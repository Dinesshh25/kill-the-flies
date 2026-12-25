use crate::types::{EPSILON, FlyTier, FruitKind};
use serde::{Deserialize, Serialize};

/// Mengembalikan profil daya tarik buah sebagai vektor kolom [Hitam, Buah, Mutant].
pub fn fruit_attraction_profile(fruit: FruitKind) -> [f64; 3] {
    match fruit {
        FruitKind::Banana => [1.0, 0.0, 0.0],
        FruitKind::Mango => [2.0, 1.0, 0.0],
        FruitKind::Watermelon => [3.0, 2.0, 1.0],
    }
}

/// Memeriksa apakah buah tertentu dapat menarik jenis lalat `tier`.
pub fn can_attract_fly(fruit: FruitKind, tier: FlyTier) -> bool {
    let idx = match tier {
        FlyTier::Black => 0,
        FlyTier::Fruit => 1,
        FlyTier::Mutant => 2,
    };
    fruit_attraction_profile(fruit)[idx] > EPSILON
}

/// Matriks kolom 3x3 default: [Pisang | Mangga | Semangka].
pub fn default_fruit_matrix() -> [[f64; 3]; 3] {
    let cols = [
        fruit_attraction_profile(FruitKind::Banana),
        fruit_attraction_profile(FruitKind::Mango),
        fruit_attraction_profile(FruitKind::Watermelon),
    ];
    let mut m = [[0.0; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            m[row][col] = cols[col][row];
        }
    }
    m
}

/// Kasus batas hipotesis "buah duplikat": kolom 2 menggandakan profil Mangga (2, 1, 0).
pub fn duplicate_fruit_matrix() -> [[f64; 3]; 3] {
    let cols = [
        fruit_attraction_profile(FruitKind::Banana),
        fruit_attraction_profile(FruitKind::Mango),
        fruit_attraction_profile(FruitKind::Mango),
    ];
    let mut m = [[0.0; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            m[row][col] = cols[col][row];
        }
    }
    m
}

/// Perkalian matriks 3x3 dengan vektor kolom 3 dimensi (m * v).
pub fn mat_vec_mul_3x3(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[row][0] * v[0] + m[row][1] * v[1] + m[row][2] * v[2];
    }
    out
}

fn clean_zero(val: f64) -> f64 {
    if val.abs() <= EPSILON {
        0.0
    } else {
        val
    }
}

/// Hasil eliminasi baris eselon tereduksi (RREF) untuk matriks 3x3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RrefResult {
    pub rref: [[f64; 3]; 3],
    pub pivot_cols: Vec<usize>,
}

/// Menghitung RREF matriks 3x3 dengan partial pivoting dan toleransi `EPSILON`.
pub fn rref_3x3(mut matrix: [[f64; 3]; 3]) -> RrefResult {
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    for col in 0..3 {
        if pivot_row >= 3 {
            break;
        }

        let mut best_row = pivot_row;
        let mut best_abs = matrix[pivot_row][col].abs();
        for row in (pivot_row + 1)..3 {
            let candidate = matrix[row][col].abs();
            if candidate > best_abs {
                best_abs = candidate;
                best_row = row;
            }
        }

        if best_abs <= EPSILON {
            continue;
        }

        if best_row != pivot_row {
            matrix.swap(best_row, pivot_row);
        }

        let pivot = matrix[pivot_row][col];
        for c in col..3 {
            matrix[pivot_row][c] /= pivot;
        }
        matrix[pivot_row][col] = 1.0;

        for row in 0..3 {
            if row == pivot_row {
                continue;
            }
            let factor = matrix[row][col];
            if factor.abs() > EPSILON {
                for c in col..3 {
                    matrix[row][c] -= factor * matrix[pivot_row][c];
                }
            }
            matrix[row][col] = 0.0;
        }

        pivot_cols.push(col);
        pivot_row += 1;
    }

    for row in &mut matrix {
        for cell in row.iter_mut() {
            *cell = clean_zero(*cell);
        }
    }

    RrefResult {
        rref: matrix,
        pivot_cols,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fruit_attraction_rules_and_matrix_columns_are_accurate() {
        assert!(can_attract_fly(FruitKind::Banana, FlyTier::Black));
        assert!(!can_attract_fly(FruitKind::Banana, FlyTier::Fruit));
        assert!(!can_attract_fly(FruitKind::Banana, FlyTier::Mutant));

        assert!(can_attract_fly(FruitKind::Mango, FlyTier::Black));
        assert!(can_attract_fly(FruitKind::Mango, FlyTier::Fruit));
        assert!(!can_attract_fly(FruitKind::Mango, FlyTier::Mutant));

        assert!(can_attract_fly(FruitKind::Watermelon, FlyTier::Black));
        assert!(can_attract_fly(FruitKind::Watermelon, FlyTier::Fruit));
        assert!(can_attract_fly(FruitKind::Watermelon, FlyTier::Mutant));

        let b = default_fruit_matrix();
        assert_eq!(b, [[1.0, 2.0, 3.0], [0.0, 1.0, 2.0], [0.0, 0.0, 1.0]]);
        assert_eq!(
            duplicate_fruit_matrix(),
            [[1.0, 2.0, 2.0], [0.0, 1.0, 1.0], [0.0, 0.0, 0.0]]
        );
        assert_eq!(mat_vec_mul_3x3(&b, [1.0, 1.0, 1.0]), [6.0, 3.0, 1.0]);
    }

    #[test]
    fn rref_3x3_handles_full_rank_duplicate_and_row_swap() {
        let full = rref_3x3(default_fruit_matrix());
        assert_eq!(full.pivot_cols, vec![0, 1, 2]);
        assert_eq!(
            full.rref,
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        );

        let dup = rref_3x3(duplicate_fruit_matrix());
        assert_eq!(dup.pivot_cols, vec![0, 1]);
        assert_eq!(
            dup.rref,
            [[1.0, 0.0, 0.0], [0.0, 1.0, 1.0], [0.0, 0.0, 0.0]]
        );

        let swapped = rref_3x3([[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(swapped.pivot_cols, vec![0, 1, 2]);
        assert_eq!(
            swapped.rref,
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        );
    }
}
