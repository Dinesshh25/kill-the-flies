use crate::slot_economy::fruit_basis::fruit_attraction_profile;
use crate::types::{FlyTier, FruitKind, Vec2};

const FRUIT_WEIGHT_PER_PROFILE: f64 = 0.15;
const FLEE_PATH_WEIGHT: f64 = 0.2;
const FLEE_FRUIT_WEIGHT: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FruitAttraction {
    pub kind: FruitKind,
    pub pos: Vec2,
}

impl FruitAttraction {
    pub(super) fn pull(self, from: Vec2, tier: FlyTier) -> Vec2 {
        let profile_index = match tier {
            FlyTier::Black => 0,
            FlyTier::Fruit => 1,
            FlyTier::Mutant => 2,
        };
        let weight = fruit_attraction_profile(self.kind)[profile_index] * FRUIT_WEIGHT_PER_PROFILE;
        if weight == 0.0 || !self.pos.x.is_finite() || !self.pos.y.is_finite() {
            return Vec2::ZERO;
        }
        self.pos.sub(from).normalized().scale(weight)
    }
}

/// Kombinasi linear arah graf, tarikan buah, dan dorongan kabur sebelum normalisasi (T08).
pub(super) fn combine_motion(path: Vec2, fruit_pull: Vec2, escape: Option<Vec2>) -> Vec2 {
    match escape {
        Some(escape) => path
            .scale(FLEE_PATH_WEIGHT)
            .add(fruit_pull.scale(FLEE_FRUIT_WEIGHT))
            .add(escape),
        None => path.add(fruit_pull),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::EPSILON;

    #[test]
    fn fleeing_combination_matches_manual_weighted_sum() {
        let path = Vec2::new(1.0, 0.0);
        let escape = Vec2::new(-0.6, -0.8);
        let fruit = FruitAttraction {
            kind: FruitKind::Watermelon,
            pos: Vec2::new(0.0, 100.0),
        };
        let pull = fruit.pull(Vec2::ZERO, FlyTier::Black);
        let combined = combine_motion(path, pull, Some(escape));

        assert!(combined.sub(Vec2::new(-0.4, -0.575)).norm() < EPSILON);
        assert!(combined.dot(escape) > 0.0);
    }

    #[test]
    fn fruit_pull_uses_the_profile_of_the_flys_tier() {
        let mango = FruitAttraction {
            kind: FruitKind::Mango,
            pos: Vec2::new(100.0, 0.0),
        };
        assert!((mango.pull(Vec2::ZERO, FlyTier::Black).x - 0.30).abs() < EPSILON);
        assert!((mango.pull(Vec2::ZERO, FlyTier::Fruit).x - 0.15).abs() < EPSILON);
        assert_eq!(mango.pull(Vec2::ZERO, FlyTier::Mutant), Vec2::ZERO);
        assert_eq!(mango.pull(mango.pos, FlyTier::Black), Vec2::ZERO);
    }
}
