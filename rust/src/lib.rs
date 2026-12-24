use godot::prelude::*;

pub mod types;
pub mod tools;
pub mod flies;
pub mod slot_economy;
pub mod storage;
pub mod simulation;
mod bridge;

struct KillTheFliesExtension;

#[gdextension]
unsafe impl ExtensionLibrary for KillTheFliesExtension {}
