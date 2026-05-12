use crate::item::{Item, ItemKind, EquipSlot, WeaponType, ArmorTier};

// ── Weapons ───────────────────────────────────────────────────────────────────

pub fn iron_sword() -> Item {
    Item::new("Iron Sword", "A trusty iron blade.", 8, 40,
        ItemKind::Weapon { damage_min: 4, damage_max: 8, speed: 2, weapon_type: WeaponType::MeleeHeavy }, Some(EquipSlot::MainHand))
}

pub fn daggers() -> Item {
    Item::new("Daggers", "Twin blades for quick strikes.", 5, 30,
        ItemKind::Weapon { damage_min: 2, damage_max: 6, speed: 1, weapon_type: WeaponType::MeleeLight }, Some(EquipSlot::MainHand))
}

pub fn apprentice_staff() -> Item {
    Item::new("Apprentice Staff", "Channels magical energy.", 6, 35,
        ItemKind::Weapon { damage_min: 3, damage_max: 10, speed: 2, weapon_type: WeaponType::Staff }, Some(EquipSlot::MainHand))
}

pub fn mace() -> Item {
    Item::new("Mace", "A blessed weapon.", 7, 38,
        ItemKind::Weapon { damage_min: 3, damage_max: 7, speed: 2, weapon_type: WeaponType::MeleeHeavy }, Some(EquipSlot::MainHand))
}

pub fn rusty_knife() -> Item {
    Item::new("Rusty Knife", "A notched, poorly maintained blade.", 3, 5,
        ItemKind::Weapon { damage_min: 1, damage_max: 4, speed: 1, weapon_type: WeaponType::MeleeLight }, Some(EquipSlot::MainHand))
}

pub fn short_bow() -> Item {
    Item::new("Short Bow", "A simple hunting bow.", 4, 45,
        ItemKind::Weapon { damage_min: 3, damage_max: 7, speed: 2, weapon_type: WeaponType::MeleeHeavy }, Some(EquipSlot::MainHand))
}

#[allow(dead_code)]
pub fn greatsword() -> Item {
    Item::new("Greatsword", "A massive two-handed blade.", 14, 120,
        ItemKind::Weapon { damage_min: 8, damage_max: 16, speed: 3, weapon_type: WeaponType::MeleeHeavy }, Some(EquipSlot::MainHand))
}

#[allow(dead_code)]
pub fn hand_axe() -> Item {
    Item::new("Hand Axe", "A well-balanced throwing axe.", 5, 35,
        ItemKind::Weapon { damage_min: 3, damage_max: 8, speed: 2, weapon_type: WeaponType::MeleeHeavy }, Some(EquipSlot::MainHand))
}

pub fn short_sword() -> Item {
    Item::new("Short Sword", "A light, versatile blade good for quick strikes.", 5, 30,
        ItemKind::Weapon { damage_min: 3, damage_max: 7, speed: 2, weapon_type: WeaponType::MeleeLight }, Some(EquipSlot::MainHand))
}

pub fn short_sword_offhand() -> Item {
    Item::new("Short Sword (Off-Hand)", "A matching short sword held in the off-hand.", 5, 30,
        ItemKind::Weapon { damage_min: 3, damage_max: 7, speed: 2, weapon_type: WeaponType::MeleeLight }, Some(EquipSlot::Offhand))
}

pub fn apprentice_wand() -> Item {
    Item::new("Apprentice Wand", "A slender wand crackling with arcane energy. Fast but weak.", 2, 40,
        ItemKind::Weapon { damage_min: 2, damage_max: 5, speed: 1, weapon_type: WeaponType::Wand }, Some(EquipSlot::MainHand))
}

pub fn arcane_wand() -> Item {
    Item::new("Arcane Wand", "A polished wand etched with runes. Quick attacks powered by intellect.", 3, 75,
        ItemKind::Weapon { damage_min: 4, damage_max: 8, speed: 1, weapon_type: WeaponType::Wand }, Some(EquipSlot::MainHand))
}

// ── Armor ─────────────────────────────────────────────────────────────────────
//
// dodge_penalty: higher values make the wearer easier to hit (heavier armour).
// tier: determines which armor skill reduces the dodge penalty.

pub fn leather_armor() -> Item {
    Item::new("Leather Armor", "Basic but protective.", 5, 30,
        ItemKind::Armor { defense: 3, dodge_penalty: 5, tier: ArmorTier::Medium }, Some(EquipSlot::Body))
}

pub fn leather_vest() -> Item {
    Item::new("Leather Vest", "Light and flexible.", 4, 25,
        ItemKind::Armor { defense: 2, dodge_penalty: 3, tier: ArmorTier::Light }, Some(EquipSlot::Body))
}

pub fn mage_robes() -> Item {
    Item::new("Mage Robes", "Light but enchanted.", 3, 20,
        ItemKind::Armor { defense: 1, dodge_penalty: 0, tier: ArmorTier::Robe }, Some(EquipSlot::Body))
}

pub fn chain_mail() -> Item {
    Item::new("Chain Mail", "Sturdy ring armor.", 6, 55,
        ItemKind::Armor { defense: 4, dodge_penalty: 10, tier: ArmorTier::Heavy }, Some(EquipSlot::Body))
}

#[allow(dead_code)]
pub fn holy_symbol() -> Item {
    Item::new("Holy Symbol", "Focus for divine magic.", 2, 20,
        ItemKind::Armor { defense: 0, dodge_penalty: 0, tier: ArmorTier::Light }, Some(EquipSlot::Offhand))
}

pub fn talisman() -> Item {
    Item::new("Talisman", "A blessed relic that amplifies divine magic. Empowers all holy spells.", 2, 35,
        ItemKind::Armor { defense: 0, dodge_penalty: 0, tier: ArmorTier::Light }, Some(EquipSlot::Offhand))
}

pub fn orb() -> Item {
    Item::new("Arcane Orb", "A crystal sphere that enhances arcane precision and spell potency.", 2, 35,
        ItemKind::Armor { defense: 0, dodge_penalty: 0, tier: ArmorTier::Robe }, Some(EquipSlot::Offhand))
}

pub fn wooden_shield() -> Item {
    Item::new("Wooden Shield", "A battered but serviceable shield.", 5, 20,
        ItemKind::Armor { defense: 2, dodge_penalty: 3, tier: ArmorTier::Medium }, Some(EquipSlot::Offhand))
}

pub fn iron_helmet() -> Item {
    Item::new("Iron Helmet", "Dented but solid head protection.", 4, 30,
        ItemKind::Armor { defense: 2, dodge_penalty: 4, tier: ArmorTier::Medium }, Some(EquipSlot::Head))
}

// ── Consumables ───────────────────────────────────────────────────────────────

pub fn health_potion() -> Item {
    Item::new("Health Potion", "Restores 20 HP.", 1, 25,
        ItemKind::Consumable { effect: "heal:20".to_string() }, None)
}

pub fn health_potion_large() -> Item {
    Item::new("Large Health Potion", "Restores 50 HP.", 1, 60,
        ItemKind::Consumable { effect: "heal:50".to_string() }, None)
}

pub fn mana_potion() -> Item {
    Item::new("Mana Potion", "Restores 20 MP.", 1, 25,
        ItemKind::Consumable { effect: "mana:20".to_string() }, None)
}

pub fn smoke_bomb() -> Item {
    Item::new("Smoke Bomb", "Escape from combat.", 1, 15,
        ItemKind::Consumable { effect: "flee".to_string() }, None)
}

pub fn antidote() -> Item {
    Item::new("Antidote", "Cures poison and removes weapon coatings.", 1, 20,
        ItemKind::Consumable { effect: "cure:poison".to_string() }, None)
}

/// Coats your weapon in weak poison (3 damage/tick for 5 ticks).
pub fn weak_poison() -> Item {
    Item::new("Weak Poison", "Coat your weapon. Deals 3 damage per tick for 5 ticks.", 1, 20,
        ItemKind::Consumable { effect: "poison:3:5".to_string() }, None)
}

/// Coats your weapon in viper venom (2 damage/tick, reduces evasion by 10 for 8 ticks).
pub fn viper_venom() -> Item {
    Item::new("Viper Venom", "Coat your weapon. Deals 2 damage/tick and reduces evasion by 10 for 8 ticks.", 1, 35,
        ItemKind::Consumable { effect: "poison:2:8:evasion:-10".to_string() }, None)
}

// ── Misc / Quest ──────────────────────────────────────────────────────────────

pub fn torch() -> Item {
    Item::new("Torch", "A simple wooden torch. Lights dark places.", 2, 5,
        ItemKind::Misc, None)
}

pub fn old_coin() -> Item {
    Item::new("Old Coin", "A heavy coin stamped with an unfamiliar crest.", 1, 10,
        ItemKind::Misc, None)
}

pub fn stolen_coin_purse() -> Item {
    Item::new("Stolen Coin Purse", "Smells like someone else's money.", 1, 15,
        ItemKind::Misc, None)
}

pub fn welcome_notice() -> Item {
    Item::new(
        "Notice Board",
        "A large board covered in notices. The top sheet reads: \
'Welcome to Ironhaven! You are in the Iron Company Training Hall. \
Use EXAMINE to inspect objects, TALK to speak with NPCs, \
GO <direction> to move between rooms, and ATTACK <target> to enter combat. \
Type HELP at any time for a full list of commands. \
Speak with Sergeant Aldric before heading into the city.'",
        3, 0, ItemKind::Misc, None,
    )
}

pub fn training_sign() -> Item {
    Item::new(
        "Training Sign",
        "Faded text on a weathered post: \
'TRAINING YARD — Attack the dummy to practice combat. \
Type ATTACK DUMMY to begin. The dummy resets itself after a short time. \
Head back south when you are done.'",
        1, 0, ItemKind::Misc, None,
    )
}

#[allow(dead_code)]
pub fn mysterious_key() -> Item {
    Item::new("Mysterious Key", "An iron key with a wolf's head carved into the bow.", 1, 0,
        ItemKind::QuestItem, None)
}
