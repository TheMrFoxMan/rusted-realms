use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EquipSlot {
    MainHand,
    Offhand,
    Body,
    Head,
    Hands,
    Feet,
    Ring,
    Neck,
}

/// Determines which stat bonus applies to melee/magic weapon attacks.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum WeaponType {
    #[default]
    MeleeHeavy,   // STR only — greatswords, maces, axes
    MeleeLight,   // max(STR, DEX) finesse — daggers, short swords
    Staff,        // INT — staves (high dmg, slower speed)
    Wand,         // INT — wands (lower dmg, fast speed 1)
}

/// Armor weight category. Determines which armor skill reduces dodge penalty.
/// Defaults to `Medium` when absent so old save files remain compatible.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ArmorTier { Light, Medium, Heavy, Robe }

fn default_armor_tier() -> ArmorTier { ArmorTier::Medium }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ItemKind {
    Weapon { damage_min: u32, damage_max: u32, speed: u32, #[serde(default)] weapon_type: WeaponType },
    /// `dodge_penalty` — positive = harder to dodge enemy attacks (heavier armour).
    /// Deserialises as 0 when absent so old save files remain compatible.
    /// `tier` — determines which armor skill applies. Defaults to Medium for old saves.
    Armor { defense: u32, #[serde(default)] dodge_penalty: i32, #[serde(default = "default_armor_tier")] tier: ArmorTier },
    Consumable { effect: String },
    QuestItem,
    Misc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub description: String,
    pub weight: u32,
    pub value: u32, // gold value
    pub kind: ItemKind,
    pub equip_slot: Option<EquipSlot>,
}

impl Item {
    pub fn new(
        name: &str,
        description: &str,
        weight: u32,
        value: u32,
        kind: ItemKind,
        equip_slot: Option<EquipSlot>,
    ) -> Self {
        Item {
            name: name.to_string(),
            description: description.to_string(),
            weight,
            value,
            kind,
            equip_slot,
        }
    }

    pub fn type_label(&self) -> &str {
        match &self.kind {
            ItemKind::Weapon { .. } => "Weapon",
            ItemKind::Armor { .. } => "Armor",
            ItemKind::Consumable { .. } => "Consumable",
            ItemKind::QuestItem => "Quest Item",
            ItemKind::Misc => "Misc",
        }
    }
}
