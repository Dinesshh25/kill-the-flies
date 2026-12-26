//! Logika lalat, sensor kursor, dan geometri lintasan (T02, T07, T08).

mod agent;
mod geometry;

pub use agent::FlyAgent;
pub use geometry::{det2, det2_by_row_reduction, line_intersection_cramer};
