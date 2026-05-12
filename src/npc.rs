use serde::{Deserialize, Serialize};
use crate::item::Item;
use crate::character::ActivePoison;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Disposition {
    Friendly,   // Can talk to, won't fight
    Neutral,    // Can talk to, confirms before attacking (guard-like)
    Hostile,    // Attackable immediately; may roam and respawn
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Npc {
    pub id: String,
    pub name: String,
    pub description: String,       // shown in room listing
    pub dialogue: String,          // response when talked to
    pub disposition: Disposition,
    pub hp: i32,
    pub max_hp: i32,
    pub damage_min: u32,
    pub damage_max: u32,
    pub defense: u32,
    pub speed: u32,                // ticks between attacks
    /// Base hit chance (0–100). Compared against target's evasion to determine
    /// whether an attack lands. Deserialises as 70 when absent (safe default).
    #[serde(default = "default_accuracy")]
    pub accuracy: u32,
    /// Base dodge rating (0–100). Subtracted from attacker's accuracy.
    /// Deserialises as 0 when absent so old save files remain compatible.
    #[serde(default)]
    pub evasion: u32,
    pub xp_reward: u32,
    pub gold_drop: (u32, u32),     // (min, max) gold on death
    pub item_drops: Vec<Item>,     // possible item drops
    pub alive: bool,
    pub flee_chance: f32,          // 0.0 = never flees, 1.0 = always flees
    pub roam_chance: f32,          // 0.0 = stationary; >0 = may wander each world tick
    /// Ticks remaining before this NPC may roam again. Set to `NPC_ROAM_COOLDOWN_TICKS`
    /// after each move. Prevents NPCs from teleporting across the map every few seconds.
    /// Runtime state — always starts at 0; `#[serde(default)]` keeps old saves valid.
    #[serde(default)]
    pub roam_cooldown_remaining: u32,
    pub respawn_ticks: u32,        // 0 = never respawns; >0 = ticks before re-appearing
    /// Creature level — used for relative strength display in examine.
    /// Defaults to 1 so old saves remain compatible.
    #[serde(default = "default_npc_level")]
    pub level: i32,
    /// Poison applied to the player on a successful hit. None = no poison.
    /// `#[serde(default)]` preserves old save compatibility.
    #[serde(default)]
    pub poison_on_hit: Option<ActivePoison>,
}

fn default_accuracy() -> u32 { 70 }
fn default_npc_level() -> i32 { 1 }

impl Npc {
    pub fn is_talkable(&self) -> bool {
        self.disposition != Disposition::Hostile && self.alive
    }

    #[allow(dead_code)]
    pub fn is_attackable(&self) -> bool {
        self.alive && self.disposition != Disposition::Friendly
    }
}
