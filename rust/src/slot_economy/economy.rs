use crate::slot_economy::local_types::{NextUpgradeCosts, SlotOutcome, UpgradeKind, UpgradeLevels};
use crate::types::{BASE_DMG, FruitKind, ToolKind};
use serde::{Deserialize, Serialize};

/// Spesifikasi dasar setiap alat (harga, setengah panjang/lebar, cooldown, bonus DMG).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ToolSpec {
    pub kind: ToolKind,
    pub price: u64,
    pub half_length: f64,
    pub half_width: f64,
    pub base_cooldown: f64,
    pub bonus_dmg: u32,
}

/// Mengembalikan spesifikasi stat untuk 3 alat permainan.
pub fn tool_spec(kind: ToolKind) -> ToolSpec {
    match kind {
        ToolKind::Hand => ToolSpec {
            kind: ToolKind::Hand,
            price: 0,
            half_length: 40.0,
            half_width: 24.0,
            base_cooldown: 0.35,
            bonus_dmg: 0,
        },
        ToolKind::Swatter => ToolSpec {
            kind: ToolKind::Swatter,
            price: 40,
            half_length: 60.0,
            half_width: 36.0,
            base_cooldown: 0.30,
            bonus_dmg: 4,
        },
        ToolKind::Spray => ToolSpec {
            kind: ToolKind::Spray,
            price: 180,
            half_length: 85.0,
            half_width: 50.0,
            base_cooldown: 0.25,
            bonus_dmg: 14,
        },
    }
}

/// Menghitung harga upgrade berikutnya berdasarkan jenis dan level saat ini.
pub fn upgrade_cost(kind: UpgradeKind, current_level: u32) -> u64 {
    let lvl = current_level.max(1) as u64;
    match kind {
        UpgradeKind::Dmg => 15 * lvl,
        UpgradeKind::Cooldown => 20 * lvl,
        UpgradeKind::Luck => 25 * lvl,
    }
}

/// Merangkum seluruh harga upgrade dan alat berikutnya untuk ditampilkan di UI.
pub fn next_upgrade_costs(levels: &UpgradeLevels) -> NextUpgradeCosts {
    NextUpgradeCosts {
        dmg_cost: upgrade_cost(UpgradeKind::Dmg, levels.dmg_level),
        cooldown_cost: upgrade_cost(UpgradeKind::Cooldown, levels.cooldown_level),
        luck_cost: upgrade_cost(UpgradeKind::Luck, levels.luck_level),
        swatter_cost: tool_spec(ToolKind::Swatter).price,
        spray_cost: tool_spec(ToolKind::Spray).price,
    }
}

/// Menghitung DMG efektif berdasarkan alat aktif dan level upgrade DMG.
pub fn effective_dmg(tool: ToolKind, dmg_level: u32) -> u32 {
    BASE_DMG + tool_spec(tool).bonus_dmg + dmg_level.saturating_sub(1)
}

/// Menghitung cooldown klik efektif dengan batas bawah 0.10 detik.
pub fn effective_cooldown(tool: ToolKind, cooldown_level: u32) -> f64 {
    (tool_spec(tool).base_cooldown - cooldown_level.saturating_sub(1) as f64 * 0.02).max(0.10)
}

/// Durasi aktif efek buah pada masing-masing hasil 3-reel (detik).
pub const SLOT_TIMER_ALL_DIFFERENT: f64 = 12.0;
pub const SLOT_TIMER_TWO_SAME: f64 = 18.0;
pub const SLOT_TIMER_MUTATION: f64 = 25.0;

/// Parameter dasar spawn, pity bonus, dan batas waktu milestone.
pub const DEFAULT_SPAWN_CAP: usize = 8;
pub const DEFAULT_SPAWN_RATE_SEC: f64 = 1.8;
pub const PITY_BIG_WIN_THRESHOLD: u32 = 5;
pub const BIG_WIN_BONUS_COINS: u64 = 10;
pub const MILESTONE_TIME_LIMIT_SECS: f64 = 600.0;

/// Hasil evaluasi aturan 3-reel (tanpa zonk).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ReelEvaluation {
    pub active_fruit: FruitKind,
    pub outcome: SlotOutcome,
    pub has_power_effect: bool,
    pub is_mutation: bool,
    pub drop_multiplier: u32,
    pub timer_duration: f64,
}

/// Mengembalikan peringkat tingkat buah (Pisang=0, Mangga=1, Semangka=2).
pub fn fruit_tier_rank(fruit: FruitKind) -> u8 {
    match fruit {
        FruitKind::Banana => 0,
        FruitKind::Mango => 1,
        FruitKind::Watermelon => 2,
    }
}

/// Mengevaluasi kombinasi 3 reel slot machine menjadi buah aktif dan efeknya.
pub fn evaluate_reels(reels: [FruitKind; 3]) -> ReelEvaluation {
    if reels[0] == reels[1] && reels[1] == reels[2] {
        ReelEvaluation {
            active_fruit: reels[0],
            outcome: SlotOutcome::ThreeOfAKindMutation,
            has_power_effect: true,
            is_mutation: true,
            drop_multiplier: 2,
            timer_duration: SLOT_TIMER_MUTATION,
        }
    } else if reels[0] == reels[1] || reels[0] == reels[2] {
        ReelEvaluation {
            active_fruit: reels[0],
            outcome: SlotOutcome::TwoOfAKindPower,
            has_power_effect: true,
            is_mutation: false,
            drop_multiplier: 1,
            timer_duration: SLOT_TIMER_TWO_SAME,
        }
    } else if reels[1] == reels[2] {
        ReelEvaluation {
            active_fruit: reels[1],
            outcome: SlotOutcome::TwoOfAKindPower,
            has_power_effect: true,
            is_mutation: false,
            drop_multiplier: 1,
            timer_duration: SLOT_TIMER_TWO_SAME,
        }
    } else {
        let highest = reels
            .into_iter()
            .max_by_key(|&fruit| fruit_tier_rank(fruit))
            .unwrap_or(FruitKind::Banana);
        ReelEvaluation {
            active_fruit: highest,
            outcome: SlotOutcome::AllDifferentHighest,
            has_power_effect: false,
            is_mutation: false,
            drop_multiplier: 1,
            timer_duration: SLOT_TIMER_ALL_DIFFERENT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::EPSILON;

    #[test]
    fn tool_specs_and_shop_formulas_match_balance() {
        let hand = tool_spec(ToolKind::Hand);
        let swatter = tool_spec(ToolKind::Swatter);
        let spray = tool_spec(ToolKind::Spray);
        assert_eq!(hand.price, 0);
        assert_eq!(swatter.price, 40);
        assert_eq!(spray.price, 180);
        assert_eq!((hand.half_length, hand.half_width), (40.0, 24.0));
        assert_eq!((swatter.half_length, swatter.half_width), (60.0, 36.0));
        assert_eq!((spray.half_length, spray.half_width), (85.0, 50.0));

        assert_eq!(upgrade_cost(UpgradeKind::Dmg, 1), 15);
        assert_eq!(upgrade_cost(UpgradeKind::Dmg, 2), 30);
        assert_eq!(upgrade_cost(UpgradeKind::Cooldown, 1), 20);
        assert_eq!(upgrade_cost(UpgradeKind::Cooldown, 2), 40);
        assert_eq!(upgrade_cost(UpgradeKind::Luck, 1), 25);
        assert_eq!(upgrade_cost(UpgradeKind::Luck, 2), 50);

        let costs = next_upgrade_costs(&UpgradeLevels::default());
        assert_eq!(costs.dmg_cost, 15);
        assert_eq!(costs.swatter_cost, 40);
        assert_eq!(costs.spray_cost, 180);

        assert_eq!(effective_dmg(ToolKind::Hand, 1), 1);
        assert_eq!(effective_dmg(ToolKind::Spray, 3), 17);
        assert!((effective_cooldown(ToolKind::Spray, 50) - 0.10).abs() < EPSILON);
    }

    #[test]
    fn evaluate_reels_handles_all_three_outcomes_and_permutations() {
        let muta = evaluate_reels([FruitKind::Watermelon; 3]);
        assert_eq!(muta.active_fruit, FruitKind::Watermelon);
        assert_eq!(muta.outcome, SlotOutcome::ThreeOfAKindMutation);
        assert!(muta.has_power_effect && muta.is_mutation);
        assert_eq!(muta.drop_multiplier, 2);
        assert_eq!(muta.timer_duration, SLOT_TIMER_MUTATION);

        let two_01 = evaluate_reels([FruitKind::Mango, FruitKind::Mango, FruitKind::Banana]);
        let two_02 = evaluate_reels([FruitKind::Mango, FruitKind::Banana, FruitKind::Mango]);
        let two_12 = evaluate_reels([FruitKind::Banana, FruitKind::Mango, FruitKind::Mango]);
        for ev in [two_01, two_02, two_12] {
            assert_eq!(ev.active_fruit, FruitKind::Mango);
            assert_eq!(ev.outcome, SlotOutcome::TwoOfAKindPower);
            assert!(ev.has_power_effect && !ev.is_mutation);
            assert_eq!(ev.drop_multiplier, 1);
            assert_eq!(ev.timer_duration, SLOT_TIMER_TWO_SAME);
        }

        let diff = evaluate_reels([FruitKind::Banana, FruitKind::Watermelon, FruitKind::Mango]);
        assert_eq!(diff.active_fruit, FruitKind::Watermelon);
        assert_eq!(diff.outcome, SlotOutcome::AllDifferentHighest);
        assert!(!diff.has_power_effect && !diff.is_mutation);
        assert_eq!(diff.drop_multiplier, 1);
        assert_eq!(diff.timer_duration, SLOT_TIMER_ALL_DIFFERENT);
    }
}
