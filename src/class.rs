use serde::{Deserialize, Serialize};
use crate::item::Item;
use crate::tui::Tui;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Class {
    pub name: String,
    pub description: String,
    pub primary_stat: String,
    pub hp_per_level: u32,
    pub starting_items: Vec<Item>,
}

impl Class {
    pub fn select(tui: &mut Tui) -> Class {
        let classes = crate::data::classes::all();
        tui.println("\n── Choose Your Class ─────────────────────");
        for (i, class) in classes.iter().enumerate() {
            tui.println(&format!("[{}] {} - {}", i + 1, class.name, class.description));
            tui.println(&format!("     Primary Stat: {} | HP/Level: {}", class.primary_stat, class.hp_per_level));
        }
        tui.println("──────────────────────────────────────────");

        loop {
            let input = tui.read_line();
            if let Ok(n) = input.trim().parse::<usize>() {
                if n >= 1 && n <= classes.len() {
                    let class = classes[n - 1].clone();
                    tui.println(&format!("You have chosen: {}", class.name));
                    return class;
                }
            }
            tui.println("Invalid choice, try again.");
        }
    }
}
