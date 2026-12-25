use crate::types::{SaveData, ToolKind};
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
}
