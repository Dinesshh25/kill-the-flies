use crate::slot_economy::fruit_basis::can_attract_fly;
use crate::slot_economy::graph_economy::coin_drop;
use crate::slot_economy::local_types::{
    FlyKills, FruitCounts, NextUpgradeCosts, OwnedTools, SlotOutcome, UpgradeKind, UpgradeLevels,
};
use crate::slot_economy::rng::SplitMix64;
use crate::types::{BASE_DMG, FlyTier, FruitKind, SLOT_COST, ToolKind};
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

/// State lengkap mesin slot 3-reel, toko upgrade, alat, koleksi, dan ekonomi permainan.
#[derive(Debug, Clone)]
pub struct SlotEconomy {
    pub coins: u64,
    pub score: u64,
    pub upgrades: UpgradeLevels,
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
    pub pity_counter: u32,
    pub last_state_fruit: FruitKind,
    pub fruit_counts: FruitCounts,
    pub fly_kills: FlyKills,
    pub elapsed_secs: f64,
    pub milestone_reached: bool,
    pub endless_mode: bool,
    pub rng: SplitMix64,
}

impl SlotEconomy {
    pub fn new(seed: u64) -> Self {
        Self {
            coins: 0,
            score: 0,
            upgrades: UpgradeLevels::default(),
            owned_tools: OwnedTools::default(),
            active_tool: ToolKind::Hand,
            reels: [FruitKind::Banana; 3],
            active_fruit: None,
            last_outcome: None,
            has_power_effect: false,
            is_mutation: false,
            drop_multiplier: 1,
            timer_left: 0.0,
            roll_locked: false,
            pity_counter: 0,
            last_state_fruit: FruitKind::Banana,
            fruit_counts: FruitCounts::default(),
            fly_kills: FlyKills::default(),
            elapsed_secs: 0.0,
            milestone_reached: false,
            endless_mode: false,
            rng: SplitMix64::new(seed),
        }
    }

    /// Memajukan waktu simulasi ekonomi dan membuka kunci roll saat timer buah habis.
    pub fn tick(&mut self, delta: f64) {
        if !delta.is_finite() || delta <= 0.0 {
            return;
        }
        self.elapsed_secs += delta;
        if self.roll_locked {
            self.timer_left = (self.timer_left - delta).max(0.0);
            if self.timer_left <= 0.0 {
                self.roll_locked = false;
                self.active_fruit = None;
                self.has_power_effect = false;
                self.is_mutation = false;
                self.drop_multiplier = 1;
            }
        }
    }

    /// Mencatat lalat yang dikalahkan, menambahkan koin/skor, dan mengembalikan jumlah koin.
    pub fn on_fly_killed(&mut self, tier: FlyTier) -> u64 {
        let reward = coin_drop(tier, self.drop_multiplier);
        self.coins = self.coins.saturating_add(reward);
        self.score = self.score.saturating_add(reward);
        self.fly_kills.add(tier);
        reward
    }

    /// Anti-soft-lock: wajib memunculkan Lalat Hitam saat koin pemain di bawah harga slot.
    pub fn should_force_black_fly(&self) -> bool {
        self.coins < SLOT_COST
    }

    pub fn active_spawn_cap(&self) -> usize {
        if self.is_mutation {
            DEFAULT_SPAWN_CAP + 2
        } else {
            DEFAULT_SPAWN_CAP
        }
    }

    pub fn active_spawn_rate_sec(&self) -> f64 {
        if self.is_mutation {
            DEFAULT_SPAWN_RATE_SEC * 0.6
        } else if self.has_power_effect {
            DEFAULT_SPAWN_RATE_SEC * 0.85
        } else {
            DEFAULT_SPAWN_RATE_SEC
        }
    }

    /// Memeriksa apakah jenis lalat boleh ditarik saat ini (tanpa buah aktif hanya Hitam).
    pub fn can_attract_tier(&self, tier: FlyTier) -> bool {
        match self.active_fruit {
            Some(fruit) => can_attract_fly(fruit, tier),
            None => tier == FlyTier::Black,
        }
    }

    pub fn current_dmg(&self) -> u32 {
        effective_dmg(self.active_tool, self.upgrades.dmg_level)
    }

    pub fn current_cooldown(&self) -> f64 {
        effective_cooldown(self.active_tool, self.upgrades.cooldown_level)
    }

    pub fn rng_seed(&self) -> u64 {
        self.rng.seed()
    }

    pub fn roll_count(&self) -> u64 {
        self.rng.roll_count()
    }

    /// Membeli 1 level upgrade (DMG, cooldown, atau keberuntungan slot).
    pub fn buy_upgrade(&mut self, kind: UpgradeKind) -> Result<u64, &'static str> {
        let current_level = match kind {
            UpgradeKind::Dmg => self.upgrades.dmg_level,
            UpgradeKind::Cooldown => self.upgrades.cooldown_level,
            UpgradeKind::Luck => self.upgrades.luck_level,
        };
        let cost = upgrade_cost(kind, current_level);
        if self.coins < cost {
            return Err("Koin tidak cukup");
        }
        self.coins -= cost;
        match kind {
            UpgradeKind::Dmg => self.upgrades.dmg_level += 1,
            UpgradeKind::Cooldown => self.upgrades.cooldown_level += 1,
            UpgradeKind::Luck => self.upgrades.luck_level += 1,
        }
        Ok(cost)
    }

    /// Membeli alat baru dan langsung mengaktifkannya.
    pub fn buy_tool(&mut self, kind: ToolKind) -> Result<u64, &'static str> {
        if self.owned_tools.has(kind) {
            return Err("Alat sudah dimiliki");
        }
        let cost = tool_spec(kind).price;
        if self.coins < cost {
            return Err("Koin tidak cukup");
        }
        self.coins -= cost;
        self.owned_tools.unlock(kind);
        self.active_tool = kind;
        Ok(cost)
    }

    /// Memilih alat yang sudah dimiliki sebagai alat aktif.
    pub fn select_tool(&mut self, kind: ToolKind) -> Result<(), &'static str> {
        if !self.owned_tools.has(kind) {
            return Err("Alat belum dimiliki");
        }
        self.active_tool = kind;
        Ok(())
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

    #[test]
    fn slot_economy_state_tick_drop_and_anti_soft_lock() {
        let mut econ = SlotEconomy::new(20261224);
        assert_eq!(econ.coins, 0);
        assert!(econ.should_force_black_fly());
        assert_eq!(econ.current_dmg(), 1);
        assert!(econ.can_attract_tier(FlyTier::Black));
        assert!(!econ.can_attract_tier(FlyTier::Fruit));
        assert!(!econ.can_attract_tier(FlyTier::Mutant));

        econ.tick(-5.0);
        assert_eq!(econ.elapsed_secs, 0.0);

        let r1 = econ.on_fly_killed(FlyTier::Black);
        assert_eq!(r1, 2);
        assert_eq!(econ.coins, 2);
        assert!(econ.should_force_black_fly());

        econ.drop_multiplier = 2;
        let r2 = econ.on_fly_killed(FlyTier::Fruit);
        assert_eq!(r2, 30);
        assert_eq!(econ.coins, 32);
        assert_eq!(econ.score, 32);
        assert!(!econ.should_force_black_fly());
        assert_eq!(econ.fly_kills.total(), 2);

        econ.roll_locked = true;
        econ.active_fruit = Some(FruitKind::Watermelon);
        econ.has_power_effect = true;
        econ.is_mutation = true;
        econ.timer_left = 10.0;
        assert_eq!(econ.active_spawn_cap(), DEFAULT_SPAWN_CAP + 2);
        assert!((econ.active_spawn_rate_sec() - DEFAULT_SPAWN_RATE_SEC * 0.6).abs() < EPSILON);

        econ.tick(10.0);
        assert!(!econ.roll_locked);
        assert_eq!(econ.active_fruit, None);
        assert_eq!(econ.drop_multiplier, 1);
        assert!(!econ.has_power_effect);
        assert!(!econ.is_mutation);
    }

    #[test]
    fn buy_upgrade_and_tool_transactions_validate_coins_and_ownership() {
        let mut econ = SlotEconomy::new(20261224);
        assert!(econ.buy_upgrade(UpgradeKind::Dmg).is_err());
        assert!(econ.select_tool(ToolKind::Swatter).is_err());

        econ.coins = 300;
        assert_eq!(econ.buy_upgrade(UpgradeKind::Dmg), Ok(15));
        assert_eq!(econ.buy_upgrade(UpgradeKind::Cooldown), Ok(20));
        assert_eq!(econ.buy_upgrade(UpgradeKind::Luck), Ok(25));
        assert_eq!(econ.upgrades.dmg_level, 2);
        assert_eq!(econ.upgrades.cooldown_level, 2);
        assert_eq!(econ.upgrades.luck_level, 2);
        assert_eq!(econ.current_dmg(), 2);
        assert!((econ.current_cooldown() - 0.33).abs() < EPSILON);

        assert_eq!(econ.buy_tool(ToolKind::Swatter), Ok(40));
        assert_eq!(econ.active_tool, ToolKind::Swatter);
        assert!(econ.buy_tool(ToolKind::Swatter).is_err());
        assert_eq!(econ.buy_tool(ToolKind::Spray), Ok(180));
        assert_eq!(econ.active_tool, ToolKind::Spray);
        assert!(econ.owned_tools.all_owned());
        assert_eq!(econ.coins, 20);

        assert_eq!(econ.select_tool(ToolKind::Hand), Ok(()));
        assert_eq!(econ.active_tool, ToolKind::Hand);
    }
}
