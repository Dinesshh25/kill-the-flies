use crate::types::{SaveData, ToolKind};
use rusqlite::{params, Connection, Error, Result};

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
        Ok(Self { conn })
    }

    pub fn save(&self, data: &SaveData) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO player_progress
             (id, coins, dmg_level, cooldown_level, luck_level, active_tool, rng_seed)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                data.coins as i64,
                data.dmg_level as i64,
                data.cooldown_level as i64,
                data.luck_level as i64,
                data.active_tool.as_str(),
                data.rng_seed as i64,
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
                Ok(SaveData {
                    coins: row.get::<_, i64>(0)? as u64,
                    dmg_level: row.get::<_, i64>(1)? as u32,
                    cooldown_level: row.get::<_, i64>(2)? as u32,
                    luck_level: row.get::<_, i64>(3)? as u32,
                    active_tool: ToolKind::from_db(&tool_str),
                    rng_seed: row.get::<_, i64>(5)? as u64,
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
