//! Spell definitions and registration helpers.
//!
//! Each spell is a plain constructor function returning a `Spell` (= `Ability`)
//! object. Two helpers drive the ability-grant pipeline:
//!
//! * `starting_spells_for(class)` — guaranteed spells handed to a new character
//!   immediately after class selection, before any interactive kit choices.
//! * `levelup_spells_for(class, level)` — spells auto-learned when the character
//!   reaches the given level.
//!
//! Interactive spell choices during character creation are handled in
//! `character::create_character()` and call into these constructors directly.

#![allow(dead_code)]
use crate::spell::{Spell, SpellEffect, SpellStat, LearnSource};

// ── Wizard Spells ─────────────────────────────────────────────────────────────

pub fn magic_missile() -> Spell {
    Spell::new(
        "Magic Missile",
        "A bolt of pure arcane force. Always hits.",
        5, 3,
        SpellEffect::Damage { min: 6, max: 12 },
        LearnSource::Starting,
        true,
        SpellStat::Intelligence,
    )
}

pub fn blink() -> Spell {
    Spell::new(
        "Blink",
        "Teleport away from danger. Guaranteed escape.",
        8, 10,
        SpellEffect::Flee,
        LearnSource::Starting,
        true,
        SpellStat::Intelligence,
    )
}

pub fn fireball() -> Spell {
    Spell::new(
        "Fireball",
        "An explosive burst of flame. High damage, longer cooldown.",
        14, 8,
        SpellEffect::Damage { min: 14, max: 22 },
        LearnSource::LevelUp(4),
        true,
        SpellStat::Intelligence,
    )
}

pub fn frost_bolt() -> Spell {
    Spell::new(
        "Frost Bolt",
        "A shard of ice that chills the target.",
        8, 4,
        SpellEffect::Damage { min: 8, max: 14 },
        LearnSource::LevelUp(2),
        true,
        SpellStat::Intelligence,
    )
}

pub fn arcane_shield() -> Spell {
    Spell::new(
        "Arcane Shield",
        "A barrier of magical energy bolsters your defenses.",
        10, 12,
        SpellEffect::Buff { stat: "defense".to_string(), amount: 4, duration_ticks: 20 },
        LearnSource::Teacher("elder_mage".to_string()),
        false,
        SpellStat::Intelligence,
    )
}

pub fn mana_surge() -> Spell {
    Spell::new(
        "Mana Surge",
        "Channel raw magic for a devastating strike.",
        18, 15,
        SpellEffect::Damage { min: 20, max: 35 },
        LearnSource::Spellbook("Tome of the Arcane Surge".to_string()),
        true,
        SpellStat::Intelligence,
    )
}

pub fn shock_bolt() -> Spell {
    Spell::new(
        "Shock Bolt",
        "A crackling bolt of lightning that surges through the enemy.",
        6, 4,
        SpellEffect::Damage { min: 5, max: 10 },
        LearnSource::Starting,
        true,
        SpellStat::Intelligence,
    )
}

pub fn flare_bolt() -> Spell {
    Spell::new(
        "Flare Bolt",
        "A blazing burst of fire that scorches everything in its path.",
        8, 5,
        SpellEffect::Damage { min: 8, max: 14 },
        LearnSource::Starting,
        true,
        SpellStat::Intelligence,
    )
}

pub fn chill_bolt() -> Spell {
    Spell::new(
        "Chill Bolt",
        "A piercing shard of frost that slows the target's movements.",
        6, 4,
        SpellEffect::Damage { min: 5, max: 9 },
        LearnSource::Starting,
        true,
        SpellStat::Intelligence,
    )
}

pub fn arcane_bolt() -> Spell {
    Spell::new(
        "Arcane Bolt",
        "A reliable bolt of pure arcane energy.",
        5, 3,
        SpellEffect::Damage { min: 6, max: 10 },
        LearnSource::Starting,
        true,
        SpellStat::Intelligence,
    )
}

pub fn shield_spell() -> Spell {
    Spell::new(
        "Shield",
        "Conjure a magical barrier that absorbs incoming damage. Scales with level.",
        8, 12,
        SpellEffect::Absorb { amount: 15 },
        LearnSource::Starting,
        false,
        SpellStat::Intelligence,
    )
}

pub fn light() -> Spell {
    Spell::new(
        "Light",
        "Illuminate your surroundings, sharpening your reflexes and awareness.",
        3, 15,
        SpellEffect::Buff { stat: "defense".to_string(), amount: 2, duration_ticks: 30 },
        LearnSource::Starting,
        false,
        SpellStat::Intelligence,
    )
}

// ── Cleric Spells ─────────────────────────────────────────────────────────────

pub fn heal() -> Spell {
    Spell::new(
        "Heal",
        "Call upon divine power to restore your wounds.",
        6, 4,
        SpellEffect::Heal { amount: 25 },
        LearnSource::Starting,
        false,
        SpellStat::Wisdom,
    )
}

pub fn smite() -> Spell {
    Spell::new(
        "Smite",
        "Channel holy wrath through your weapon.",
        7, 4,
        SpellEffect::Damage { min: 8, max: 14 },
        LearnSource::Starting,
        true,
        SpellStat::Wisdom,
    )
}

pub fn divine_bolt() -> Spell {
    Spell::new(
        "Divine Bolt",
        "A bolt of holy energy that sears unholy creatures.",
        7, 5,
        SpellEffect::Damage { min: 7, max: 12 },
        LearnSource::Starting,
        true,
        SpellStat::Wisdom,
    )
}

pub fn greater_heal() -> Spell {
    Spell::new(
        "Greater Heal",
        "A powerful surge of divine healing.",
        14, 8,
        SpellEffect::Heal { amount: 55 },
        LearnSource::LevelUp(3),
        false,
        SpellStat::Wisdom,
    )
}

pub fn divine_barrier() -> Spell {
    Spell::new(
        "Divine Barrier",
        "Surround yourself with holy light, reducing incoming damage.",
        10, 12,
        SpellEffect::Buff { stat: "defense".to_string(), amount: 5, duration_ticks: 20 },
        LearnSource::LevelUp(5),
        false,
        SpellStat::Wisdom,
    )
}

pub fn holy_nova() -> Spell {
    Spell::new(
        "Holy Nova",
        "An eruption of sacred energy sears unholy creatures.",
        16, 10,
        SpellEffect::Damage { min: 12, max: 20 },
        LearnSource::Teacher("high_priest".to_string()),
        true,
        SpellStat::Wisdom,
    )
}

pub fn word_of_renewal() -> Spell {
    Spell::new(
        "Word of Renewal",
        "A sacred word that deeply restores your vitality.",
        20, 16,
        SpellEffect::Heal { amount: 100 },
        LearnSource::Spellbook("Scripture of the Undying Flame".to_string()),
        false,
        SpellStat::Wisdom,
    )
}

// ── Shared / Universal ────────────────────────────────────────────────────────

pub fn knock() -> Spell {
    Spell::new(
        "Knock",
        "Magically unlock a door. Use 'knock <direction>' to attempt. Success scales with INT and spell skill.",
        8, 20,
        SpellEffect::Unlock,
        LearnSource::Starting,
        false,
        SpellStat::Intelligence,
    )
}

pub fn minor_heal() -> Spell {
    Spell::new(
        "Minor Heal",
        "A faint glimmer of healing energy. Any caster can learn this.",
        3, 3,
        SpellEffect::Heal { amount: 10 },
        LearnSource::Spellbook("Scroll of Minor Healing".to_string()),
        false,
        SpellStat::Intelligence,
    )
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Returns spells guaranteed to a class at creation.
/// Class-specific *choice* spells are handled interactively in create_character().
pub fn starting_spells_for(class_name: &str) -> Vec<Spell> {
    match class_name {
        "Wizard" => vec![blink(), knock()],  // blink + knock guaranteed; elemental bolt chosen interactively
        "Cleric" => vec![heal()],            // heal guaranteed; 2nd spell chosen interactively
        _        => vec![],
    }
}

pub fn levelup_spells_for(class_name: &str, level: u32) -> Vec<Spell> {
    match class_name {
        "Wizard" => match level {
            2 => vec![frost_bolt()],
            4 => vec![fireball()],
            _ => vec![],
        },
        "Cleric" => match level {
            3 => vec![greater_heal()],
            5 => vec![divine_barrier()],
            _ => vec![],
        },
        _ => vec![],
    }
}

pub fn get_by_name(name: &str) -> Option<Spell> {
    let all = vec![
        magic_missile(), blink(), fireball(), frost_bolt(),
        arcane_shield(), mana_surge(),
        shock_bolt(), flare_bolt(), chill_bolt(), arcane_bolt(),
        shield_spell(), light(),
        heal(), smite(), divine_bolt(), greater_heal(), divine_barrier(),
        holy_nova(), word_of_renewal(),
        minor_heal(),
    ];
    all.into_iter().find(|s| s.name.to_lowercase() == name.to_lowercase())
}
