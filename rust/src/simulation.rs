use crate::storage::SaveDb;
use crate::types::{
    FlySnapshot, FlyState, FlyTier, FruitKind, GameSnapshot, SaveData, SlotSnapshot, ToolKind,
    ToolSnapshot, Vec2, BASE_DMG, GRAPH_NODES,
};

pub struct Simulation {
    pub state: GameSnapshot,
    pub dmg_level: u32,
    pub cooldown_level: u32,
    pub luck_level: u32,
    pub rng_seed: u64,
    storage: Option<SaveDb>,
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new()
    }
}

impl Simulation {
    pub fn new() -> Self {
        let dummy_fly = FlySnapshot {
            id: 1,
            tier: FlyTier::Black,
            state: FlyState::Patrolling,
            pos: GRAPH_NODES[0],
            vel: Vec2::ZERO,
            hp: FlyTier::Black.max_hp(),
            max_hp: FlyTier::Black.max_hp(),
            current_node: 0,
            target_node: 1,
        };

        Self {
            state: GameSnapshot {
                coins: 0,
                dmg: BASE_DMG,
                click_cooldown: 0.35,
                paused: false,
                show_overlay: true,
                tool: ToolSnapshot {
                    kind: ToolKind::Hand,
                    pos: Vec2::new(450.0, 325.0),
                    angle_rad: 0.0,
                    half_length: 40.0,
                    half_width: 24.0,
                    cooldown_left: 0.0,
                },
                flies: vec![dummy_fly],
                slot: SlotSnapshot {
                    reels: [FruitKind::Banana, FruitKind::Banana, FruitKind::Banana],
                    active_fruit: None,
                    timer_left: 0.0,
                    is_mutation: false,
                    roll_locked: false,
                },
                inspect_log: "Tahap 0 siap: 1 lalat dummy di node A.".to_string(),
            },
            dmg_level: 1,
            cooldown_level: 1,
            luck_level: 1,
            rng_seed: 20261224,
            storage: None,
        }
    }

    pub fn init_storage(&mut self, db_path: &str) -> Result<String, String> {
        let db = SaveDb::open(db_path).map_err(|e| e.to_string())?;
        self.storage = Some(db);
        Ok(format!("SQLite aktif di {}", db_path))
    }

    pub fn step(&mut self, delta: f64, cursor: Vec2) {
        if self.state.paused {
            return;
        }
        self.state.tool.pos = cursor;
        self.state.tool.cooldown_left = (self.state.tool.cooldown_left - delta).max(0.0);
    }

    pub fn click_attack(&mut self, cursor: Vec2) -> String {
        if self.state.paused {
            return r#"{"ok":false,"reason":"paused"}"#.to_string();
        }
        self.state.tool.pos = cursor;
        self.state.inspect_log = format!(
            "Klik di ({:.1}, {:.1}) dengan {}",
            cursor.x,
            cursor.y,
            self.state.tool.kind.as_str()
        );
        format!(
            r#"{{"ok":true,"x":{:.1},"y":{:.1}}}"#,
            cursor.x, cursor.y
        )
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.state.paused = !self.state.paused;
        self.state.paused
    }

    pub fn toggle_overlay(&mut self) -> bool {
        self.state.show_overlay = !self.state.show_overlay;
        self.state.show_overlay
    }

    pub fn save_progress(&self) -> Result<(), String> {
        let db = self.storage.as_ref().ok_or("SQLite belum diinisialisasi")?;
        let data = SaveData {
            coins: self.state.coins,
            dmg_level: self.dmg_level,
            cooldown_level: self.cooldown_level,
            luck_level: self.luck_level,
            active_tool: self.state.tool.kind,
            rng_seed: self.rng_seed,
        };
        db.save(&data).map_err(|e| e.to_string())
    }

    pub fn load_progress(&mut self) -> Result<bool, String> {
        let db = self.storage.as_ref().ok_or("SQLite belum diinisialisasi")?;
        match db.load().map_err(|e| e.to_string())? {
            Some(data) => {
                self.state.coins = data.coins;
                self.dmg_level = data.dmg_level;
                self.cooldown_level = data.cooldown_level;
                self.luck_level = data.luck_level;
                self.state.tool.kind = data.active_tool;
                self.rng_seed = data.rng_seed;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    pub fn snapshot_json(&self) -> String {
        serde_json::to_string(&self.state).unwrap_or_else(|e| format!(r#"{{"error":"{}"}}"#, e))
    }
}
