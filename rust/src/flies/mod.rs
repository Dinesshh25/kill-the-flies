//! Logika lalat, sensor kursor, dan geometri lintasan (T02, T07, T08).

mod agent;
mod arena;
mod fov;
mod geometry;
mod steering;

#[cfg(test)]
mod report_tests;

pub use agent::FlyAgent;
pub use arena::{project_wall_slide, ARENA_MAX, ARENA_MIN};
pub use fov::{
    CursorDetection, FovRegion, FRONT_FOV_DISTANCE, FRONT_FOV_HALF_ANGLE_RAD, REAR_FOV_DISTANCE,
    REAR_FOV_HALF_ANGLE_RAD,
};
pub use geometry::{det2, det2_by_row_reduction, line_intersection_cramer};
pub use steering::FruitAttraction;
