use super::arena::move_within_arena;
use super::fov::{detect_cursor, CursorDetection};
use super::steering::{combine_motion, FruitAttraction};
use crate::slot_economy::graph_economy::{is_valid_edge, neighbors};
use crate::types::{FlySnapshot, FlyState, FlyTier, Vec2, GRAPH_NODES};

const PATROL_SPEED: f64 = 110.0;
const FLEE_SPEED: f64 = 290.0;
const FLEE_DURATION: f64 = 0.9;
const REST_DURATION: f64 = 1.1;
const TAKEOFF_DELAY: f64 = 0.25;
const WALL_SLIDE_DURATION: f64 = 0.25;

pub struct FlyAgent {
    pub snap: FlySnapshot,
    pub heading: Vec2,
    route_step: usize,
    state_time_left: f64,
    takeoff_time_left: Option<f64>,
    escape_direction: Vec2,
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
            state_time_left: 0.0,
            takeoff_time_left: None,
            escape_direction: Vec2::ZERO,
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

    /// Memajukan perilaku lalat. `None` berarti kursor berada di luar arena.
    pub fn update(&mut self, delta: f64, cursor: Option<Vec2>) {
        self.update_with_fruit(delta, cursor, None);
    }

    /// Memajukan perilaku dengan posisi dan jenis buah yang sedang aktif.
    pub fn update_with_fruit(
        &mut self,
        delta: f64,
        cursor: Option<Vec2>,
        fruit: Option<FruitAttraction>,
    ) {
        if !delta.is_finite() || delta <= 0.0 {
            return;
        }
        match self.snap.state {
            FlyState::Patrolling => {
                if let Some(detection) = cursor.and_then(|pos| self.sense_cursor(pos)) {
                    self.start_flee(detection.escape_direction);
                    self.step_flee(delta, fruit);
                } else {
                    self.step_patrol_with_fruit(delta, fruit);
                }
            }
            FlyState::Fleeing => self.step_flee(delta, fruit),
            FlyState::Resting => {
                let detection = cursor.and_then(|pos| self.sense_cursor(pos));
                self.step_rest(delta, detection, fruit);
            }
            FlyState::WallSliding => self.step_wall_slide(delta),
        }
    }

    /// Bergerak sampai satu node per langkah dan memilih sisi berikutnya saat tiba.
    pub fn step_patrol(&mut self, delta: f64) {
        self.step_patrol_with_fruit(delta, None);
    }

    fn step_patrol_with_fruit(&mut self, delta: f64, fruit: Option<FruitAttraction>) {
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
            self.heading = combine_motion(self.heading, self.fruit_pull(fruit), None).normalized();
            self.move_or_slide(self.heading.scale(PATROL_SPEED), delta, delta);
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
        self.state_time_left = 0.0;
        self.takeoff_time_left = None;
        self.escape_direction = Vec2::ZERO;
    }

    fn start_flee(&mut self, direction: Vec2) {
        self.heading = direction;
        self.escape_direction = direction;
        self.snap.state = FlyState::Fleeing;
        self.state_time_left = FLEE_DURATION;
        self.takeoff_time_left = None;
    }

    fn step_flee(&mut self, delta: f64, fruit: Option<FruitAttraction>) {
        let travel_time = delta.min(self.state_time_left);
        let path = GRAPH_NODES
            .get(self.snap.target_node)
            .map_or(Vec2::ZERO, |&target| target.sub(self.snap.pos).normalized());
        self.heading =
            combine_motion(path, self.fruit_pull(fruit), Some(self.escape_direction)).normalized();
        if self.move_or_slide(self.heading.scale(FLEE_SPEED), travel_time, delta) {
            return;
        }
        self.state_time_left -= travel_time;
        if self.state_time_left <= 0.0 {
            self.snap.state = FlyState::Resting;
            self.snap.vel = Vec2::ZERO;
            self.state_time_left = REST_DURATION;
        }
    }

    fn fruit_pull(&self, fruit: Option<FruitAttraction>) -> Vec2 {
        fruit.map_or(Vec2::ZERO, |fruit| {
            fruit.pull(self.snap.pos, self.snap.tier)
        })
    }

    fn move_or_slide(&mut self, velocity: Vec2, travel_time: f64, frame_time: f64) -> bool {
        let movement = move_within_arena(self.snap.pos, velocity, travel_time);
        self.snap.pos = movement.pos;
        self.snap.vel = movement.vel;
        if movement.hit_wall {
            self.snap.state = FlyState::WallSliding;
            self.state_time_left = WALL_SLIDE_DURATION;
            self.step_wall_slide(frame_time - movement.elapsed);
        }
        movement.hit_wall
    }

    fn step_wall_slide(&mut self, delta: f64) {
        let travel_time = delta.min(self.state_time_left);
        let movement = move_within_arena(self.snap.pos, self.snap.vel, travel_time);
        self.snap.pos = movement.pos;
        self.snap.vel = movement.vel;
        let direction = movement.vel.normalized();
        if direction != Vec2::ZERO {
            self.heading = direction;
        }

        self.state_time_left -= travel_time;
        if self.state_time_left <= 0.0 {
            self.resume_patrol();
        }
    }

    fn step_rest(
        &mut self,
        delta: f64,
        detection: Option<CursorDetection>,
        fruit: Option<FruitAttraction>,
    ) {
        self.state_time_left = (self.state_time_left - delta).max(0.0);
        if let Some(detection) = detection {
            let wait = self.takeoff_time_left.get_or_insert(TAKEOFF_DELAY);
            let waited = delta.min(*wait);
            *wait -= waited;
            if *wait <= 0.0 {
                self.start_flee(detection.escape_direction);
                self.step_flee(delta - waited, fruit);
            }
        } else {
            self.takeoff_time_left = None;
            if self.state_time_left <= 0.0 {
                self.resume_patrol();
            }
        }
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
    use crate::flies::ARENA_MIN;
    use crate::types::{FruitKind, EPSILON};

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

    #[test]
    fn detecting_cursor_from_front_starts_a_timed_diagonal_flight() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
        let start = Vec2::new(500.0, 300.0);
        fly.snap.pos = start;
        fly.heading = Vec2::new(1.0, 0.0);
        fly.update(0.1, Some(start.add(Vec2::new(80.0, 25.0))));

        assert_eq!(fly.snap.state, FlyState::Fleeing);
        assert!(fly.snap.pos.x < start.x && fly.snap.pos.y < start.y);
        assert!((fly.snap.vel.norm() - FLEE_SPEED).abs() < EPSILON);

        let mid_flight = fly.snap.pos;
        fly.update(FLEE_DURATION, None);
        assert_eq!(fly.snap.state, FlyState::Resting);
        assert_eq!(fly.snap.vel, Vec2::ZERO);
        let total_travel = mid_flight.sub(start).norm() + fly.snap.pos.sub(mid_flight).norm();
        assert!((total_travel - FLEE_SPEED * FLEE_DURATION).abs() < EPSILON);
    }

    fn fly_resting_near_e() -> FlyAgent {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 4, 5).unwrap();
        let start = Vec2::new(220.0, 480.0);
        fly.snap.pos = start;
        fly.heading = Vec2::new(1.0, 0.0);
        fly.update(FLEE_DURATION, Some(start.add(Vec2::new(-40.0, 0.0))));
        assert_eq!(fly.snap.state, FlyState::Resting);
        assert!((fly.snap.pos.x - 481.0).abs() < EPSILON);
        assert_eq!(fly.snap.pos.y, start.y);
        fly
    }

    #[test]
    fn rest_ends_on_nearest_graph_node_when_cursor_is_away() {
        let mut fly = fly_resting_near_e();
        let landing_pos = fly.snap.pos;
        fly.update(0.5, None);
        assert_eq!(fly.snap.state, FlyState::Resting);
        assert_eq!(fly.snap.pos, landing_pos);

        fly.update(REST_DURATION - 0.5, None);
        assert_eq!(fly.snap.state, FlyState::Patrolling);
        assert_eq!(fly.snap.current_node, 4);
        assert!(is_valid_edge(4, fly.snap.target_node).unwrap());
        assert_eq!(fly.snap.pos, landing_pos);
    }

    #[test]
    fn resting_fly_requires_a_continuous_threat_before_takeoff() {
        let mut fly = fly_resting_near_e();
        let landing_pos = fly.snap.pos;
        let cursor = Some(landing_pos.add(Vec2::new(100.0, 0.0)));

        fly.update(0.10, cursor);
        fly.update(0.05, None);
        fly.update(0.20, cursor);
        assert_eq!(fly.snap.state, FlyState::Resting);
        assert_eq!(fly.snap.pos, landing_pos);

        fly.update(0.06, cursor);
        assert_eq!(fly.snap.state, FlyState::Fleeing);
        assert!(fly.snap.pos.x < landing_pos.x);
    }

    #[test]
    fn fleeing_fly_slides_along_wall_then_resumes_nearest_route() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
        let start = Vec2::new(50.0, 250.0);
        fly.snap.pos = start;
        fly.heading = Vec2::new(1.0, 0.0);
        fly.update(0.1, Some(start.add(Vec2::new(80.0, 25.0))));

        assert_eq!(fly.snap.state, FlyState::WallSliding);
        assert_eq!(fly.snap.pos.x, ARENA_MIN.x);
        assert_eq!(fly.snap.vel.x, 0.0);
        assert!(fly.snap.vel.y < 0.0);

        let first_wall_pos = fly.snap.pos;
        fly.update(WALL_SLIDE_DURATION, None);
        assert_eq!(fly.snap.state, FlyState::Patrolling);
        assert_eq!(fly.snap.vel, Vec2::ZERO);
        assert_eq!(fly.snap.pos.x, ARENA_MIN.x);
        assert!(fly.snap.pos.y < first_wall_pos.y);
        assert_eq!(fly.snap.current_node, 0);
        assert!(is_valid_edge(0, fly.snap.target_node).unwrap());
    }

    #[test]
    fn compatible_fruit_bends_patrol_toward_it_without_losing_the_route() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
        let mut mutant = FlyAgent::new(2, FlyTier::Mutant, 0, 1).unwrap();
        let start = fly.snap.pos;
        let fruit = Some(FruitAttraction {
            kind: FruitKind::Mango,
            pos: start.add(Vec2::new(0.0, 100.0)),
        });

        fly.update_with_fruit(0.1, None, fruit);
        mutant.update_with_fruit(0.1, None, fruit);

        assert!(fly.snap.pos.x > start.x && fly.snap.pos.y > start.y);
        assert!(mutant.snap.pos.x > start.x && mutant.snap.pos.y < start.y);
        assert_eq!((fly.snap.current_node, fly.snap.target_node), (0, 1));
        assert!((fly.snap.vel.norm() - PATROL_SPEED).abs() < EPSILON);
    }

    #[test]
    fn fruit_bends_the_escape_but_the_fly_still_moves_away_from_the_cursor() {
        let mut fly = FlyAgent::new(1, FlyTier::Black, 4, 5).unwrap();
        let mut plain = FlyAgent::new(2, FlyTier::Black, 4, 5).unwrap();
        let start = fly.snap.pos;
        let cursor = Vec2::new(start.x + 80.0, start.y + 25.0);
        let fruit = Some(FruitAttraction {
            kind: FruitKind::Watermelon,
            pos: start.add(Vec2::new(0.0, 100.0)),
        });

        fly.update_with_fruit(0.1, Some(cursor), fruit);
        plain.update(0.1, Some(cursor));

        assert_eq!(fly.snap.state, FlyState::Fleeing);
        assert!(fly.snap.pos.y > plain.snap.pos.y);
        assert!(fly.snap.pos.sub(start).dot(cursor.sub(start)) < 0.0);
    }
}
