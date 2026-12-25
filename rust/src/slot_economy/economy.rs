use crate::slot_economy::local_types::{NextUpgradeCosts, UpgradeKind, UpgradeLevels};
use crate::types::{BASE_DMG, ToolKind};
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
}
