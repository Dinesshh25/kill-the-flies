use crate::slot_economy::economy::SlotRollResult;
use crate::slot_economy::local_types::SlotOutcome;
use crate::types::{FruitKind, SaveData, ToolKind};
use rusqlite::types::Type;
use rusqlite::{params, Connection, Error, Result};
use std::collections::HashSet;

/// Versi skema SQLite saat ini untuk migrasi backward-compatible.
pub const CURRENT_SCHEMA_VERSION: u32 = 2;

const EXTENDED_COLUMNS: [(&str, &str); 15] = [
    ("schema_version", "INTEGER NOT NULL DEFAULT 2"),
    ("has_swatter", "INTEGER NOT NULL DEFAULT 0"),
    ("has_spray", "INTEGER NOT NULL DEFAULT 0"),
    ("score", "INTEGER NOT NULL DEFAULT 0"),
    ("roll_count", "INTEGER NOT NULL DEFAULT 0"),
    ("pity_counter", "INTEGER NOT NULL DEFAULT 0"),
    ("last_fruit", "TEXT NOT NULL DEFAULT 'Banana'"),
    ("collected_banana", "INTEGER NOT NULL DEFAULT 0"),
    ("collected_mango", "INTEGER NOT NULL DEFAULT 0"),
    ("collected_watermelon", "INTEGER NOT NULL DEFAULT 0"),
    ("kills_black", "INTEGER NOT NULL DEFAULT 0"),
    ("kills_fruit", "INTEGER NOT NULL DEFAULT 0"),
    ("kills_mutant", "INTEGER NOT NULL DEFAULT 0"),
    ("milestone_reached", "INTEGER NOT NULL DEFAULT 0"),
    ("endless_mode", "INTEGER NOT NULL DEFAULT 0"),
];

fn conversion_err(col: usize, ty: Type, msg: String) -> Error {
    Error::FromSqlConversionFailure(
        col,
        ty,
        Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, msg)),
    )
}

fn to_i64_checked(value: u64, field: &str) -> Result<i64> {
    i64::try_from(value).map_err(|_| {
        conversion_err(
            0,
            Type::Integer,
            format!("Nilai field '{}' melebihi batas i64::MAX: {}", field, value),
        )
    })
}

fn to_u64_checked(value: i64, field: &str) -> Result<u64> {
    u64::try_from(value).map_err(|_| {
        conversion_err(
            0,
            Type::Integer,
            format!("Nilai field '{}' tidak boleh negatif: {}", field, value),
        )
    })
}

fn to_u32_checked(value: i64, field: &str) -> Result<u32> {
    u32::try_from(value).map_err(|_| {
        conversion_err(
            0,
            Type::Integer,
            format!("Nilai field '{}' di luar rentang u32: {}", field, value),
        )
    })
}

fn tool_from_db_strict(s: &str) -> Result<ToolKind> {
    match s {
        "Hand" => Ok(ToolKind::Hand),
        "Swatter" => Ok(ToolKind::Swatter),
        "Spray" => Ok(ToolKind::Spray),
        _ => Err(conversion_err(
            0,
            Type::Text,
            format!("Nilai active_tool tidak valid di DB: '{}'", s),
        )),
    }
}

fn fruit_to_db(fruit: FruitKind) -> &'static str {
    match fruit {
        FruitKind::Banana => "Banana",
        FruitKind::Mango => "Mango",
        FruitKind::Watermelon => "Watermelon",
    }
}

fn fruit_from_db_strict(s: &str) -> Result<FruitKind> {
    match s {
        "Banana" => Ok(FruitKind::Banana),
        "Mango" => Ok(FruitKind::Mango),
        "Watermelon" => Ok(FruitKind::Watermelon),
        _ => Err(conversion_err(
            0,
            Type::Text,
            format!("Nilai buah tidak valid di DB: '{}'", s),
        )),
    }
}

fn bool_to_int(b: bool) -> i64 {
    if b { 1 } else { 0 }
}

fn int_to_bool_strict(value: i64, field: &str) -> Result<bool> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(conversion_err(
            0,
            Type::Integer,
            format!("Nilai boolean '{}' harus 0 atau 1, didapat: {}", field, value),
        )),
    }
}

fn outcome_to_db(outcome: SlotOutcome) -> &'static str {
    match outcome {
        SlotOutcome::AllDifferentHighest => "AllDifferentHighest",
        SlotOutcome::TwoOfAKindPower => "TwoOfAKindPower",
        SlotOutcome::ThreeOfAKindMutation => "ThreeOfAKindMutation",
    }
}

fn outcome_from_db_strict(s: &str) -> Result<SlotOutcome> {
    match s {
        "AllDifferentHighest" => Ok(SlotOutcome::AllDifferentHighest),
        "TwoOfAKindPower" => Ok(SlotOutcome::TwoOfAKindPower),
        "ThreeOfAKindMutation" => Ok(SlotOutcome::ThreeOfAKindMutation),
        _ => Err(conversion_err(
            0,
            Type::Text,
            format!("Nilai outcome tidak valid di slot_history: '{}'", s),
        )),
    }
}

/// Satu baris riwayat putaran slot machine 3-reel di tabel `slot_history`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotHistoryEntry {
    pub roll_no: u64,
    pub seed: u64,
    pub prev_fruit: FruitKind,
    pub reels: [FruitKind; 3],
    pub active_fruit: FruitKind,
    pub outcome: SlotOutcome,
    pub bonus_coins: u64,
    pub pity_after: u32,
    pub coins_after: u64,
}

impl From<&SlotRollResult> for SlotHistoryEntry {
    fn from(r: &SlotRollResult) -> Self {
        Self {
            roll_no: r.roll_no,
            seed: r.seed,
            prev_fruit: r.prev_fruit,
            reels: r.reels,
            active_fruit: r.active_fruit,
            outcome: r.outcome,
            bonus_coins: r.bonus_coins,
            pity_after: r.pity_after,
            coins_after: r.coins_after,
        }
    }
}

/// Data simpanan lengkap untuk progres slot, toko, koleksi buah, kill lalat, dan milestone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtendedSaveData {
    pub coins: u64,
    pub dmg_level: u32,
    pub cooldown_level: u32,
    pub luck_level: u32,
    pub active_tool: ToolKind,
    pub rng_seed: u64,
    pub has_swatter: bool,
    pub has_spray: bool,
    pub score: u64,
    pub roll_count: u64,
    pub pity_counter: u32,
    pub last_fruit: FruitKind,
    pub collected_banana: u32,
    pub collected_mango: u32,
    pub collected_watermelon: u32,
    pub kills_black: u32,
    pub kills_fruit: u32,
    pub kills_mutant: u32,
    pub milestone_reached: bool,
    pub endless_mode: bool,
}

pub struct SaveDb {
    conn: Connection,
}

impl SaveDb {
    pub fn open(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS player_progress (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                coins INTEGER NOT NULL,
                dmg_level INTEGER NOT NULL,
                cooldown_level INTEGER NOT NULL,
                luck_level INTEGER NOT NULL,
                active_tool TEXT NOT NULL,
                rng_seed INTEGER NOT NULL
            )",
            [],
        )?;
        let db = Self { conn };
        db.ensure_player_progress_columns()?;
        db.conn.execute(
            "CREATE TABLE IF NOT EXISTS slot_history (
                roll_no INTEGER PRIMARY KEY,
                seed INTEGER NOT NULL,
                prev_fruit TEXT NOT NULL,
                reel_0 TEXT NOT NULL,
                reel_1 TEXT NOT NULL,
                reel_2 TEXT NOT NULL,
                active_fruit TEXT NOT NULL,
                outcome TEXT NOT NULL,
                bonus_coins INTEGER NOT NULL,
                pity_after INTEGER NOT NULL,
                coins_after INTEGER NOT NULL
            )",
            [],
        )?;
        Ok(db)
    }

    fn ensure_player_progress_columns(&self) -> Result<()> {
        let mut stmt = self.conn.prepare("PRAGMA table_info(player_progress)")?;
        let existing: HashSet<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<Result<HashSet<String>>>()?;
        drop(stmt);

        for (col_name, col_def) in EXTENDED_COLUMNS {
            if !existing.contains(col_name) {
                let sql = format!(
                    "ALTER TABLE player_progress ADD COLUMN {} {}",
                    col_name, col_def
                );
                self.conn.execute(&sql, [])?;
            }
        }
        Ok(())
    }

    pub fn save(&self, data: &SaveData) -> Result<()> {
        let coins = to_i64_checked(data.coins, "coins")?;
        let rng_seed = to_i64_checked(data.rng_seed, "rng_seed")?;
        self.conn.execute(
            "INSERT INTO player_progress
             (id, coins, dmg_level, cooldown_level, luck_level, active_tool, rng_seed)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                coins = excluded.coins,
                dmg_level = excluded.dmg_level,
                cooldown_level = excluded.cooldown_level,
                luck_level = excluded.luck_level,
                active_tool = excluded.active_tool,
                rng_seed = excluded.rng_seed",
            params![
                coins,
                data.dmg_level as i64,
                data.cooldown_level as i64,
                data.luck_level as i64,
                data.active_tool.as_str(),
                rng_seed,
            ],
        )?;
        Ok(())
    }

    pub fn load(&self) -> Result<Option<SaveData>> {
        let res = self.conn.query_row(
            "SELECT coins, dmg_level, cooldown_level, luck_level, active_tool, rng_seed
             FROM player_progress WHERE id = 1",
            [],
            |row| {
                let tool_str: String = row.get(4)?;
                let coins = to_u64_checked(row.get::<_, i64>(0)?, "coins")?;
                let rng_seed = to_u64_checked(row.get::<_, i64>(5)?, "rng_seed")?;
                Ok(SaveData {
                    coins,
                    dmg_level: row.get::<_, i64>(1)? as u32,
                    cooldown_level: row.get::<_, i64>(2)? as u32,
                    luck_level: row.get::<_, i64>(3)? as u32,
                    active_tool: ToolKind::from_db(&tool_str),
                    rng_seed,
                })
            },
        );
        match res {
            Ok(data) => Ok(Some(data)),
            Err(Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn save_extended(&self, data: &ExtendedSaveData) -> Result<()> {
        let coins = to_i64_checked(data.coins, "coins")?;
        let score = to_i64_checked(data.score, "score")?;
        let roll_count = to_i64_checked(data.roll_count, "roll_count")?;
        let rng_seed = to_i64_checked(data.rng_seed, "rng_seed")?;

        self.conn.execute(
            "INSERT INTO player_progress
             (id, coins, dmg_level, cooldown_level, luck_level, active_tool, rng_seed,
              schema_version, has_swatter, has_spray, score, roll_count, pity_counter,
              last_fruit, collected_banana, collected_mango, collected_watermelon,
              kills_black, kills_fruit, kills_mutant, milestone_reached, endless_mode)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)
             ON CONFLICT(id) DO UPDATE SET
                coins = excluded.coins,
                dmg_level = excluded.dmg_level,
                cooldown_level = excluded.cooldown_level,
                luck_level = excluded.luck_level,
                active_tool = excluded.active_tool,
                rng_seed = excluded.rng_seed,
                schema_version = excluded.schema_version,
                has_swatter = excluded.has_swatter,
                has_spray = excluded.has_spray,
                score = excluded.score,
                roll_count = excluded.roll_count,
                pity_counter = excluded.pity_counter,
                last_fruit = excluded.last_fruit,
                collected_banana = excluded.collected_banana,
                collected_mango = excluded.collected_mango,
                collected_watermelon = excluded.collected_watermelon,
                kills_black = excluded.kills_black,
                kills_fruit = excluded.kills_fruit,
                kills_mutant = excluded.kills_mutant,
                milestone_reached = excluded.milestone_reached,
                endless_mode = excluded.endless_mode",
            params![
                coins,
                data.dmg_level as i64,
                data.cooldown_level as i64,
                data.luck_level as i64,
                data.active_tool.as_str(),
                rng_seed,
                CURRENT_SCHEMA_VERSION as i64,
                bool_to_int(data.has_swatter),
                bool_to_int(data.has_spray),
                score,
                roll_count,
                data.pity_counter as i64,
                fruit_to_db(data.last_fruit),
                data.collected_banana as i64,
                data.collected_mango as i64,
                data.collected_watermelon as i64,
                data.kills_black as i64,
                data.kills_fruit as i64,
                data.kills_mutant as i64,
                bool_to_int(data.milestone_reached),
                bool_to_int(data.endless_mode),
            ],
        )?;
        Ok(())
    }

    pub fn load_extended(&self) -> Result<Option<ExtendedSaveData>> {
        let res = self.conn.query_row(
            "SELECT coins, dmg_level, cooldown_level, luck_level, active_tool, rng_seed,
                    has_swatter, has_spray, score, roll_count, pity_counter, last_fruit,
                    collected_banana, collected_mango, collected_watermelon,
                    kills_black, kills_fruit, kills_mutant, milestone_reached, endless_mode
             FROM player_progress WHERE id = 1",
            [],
            |row| {
                let tool_str: String = row.get(4)?;
                let last_fruit_str: String = row.get(11)?;
                Ok(ExtendedSaveData {
                    coins: to_u64_checked(row.get::<_, i64>(0)?, "coins")?,
                    dmg_level: to_u32_checked(row.get::<_, i64>(1)?, "dmg_level")?,
                    cooldown_level: to_u32_checked(row.get::<_, i64>(2)?, "cooldown_level")?,
                    luck_level: to_u32_checked(row.get::<_, i64>(3)?, "luck_level")?,
                    active_tool: tool_from_db_strict(&tool_str)?,
                    rng_seed: to_u64_checked(row.get::<_, i64>(5)?, "rng_seed")?,
                    has_swatter: int_to_bool_strict(row.get::<_, i64>(6)?, "has_swatter")?,
                    has_spray: int_to_bool_strict(row.get::<_, i64>(7)?, "has_spray")?,
                    score: to_u64_checked(row.get::<_, i64>(8)?, "score")?,
                    roll_count: to_u64_checked(row.get::<_, i64>(9)?, "roll_count")?,
                    pity_counter: to_u32_checked(row.get::<_, i64>(10)?, "pity_counter")?,
                    last_fruit: fruit_from_db_strict(&last_fruit_str)?,
                    collected_banana: to_u32_checked(row.get::<_, i64>(12)?, "collected_banana")?,
                    collected_mango: to_u32_checked(row.get::<_, i64>(13)?, "collected_mango")?,
                    collected_watermelon: to_u32_checked(
                        row.get::<_, i64>(14)?,
                        "collected_watermelon",
                    )?,
                    kills_black: to_u32_checked(row.get::<_, i64>(15)?, "kills_black")?,
                    kills_fruit: to_u32_checked(row.get::<_, i64>(16)?, "kills_fruit")?,
                    kills_mutant: to_u32_checked(row.get::<_, i64>(17)?, "kills_mutant")?,
                    milestone_reached: int_to_bool_strict(
                        row.get::<_, i64>(18)?,
                        "milestone_reached",
                    )?,
                    endless_mode: int_to_bool_strict(row.get::<_, i64>(19)?, "endless_mode")?,
                })
            },
        );
        match res {
            Ok(data) => Ok(Some(data)),
            Err(Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn record_slot_roll(&self, entry: &SlotHistoryEntry) -> Result<()> {
        let roll_no = to_i64_checked(entry.roll_no, "roll_no")?;
        let seed = to_i64_checked(entry.seed, "seed")?;
        let bonus_coins = to_i64_checked(entry.bonus_coins, "bonus_coins")?;
        let coins_after = to_i64_checked(entry.coins_after, "coins_after")?;

        self.conn.execute(
            "INSERT INTO slot_history
             (roll_no, seed, prev_fruit, reel_0, reel_1, reel_2, active_fruit,
              outcome, bonus_coins, pity_after, coins_after)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                roll_no,
                seed,
                fruit_to_db(entry.prev_fruit),
                fruit_to_db(entry.reels[0]),
                fruit_to_db(entry.reels[1]),
                fruit_to_db(entry.reels[2]),
                fruit_to_db(entry.active_fruit),
                outcome_to_db(entry.outcome),
                bonus_coins,
                entry.pity_after as i64,
                coins_after,
            ],
        )?;
        Ok(())
    }

    pub fn list_slot_history(&self, limit: usize) -> Result<Vec<SlotHistoryEntry>> {
        if limit == 0 {
            return Ok(vec![]);
        }
        let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare(
            "SELECT roll_no, seed, prev_fruit, reel_0, reel_1, reel_2, active_fruit,
                    outcome, bonus_coins, pity_after, coins_after
             FROM slot_history
             ORDER BY roll_no ASC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit_i64], |row| {
            let prev_str: String = row.get(2)?;
            let r0_str: String = row.get(3)?;
            let r1_str: String = row.get(4)?;
            let r2_str: String = row.get(5)?;
            let active_str: String = row.get(6)?;
            let outcome_str: String = row.get(7)?;
            Ok(SlotHistoryEntry {
                roll_no: to_u64_checked(row.get::<_, i64>(0)?, "roll_no")?,
                seed: to_u64_checked(row.get::<_, i64>(1)?, "seed")?,
                prev_fruit: fruit_from_db_strict(&prev_str)?,
                reels: [
                    fruit_from_db_strict(&r0_str)?,
                    fruit_from_db_strict(&r1_str)?,
                    fruit_from_db_strict(&r2_str)?,
                ],
                active_fruit: fruit_from_db_strict(&active_str)?,
                outcome: outcome_from_db_strict(&outcome_str)?,
                bonus_coins: to_u64_checked(row.get::<_, i64>(8)?, "bonus_coins")?,
                pity_after: to_u32_checked(row.get::<_, i64>(9)?, "pity_after")?,
                coins_after: to_u64_checked(row.get::<_, i64>(10)?, "coins_after")?,
            })
        })?;
        rows.collect()
    }

    pub fn count_slot_history(&self) -> Result<u64> {
        let count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM slot_history", [], |row| row.get(0))?;
        to_u64_checked(count, "count_slot_history")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db_path(label: &str) -> String {
        let path = std::env::temp_dir().join(format!(
            "kill_the_flies_{}_{}.db",
            label,
            std::process::id()
        ));
        path.to_string_lossy().to_string()
    }

    fn cleanup_db_files(path: &str) {
        for suffix in ["", "-journal", "-wal"] {
            let p = format!("{}{}", path, suffix);
            let _ = std::fs::remove_file(p);
        }
    }

    #[test]
    fn empty_memory_db_returns_none_and_rejects_seed_overflow() {
        let db = SaveDb::open(":memory:").unwrap();
        assert!(db.load().unwrap().is_none());

        let overflow = SaveData {
            coins: 10,
            dmg_level: 1,
            cooldown_level: 1,
            luck_level: 1,
            active_tool: ToolKind::Hand,
            rng_seed: (i64::MAX as u64) + 1,
        };
        assert!(db.save(&overflow).is_err());
    }

    #[test]
    fn migrates_legacy_schema_without_losing_data_or_extended_columns() {
        let path = temp_db_path("migrate_legacy");
        cleanup_db_files(&path);

        {
            let conn = Connection::open(&path).unwrap();
            conn.execute(
                "CREATE TABLE player_progress (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    coins INTEGER NOT NULL,
                    dmg_level INTEGER NOT NULL,
                    cooldown_level INTEGER NOT NULL,
                    luck_level INTEGER NOT NULL,
                    active_tool TEXT NOT NULL,
                    rng_seed INTEGER NOT NULL
                )",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO player_progress
                 (id, coins, dmg_level, cooldown_level, luck_level, active_tool, rng_seed)
                 VALUES (1, 77, 2, 3, 4, 'Swatter', 20261224)",
                [],
            )
            .unwrap();
        }

        let db = SaveDb::open(&path).unwrap();
        let loaded = db.load().unwrap().unwrap();
        assert_eq!(loaded.coins, 77);
        assert_eq!(loaded.dmg_level, 2);
        assert_eq!(loaded.cooldown_level, 3);
        assert_eq!(loaded.luck_level, 4);
        assert_eq!(loaded.active_tool, ToolKind::Swatter);
        assert_eq!(loaded.rng_seed, 20261224);

        db.conn
            .execute(
                "UPDATE player_progress SET score = 555, has_swatter = 1 WHERE id = 1",
                [],
            )
            .unwrap();

        let updated = SaveData {
            coins: 99,
            dmg_level: 3,
            cooldown_level: 3,
            luck_level: 4,
            active_tool: ToolKind::Swatter,
            rng_seed: 20261224,
        };
        db.save(&updated).unwrap();

        let (score, has_swatter): (i64, i64) = db
            .conn
            .query_row(
                "SELECT score, has_swatter FROM player_progress WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(score, 555);
        assert_eq!(has_swatter, 1);

        drop(db);
        cleanup_db_files(&path);
    }

    #[test]
    fn extended_save_round_trips_and_legacy_save_preserves_extended_fields() {
        let db = SaveDb::open(":memory:").unwrap();
        let data = ExtendedSaveData {
            coins: 250,
            dmg_level: 3,
            cooldown_level: 2,
            luck_level: 4,
            active_tool: ToolKind::Spray,
            rng_seed: 20261224,
            has_swatter: true,
            has_spray: true,
            score: 900,
            roll_count: 12,
            pity_counter: 3,
            last_fruit: FruitKind::Watermelon,
            collected_banana: 6,
            collected_mango: 4,
            collected_watermelon: 2,
            kills_black: 20,
            kills_fruit: 5,
            kills_mutant: 1,
            milestone_reached: true,
            endless_mode: true,
        };
        db.save_extended(&data).unwrap();
        assert_eq!(db.load_extended().unwrap(), Some(data.clone()));

        let base = db.load().unwrap().unwrap();
        assert_eq!(base.coins, 250);
        assert_eq!(base.dmg_level, 3);
        assert_eq!(base.cooldown_level, 2);
        assert_eq!(base.luck_level, 4);
        assert_eq!(base.active_tool, ToolKind::Spray);
        assert_eq!(base.rng_seed, 20261224);

        let updated_base = SaveData {
            coins: 300,
            dmg_level: 4,
            cooldown_level: 2,
            luck_level: 4,
            active_tool: ToolKind::Swatter,
            rng_seed: 20261224,
        };
        db.save(&updated_base).unwrap();

        let after = db.load_extended().unwrap().unwrap();
        assert_eq!(after.coins, 300);
        assert_eq!(after.dmg_level, 4);
        assert_eq!(after.active_tool, ToolKind::Swatter);
        assert_eq!(after.score, 900);
        assert_eq!(after.roll_count, 12);
        assert_eq!(after.last_fruit, FruitKind::Watermelon);
        assert!(after.has_swatter && after.has_spray && after.milestone_reached);
    }

    #[test]
    fn load_extended_rejects_corrupt_values() {
        let db = SaveDb::open(":memory:").unwrap();
        let valid = ExtendedSaveData {
            coins: 10,
            dmg_level: 1,
            cooldown_level: 1,
            luck_level: 1,
            active_tool: ToolKind::Hand,
            rng_seed: 20261224,
            has_swatter: false,
            has_spray: false,
            score: 0,
            roll_count: 0,
            pity_counter: 0,
            last_fruit: FruitKind::Banana,
            collected_banana: 0,
            collected_mango: 0,
            collected_watermelon: 0,
            kills_black: 0,
            kills_fruit: 0,
            kills_mutant: 0,
            milestone_reached: false,
            endless_mode: false,
        };
        db.save_extended(&valid).unwrap();

        db.conn
            .execute("UPDATE player_progress SET active_tool = 'Laser' WHERE id = 1", [])
            .unwrap();
        assert!(db.load_extended().is_err());

        db.save_extended(&valid).unwrap();
        db.conn
            .execute("UPDATE player_progress SET last_fruit = 'Durian' WHERE id = 1", [])
            .unwrap();
        assert!(db.load_extended().is_err());

        db.save_extended(&valid).unwrap();
        db.conn
            .execute("UPDATE player_progress SET has_swatter = 2 WHERE id = 1", [])
            .unwrap();
        assert!(db.load_extended().is_err());

        db.save_extended(&valid).unwrap();
        db.conn
            .execute("UPDATE player_progress SET coins = -5 WHERE id = 1", [])
            .unwrap();
        assert!(db.load_extended().is_err());
    }

    #[test]
    fn slot_history_records_queries_limits_and_rejects_duplicates_or_corruption() {
        use crate::slot_economy::economy::SlotEconomy;

        let db = SaveDb::open(":memory:").unwrap();
        assert_eq!(db.count_slot_history().unwrap(), 0);
        assert!(db.list_slot_history(0).unwrap().is_empty());

        let mut econ = SlotEconomy::new(20261224);
        econ.coins = 100;
        let first_roll = econ.roll_slot().unwrap();
        let e1 = SlotHistoryEntry::from(&first_roll);
        let e2 = SlotHistoryEntry {
            roll_no: 2,
            seed: 20261224,
            prev_fruit: e1.reels[2],
            reels: [FruitKind::Banana, FruitKind::Banana, FruitKind::Banana],
            active_fruit: FruitKind::Banana,
            outcome: SlotOutcome::ThreeOfAKindMutation,
            bonus_coins: 0,
            pity_after: 0,
            coins_after: 80,
        };
        let e3 = SlotHistoryEntry {
            roll_no: 3,
            seed: 20261224,
            prev_fruit: FruitKind::Banana,
            reels: [FruitKind::Banana, FruitKind::Mango, FruitKind::Watermelon],
            active_fruit: FruitKind::Watermelon,
            outcome: SlotOutcome::AllDifferentHighest,
            bonus_coins: 10,
            pity_after: 0,
            coins_after: 80,
        };

        db.record_slot_roll(&e1).unwrap();
        db.record_slot_roll(&e2).unwrap();
        db.record_slot_roll(&e3).unwrap();
        assert_eq!(db.count_slot_history().unwrap(), 3);
        assert!(db.record_slot_roll(&e1).is_err());

        let top2 = db.list_slot_history(2).unwrap();
        assert_eq!(top2, vec![e1.clone(), e2.clone()]);
        assert!(db.list_slot_history(0).unwrap().is_empty());

        db.conn
            .execute(
                "UPDATE slot_history SET outcome = 'Zonk' WHERE roll_no = 2",
                [],
            )
            .unwrap();
        assert!(db.list_slot_history(10).is_err());
    }

    fn snapshot_from_economy(econ: &crate::slot_economy::economy::SlotEconomy) -> ExtendedSaveData {
        ExtendedSaveData {
            coins: econ.coins,
            dmg_level: econ.upgrades.dmg_level,
            cooldown_level: econ.upgrades.cooldown_level,
            luck_level: econ.upgrades.luck_level,
            active_tool: econ.active_tool,
            rng_seed: econ.rng_seed(),
            has_swatter: econ.owned_tools.swatter,
            has_spray: econ.owned_tools.spray,
            score: econ.score,
            roll_count: econ.slot_roll_count(),
            pity_counter: econ.pity_counter,
            last_fruit: econ.last_state_fruit,
            collected_banana: econ.fruit_counts.banana,
            collected_mango: econ.fruit_counts.mango,
            collected_watermelon: econ.fruit_counts.watermelon,
            kills_black: econ.fly_kills.black,
            kills_fruit: econ.fly_kills.fruit,
            kills_mutant: econ.fly_kills.mutant,
            milestone_reached: econ.milestone_reached,
            endless_mode: econ.endless_mode,
        }
    }

    #[test]
    fn file_persistence_survives_reopen_and_preserves_slot_history() {
        use crate::slot_economy::economy::SlotEconomy;
        use crate::types::FlyTier;

        let path = temp_db_path("reopen_persist");
        cleanup_db_files(&path);

        let mut econ = SlotEconomy::new(20261224);
        econ.coins = 100;
        let mut expected_history = Vec::new();
        for _ in 0..5 {
            let res = econ.roll_slot().unwrap();
            expected_history.push(SlotHistoryEntry::from(&res));
            econ.tick(res.timer_duration);
        }
        econ.on_fly_killed(FlyTier::Black);
        econ.on_fly_killed(FlyTier::Fruit);
        let expected_save = snapshot_from_economy(&econ);

        {
            let db = SaveDb::open(&path).unwrap();
            db.save_extended(&expected_save).unwrap();
            for entry in &expected_history {
                db.record_slot_roll(entry).unwrap();
            }
        }

        let reopened = SaveDb::open(&path).unwrap();
        assert_eq!(reopened.load_extended().unwrap(), Some(expected_save));
        assert_eq!(reopened.count_slot_history().unwrap(), 5);
        assert_eq!(reopened.list_slot_history(10).unwrap(), expected_history);
        drop(reopened);

        cleanup_db_files(&path);
    }

    #[test]
    fn print_storage_appendix_dump() {
        use crate::slot_economy::economy::SlotEconomy;
        use crate::types::FlyTier;

        let db = SaveDb::open(":memory:").unwrap();
        let mut econ = SlotEconomy::new(20261224);
        econ.coins = 100;

        let mut history = Vec::new();
        for _ in 0..5 {
            let res = econ.roll_slot().unwrap();
            let entry = SlotHistoryEntry::from(&res);
            db.record_slot_roll(&entry).unwrap();
            history.push(entry);
            econ.tick(res.timer_duration);
        }
        econ.on_fly_killed(FlyTier::Black);
        econ.on_fly_killed(FlyTier::Fruit);
        econ.buy_tool(ToolKind::Swatter).unwrap();

        let saved = snapshot_from_economy(&econ);
        db.save_extended(&saved).unwrap();
        let reloaded = db.load_extended().unwrap().unwrap();
        let reloaded_history = db.list_slot_history(10).unwrap();

        assert_eq!(saved, reloaded);
        assert_eq!(history, reloaded_history);

        println!("=== LAMPIRAN B: DUMP TABEL SQLITE player_progress (schema_version={}) ===", CURRENT_SCHEMA_VERSION);
        println!(
            "id | schema_version | coins | dmg_lvl | cd_lvl | luck_lvl | active_tool | has_swatter | has_spray | score | roll_count | pity | last_fruit | col_b | col_m | col_w | kill_b | kill_f | kill_m | milestone | endless | rng_seed"
        );
        println!(
            "1 | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
            CURRENT_SCHEMA_VERSION,
            reloaded.coins,
            reloaded.dmg_level,
            reloaded.cooldown_level,
            reloaded.luck_level,
            reloaded.active_tool.as_str(),
            bool_to_int(reloaded.has_swatter),
            bool_to_int(reloaded.has_spray),
            reloaded.score,
            reloaded.roll_count,
            reloaded.pity_counter,
            fruit_to_db(reloaded.last_fruit),
            reloaded.collected_banana,
            reloaded.collected_mango,
            reloaded.collected_watermelon,
            reloaded.kills_black,
            reloaded.kills_fruit,
            reloaded.kills_mutant,
            bool_to_int(reloaded.milestone_reached),
            bool_to_int(reloaded.endless_mode),
            reloaded.rng_seed
        );

        println!("=== LAMPIRAN B: DUMP TABEL SQLITE slot_history (5 baris) ===");
        println!("roll_no | seed | prev_fruit | reels | active_fruit | outcome | bonus_coins | pity_after | coins_after");
        for e in &reloaded_history {
            println!(
                "{} | {} | {} | [{}, {}, {}] | {} | {} | {} | {} | {}",
                e.roll_no,
                e.seed,
                fruit_to_db(e.prev_fruit),
                fruit_to_db(e.reels[0]),
                fruit_to_db(e.reels[1]),
                fruit_to_db(e.reels[2]),
                fruit_to_db(e.active_fruit),
                outcome_to_db(e.outcome),
                e.bonus_coins,
                e.pity_after,
                e.coins_after
            );
        }

        println!("=== VERIFIKASI ROUND-TRIP BAB 4.8 ===");
        println!("player_progress_match = {}", saved == reloaded);
        println!("slot_history_count = {}", reloaded_history.len());
        println!("slot_history_match = {}", history == reloaded_history);
    }
}
