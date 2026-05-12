//! Maneuver definitions and registration helpers.
//!
//! Maneuvers are martial techniques for non-caster classes (Fighter, Rogue) and
//! hybrid classes (Cleric). Mechanically they are identical to spells — each is a
//! `Spell` (= `Ability`) object — but they are stored in `Character::known_maneuvers`
//! so the UI can list them separately under the maneuvers header.
//!
//! Scaling stats:
//! * Fighter maneuvers scale with `Strength`
//! * Rogue maneuvers scale with `Dexterity`
//! * Cleric maneuvers scale with `Wisdom`
//!
//! Two helpers mirror the spell pipeline:
//! * `starting_maneuvers_for(class)` — guaranteed maneuvers at character creation.
//! * `levelup_maneuvers_for(class, level)` — auto-learned on level up.

#![allow(dead_code)]
use crate::spell::{Spell, SpellEffect, SpellStat, LearnSource};

// ── Fighter Maneuvers ─────────────────────────────────────────────────────────

pub fn cleave() -> Spell {
    Spell::new(
        "Cleave",
        "A brutal downward strike that cleaves through armor.",
        6, 5,
        SpellEffect::Damage { min: 7, max: 12 },
        LearnSource::Starting,
        true,
        SpellStat::Strength,
    )
}

pub fn battlecry() -> Spell {
    Spell::new(
        "Battlecry",
        "A thunderous war cry that hardens your defenses.",
        5, 8,
        SpellEffect::Buff { stat: "defense".to_string(), amount: 3, duration_ticks: 15 },
        LearnSource::Starting,
        false,
        SpellStat::Strength,
    )
}

pub fn bash() -> Spell {
    Spell::new(
        "Bash",
        "A powerful shield slam that stuns the enemy, preventing their next attacks.",
        7, 8,
        SpellEffect::Stun { duration_ticks: 2 },
        LearnSource::Starting,
        true,
        SpellStat::Strength,
    )
}

pub fn power_attack() -> Spell {
    Spell::new(
        "Power Attack",
        "Wind up for a devastating overhead swing with massive force.",
        12, 10,
        SpellEffect::Damage { min: 14, max: 22 },
        LearnSource::Starting,
        true,
        SpellStat::Strength,
    )
}

pub fn twin_strike() -> Spell {
    Spell::new(
        "Twin Strike",
        "Strike rapidly with both weapons in swift succession.",
        8, 6,
        SpellEffect::Damage { min: 8, max: 16 },
        LearnSource::Starting,
        true,
        SpellStat::Dexterity,
    )
}

pub fn slam() -> Spell {
    Spell::new(
        "Slam",
        "A powerful shield slam that staggers the enemy.",
        10, 8,
        SpellEffect::Damage { min: 10, max: 18 },
        LearnSource::LevelUp(3),
        true,
        SpellStat::Strength,
    )
}

pub fn whirlwind() -> Spell {
    Spell::new(
        "Whirlwind",
        "Spin in a deadly arc, striking with tremendous force.",
        14, 12,
        SpellEffect::Damage { min: 16, max: 26 },
        LearnSource::LevelUp(5),
        true,
        SpellStat::Strength,
    )
}

pub fn devastate() -> Spell {
    Spell::new(
        "Devastate",
        "A crippling blow that leaves nothing standing.",
        20, 15,
        SpellEffect::Damage { min: 22, max: 35 },
        LearnSource::LevelUp(7),
        true,
        SpellStat::Strength,
    )
}

// ── Rogue Maneuvers ───────────────────────────────────────────────────────────

pub fn strike() -> Spell {
    Spell::new(
        "Strike",
        "A quick precise strike targeting vulnerable spots.",
        5, 4,
        SpellEffect::Damage { min: 6, max: 10 },
        LearnSource::Starting,
        true,
        SpellStat::Dexterity,
    )
}

pub fn backstab() -> Spell {
    Spell::new(
        "Backstab",
        "Strike a vital spot for massive damage.",
        8, 6,
        SpellEffect::Damage { min: 10, max: 18 },
        LearnSource::Starting,
        true,
        SpellStat::Dexterity,
    )
}

pub fn sneak_attack() -> Spell {
    Spell::new(
        "Sneak Attack",
        "A precise strike to a vital spot that deals massive damage.",
        10, 8,
        SpellEffect::Damage { min: 14, max: 22 },
        LearnSource::Starting,
        true,
        SpellStat::Dexterity,
    )
}

pub fn off_guard() -> Spell {
    Spell::new(
        "Off Guard",
        "A feint that leaves the enemy exposed, reducing their defense for several attacks.",
        5, 6,
        SpellEffect::Debuff { stat: "defense".to_string(), amount: 4, duration_ticks: 8 },
        LearnSource::Starting,
        true,
        SpellStat::Dexterity,
    )
}

pub fn evade() -> Spell {
    Spell::new(
        "Evade",
        "Dodge and weave, improving your defenses.",
        8, 10,
        SpellEffect::Buff { stat: "defense".to_string(), amount: 4, duration_ticks: 12 },
        LearnSource::LevelUp(3),
        false,
        SpellStat::Dexterity,
    )
}

pub fn shadowstrike() -> Spell {
    Spell::new(
        "Shadowstrike",
        "Emerge from the shadows for a devastating blow.",
        18, 12,
        SpellEffect::Damage { min: 20, max: 30 },
        LearnSource::LevelUp(5),
        true,
        SpellStat::Dexterity,
    )
}

pub fn assassinate() -> Spell {
    Spell::new(
        "Assassinate",
        "A perfectly placed lethal strike.",
        24, 16,
        SpellEffect::Damage { min: 28, max: 42 },
        LearnSource::LevelUp(7),
        true,
        SpellStat::Dexterity,
    )
}

// ── Cleric Maneuvers ──────────────────────────────────────────────────────────

pub fn bludgeon() -> Spell {
    Spell::new(
        "Bludgeon",
        "A holy-empowered strike channeled through your weapon.",
        7, 5,
        SpellEffect::Damage { min: 8, max: 14 },
        LearnSource::Starting,
        true,
        SpellStat::Wisdom,
    )
}

pub fn consecrate() -> Spell {
    Spell::new(
        "Consecrate",
        "A sanctified strike that burns with divine light.",
        10, 8,
        SpellEffect::Damage { min: 10, max: 16 },
        LearnSource::LevelUp(2),
        true,
        SpellStat::Wisdom,
    )
}

pub fn hammerstrike() -> Spell {
    Spell::new(
        "Hammerstrike",
        "Call down a hammer of pure divine force.",
        16, 12,
        SpellEffect::Damage { min: 18, max: 28 },
        LearnSource::LevelUp(4),
        true,
        SpellStat::Wisdom,
    )
}

pub fn wrathful() -> Spell {
    Spell::new(
        "Wrathful",
        "Channel the full wrath of the gods into a single strike.",
        22, 16,
        SpellEffect::Damage { min: 24, max: 38 },
        LearnSource::LevelUp(6),
        true,
        SpellStat::Wisdom,
    )
}

// ── Racial Maneuvers ──────────────────────────────────────────────────────────
//
// Each race has one racial maneuver granted at character creation.
// These can be used in or out of combat and scale with their racial skill.

pub fn resilience() -> Spell {
    Spell::new(
        "Resilience",
        "Absorb the next blow with iron will. A human's stubborn endurance.",
        6, 15,
        SpellEffect::Absorb { amount: 10 },
        LearnSource::Starting,
        false,
        SpellStat::Strength,
    )
}

pub fn stone_skin() -> Spell {
    Spell::new(
        "Stone Skin",
        "Your skin hardens like granite, shrugging off blows.",
        5, 12,
        SpellEffect::Buff { stat: "defense".to_string(), amount: 4, duration_ticks: 15 },
        LearnSource::Starting,
        false,
        SpellStat::Strength,
    )
}

pub fn keen_eye() -> Spell {
    Spell::new(
        "Keen Eye",
        "Elven precision sharpens your aim, improving accuracy.",
        5, 12,
        SpellEffect::Buff { stat: "accuracy".to_string(), amount: 15, duration_ticks: 12 },
        LearnSource::Starting,
        false,
        SpellStat::Dexterity,
    )
}

pub fn bloodlust() -> Spell {
    Spell::new(
        "Bloodlust",
        "Orcish fury surges through you, boosting raw damage output.",
        4, 12,
        SpellEffect::Buff { stat: "damage".to_string(), amount: 4, duration_ticks: 10 },
        LearnSource::Starting,
        false,
        SpellStat::Strength,
    )
}

pub fn lucky() -> Spell {
    Spell::new(
        "Lucky",
        "Halfling fortune smiles — your evasion spikes dramatically.",
        5, 12,
        SpellEffect::Buff { stat: "evasion".to_string(), amount: 20, duration_ticks: 10 },
        LearnSource::Starting,
        false,
        SpellStat::Dexterity,
    )
}

pub fn fire_breath() -> Spell {
    Spell::new(
        "Fire Breath",
        "Unleash a torrent of draconic flame that scorches all in its path.",
        8, 12,
        SpellEffect::Damage { min: 8, max: 16 },
        LearnSource::Starting,
        false,
        SpellStat::Intelligence,
    )
}

/// Look up a racial maneuver by its `racial_maneuver_id`. Returns `None` for
/// unknown ids (safe to unwrap after verifying `data/races.rs` is in sync).
pub fn racial_maneuver_for(id: &str) -> Option<Spell> {
    match id {
        "resilience"  => Some(resilience()),
        "stone_skin"  => Some(stone_skin()),
        "keen_eye"    => Some(keen_eye()),
        "bloodlust"   => Some(bloodlust()),
        "lucky"       => Some(lucky()),
        "fire_breath" => Some(fire_breath()),
        _ => None,
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Returns maneuvers guaranteed to a class at creation.
/// Class-specific *choice* maneuvers are handled interactively in create_character().
pub fn starting_maneuvers_for(class_name: &str) -> Vec<Spell> {
    match class_name {
        "Fighter" => vec![],    // all Fighter maneuvers chosen by kit selection
        "Rogue"   => vec![sneak_attack(), twin_strike()], // core Rogue identity
        "Cleric"  => vec![bludgeon()],
        _         => vec![],
    }
}

pub fn levelup_maneuvers_for(class_name: &str, level: u32) -> Vec<Spell> {
    match class_name {
        "Fighter" => match level {
            3 => vec![slam()],
            5 => vec![whirlwind()],
            7 => vec![devastate()],
            _ => vec![],
        },
        "Rogue" => match level {
            3 => vec![evade()],
            5 => vec![shadowstrike()],
            7 => vec![assassinate()],
            _ => vec![],
        },
        "Cleric" => match level {
            2 => vec![consecrate()],
            4 => vec![hammerstrike()],
            6 => vec![wrathful()],
            _ => vec![],
        },
        _ => vec![],
    }
}
