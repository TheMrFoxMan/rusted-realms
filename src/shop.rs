use colored::Colorize;
use crate::character::Character;
use crate::item::{Item, ItemKind};
use crate::tui::Tui;

pub struct ShopItem {
    pub item: Item,
    pub price: u32,
}

impl ShopItem {
    pub fn new(item: Item, price: u32) -> Self {
        ShopItem { item, price }
    }
}

pub struct Shop {
    pub owner_name: String,
    pub greeting: String,
    pub stock: Vec<ShopItem>,
}

impl Shop {
    pub fn list(&self, character: &Character, tui: &mut Tui) {
        tui.println(&format!("\n{}", format!("── {}'s Wares ──────────────────────────", self.owner_name).bold().white()));
        tui.println(&self.greeting.yellow().to_string());
        tui.println("");
        for (i, entry) in self.stock.iter().enumerate() {
            let stats = match &entry.item.kind {
                ItemKind::Weapon { damage_min, damage_max, speed, .. } =>
                    format!("DMG {}-{}  SPD {}", damage_min, damage_max, speed).dimmed().to_string(),
                ItemKind::Armor { defense, .. } =>
                    format!("DEF +{}", defense).dimmed().to_string(),
                ItemKind::Consumable { effect } =>
                    effect
                        .replace("heal:", "Heals ")
                        .replace("mana:", "Mana +")
                        .dimmed()
                        .to_string(),
                _ => String::new(),
            };
            let affordable = if character.inventory.gold >= entry.price { "" } else { " ✗" };
            tui.println(&format!("  [{}] {:<22} {}  {} gold{}",
                (i + 1).to_string().cyan(),
                entry.item.name.white(),
                stats,
                entry.price.to_string().yellow(),
                affordable.red()));
        }
        tui.println(&"──────────────────────────────────────────".white().to_string());
        tui.println(&format!("  Your gold: {}", character.inventory.gold.to_string().yellow()));
    }

    pub fn buy(&self, item_name: &str, character: &mut Character, tui: &mut Tui) {
        let entry = self.stock.iter().find(|e|
            e.item.name.to_lowercase().contains(&item_name.to_lowercase())
        );

        match entry {
            None => {
                tui.println(&format!("I don't carry '{}'. Try '{}' to see what I have.",
                    item_name,
                    format!("{} list", self.owner_name.to_lowercase()).cyan()));
            }
            Some(entry) => {
                if character.inventory.gold < entry.price {
                    tui.println(&format!("You can't afford that. {} gold needed, you have {}.",
                        entry.price.to_string().yellow(),
                        character.inventory.gold.to_string().yellow()));
                    return;
                }
                character.inventory.gold -= entry.price;
                character.inventory.items.push(entry.item.clone());
                tui.println(&format!("You purchase {} for {} gold. ({} gold remaining)",
                    entry.item.name.cyan(),
                    entry.price.to_string().yellow(),
                    character.inventory.gold.to_string().yellow()));
            }
        }
    }
}
