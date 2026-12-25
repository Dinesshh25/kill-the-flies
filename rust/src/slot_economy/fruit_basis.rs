use crate::types::{EPSILON, FlyTier, FruitKind};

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
}
