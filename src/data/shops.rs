use crate::shop::{Shop, ShopItem};
use crate::data::items;

pub fn grimtooth() -> Shop {
    Shop {
        owner_name: "Grimtooth".to_string(),
        greeting: "\"See something you want? Got coin? Then we're talking.\"".to_string(),
        stock: vec![
            // Weapons
            ShopItem::new(items::iron_sword(),         45),
            ShopItem::new(items::daggers(),            30),
            ShopItem::new(items::mace(),               40),
            ShopItem::new(items::short_bow(),          50),
            ShopItem::new(items::rusty_knife(),         8),
            ShopItem::new(items::apprentice_staff(),   40),
            ShopItem::new(items::apprentice_wand(),    45),
            ShopItem::new(items::arcane_wand(),        80),
            // Armor
            ShopItem::new(items::leather_armor(),      35),
            ShopItem::new(items::leather_vest(),       25),
            ShopItem::new(items::chain_mail(),         75),
            ShopItem::new(items::wooden_shield(),      22),
            ShopItem::new(items::iron_helmet(),        30),
            ShopItem::new(items::mage_robes(),         25),
        ],
    }
}

pub fn barkeep() -> Shop {
    Shop {
        owner_name: "Barkeep".to_string(),
        greeting: "\"I've got supplies if you've got the coin. Adventuring's thirsty work.\"".to_string(),
        stock: vec![
            ShopItem::new(items::health_potion(),       25),
            ShopItem::new(items::health_potion_large(), 60),
            ShopItem::new(items::mana_potion(),         25),
            ShopItem::new(items::antidote(),            20),
            ShopItem::new(items::smoke_bomb(),          15),
            ShopItem::new(items::torch(),                5),
        ],
    }
}