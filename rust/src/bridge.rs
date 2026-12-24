use crate::simulation::Simulation;
use crate::types::Vec2;
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base = Node)]
pub struct GameBridge {
    base: Base<Node>,
    sim: Simulation,
}

#[godot_api]
impl INode for GameBridge {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            sim: Simulation::new(),
        }
    }
}

#[godot_api]
impl GameBridge {
    #[func]
    fn ping(&self) -> GString {
        GString::from(r#"{"ok":true,"project":"kill-the-flies","stage":"tahap-0"}"#)
    }

    #[func]
    fn init_storage(&mut self, db_path: GString) -> GString {
        let msg = match self.sim.init_storage(&db_path.to_string()) {
            Ok(ok) => format!(r#"{{"ok":true,"msg":"{}"}}"#, ok.replace('\\', "\\\\")),
            Err(err) => format!(r#"{{"ok":false,"error":"{}"}}"#, err.replace('"', "'")),
        };
        GString::from(&msg)
    }

    #[func]
    fn step(&mut self, delta: f64, cursor_x: f64, cursor_y: f64) {
        self.sim.step(delta, Vec2::new(cursor_x, cursor_y));
    }

    #[func]
    fn click_attack(&mut self, cursor_x: f64, cursor_y: f64) -> GString {
        GString::from(&self.sim.click_attack(Vec2::new(cursor_x, cursor_y)))
    }

    #[func]
    fn toggle_pause(&mut self) -> bool {
        self.sim.toggle_pause()
    }

    #[func]
    fn toggle_overlay(&mut self) -> bool {
        self.sim.toggle_overlay()
    }

    #[func]
    fn save_progress(&self) -> GString {
        let msg = match self.sim.save_progress() {
            Ok(()) => r#"{"ok":true}"#.to_string(),
            Err(e) => format!(r#"{{"ok":false,"error":"{}"}}"#, e.replace('"', "'")),
        };
        GString::from(&msg)
    }

    #[func]
    fn load_progress(&mut self) -> GString {
        let msg = match self.sim.load_progress() {
            Ok(found) => format!(r#"{{"ok":true,"found":{}}}"#, found),
            Err(e) => format!(r#"{{"ok":false,"error":"{}"}}"#, e.replace('"', "'")),
        };
        GString::from(&msg)
    }

    #[func]
    fn get_snapshot_json(&self) -> GString {
        GString::from(&self.sim.snapshot_json())
    }
}
