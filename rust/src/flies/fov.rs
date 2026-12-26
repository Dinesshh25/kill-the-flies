use crate::types::{Vec2, EPSILON};
use std::f64::consts::PI;

pub const FRONT_FOV_DISTANCE: f64 = 160.0;
pub const FRONT_FOV_HALF_ANGLE_RAD: f64 = 55.0 * PI / 180.0;
pub const REAR_FOV_DISTANCE: f64 = 55.0;
pub const REAR_FOV_HALF_ANGLE_RAD: f64 = 60.0 * PI / 180.0;
const DIAGONAL_ESCAPE_RAD: f64 = 35.0 * PI / 180.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FovRegion {
    Front,
    Rear,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CursorDetection {
    pub region: FovRegion,
    pub distance: f64,
    pub dot: f64,
    pub cross_z: f64,
    pub escape_direction: Vec2,
}

pub(super) fn detect_cursor(pos: Vec2, heading: Vec2, cursor: Vec2) -> Option<CursorDetection> {
    let heading = heading.normalized();
    if heading == Vec2::ZERO || !heading.x.is_finite() || !heading.y.is_finite() {
        return None;
    }

    let to_cursor = cursor.sub(pos);
    let distance = to_cursor.norm();
    if !distance.is_finite() || distance > FRONT_FOV_DISTANCE + EPSILON {
        return None;
    }
    // Jika kursor tepat menumpuk di lalat, gunakan arah hadap sebagai arah ancaman.
    let direction = if distance <= EPSILON {
        heading
    } else {
        to_cursor.scale(1.0 / distance)
    };
    let dot = heading.dot(direction);
    let cross_z = heading.cross_z(direction);

    let (region, escape_direction) = if dot >= FRONT_FOV_HALF_ANGLE_RAD.cos() - EPSILON {
        // +Y ke bawah. Rotasikan arah balik ke sisi yang menjauhi kursor.
        let angle = DIAGONAL_ESCAPE_RAD.copysign(cross_z);
        let (sin, cos) = angle.sin_cos();
        let back = heading.scale(-1.0);
        let diagonal = Vec2::new(back.x * cos - back.y * sin, back.x * sin + back.y * cos);
        (FovRegion::Front, diagonal)
    } else if distance <= REAR_FOV_DISTANCE + EPSILON
        && dot <= -REAR_FOV_HALF_ANGLE_RAD.cos() + EPSILON
    {
        (FovRegion::Rear, heading)
    } else {
        return None;
    };

    Some(CursorDetection {
        region,
        distance,
        dot,
        cross_z,
        escape_direction,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_and_rear_cones_use_different_distance_limits() {
        let pos = Vec2::new(400.0, 300.0);
        let right = Vec2::new(1.0, 0.0);
        for (region, limit, sign) in [
            (FovRegion::Front, FRONT_FOV_DISTANCE, 1.0),
            (FovRegion::Rear, REAR_FOV_DISTANCE, -1.0),
        ] {
            let at_limit = pos.add(right.scale(sign * limit));
            let outside = pos.add(right.scale(sign * (limit + 1.0)));
            assert_eq!(detect_cursor(pos, right, at_limit).unwrap().region, region);
            assert!(detect_cursor(pos, right, outside).is_none());
        }
        assert!(detect_cursor(pos, right, pos.add(Vec2::new(0.0, 30.0))).is_none());
    }

    #[test]
    fn front_detection_turns_back_diagonally_away_from_either_side() {
        let pos = Vec2::ZERO;
        let heading = Vec2::new(3.0, 0.0);
        for side in [-1.0, 1.0] {
            let to_cursor = Vec2::new(80.0, side * 110.0);
            let detection = detect_cursor(pos, heading, to_cursor).unwrap();
            assert_eq!(detection.region, FovRegion::Front);
            assert_eq!(detection.cross_z.signum(), side);
            assert!(detection.escape_direction.x < 0.0);
            assert!(detection.escape_direction.y * side < 0.0);
            assert!(detection.escape_direction.dot(to_cursor) < 0.0);
            assert!((detection.escape_direction.norm() - 1.0).abs() < EPSILON);
        }
    }

    #[test]
    fn rear_detection_escapes_straight_along_heading() {
        let heading = Vec2::new(0.0, 5.0);
        let detection = detect_cursor(Vec2::ZERO, heading, Vec2::new(20.0, -40.0)).unwrap();
        assert_eq!(detection.region, FovRegion::Rear);
        assert_eq!(detection.escape_direction, Vec2::new(0.0, 1.0));
        assert!(detection.dot < 0.0);
    }

    #[test]
    fn overlap_uses_heading_and_invalid_vectors_do_not_detect() {
        let pos = Vec2::new(10.0, 20.0);
        let heading = Vec2::new(1.0, 0.0);
        let detection = detect_cursor(pos, heading, pos).unwrap();
        assert_eq!(detection.region, FovRegion::Front);
        assert_eq!(detection.distance, 0.0);
        assert!((detection.escape_direction.norm() - 1.0).abs() < EPSILON);
        assert!(detect_cursor(pos, Vec2::ZERO, pos).is_none());
        assert!(detect_cursor(pos, heading, Vec2::new(f64::NAN, 0.0)).is_none());
    }
}
