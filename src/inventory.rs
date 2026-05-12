use serde::{Deserialize, Serialize};
use crate::item::Item;
use crate::tui::Tui;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub items: Vec<Item>,
    pub gold: u32,
    pub max_weight: u32,
}

impl Inventory {
    pub fn new(max_weight: u32) -> Self {
        Inventory { items: Vec::new(), gold: 0, max_weight }
    }

    pub fn add_item(&mut self, item: Item, tui: &mut Tui) -> bool {
        let current_weight: u32 = self.items.iter().map(|i| i.weight).sum();
        if current_weight + item.weight > self.max_weight {
            tui.println("You can't carry any more weight!");
            return false;
        }
        tui.println(&format!("Picked up: {}", item.name));
        self.items.push(item);
        true
    }

    pub fn remove_item(&mut self, name: &str) -> Option<Item> {
        if let Some(pos) = self.items.iter().position(|i| i.name.to_lowercase() == name.to_lowercase()) {
            Some(self.items.remove(pos))
        } else {
            None
        }
    }

    pub fn find_item(&self, name: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.name.to_lowercase().contains(&name.to_lowercase()))
    }

    pub fn list_items(&self, tui: &mut Tui) {
        let weight: u32 = self.items.iter().map(|i| i.weight).sum();
        tui.println(&format!("\n── Inventory ({}/{} weight) ──  Gold: {} ──",
            weight, self.max_weight, self.gold));
        if self.items.is_empty() {
            tui.println("  (empty)");
        } else {
            for (i, item) in self.items.iter().enumerate() {
                tui.println(&format!("  [{}] {} [{}] - {}",
                    i + 1, item.name, item.type_label(), item.description));
            }
        }
        tui.println("─────────────────────────────────────────");
    }
}
