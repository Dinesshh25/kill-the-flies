use crate::slot_economy::graph_economy::{solve_spl_2x2, Spl2VarResult};
use crate::types::Vec2;

/// Determinan matriks 2×2 dengan ekspansi kofaktor pada baris pertama.
/// Jika kolom matriks adalah dua sisi area pukul, nilai mutlaknya adalah luas area.
pub fn det2([[a, b], [c, d]]: [[f64; 2]; 2]) -> f64 {
    a * d - b * c
}

/// Determinan matriks 2×2 dengan eliminasi baris dan pivot parsial.
pub fn det2_by_row_reduction(mut matrix: [[f64; 2]; 2]) -> f64 {
    let mut sign = 1.0;
    if matrix[1][0].abs() > matrix[0][0].abs() {
        matrix.swap(0, 1);
        sign = -1.0;
    }

    let [[pivot, upper_right], [lower_left, lower_right]] = matrix;
    if pivot == 0.0 {
        return 0.0;
    }

    let second_pivot = lower_right - (lower_left / pivot) * upper_right;
    sign * pivot * second_pivot
}

/// Titik potong unik garis gerak lalat dan garis ayunan alat, memakai aturan Cramer.
/// Garis berlaku ke dua arah. Garis sejajar, berimpit, dan arah nol mengembalikan `None`.
pub fn line_intersection_cramer(
    fly_pos: Vec2,
    fly_direction: Vec2,
    swing_pos: Vec2,
    swing_direction: Vec2,
) -> Option<Vec2> {
    let fly_direction = fly_direction.normalized();
    let swing_direction = swing_direction.normalized();
    let offset = swing_pos.sub(fly_pos);

    // fly_pos + t·fly_direction = swing_pos + u·swing_direction
    let coefficients = [
        [fly_direction.x, -swing_direction.x],
        [fly_direction.y, -swing_direction.y],
    ];
    let Spl2VarResult::Unique {
        x: fly_distance, ..
    } = solve_spl_2x2(coefficients, [offset.x, offset.y])
    else {
        return None;
    };

    let point = fly_pos.add(fly_direction.scale(fly_distance));
    (point.x.is_finite() && point.y.is_finite()).then_some(point)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::EPSILON;

    #[test]
    fn determinant_methods_match_manual_results() {
        let cases = [
            ([[4.0, 1.0], [2.0, 3.0]], 10.0),
            ([[0.0, 4.0], [3.0, 2.0]], -12.0),
            ([[2.0, 4.0], [1.0, 2.0]], 0.0),
            ([[0.0, 4.0], [0.0, 2.0]], 0.0),
        ];
        for (matrix, expected) in cases {
            let cofactor = det2(matrix);
            let reduction = det2_by_row_reduction(matrix);
            assert!((cofactor - expected).abs() < EPSILON);
            assert!((reduction - expected).abs() < EPSILON);
        }
    }

    #[test]
    fn row_reduction_preserves_small_nonzero_determinants() {
        let matrix = [[EPSILON / 8.0, 0.0], [0.0, 2.0]];
        assert_eq!(det2_by_row_reduction(matrix), EPSILON / 4.0);
    }

    #[test]
    fn cramer_finds_crossing_of_two_diagonal_lines() {
        let point = line_intersection_cramer(
            Vec2::new(2.0, 1.0),
            Vec2::new(20.0, 10.0),
            Vec2::new(8.0, 1.0),
            Vec2::new(-0.5, 0.5),
        )
        .unwrap();

        assert!(point.sub(Vec2::new(6.0, 3.0)).norm() < EPSILON);
    }

    #[test]
    fn cramer_rejects_lines_without_a_unique_crossing() {
        let along_x = Vec2::new(1.0, 0.0);
        let above = Vec2::new(0.0, 2.0);
        let on_line = Vec2::new(3.0, 0.0);

        assert_eq!(
            line_intersection_cramer(Vec2::ZERO, along_x, above, along_x),
            None
        );
        assert_eq!(
            line_intersection_cramer(Vec2::ZERO, along_x, on_line, along_x),
            None
        );
        assert_eq!(
            line_intersection_cramer(Vec2::ZERO, Vec2::ZERO, above, along_x),
            None
        );
    }
}
