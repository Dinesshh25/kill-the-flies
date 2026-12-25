// TODO Anggota 3: SPL/graf (T01), rank/nulitas matriks buah (T10),
// eigenvektor Markov 3x3 + seeded RNG (T13)
use crate::types::{
    FlySnapshot, FlyState, FlyTier, Vec2, ADJ_MATRIX, EPSILON, GRAPH_LABELS, GRAPH_NODES,
};

// Batas arena referensi (selaras dengan GRAPH_NODES 900x650 di types.rs)
pub const ARENA_MIN_X: f64 = 32.0;
pub const ARENA_MAX_X: f64 = 868.0;
pub const ARENA_MIN_Y: f64 = 32.0;
pub const ARENA_MAX_Y: f64 = 618.0;

// Parameter steering & sensor (kalibrasi ulang saat balancing)
pub const PATROL_SPEED: f64 = 110.0;
pub const FLEE_SPEED: f64 = 290.0;
pub const STEER_RATE: f64 = 7.5;
pub const ARRIVE_RADIUS: f64 = 18.0;

pub const FRONT_FOV_DIST: f64 = 160.0;
pub const FRONT_FOV_COS: f64 = 0.573_576; // cos(55 deg) -> kerucut depan total 110 deg
pub const REAR_FOV_DIST: f64 = 55.0;
pub const REAR_FOV_COS: f64 = -0.5; // -cos(60 deg) -> sensor belakang kecil
pub const DIAGONAL_ESCAPE_RAD: f64 = 0.610_865; // 35 deg

pub const FLEE_DURATION: f64 = 0.9;
pub const REST_DURATION: f64 = 1.1;
pub const TAKEOFF_DELAY: f64 = 0.25;
pub const WALL_SLIDE_DURATION: f64 = 0.25;

/// Determinan 2x2 (T02) — juga siap dipanggil read-only oleh modul tools/.
pub fn det2(a: Vec2, b: Vec2) -> f64 {
    a.x * b.y - a.y * b.x
}

/// Transformasi rotasi 2D (T12) pada konvensi Godot 2D (+Y ke bawah).
pub fn rotate_vec(v: Vec2, rad: f64) -> Vec2 {
    let (s, c) = rad.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// Proyeksi vektor untuk wall-sliding (T07): buang komponen yang menembus dinding.
pub fn project_wall_slide(vel: Vec2, inward_normal: Vec2) -> Vec2 {
    let vn = vel.dot(inward_normal);
    if vn < 0.0 {
        vel.sub(inward_normal.scale(vn))
    } else {
        vel
    }
}

/// Cari indeks node graf A-F terdekat dari posisi lalat.
pub fn nearest_node_idx(pos: Vec2) -> usize {
    let mut best_idx = 0;
    let mut best_dist_sq = f64::INFINITY;
    for (i, node) in GRAPH_NODES.iter().enumerate() {
        let d_sq = node.sub(pos).norm_sq();
        if d_sq < best_dist_sq {
            best_dist_sq = d_sq;
            best_idx = i;
        }
    }
    best_idx
}

/// Pilih tetangga terhubung dari baris ADJ_MATRIX secara deterministik (bisa direproduksi).
pub fn pick_next_neighbor(current: usize, prev: Option<usize>, step_counter: usize) -> usize {
    let mut candidates = Vec::new();
    for (j, &connected) in ADJ_MATRIX[current].iter().enumerate() {
        if connected == 1 && Some(j) != prev {
            candidates.push(j);
        }
    }
    if candidates.is_empty() {
        for (j, &connected) in ADJ_MATRIX[current].iter().enumerate() {
            if connected == 1 {
                candidates.push(j);
            }
        }
    }
    if candidates.is_empty() {
        current
    } else {
        candidates[step_counter % candidates.len()]
    }
}

pub struct FlyAgent {
    pub snap: FlySnapshot,
    pub heading: Vec2,
    flee_timer: f64,
    rest_timer: f64,
    takeoff_timer: f64,
    wall_slide_timer: f64,
    route_step: usize,
}

impl FlyAgent {
    pub fn new(id: u32, tier: FlyTier, start_node: usize, target_node: usize) -> Self {
        let pos = GRAPH_NODES[start_node];
        let initial_dir = GRAPH_NODES[target_node].sub(pos).normalized();
        let heading = if initial_dir.norm() > EPSILON {
            initial_dir
        } else {
            Vec2::new(1.0, 0.0)
        };

        Self {
            snap: FlySnapshot {
                id,
                tier,
                state: FlyState::Patrolling,
                pos,
                vel: Vec2::ZERO,
                hp: tier.max_hp(),
                max_hp: tier.max_hp(),
                current_node: start_node,
                target_node,
            },
            heading,
            flee_timer: 0.0,
            rest_timer: 0.0,
            takeoff_timer: 0.0,
            wall_slide_timer: 0.0,
            route_step: 0,
        }
    }

    pub fn update(&mut self, delta: f64, cursor: Vec2, fruit_dir: Vec2, fruit_weight: f64) {
        if delta <= 0.0 {
            return;
        }

        let to_cursor = cursor.sub(self.snap.pos);
        let dist_cursor = to_cursor.norm();
        let dir_to_cursor = if dist_cursor > EPSILON {
            to_cursor.scale(1.0 / dist_cursor)
        } else {
            self.heading
        };
        let away_dir = dir_to_cursor.scale(-1.0);

        // Sensor FOV depan & belakang (T07: dot product)
        let dot_fov = self.heading.dot(dir_to_cursor);
        let in_front = dist_cursor <= FRONT_FOV_DIST && dot_fov >= FRONT_FOV_COS;
        let in_rear = dist_cursor <= REAR_FOV_DIST && dot_fov <= REAR_FOV_COS;
        let cursor_detected = in_front || in_rear;

        // 1. Transisi state lalat
        match self.snap.state {
            FlyState::Patrolling => {
                if cursor_detected {
                    self.snap.state = FlyState::Fleeing;
                    self.flee_timer = FLEE_DURATION;
                }
            }
            FlyState::Fleeing => {
                self.flee_timer -= delta;
                if self.flee_timer <= 0.0 || dist_cursor > FRONT_FOV_DIST * 1.25 {
                    self.snap.state = FlyState::Resting;
                    self.rest_timer = REST_DURATION;
                    self.takeoff_timer = 0.0;
                    self.snap.vel = Vec2::ZERO;
                    return;
                }
            }
            FlyState::Resting => {
                if cursor_detected {
                    if self.takeoff_timer <= 0.0 {
                        self.takeoff_timer = TAKEOFF_DELAY;
                    } else {
                        self.takeoff_timer -= delta;
                        if self.takeoff_timer <= 0.0 {
                            self.snap.state = FlyState::Fleeing;
                            self.flee_timer = FLEE_DURATION;
                        }
                    }
                    if self.snap.state == FlyState::Resting {
                        return;
                    }
                } else {
                    self.takeoff_timer = 0.0;
                    self.rest_timer -= delta;
                    if self.rest_timer <= 0.0 {
                        self.reroute_from_nearest();
                        self.snap.state = FlyState::Patrolling;
                    } else {
                        return;
                    }
                }
            }
            FlyState::WallSliding => {
                self.wall_slide_timer -= delta;
                if self.wall_slide_timer <= 0.0 {
                    self.reroute_from_nearest();
                    self.snap.state = FlyState::Patrolling;
                }
            }
        }

        // 2. Arah patroli graf A-F
        let to_target = GRAPH_NODES[self.snap.target_node].sub(self.snap.pos);
        if matches!(self.snap.state, FlyState::Patrolling | FlyState::WallSliding)
            && to_target.norm() <= ARRIVE_RADIUS
        {
            let prev = self.snap.current_node;
            self.snap.current_node = self.snap.target_node;
            self.route_step += 1;
            self.snap.target_node =
                pick_next_neighbor(self.snap.current_node, Some(prev), self.route_step);
        }
        let path_dir = GRAPH_NODES[self.snap.target_node]
            .sub(self.snap.pos)
            .normalized();

        // 3. Arah kabur (depan = diagonal via cross_z + rotasi T12; belakang = lurus ke depan)
        let flee_dir = if in_front || (self.snap.state == FlyState::Fleeing && dot_fov >= 0.0) {
            let side = if self.heading.cross_z(dir_to_cursor) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            rotate_vec(away_dir, side * DIAGONAL_ESCAPE_RAD)
        } else {
            away_dir
        };

        // 4. Kombinasi linear arah gerak (T08)
        let (w_path, w_flee, target_speed) = match self.snap.state {
            FlyState::Patrolling => (1.0, 0.0, PATROL_SPEED),
            FlyState::Fleeing => (0.2, 1.0, FLEE_SPEED),
            FlyState::WallSliding => (1.0, 0.0, PATROL_SPEED * 1.1),
            FlyState::Resting => (0.0, 0.0, 0.0),
        };

        let combined = path_dir
            .scale(w_path)
            .add(flee_dir.scale(w_flee))
            .add(fruit_dir.scale(fruit_weight));

        let desired_vel = combined.normalized().scale(target_speed);
        let steering = desired_vel.sub(self.snap.vel).scale(STEER_RATE);
        let mut next_vel = self.snap.vel.add(steering.scale(delta));

        if next_vel.norm() > target_speed && target_speed > EPSILON {
            next_vel = next_vel.normalized().scale(target_speed);
        }

        let mut next_pos = self.snap.pos.add(next_vel.scale(delta));

        // 5. Batas arena & proyeksi wall-sliding (T07)
        let mut hit_wall = false;
        if next_pos.x < ARENA_MIN_X {
            next_pos.x = ARENA_MIN_X;
            next_vel = project_wall_slide(next_vel, Vec2::new(1.0, 0.0));
            hit_wall = true;
        } else if next_pos.x > ARENA_MAX_X {
            next_pos.x = ARENA_MAX_X;
            next_vel = project_wall_slide(next_vel, Vec2::new(-1.0, 0.0));
            hit_wall = true;
        }

        if next_pos.y < ARENA_MIN_Y {
            next_pos.y = ARENA_MIN_Y;
            next_vel = project_wall_slide(next_vel, Vec2::new(0.0, 1.0));
            hit_wall = true;
        } else if next_pos.y > ARENA_MAX_Y {
            next_pos.y = ARENA_MAX_Y;
            next_vel = project_wall_slide(next_vel, Vec2::new(0.0, -1.0));
            hit_wall = true;
        }

        if hit_wall {
            self.snap.state = FlyState::WallSliding;
            self.wall_slide_timer = WALL_SLIDE_DURATION;
        }

        self.snap.pos = next_pos;
        self.snap.vel = next_vel;
        if next_vel.norm() > 1.0 {
            self.heading = next_vel.normalized();
        }
    }

    pub fn reroute_from_nearest(&mut self) {
        let nearest = nearest_node_idx(self.snap.pos);
        self.snap.current_node = nearest;
        self.route_step += 1;
        self.snap.target_node = pick_next_neighbor(nearest, None, self.route_step);
    }

    pub fn debug_summary(&self) -> String {
        format!(
            "state={:?} pos=({:.1},{:.1}) rute={}->{}",
            self.snap.state,
            self.snap.pos.x,
            self.snap.pos.y,
            GRAPH_LABELS[self.snap.current_node],
            GRAPH_LABELS[self.snap.target_node]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn det2_returns_correct_area() {
        assert!((det2(Vec2::new(3.0, 1.0), Vec2::new(2.0, 5.0)) - 13.0).abs() < EPSILON);
    }

    #[test]
    fn front_fov_triggers_diagonal_flee() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1);
        fly.snap.pos = Vec2::new(400.0, 300.0);
        fly.heading = Vec2::new(1.0, 0.0);
        // Kursor di depan-bawah kanan
        fly.update(0.05, Vec2::new(480.0, 310.0), Vec2::ZERO, 0.0);

        assert_eq!(fly.snap.state, FlyState::Fleeing);
        assert!(fly.snap.vel.x < 0.0, "harus berbalik ke belakang");
        assert!(fly.snap.vel.y < 0.0, "harus menyerong ke atas menjauhi kursor");
    }

    #[test]
    fn rear_fov_triggers_forward_flee() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1);
        fly.snap.pos = Vec2::new(400.0, 300.0);
        fly.heading = Vec2::new(1.0, 0.0);
        // Kursor tepat di belakang (jarak 40 <= REAR_FOV_DIST)
        fly.update(0.05, Vec2::new(360.0, 300.0), Vec2::ZERO, 0.0);

        assert_eq!(fly.snap.state, FlyState::Fleeing);
        assert!(fly.snap.vel.x > 0.0, "harus lari ke depan menjauhi kursor");
    }

    #[test]
    fn reroute_resumes_from_nearest_node_e() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1); // awal A -> B
        fly.snap.pos = Vec2::new(485.0, 495.0); // jatuh dekat E (480, 500)
        fly.reroute_from_nearest();

        assert_eq!(fly.snap.current_node, 4, "harus lanjut dari node E");
        assert_eq!(ADJ_MATRIX[4][fly.snap.target_node], 1, "target harus terhubung ke E");
    }

    #[test]
    fn wall_slide_removes_normal_velocity() {
        let slid = project_wall_slide(Vec2::new(-120.0, 80.0), Vec2::new(1.0, 0.0));
        assert!(slid.x.abs() < EPSILON);
        assert!((slid.y - 80.0).abs() < EPSILON);
    }
}
