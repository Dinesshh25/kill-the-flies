use crate::slot_economy::rng::SplitMix64;
use crate::types::{EPSILON, FruitKind};
use serde::{Deserialize, Serialize};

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

/// Koefisien polinomial karakteristik det(lambda*I - P) = lambda^3 + c2*lambda^2 + c1*lambda + c0.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CharacteristicPoly3x3 {
    pub trace: f64,
    pub det: f64,
    pub c2: f64,
    pub c1: f64,
    pub c0: f64,
    pub eval_at_one: f64,
}

/// Menghitung polinomial karakteristik untuk matriks 3x3.
pub fn characteristic_poly_3x3(p: &[[f64; 3]; 3]) -> CharacteristicPoly3x3 {
    let trace = p[0][0] + p[1][1] + p[2][2];
    let m00 = p[1][1] * p[2][2] - p[1][2] * p[2][1];
    let m11 = p[0][0] * p[2][2] - p[0][2] * p[2][0];
    let m22 = p[0][0] * p[1][1] - p[0][1] * p[1][0];
    let det = p[0][0] * m00
        - p[0][1] * (p[1][0] * p[2][2] - p[1][2] * p[2][0])
        + p[0][2] * (p[1][0] * p[2][1] - p[1][1] * p[2][0]);
    let c2 = -trace;
    let c1 = m00 + m11 + m22;
    let c0 = -det;
    let eval_at_one = 1.0 + c2 + c1 + c0;

    CharacteristicPoly3x3 {
        trace,
        det,
        c2,
        c1,
        c0,
        eval_at_one,
    }
}

/// Laporan distribusi stasioner dan residu eigen (P v = lambda v, lambda = 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarkovReport {
    pub matrix: [[f64; 3]; 3],
    pub lambda: f64,
    pub char_poly: CharacteristicPoly3x3,
    pub eigenvector_raw: [f64; 3],
    pub stationary_probs: [f64; 3],
    pub residual_vec: [f64; 3],
    pub residual_norm: f64,
}

/// Menghitung distribusi stasioner tunggal untuk matriks kolom-stokastik 3x3.
pub fn stationary_distribution(p: &[[f64; 3]; 3]) -> Result<MarkovReport, &'static str> {
    validate_column_stochastic(p)?;

    let mut aug = [
        [p[0][0] - 1.0, p[0][1], p[0][2], 0.0],
        [p[1][0], p[1][1] - 1.0, p[1][2], 0.0],
        [1.0, 1.0, 1.0, 1.0],
    ];

    for col in 0..3 {
        let mut best_row = col;
        let mut best_abs = aug[col][col].abs();
        for row in (col + 1)..3 {
            let candidate = aug[row][col].abs();
            if candidate > best_abs {
                best_abs = candidate;
                best_row = row;
            }
        }
        if best_abs <= EPSILON {
            return Err("Distribusi stasioner tidak tunggal (ruang eigen lambda = 1 berdimensi > 1)");
        }
        if best_row != col {
            aug.swap(best_row, col);
        }

        let pivot = aug[col][col];
        for c in col..4 {
            aug[col][c] /= pivot;
        }
        aug[col][col] = 1.0;

        for row in 0..3 {
            if row == col {
                continue;
            }
            let factor = aug[row][col];
            for c in col..4 {
                aug[row][c] -= factor * aug[col][c];
            }
            aug[row][col] = 0.0;
        }
    }

    let mut stationary_probs = [aug[0][3], aug[1][3], aug[2][3]];
    for v in &mut stationary_probs {
        if *v < -EPSILON {
            return Err("Solusi stasioner menghasilkan probabilitas negatif");
        }
        if *v < 0.0 || *v == 0.0 {
            *v = 0.0;
        }
    }

    let min_pos = stationary_probs
        .iter()
        .copied()
        .filter(|&v| v > EPSILON)
        .fold(f64::INFINITY, f64::min);
    let eigenvector_raw = if min_pos.is_finite() {
        [
            stationary_probs[0] / min_pos,
            stationary_probs[1] / min_pos,
            stationary_probs[2] / min_pos,
        ]
    } else {
        stationary_probs
    };

    let pv = mat_vec_mul_3x3(p, stationary_probs);
    let residual_vec = [
        pv[0] - stationary_probs[0],
        pv[1] - stationary_probs[1],
        pv[2] - stationary_probs[2],
    ];
    let residual_norm = (residual_vec[0] * residual_vec[0]
        + residual_vec[1] * residual_vec[1]
        + residual_vec[2] * residual_vec[2])
        .sqrt();

    Ok(MarkovReport {
        matrix: *p,
        lambda: 1.0,
        char_poly: characteristic_poly_3x3(p),
        eigenvector_raw,
        stationary_probs,
        residual_vec,
        residual_norm,
    })
}

/// Mengambil sampel buah berikutnya berdasarkan kolom `prev` pada matriks transisi `p`.
pub fn sample_next_fruit(
    p: &[[f64; 3]; 3],
    prev: FruitKind,
    rng: &mut SplitMix64,
) -> Result<FruitKind, &'static str> {
    validate_column_stochastic(p)?;
    let u = rng.next_f64_unit();
    let col = fruit_index(prev);
    let next = if u < p[0][col] {
        FruitKind::Banana
    } else if u < p[0][col] + p[1][col] {
        FruitKind::Mango
    } else {
        FruitKind::Watermelon
    };
    Ok(next)
}

/// Melakukan satu putaran 3-reel berantai menggunakan transisi Markov dan RNG deterministik.
pub fn roll_three_reels(
    p: &[[f64; 3]; 3],
    prev: FruitKind,
    rng: &mut SplitMix64,
) -> Result<[FruitKind; 3], &'static str> {
    let r0 = sample_next_fruit(p, prev, rng)?;
    let r1 = sample_next_fruit(p, r0, rng)?;
    let r2 = sample_next_fruit(p, r1, rng)?;
    Ok([r0, r1, r2])
}

/// Ringkasan hasil simulasi Rantai Markov untuk eksperimen parameter (Bab 4.5 & 4.7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarkovSimulationReport {
    pub seed: u64,
    pub roll_steps: usize,
    pub total_fruit_draws: usize,
    pub counts: [usize; 3],
    pub empirical_probs: [f64; 3],
    pub theoretical_probs: [f64; 3],
    pub max_abs_error: f64,
    pub two_same_count: usize,
    pub mutation_three_same_count: usize,
    pub mutation_rate: f64,
    pub watermelon_mutation_count: usize,
}

/// Menjalankan simulasi 3-reel berantai sebanyak `roll_steps` dengan RNG deterministik.
pub fn simulate_chain(
    p: &[[f64; 3]; 3],
    initial: FruitKind,
    seed: u64,
    roll_steps: usize,
) -> Result<MarkovSimulationReport, &'static str> {
    if roll_steps == 0 {
        return Err("Jumlah langkah simulasi harus lebih dari 0");
    }

    let theoretical_probs = stationary_distribution(p)?.stationary_probs;
    let mut rng = SplitMix64::new(seed);
    let mut prev = initial;
    let mut counts = [0usize; 3];
    let mut two_same_count = 0usize;
    let mut mutation_three_same_count = 0usize;
    let mut watermelon_mutation_count = 0usize;

    for _ in 0..roll_steps {
        let reels = roll_three_reels(p, prev, &mut rng)?;
        for &fruit in &reels {
            counts[fruit_index(fruit)] += 1;
        }
        if reels[0] == reels[1] && reels[1] == reels[2] {
            mutation_three_same_count += 1;
            if reels[0] == FruitKind::Watermelon {
                watermelon_mutation_count += 1;
            }
        } else if reels[0] == reels[1] || reels[1] == reels[2] || reels[0] == reels[2] {
            two_same_count += 1;
        }
        prev = reels[2];
    }

    let total_fruit_draws = roll_steps * 3;
    let empirical_probs = [
        counts[0] as f64 / total_fruit_draws as f64,
        counts[1] as f64 / total_fruit_draws as f64,
        counts[2] as f64 / total_fruit_draws as f64,
    ];
    let mut max_abs_error = 0.0_f64;
    for i in 0..3 {
        let err = (empirical_probs[i] - theoretical_probs[i]).abs();
        if err > max_abs_error {
            max_abs_error = err;
        }
    }
    let mutation_rate = mutation_three_same_count as f64 / roll_steps as f64;

    Ok(MarkovSimulationReport {
        seed,
        roll_steps,
        total_fruit_draws,
        counts,
        empirical_probs,
        theoretical_probs,
        max_abs_error,
        two_same_count,
        mutation_three_same_count,
        mutation_rate,
        watermelon_mutation_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slot_economy::rng::DEFAULT_REPORT_SEED;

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

    #[test]
    fn characteristic_poly_matches_default_and_vanishes_at_one() {
        let poly = characteristic_poly_3x3(&default_transition_matrix());
        assert!((poly.trace - 0.75).abs() < EPSILON);
        assert!((poly.det - (-0.025)).abs() < EPSILON);
        assert!((poly.c2 - (-0.75)).abs() < EPSILON);
        assert!((poly.c1 - (-0.275)).abs() < EPSILON);
        assert!((poly.c0 - 0.025).abs() < EPSILON);
        assert!(poly.eval_at_one.abs() < EPSILON);

        let boosted_poly = characteristic_poly_3x3(&transition_matrix_with_luck(6, 0));
        assert!(boosted_poly.eval_at_one.abs() < EPSILON);
    }

    #[test]
    fn stationary_distribution_computes_exact_eigenvector_and_rejects_degenerate() {
        let base = stationary_distribution(&default_transition_matrix()).unwrap();
        let expected_probs = [0.50, 0.40, 0.10];
        let expected_raw = [5.0, 4.0, 1.0];
        for i in 0..3 {
            assert!((base.stationary_probs[i] - expected_probs[i]).abs() < EPSILON);
            assert!((base.eigenvector_raw[i] - expected_raw[i]).abs() < EPSILON);
        }
        let sum_base: f64 = base.stationary_probs.iter().sum();
        assert!((sum_base - 1.0).abs() < EPSILON);
        assert!(base.residual_norm < EPSILON);

        let boosted = stationary_distribution(&transition_matrix_with_luck(6, 0)).unwrap();
        assert!(boosted.stationary_probs[0] < base.stationary_probs[0]);
        assert!(boosted.stationary_probs[1] > base.stationary_probs[1]);
        assert!(boosted.stationary_probs[2] > base.stationary_probs[2]);
        let sum_boosted: f64 = boosted.stationary_probs.iter().sum();
        assert!((sum_boosted - 1.0).abs() < EPSILON);
        assert!(boosted.residual_norm < EPSILON);

        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert!(stationary_distribution(&identity).is_err());

        let non_stochastic = [[0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.2, 0.0, 0.0]];
        assert!(stationary_distribution(&non_stochastic).is_err());
    }

    #[test]
    fn sampling_and_three_reel_roll_are_deterministic_and_validated() {
        let p = default_transition_matrix();
        let mut rng_a = SplitMix64::new(20261224);
        let mut rng_b = SplitMix64::new(20261224);
        for _ in 0..10 {
            assert_eq!(
                roll_three_reels(&p, FruitKind::Banana, &mut rng_a),
                roll_three_reels(&p, FruitKind::Banana, &mut rng_b)
            );
        }

        let det_mango = [
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0],
        ];
        assert_eq!(
            sample_next_fruit(&det_mango, FruitKind::Banana, &mut rng_a),
            Ok(FruitKind::Mango)
        );

        let det_watermelon = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
        ];
        assert_eq!(
            sample_next_fruit(&det_watermelon, FruitKind::Mango, &mut rng_a),
            Ok(FruitKind::Watermelon)
        );

        let invalid = [[0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.0, 0.0]];
        assert!(sample_next_fruit(&invalid, FruitKind::Banana, &mut rng_a).is_err());
        assert!(roll_three_reels(&invalid, FruitKind::Banana, &mut rng_a).is_err());
    }

    #[test]
    fn simulate_chain_converges_to_stationary_distribution_and_is_reproducible() {
        let p = default_transition_matrix();
        let report_a = simulate_chain(&p, FruitKind::Banana, 20261224, 100_000).unwrap();
        let report_b = simulate_chain(&p, FruitKind::Banana, 20261224, 100_000).unwrap();
        assert_eq!(report_a, report_b);
        assert_eq!(report_a.total_fruit_draws, 300_000);
        assert_eq!(
            report_a.counts[0] + report_a.counts[1] + report_a.counts[2],
            300_000
        );
        assert!(report_a.max_abs_error < 0.01);
        assert!(simulate_chain(&p, FruitKind::Banana, 20261224, 0).is_err());
    }

    #[test]
    fn print_markov_report_values() {
        let base_p = default_transition_matrix();
        let luck_p = transition_matrix_with_luck(6, 0);

        let base_eigen = stationary_distribution(&base_p).unwrap();
        let luck_eigen = stationary_distribution(&luck_p).unwrap();
        let base_sim = simulate_chain(&base_p, FruitKind::Banana, DEFAULT_REPORT_SEED, 100_000).unwrap();
        let luck_sim = simulate_chain(&luck_p, FruitKind::Banana, DEFAULT_REPORT_SEED, 100_000).unwrap();

        assert!(base_eigen.residual_norm < EPSILON);
        assert!(luck_eigen.residual_norm < EPSILON);
        assert!(base_sim.max_abs_error < 0.01);
        assert!(luck_sim.max_abs_error < 0.01);

        println!("=== T13: ANGKA MENTAH MARKOV, EIGENVEKTOR & SIMULASI ===");
        println!("default_eigen = {:?}", base_eigen);
        println!("luck_6_pity_0_eigen = {:?}", luck_eigen);
        println!("default_sim_100k = {:?}", base_sim);
        println!("luck_6_pity_0_sim_100k = {:?}", luck_sim);
    }
}
