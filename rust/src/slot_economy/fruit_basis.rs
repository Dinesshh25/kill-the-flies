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

fn vec3_norm(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Laporan lengkap analisis basis, rank, nulitas, dan ruang nol untuk matriks 3x3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FruitBasisReport {
    pub matrix: [[f64; 3]; 3],
    pub rref: [[f64; 3]; 3],
    pub pivot_cols: Vec<usize>,
    pub rank: usize,
    pub nullity: usize,
    pub is_linearly_independent: bool,
    pub nullspace_basis: Vec<[f64; 3]>,
    pub nullspace_residual_norm: f64,
}

/// Menganalisis kebebasan linear, rank, nulitas, dan basis ruang nol (B c = 0).
pub fn analyze_basis(matrix: [[f64; 3]; 3]) -> FruitBasisReport {
    let RrefResult { rref, pivot_cols } = rref_3x3(matrix);
    let rank = pivot_cols.len();
    let nullity = 3 - rank;
    let is_linearly_independent = rank == 3;

    let mut nullspace_basis = Vec::new();
    let mut nullspace_residual_norm = 0.0_f64;

    for free_col in 0..3 {
        if pivot_cols.contains(&free_col) {
            continue;
        }
        let mut c = [0.0; 3];
        c[free_col] = 1.0;
        for (row, &pcol) in pivot_cols.iter().enumerate() {
            c[pcol] = clean_zero(-rref[row][free_col]);
        }
        let residual = vec3_norm(mat_vec_mul_3x3(&matrix, c));
        if residual > nullspace_residual_norm {
            nullspace_residual_norm = residual;
        }
        nullspace_basis.push(c);
    }

    FruitBasisReport {
        matrix,
        rref,
        pivot_cols,
        rank,
        nullity,
        is_linearly_independent,
        nullspace_basis,
        nullspace_residual_norm,
    }
}

/// Hasil uji kombinasi linear B c = target untuk profil daya tarik buah.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LinearCombinationResult {
    Unique {
        coeffs: [f64; 3],
        residual_norm: f64,
    },
    Infinite {
        rank: usize,
    },
    NoSolution {
        rank: usize,
    },
}

/// Menyelesaikan B c = target memakai eliminasi Gauss-Jordan pada matriks augmented 3x4.
pub fn solve_attraction_combination(
    matrix: [[f64; 3]; 3],
    target: [f64; 3],
) -> LinearCombinationResult {
    let mut aug = [[0.0; 4]; 3];
    for row in 0..3 {
        aug[row][0] = matrix[row][0];
        aug[row][1] = matrix[row][1];
        aug[row][2] = matrix[row][2];
        aug[row][3] = target[row];
    }

    let mut pivot_row = 0;
    let mut rank = 0;

    for col in 0..3 {
        if pivot_row >= 3 {
            break;
        }

        let mut best_row = pivot_row;
        let mut best_abs = aug[pivot_row][col].abs();
        for row in (pivot_row + 1)..3 {
            let candidate = aug[row][col].abs();
            if candidate > best_abs {
                best_abs = candidate;
                best_row = row;
            }
        }

        if best_abs <= EPSILON {
            continue;
        }

        if best_row != pivot_row {
            aug.swap(best_row, pivot_row);
        }

        let pivot = aug[pivot_row][col];
        for c in col..4 {
            aug[pivot_row][c] /= pivot;
        }
        aug[pivot_row][col] = 1.0;

        for row in 0..3 {
            if row == pivot_row {
                continue;
            }
            let factor = aug[row][col];
            if factor.abs() > EPSILON {
                for c in col..4 {
                    aug[row][c] -= factor * aug[pivot_row][c];
                }
            }
            aug[row][col] = 0.0;
        }

        rank += 1;
        pivot_row += 1;
    }

    for row in &aug {
        let all_zero_coeff = row[0].abs() <= EPSILON && row[1].abs() <= EPSILON && row[2].abs() <= EPSILON;
        if all_zero_coeff && row[3].abs() > EPSILON {
            return LinearCombinationResult::NoSolution { rank };
        }
    }

    if rank == 3 {
        let coeffs = [
            clean_zero(aug[0][3]),
            clean_zero(aug[1][3]),
            clean_zero(aug[2][3]),
        ];
        let prod = mat_vec_mul_3x3(&matrix, coeffs);
        let residual = [
            prod[0] - target[0],
            prod[1] - target[1],
            prod[2] - target[2],
        ];
        LinearCombinationResult::Unique {
            coeffs,
            residual_norm: vec3_norm(residual),
        }
    } else {
        LinearCombinationResult::Infinite { rank }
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

    #[test]
    fn analyze_basis_checks_rank_nullity_and_nullspace_cases() {
        let normal = analyze_basis(default_fruit_matrix());
        assert_eq!(normal.rank, 3);
        assert_eq!(normal.nullity, 0);
        assert_eq!(normal.rank + normal.nullity, 3);
        assert!(normal.is_linearly_independent);
        assert!(normal.nullspace_basis.is_empty());
        assert_eq!(normal.nullspace_residual_norm, 0.0);

        let dup = analyze_basis(duplicate_fruit_matrix());
        assert_eq!(dup.rank, 2);
        assert_eq!(dup.nullity, 1);
        assert!(!dup.is_linearly_independent);
        assert_eq!(dup.nullspace_basis, vec![[0.0, -1.0, 1.0]]);
        assert!(dup.nullspace_residual_norm < EPSILON);

        let combo = analyze_basis([[1.0, 2.0, 3.0], [0.0, 1.0, 2.0], [0.0, 0.0, 0.0]]);
        assert_eq!(combo.rank, 2);
        assert_eq!(combo.nullity, 1);
        assert_eq!(combo.nullspace_basis, vec![[1.0, -2.0, 1.0]]);
        assert!(combo.nullspace_residual_norm < EPSILON);

        let zero = analyze_basis([[0.0; 3]; 3]);
        assert_eq!(zero.rank, 0);
        assert_eq!(zero.nullity, 3);
        assert_eq!(zero.nullspace_basis.len(), 3);
        assert!(zero.nullspace_residual_norm < EPSILON);
    }

    #[test]
    fn solve_attraction_combination_handles_unique_infinite_and_inconsistent() {
        let b = default_fruit_matrix();
        match solve_attraction_combination(b, [6.0, 3.0, 1.0]) {
            LinearCombinationResult::Unique {
                coeffs,
                residual_norm,
            } => {
                assert!((coeffs[0] - 1.0).abs() < EPSILON);
                assert!((coeffs[1] - 1.0).abs() < EPSILON);
                assert!((coeffs[2] - 1.0).abs() < EPSILON);
                assert!(residual_norm < EPSILON);
            }
            other => panic!("diharapkan solusi unik, didapat {:?}", other),
        }

        match solve_attraction_combination(b, [1.0, 2.0, 3.0]) {
            LinearCombinationResult::Unique {
                coeffs,
                residual_norm,
            } => {
                assert!((coeffs[0] - 0.0).abs() < EPSILON);
                assert!((coeffs[1] + 4.0).abs() < EPSILON);
                assert!((coeffs[2] - 3.0).abs() < EPSILON);
                assert!(residual_norm < EPSILON);
            }
            other => panic!("diharapkan solusi unik, didapat {:?}", other),
        }

        let dup = duplicate_fruit_matrix();
        assert_eq!(
            solve_attraction_combination(dup, [1.0, 0.0, 0.0]),
            LinearCombinationResult::Infinite { rank: 2 }
        );
        assert_eq!(
            solve_attraction_combination(dup, [0.0, 0.0, 1.0]),
            LinearCombinationResult::NoSolution { rank: 2 }
        );
    }

    #[test]
    fn print_fruit_basis_report_values() {
        let normal = analyze_basis(default_fruit_matrix());
        let dup = analyze_basis(duplicate_fruit_matrix());
        let combo = analyze_basis([[1.0, 2.0, 3.0], [0.0, 1.0, 2.0], [0.0, 0.0, 0.0]]);
        let target_a = solve_attraction_combination(default_fruit_matrix(), [6.0, 3.0, 1.0]);
        let target_b = solve_attraction_combination(default_fruit_matrix(), [1.0, 2.0, 3.0]);

        assert_eq!(normal.rank, 3);
        assert_eq!(normal.nullity, 0);
        assert_eq!(dup.rank, 2);
        assert_eq!(dup.nullity, 1);
        assert_eq!(combo.rank, 2);
        assert_eq!(combo.nullity, 1);
        assert!(matches!(target_a, LinearCombinationResult::Unique { .. }));
        assert!(matches!(target_b, LinearCombinationResult::Unique { .. }));

        println!("=== T10: ANGKA MENTAH BASIS, RANK & NULITAS BUAH ===");
        println!("normal = {:?}", normal);
        println!("duplicate = {:?}", dup);
        println!("linear_combo_hypothesis = {:?}", combo);
        println!("solve(default, [6,3,1]) = {:?}", target_a);
        println!("solve(default, [1,2,3]) = {:?}", target_b);
    }
}
