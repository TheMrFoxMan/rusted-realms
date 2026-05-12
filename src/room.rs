use serde::{Deserialize, Serialize};
use colored::Colorize;
use crate::item::Item;
use crate::npc::{Npc, Disposition};
use crate::tui::Tui;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exit {
    pub direction: String,
    pub destination_id: String,
    pub locked: bool,
    pub key_name: Option<String>,
    /// Difficulty to pick/knock this lock (0 = no lock, 25 = easy, 50 = medium,
    /// 75 = hard, 100 = impossible). Deserialises as 0 for old save compatibility.
    #[serde(default)]
    pub lock_difficulty: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: Vec<Exit>,
    pub items: Vec<Item>,
    pub npcs: Vec<Npc>,
    pub spawn_ids: Vec<String>,     // NPC ids that spawn/respawn here (home list)
}

impl Room {
    pub fn describe(&self, tui: &mut Tui) {
        tui.println(&format!("\n{}", format!("── {} ──", self.name).bold().white()));
        tui.println(&self.description);

        // All entities in the room, distinguished by disposition
        if self.npcs.iter().any(|n| n.alive) {
            tui.println("");
            for npc in self.npcs.iter().filter(|n| n.alive) {
                match npc.disposition {
                    Disposition::Friendly =>
                        tui.println(&format!("  {} {}  {}", "►".green(),
                            format!("[{}]", npc.name).dimmed(),
                            npc.description.green())),
                    Disposition::Neutral =>
                        tui.println(&format!("  {} {}  {}", "►".yellow(),
                            format!("[{}]", npc.name).dimmed(),
                            npc.description.yellow())),
                    Disposition::Hostile =>
                        tui.println(&format!("  {} {}  {}", "☠".red().bold(),
                            format!("[{}]", npc.name).dimmed(),
                            npc.description.red().bold())),
                }
            }
        }

        // Ground items
        if !self.items.is_empty() {
            tui.println("");
            for item in &self.items {
                tui.println(&format!("  {} {}", "◆".cyan(), item.name.cyan()));
            }
        }

        // Exits
        tui.println("");
        if !self.exits.is_empty() {
            let dirs: Vec<String> = self.exits.iter().map(|e| {
                if e.locked {
                    format!("{} (locked)", e.direction).dimmed().to_string()
                } else {
                    e.direction.green().to_string()
                }
            }).collect();
            tui.println(&format!("  {} {}", "Exits:".bold(), dirs.join("  ")));
        } else {
            tui.println(&format!("  {}", "No visible exits.".dimmed()));
        }

        tui.println(&format!("\n  {} friendly  {} neutral  {} hostile  {} item",
            "►".green(), "►".yellow(), "☠".red().bold(), "◆".cyan()));
    }

    pub fn get_exit(&self, direction: &str) -> Option<&Exit> {
        self.exits.iter().find(|e|
            e.direction.to_lowercase() == direction.to_lowercase()
            || e.direction.to_lowercase().starts_with(&direction[..1].to_lowercase()))
    }

    pub fn get_npc(&self, name: &str) -> Option<&Npc> {
        self.npcs.iter().find(|n|
            n.name.to_lowercase().contains(&name.to_lowercase())
            || n.id.to_lowercase().contains(&name.to_lowercase()))
    }
}
