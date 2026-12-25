use crate::types::{EPSILON, FruitKind};

/// Memetakan jenis buah ke indeks state Markov [Banana = 0, Mango = 1, Watermelon = 2].
pub fn fruit_index(fruit: FruitKind) -> usize {
    match fruit {
        FruitKind::Banana => 0,
        FruitKind::Mango => 1,
        FruitKind::Watermelon => 2,
    }
}

/// Memetakan indeks state Markov (0..=2) kembali ke `FruitKind`.
pub fn index_to_fruit(idx: usize) -> Result<FruitKind, &'static str> {
    match idx {
        0 => Ok(FruitKind::Banana),
        1 => Ok(FruitKind::Mango),
        2 => Ok(FruitKind::Watermelon),
        _ => Err("Indeks state Markov harus berada pada rentang 0..=2"),
    }
}

/// Matriks transisi kolom-stokastik 3x3 default: P[i][j] = P(berikutnya = i | sebelumnya = j).
/// Distribusi stasioner eksak: [0.50, 0.40, 0.10].
pub fn default_transition_matrix() -> [[f64; 3]; 3] {
    [
        [0.40, 0.65, 0.40], // ke Pisang
        [0.55, 0.20, 0.45], // ke Mangga
        [0.05, 0.15, 0.15], // ke Semangka
    ]
}

/// Memvalidasi bahwa matriks 3x3 bersifat kolom-stokastik (non-negatif, finite, jumlah kolom = 1).
pub fn validate_column_stochastic(p: &[[f64; 3]; 3]) -> Result<(), &'static str> {
    for row in p {
        for &val in row {
            if !val.is_finite() {
                return Err("Entri matriks Markov harus bernilai finite");
            }
            if val < -EPSILON {
                return Err("Entri matriks Markov tidak boleh negatif");
            }
        }
    }
    for col in 0..3 {
        let sum = p[0][col] + p[1][col] + p[2][col];
        if (sum - 1.0).abs() > EPSILON {
            return Err("Jumlah setiap kolom matriks Markov harus sama dengan 1.0");
        }
    }
    Ok(())
}

/// Membentuk matriks transisi dengan bonus keberuntungan slot dan counter pity.
pub fn transition_matrix_with_luck(luck_level: u32, pity_counter: u32) -> [[f64; 3]; 3] {
    let mut p = default_transition_matrix();
    let bonus =
        ((luck_level.saturating_sub(1)) as f64 * 0.02 + pity_counter as f64 * 0.01).min(0.20);
    for col in 0..3 {
        let take = bonus.min((p[0][col] - 0.15).max(0.0));
        p[0][col] -= take;
        p[1][col] += 0.60 * take;
        p[2][col] += 0.40 * take;
    }
    p
}

/// Perkalian matriks 3x3 dengan vektor kolom 3 dimensi (m * v).
pub fn mat_vec_mul_3x3(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[row][0] * v[0] + m[row][1] * v[1] + m[row][2] * v[2];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_matrices_are_valid_column_stochastic() {
        let base = default_transition_matrix();
        assert!(validate_column_stochastic(&base).is_ok());

        let base_luck = transition_matrix_with_luck(1, 0);
        assert_eq!(base_luck, base);

        let boosted = transition_matrix_with_luck(6, 0);
        assert!(validate_column_stochastic(&boosted).is_ok());
        for col in 0..3 {
            assert!(boosted[0][col] < base[0][col]);
            assert!(boosted[1][col] > base[1][col]);
            assert!(boosted[2][col] > base[2][col]);
        }

        let bad_sum = [[0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.1, 0.0, 0.0]];
        assert!(validate_column_stochastic(&bad_sum).is_err());

        let bad_neg = [[-0.1, 0.5, 0.5], [0.6, 0.5, 0.5], [0.5, 0.0, 0.0]];
        assert!(validate_column_stochastic(&bad_neg).is_err());

        let bad_nan = [[f64::NAN, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.0, 0.0]];
        assert!(validate_column_stochastic(&bad_nan).is_err());

        assert_eq!(index_to_fruit(0), Ok(FruitKind::Banana));
        assert_eq!(index_to_fruit(1), Ok(FruitKind::Mango));
        assert_eq!(index_to_fruit(2), Ok(FruitKind::Watermelon));
        assert!(index_to_fruit(3).is_err());
    }
}
