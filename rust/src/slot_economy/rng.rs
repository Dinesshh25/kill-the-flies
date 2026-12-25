/// Seed RNG default untuk pengujian dan reproduksibilitas laporan (T13).
pub const DEFAULT_REPORT_SEED: u64 = 20261224;

/// PRNG deterministik murni SplitMix64 (tanpa dependensi eksternal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitMix64 {
    seed: u64,
    state: u64,
    roll_count: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            state: seed,
            roll_count: 0,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.roll_count = self.roll_count.wrapping_add(1);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Menghasilkan bilangan float seragam pada rentang [0.0, 1.0).
    pub fn next_f64_unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Memutar ulang state RNG dari seed awal sebanyak `roll_count` langkah.
    pub fn replay_from_seed(seed: u64, roll_count: u64) -> Self {
        let mut rng = Self::new(seed);
        for _ in 0..roll_count {
            let _ = rng.next_u64();
        }
        rng
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn roll_count(&self) -> u64 {
        self.roll_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_seed_produces_identical_sequences() {
        let mut a_u64 = SplitMix64::new(DEFAULT_REPORT_SEED);
        let mut b_u64 = SplitMix64::new(DEFAULT_REPORT_SEED);
        for _ in 0..20 {
            assert_eq!(a_u64.next_u64(), b_u64.next_u64());
        }

        let mut a_f64 = SplitMix64::new(DEFAULT_REPORT_SEED);
        let mut b_f64 = SplitMix64::new(DEFAULT_REPORT_SEED);
        for _ in 0..20 {
            assert_eq!(a_f64.next_f64_unit().to_bits(), b_f64.next_f64_unit().to_bits());
        }
    }

    #[test]
    fn replay_from_seed_matches_eighth_output() {
        let mut original = SplitMix64::new(DEFAULT_REPORT_SEED);
        for _ in 0..7 {
            let _ = original.next_u64();
        }

        let mut replayed = SplitMix64::replay_from_seed(DEFAULT_REPORT_SEED, 7);
        assert_eq!(replayed.seed(), DEFAULT_REPORT_SEED);
        assert_eq!(replayed.roll_count(), 7);
        assert_eq!(replayed.next_u64(), original.next_u64());
        assert_eq!(replayed.roll_count(), 8);
    }

    #[test]
    fn unit_samples_are_within_half_open_unit_interval() {
        let mut rng = SplitMix64::new(DEFAULT_REPORT_SEED);
        for _ in 0..10_000 {
            let sample = rng.next_f64_unit();
            assert!((0.0..1.0).contains(&sample), "sampel di luar [0, 1): {}", sample);
        }
    }
}
