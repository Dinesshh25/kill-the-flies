use crate::types::{FlyTier, FruitKind, ToolKind};
use serde::{Deserialize, Serialize};

/// Status kepemilikan 3 alat pemain (Tangan selalu terbuka sejak awal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedTools {
    pub hand: bool,
    pub swatter: bool,
    pub spray: bool,
}

impl Default for OwnedTools {
    fn default() -> Self {
        Self {
            hand: true,
            swatter: false,
            spray: false,
        }
    }
}

impl OwnedTools {
    pub fn has(&self, tool: ToolKind) -> bool {
        match tool {
            ToolKind::Hand => self.hand,
            ToolKind::Swatter => self.swatter,
            ToolKind::Spray => self.spray,
        }
    }

    pub fn unlock(&mut self, tool: ToolKind) {
        match tool {
            ToolKind::Hand => self.hand = true,
            ToolKind::Swatter => self.swatter = true,
            ToolKind::Spray => self.spray = true,
        }
    }

    pub fn all_owned(&self) -> bool {
        self.hand && self.swatter && self.spray
    }
}

/// Koleksi buah yang pernah didapat dari slot machine 3-reel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FruitCounts {
    pub banana: u32,
    pub mango: u32,
    pub watermelon: u32,
}

impl Default for FruitCounts {
    fn default() -> Self {
        Self {
            banana: 0,
            mango: 0,
            watermelon: 0,
        }
    }
}

impl FruitCounts {
    pub fn add(&mut self, fruit: FruitKind) {
        match fruit {
            FruitKind::Banana => self.banana += 1,
            FruitKind::Mango => self.mango += 1,
            FruitKind::Watermelon => self.watermelon += 1,
        }
    }

    pub fn get(&self, fruit: FruitKind) -> u32 {
        match fruit {
            FruitKind::Banana => self.banana,
            FruitKind::Mango => self.mango,
            FruitKind::Watermelon => self.watermelon,
        }
    }
}

/// Statistik jumlah lalat yang berhasil dikalahkan per jenis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlyKills {
    pub black: u32,
    pub fruit: u32,
    pub mutant: u32,
}

impl Default for FlyKills {
    fn default() -> Self {
        Self {
            black: 0,
            fruit: 0,
            mutant: 0,
        }
    }
}

impl FlyKills {
    pub fn add(&mut self, tier: FlyTier) {
        match tier {
            FlyTier::Black => self.black += 1,
            FlyTier::Fruit => self.fruit += 1,
            FlyTier::Mutant => self.mutant += 1,
        }
    }

    pub fn get(&self, tier: FlyTier) -> u32 {
        match tier {
            FlyTier::Black => self.black,
            FlyTier::Fruit => self.fruit,
            FlyTier::Mutant => self.mutant,
        }
    }

    pub fn total(&self) -> u32 {
        self.black + self.fruit + self.mutant
    }
}

/// Klasifikasi hasil putaran slot machine 3-reel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotOutcome {
    AllDifferentHighest,
    TwoOfAKindPower,
    ThreeOfAKindMutation,
}

/// Jenis upgrade yang tersedia di toko panel kanan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpgradeKind {
    Dmg,
    Cooldown,
    Luck,
}

/// Level upgrade saat ini (semua mulai dari level 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpgradeLevels {
    pub dmg_level: u32,
    pub cooldown_level: u32,
    pub luck_level: u32,
}

impl Default for UpgradeLevels {
    fn default() -> Self {
        Self {
            dmg_level: 1,
            cooldown_level: 1,
            luck_level: 1,
        }
    }
}

/// Harga upgrade dan pembelian alat berikutnya untuk ditampilkan di UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextUpgradeCosts {
    pub dmg_cost: u64,
    pub cooldown_cost: u64,
    pub luck_cost: u64,
    pub swatter_cost: u64,
    pub spray_cost: u64,
}

/// Snapshot lengkap panel kanan (slot, toko, status ekonomi & Markov) untuk UI Godot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotPanelView {
    pub coins: u64,
    pub score: u64,
    pub dmg: u32,
    pub click_cooldown: f64,
    pub upgrades: UpgradeLevels,
    pub next_costs: NextUpgradeCosts,
    pub owned_tools: OwnedTools,
    pub active_tool: ToolKind,
    pub reels: [FruitKind; 3],
    pub active_fruit: Option<FruitKind>,
    pub last_outcome: Option<SlotOutcome>,
    pub has_power_effect: bool,
    pub is_mutation: bool,
    pub drop_multiplier: u32,
    pub timer_left: f64,
    pub roll_locked: bool,
    pub roll_count: u64,
    pub pity_counter: u32,
    pub last_state_fruit: FruitKind,
    pub stationary_probs: [f64; 3],
    pub fruit_counts: FruitCounts,
    pub fly_kills: FlyKills,
    pub spawn_cap: usize,
    pub spawn_rate_sec: f64,
    pub anti_soft_lock_active: bool,
    pub elapsed_secs: f64,
    pub milestone_reached: bool,
    pub endless_mode: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_tools_defaults_to_hand_and_unlocks_all() {
        let mut owned = OwnedTools::default();
        assert!(owned.has(ToolKind::Hand));
        assert!(!owned.has(ToolKind::Swatter));
        assert!(!owned.has(ToolKind::Spray));
        assert!(!owned.all_owned());

        owned.unlock(ToolKind::Swatter);
        assert!(owned.has(ToolKind::Swatter));
        assert!(!owned.all_owned());

        owned.unlock(ToolKind::Spray);
        assert!(owned.has(ToolKind::Spray));
        assert!(owned.all_owned());
    }

    #[test]
    fn fruit_counts_and_fly_kills_track_per_variant() {
        let mut fruits = FruitCounts::default();
        fruits.add(FruitKind::Banana);
        fruits.add(FruitKind::Banana);
        fruits.add(FruitKind::Mango);
        fruits.add(FruitKind::Watermelon);
        assert_eq!(fruits.get(FruitKind::Banana), 2);
        assert_eq!(fruits.get(FruitKind::Mango), 1);
        assert_eq!(fruits.get(FruitKind::Watermelon), 1);

        let mut kills = FlyKills::default();
        kills.add(FlyTier::Black);
        kills.add(FlyTier::Black);
        kills.add(FlyTier::Fruit);
        kills.add(FlyTier::Mutant);
        assert_eq!(kills.get(FlyTier::Black), 2);
        assert_eq!(kills.get(FlyTier::Fruit), 1);
        assert_eq!(kills.get(FlyTier::Mutant), 1);
        assert_eq!(kills.total(), 4);
    }

    #[test]
    fn slot_panel_view_round_trips_serde_json() {
        let view = SlotPanelView {
            coins: 120,
            score: 350,
            dmg: 4,
            click_cooldown: 0.25,
            upgrades: UpgradeLevels {
                dmg_level: 2,
                cooldown_level: 3,
                luck_level: 1,
            },
            next_costs: NextUpgradeCosts {
                dmg_cost: 30,
                cooldown_cost: 45,
                luck_cost: 50,
                swatter_cost: 80,
                spray_cost: 250,
            },
            owned_tools: OwnedTools {
                hand: true,
                swatter: true,
                spray: false,
            },
            active_tool: ToolKind::Swatter,
            reels: [FruitKind::Banana, FruitKind::Mango, FruitKind::Mango],
            active_fruit: Some(FruitKind::Mango),
            last_outcome: Some(SlotOutcome::TwoOfAKindPower),
            has_power_effect: true,
            is_mutation: false,
            drop_multiplier: 1,
            timer_left: 12.5,
            roll_locked: true,
            roll_count: 5,
            pity_counter: 2,
            last_state_fruit: FruitKind::Mango,
            stationary_probs: [0.5, 0.35, 0.15],
            fruit_counts: FruitCounts {
                banana: 3,
                mango: 2,
                watermelon: 0,
            },
            fly_kills: FlyKills {
                black: 10,
                fruit: 2,
                mutant: 0,
            },
            spawn_cap: 12,
            spawn_rate_sec: 1.5,
            anti_soft_lock_active: false,
            elapsed_secs: 42.0,
            milestone_reached: false,
            endless_mode: false,
        };

        let json = serde_json::to_string(&view).expect("serialize SlotPanelView gagal");
        let parsed: SlotPanelView =
            serde_json::from_str(&json).expect("deserialize SlotPanelView gagal");
        assert_eq!(parsed, view);
    }
}
