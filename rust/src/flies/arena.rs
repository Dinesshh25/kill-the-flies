use crate::types::{Vec2, EPSILON};

pub const ARENA_MIN: Vec2 = Vec2 { x: 32.0, y: 32.0 };
pub const ARENA_MAX: Vec2 = Vec2 { x: 868.0, y: 618.0 };

/// Memproyeksikan kecepatan ke arah sejajar dinding (T07).
pub fn project_wall_slide(velocity: Vec2, normal: Vec2) -> Vec2 {
    let length_sq = normal.norm_sq();
    if !length_sq.is_finite() || length_sq <= EPSILON * EPSILON {
        return velocity;
    }
    velocity.sub(normal.scale(velocity.dot(normal) / length_sq))
}

pub(super) struct ArenaMovement {
    pub pos: Vec2,
    pub vel: Vec2,
    pub elapsed: f64,
    pub hit_wall: bool,
}

/// Gerakkan lalat sampai akhir langkah atau sampai kontak pertama dengan dinding.
pub(super) fn move_within_arena(pos: Vec2, velocity: Vec2, delta: f64) -> ArenaMovement {
    let pos = clamp_position(pos);
    let wall_x = if velocity.x > 0.0 {
        ARENA_MAX.x
    } else {
        ARENA_MIN.x
    };
    let wall_y = if velocity.y > 0.0 {
        ARENA_MAX.y
    } else {
        ARENA_MIN.y
    };
    let time_x = time_to_wall(pos.x, velocity.x, wall_x);
    let time_y = time_to_wall(pos.y, velocity.y, wall_y);
    let elapsed = delta.min(time_x).min(time_y);
    let hit_x = elapsed == time_x;
    let hit_y = elapsed == time_y;
    let mut next_pos = clamp_position(pos.add(velocity.scale(elapsed)));
    let mut next_vel = velocity;

    if hit_x {
        next_pos.x = wall_x;
        next_vel = project_wall_slide(next_vel, Vec2::new(1.0, 0.0));
    }
    if hit_y {
        next_pos.y = wall_y;
        next_vel = project_wall_slide(next_vel, Vec2::new(0.0, 1.0));
    }
    ArenaMovement {
        pos: next_pos,
        vel: next_vel,
        elapsed,
        hit_wall: hit_x || hit_y,
    }
}

fn clamp_position(pos: Vec2) -> Vec2 {
    Vec2::new(
        pos.x.clamp(ARENA_MIN.x, ARENA_MAX.x),
        pos.y.clamp(ARENA_MIN.y, ARENA_MAX.y),
    )
}

fn time_to_wall(pos: f64, velocity: f64, wall: f64) -> f64 {
    if velocity == 0.0 {
        f64::INFINITY
    } else {
        (wall - pos) / velocity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_projection_preserves_tangent_with_non_unit_normal() {
        let projected = project_wall_slide(Vec2::new(-120.0, 80.0), Vec2::new(2.0, 0.0));
        assert_eq!(projected, Vec2::new(0.0, 80.0));

        let normal = Vec2::new(1.0, 1.0);
        let projected = project_wall_slide(Vec2::new(3.0, 1.0), normal);
        assert_eq!(projected, Vec2::new(1.0, -1.0));
        assert!(projected.dot(normal).abs() < EPSILON);
    }

    #[test]
    fn corner_collision_removes_both_velocity_components() {
        let motion = move_within_arena(Vec2::new(42.0, 42.0), Vec2::new(-100.0, -100.0), 0.5);
        assert!(motion.hit_wall);
        assert_eq!(motion.pos, ARENA_MIN);
        assert_eq!(motion.vel, Vec2::ZERO);
        assert!((motion.elapsed - 0.1).abs() < EPSILON);
    }
}
