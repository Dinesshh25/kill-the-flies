use serde::{Deserialize, Serialize};

/// Toleransi numerik global untuk perbandingan float (invers, Gram-Schmidt, eigen).
pub const EPSILON: f64 = 1e-6;

/// Konvensi koordinat Godot 2D: +X ke kanan, +Y ke bawah.
/// Konsekuensi pada cross_z(a, b) = a.x * b.y - a.y * b.x:
/// nilai POSITIF berarti rotasi SEARAH jarum jam secara visual di layar.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    pub fn scale(self, k: f64) -> Self {
        Self::new(self.x * k, self.y * k)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn cross_z(self, other: Self) -> f64 {
        self.x * other.y - self.y * other.x
    }

    pub fn norm_sq(self) -> f64 {
        self.dot(self)
    }

    pub fn norm(self) -> f64 {
        self.norm_sq().sqrt()
    }

    pub fn normalized(self) -> Self {
        let n = self.norm();
        if n <= EPSILON {
            Self::ZERO
        } else {
            self.scale(1.0 / n)
        }
    }
}

/// Nilai awal koordinat graf A-F (arena referensi 900x650 px — kalibrasi bersama tim).
pub const GRAPH_LABELS: [&str; 6] = ["A", "B", "C", "D", "E", "F"];
pub const GRAPH_NODES: [Vec2; 6] = [
    Vec2 { x: 140.0, y: 120.0 }, // A (0)
    Vec2 { x: 450.0, y: 110.0 }, // B (1)
    Vec2 { x: 200.0, y: 340.0 }, // C (2)
    Vec2 { x: 740.0, y: 180.0 }, // D (3)
    Vec2 { x: 480.0, y: 500.0 }, // E (4)
    Vec2 { x: 760.0, y: 480.0 }, // F (5)
];

/// Matriks ketetanggaan 6x6 simetris (T01): memuat jalur A-B dan E-F.
pub const ADJ_MATRIX: [[u8; 6]; 6] = [
    [0, 1, 1, 0, 0, 0], // A
    [1, 0, 1, 1, 0, 0], // B
    [1, 1, 0, 0, 1, 0], // C
    [0, 1, 0, 0, 1, 1], // D
    [0, 0, 1, 1, 0, 1], // E
    [0, 0, 0, 1, 1, 0], // F
];

pub const SLOT_COST: u64 = 10;
pub const BASE_DMG: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolKind {
    Hand,
    Swatter,
    Spray,
}

impl ToolKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ToolKind::Hand => "Hand",
            ToolKind::Swatter => "Swatter",
            ToolKind::Spray => "Spray",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "Swatter" => ToolKind::Swatter,
            "Spray" => ToolKind::Spray,
            _ => ToolKind::Hand,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlyTier {
    Black,  // 5 HP
    Fruit,  // 50 HP
    Mutant, // 500 HP
}

impl FlyTier {
    pub fn max_hp(self) -> u32 {
        match self {
            FlyTier::Black => 5,
            FlyTier::Fruit => 50,
            FlyTier::Mutant => 500,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlyState {
    Patrolling,
    Fleeing,
    Resting,
    WallSliding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FruitKind {
    Banana,
    Mango,
    Watermelon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlySnapshot {
    pub id: u32,
    pub tier: FlyTier,
    pub state: FlyState,
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: u32,
    pub max_hp: u32,
    pub current_node: usize,
    pub target_node: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSnapshot {
    pub kind: ToolKind,
    pub pos: Vec2,
    pub angle_rad: f64,
    pub half_length: f64,
    pub half_width: f64,
    pub cooldown_left: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotSnapshot {
    pub reels: [FruitKind; 3],
    pub active_fruit: Option<FruitKind>,
    pub timer_left: f64,
    pub is_mutation: bool,
    pub roll_locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub coins: u64,
    pub dmg: u32,
    pub click_cooldown: f64,
    pub paused: bool,
    pub show_overlay: bool,
    pub tool: ToolSnapshot,
    pub flies: Vec<FlySnapshot>,
    pub slot: SlotSnapshot,
    pub inspect_log: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub coins: u64,
    pub dmg_level: u32,
    pub cooldown_level: u32,
    pub luck_level: u32,
    pub active_tool: ToolKind,
    pub rng_seed: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adj_matrix_is_symmetric_with_zero_diagonal() {
        for i in 0..6 {
            assert_eq!(ADJ_MATRIX[i][i], 0, "diagonal node {} harus 0", i);
            for j in 0..6 {
                assert_eq!(
                    ADJ_MATRIX[i][j], ADJ_MATRIX[j][i],
                    "simetri gagal pada ({}, {})",
                    i, j
                );
            }
        }
    }

    #[test]
    fn godot_2d_cross_z_clockwise_is_positive() {
        let right = Vec2::new(1.0, 0.0);
        let down = Vec2::new(0.0, 1.0); // +Y ke bawah di Godot 2D
        assert!((right.cross_z(down) - 1.0).abs() < EPSILON);
    }
}
    