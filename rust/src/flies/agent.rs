use super::fov::{detect_cursor, CursorDetection};
use crate::slot_economy::graph_economy::{is_valid_edge, neighbors};
use crate::types::{FlySnapshot, FlyState, FlyTier, Vec2, GRAPH_NODES};

const PATROL_SPEED: f64 = 110.0;

pub struct FlyAgent {
    pub snap: FlySnapshot,
    pub heading: Vec2,
    route_step: usize,
}

impl FlyAgent {
    /// Membuat lalat pada node awal dengan target yang terhubung langsung.
    pub fn new(
        id: u32,
        tier: FlyTier,
        start_node: usize,
        target_node: usize,
    ) -> Result<Self, &'static str> {
        if !is_valid_edge(start_node, target_node)? {
            return Err("Target patroli harus terhubung ke node awal");
        }
        let pos = GRAPH_NODES[start_node];
        let heading = GRAPH_NODES[target_node].sub(pos).normalized();
        let hp = tier.max_hp();

        Ok(Self {
            snap: FlySnapshot {
                id,
                tier,
                state: FlyState::Patrolling,
                pos,
                vel: Vec2::ZERO,
                hp,
                max_hp: hp,
                current_node: start_node,
                target_node,
            },
            heading,
            route_step: 0,
        })
    }

    /// Mengukur kursor dari posisi dan arah hadap lalat saat ini.
    pub fn sense_cursor(&self, cursor: Vec2) -> Option<CursorDetection> {
        detect_cursor(self.snap.pos, self.heading, cursor)
    }

    /// Sensor melingkar milik kursor, dengan radius yang ditentukan pemanggil.
    pub fn within_cursor_sensor(&self, cursor: Vec2, radius: f64) -> bool {
        radius.is_finite() && self.snap.pos.sub(cursor).norm() <= radius
    }

    /// Bergerak sampai satu node per langkah dan memilih sisi berikutnya saat tiba.
    pub fn step_patrol(&mut self, delta: f64) {
        if self.snap.state != FlyState::Patrolling || !delta.is_finite() || delta <= 0.0 {
            return;
        }
        let Some(&target) = GRAPH_NODES.get(self.snap.target_node) else {
            self.resume_patrol();
            return;
        };

        let offset = target.sub(self.snap.pos);
        let distance = offset.norm();
        let travel = PATROL_SPEED * delta;
        if distance > 0.0 {
            self.heading = offset.scale(1.0 / distance);
        }
        if travel < distance {
            self.snap.vel = self.heading.scale(PATROL_SPEED);
            self.snap.pos = self.snap.pos.add(self.heading.scale(travel));
            return;
        }

        self.snap.vel = self.heading.scale(distance / delta);
        self.snap.pos = target;
        let previous = self.snap.current_node;
        self.snap.current_node = self.snap.target_node;
        self.pick_next_target(Some(previous));
    }

    /// Menyambung patroli dari node terdekat setelah lalat keluar dari jalurnya.
    /// Pertahankan posisi lalat agar penyambungan rute tidak membuatnya berpindah seketika.
    pub fn resume_patrol(&mut self) {
        self.snap.current_node = nearest_node(self.snap.pos);
        self.pick_next_target(None);
        self.snap.state = FlyState::Patrolling;
        self.snap.vel = Vec2::ZERO;
    }

    fn pick_next_target(&mut self, previous: Option<usize>) {
        let current = self.snap.current_node;
        let mut candidates = neighbors(current).unwrap_or_default();
        if candidates.len() > 1 {
            candidates.retain(|&candidate| Some(candidate) != previous);
        }
        self.snap.target_node = if candidates.is_empty() {
            current
        } else {
            candidates[self.route_step % candidates.len()]
        };
        self.route_step = self.route_step.wrapping_add(1);
    }
}

fn nearest_node(pos: Vec2) -> usize {
    let mut nearest = 0;
    let mut best_distance_sq = f64::INFINITY;
    for (index, &node) in GRAPH_NODES.iter().enumerate() {
        let distance_sq = node.sub(pos).norm_sq();
        if distance_sq < best_distance_sq {
            nearest = index;
            best_distance_sq = distance_sq;
        }
    }
    nearest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::EPSILON;

    #[test]
    fn flies_start_at_requested_node_with_hp_for_their_tier() {
        for (tier, hp) in [
            (FlyTier::Black, 5),
            (FlyTier::Fruit, 50),
            (FlyTier::Mutant, 500),
        ] {
            let fly = FlyAgent::new(1, tier, 0, 1).unwrap();
            assert_eq!(fly.snap.pos, GRAPH_NODES[0]);
            assert_eq!(fly.snap.state, FlyState::Patrolling);
            assert_eq!(fly.snap.hp, hp);
            assert_eq!(fly.snap.max_hp, hp);
        }
        assert!(FlyAgent::new(1, FlyTier::Black, 0, 5).is_err());
        assert!(FlyAgent::new(1, FlyTier::Black, GRAPH_NODES.len(), 1).is_err());
    }

    #[test]
    fn patrol_moves_toward_target_and_advances_along_connected_edge() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
        let expected_heading = GRAPH_NODES[1].sub(GRAPH_NODES[0]).normalized();
        fly.step_patrol(0.5);

        let travel = fly.snap.pos.sub(GRAPH_NODES[0]);
        assert!(travel.sub(expected_heading.scale(55.0)).norm() < EPSILON);
        assert!((fly.snap.vel.norm() - PATROL_SPEED).abs() < EPSILON);
        assert_eq!((fly.snap.current_node, fly.snap.target_node), (0, 1));

        fly.step_patrol(4.0);
        assert_eq!(fly.snap.pos, GRAPH_NODES[1]);
        assert_eq!(fly.snap.current_node, 1);
        assert_ne!(fly.snap.target_node, 0);
        assert!(is_valid_edge(fly.snap.current_node, fly.snap.target_node).unwrap());
    }

    #[test]
    fn interrupted_route_resumes_from_nearest_node_without_teleporting() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
        let near_e = Vec2::new(485.0, 495.0);
        fly.snap.pos = near_e;
        fly.snap.state = FlyState::Resting;

        fly.resume_patrol();
        assert_eq!(fly.snap.state, FlyState::Patrolling);
        assert_eq!(fly.snap.current_node, 4);
        assert!(is_valid_edge(4, fly.snap.target_node).unwrap());
        assert_eq!(fly.snap.pos, near_e);

        let target = GRAPH_NODES[fly.snap.target_node];
        fly.step_patrol(0.1);
        assert!(target.sub(fly.snap.pos).norm_sq() < target.sub(near_e).norm_sq());
    }

    #[test]
    fn patrol_leaves_fly_unchanged_for_invalid_delta_or_other_states() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
        for delta in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            fly.step_patrol(delta);
        }
        fly.snap.state = FlyState::Fleeing;
        fly.step_patrol(0.5);

        assert_eq!(fly.snap.pos, GRAPH_NODES[0]);
        assert_eq!(fly.snap.vel, Vec2::ZERO);
        assert_eq!(fly.snap.target_node, 1);
    }

    #[test]
    fn cursor_sensor_radius_is_independent_of_fly_fov() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
        fly.heading = Vec2::new(1.0, 0.0);
        let cursor = fly.snap.pos.add(Vec2::new(-75.0, 0.0));

        assert!(fly
            .sense_cursor(fly.snap.pos.add(Vec2::new(100.0, 0.0)))
            .is_some());
        assert!(fly.sense_cursor(cursor).is_none());
        assert!(fly.within_cursor_sensor(cursor, 75.0));
        assert!(!fly.within_cursor_sensor(cursor, 74.0));
        assert!(!fly.within_cursor_sensor(cursor, f64::NAN));
    }
}
