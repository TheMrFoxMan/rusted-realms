//! Ability system — spells, maneuvers, and all active combat/world abilities.
//!
//! Both "spells" (arcane/divine magic) and "maneuvers" (martial techniques)
//! are represented by the same `Spell` struct. The `Ability` type alias makes
//! this intent explicit: anywhere an `Ability` appears in an API boundary, it
//! can be either a spell or a maneuver. They are stored separately on
//! `Character` (`known_spells` / `known_maneuvers`) so they appear in
//! distinct UI sections, but all share the same cooldown map and
//! `try_cast_ability()` dispatch in combat.

use serde::{Deserialize, Serialize};

/// Convenience alias — `Ability` is the unified type for both spells and
/// maneuvers. Use it in signatures that accept either to signal intent.
#[allow(dead_code)]
pub type Ability = Spell;

/// How a spell or maneuver was (or can be) learned.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LearnSource {
    Starting,               // Given at character creation by class / kit selection
    LevelUp(u32),           // Unlocked automatically at this level
    Teacher(String),        // Taught by an NPC with this id
    Spellbook(String),      // Learned from an item with this name
}

/// The mechanical effect resolved when an ability is successfully used.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpellEffect {
    /// Deal `rng(min..=max) + stat_bonus + level_bonus` damage to the opponent.
    Damage { min: u32, max: u32 },
    /// Restore `amount + stat_bonus + level_bonus` HP to the player.
    Heal   { amount: u32 },
    /// Add an active buff to the player: `+amount` to `stat` for `duration_ticks`.
    Buff   { stat: String, amount: i32, duration_ticks: u32 },
    /// Guaranteed escape from combat (Wizard only — uses Blink).
    Flee,
    /// Stun the opponent, skipping their next `duration_ticks` attack
    /// opportunities. Tracked as `CombatOpponent::stunned_attacks`.
    Stun   { duration_ticks: u32 },
    /// Debuff the *opponent's* stat for `duration_ticks` attack opportunities.
    /// Positive `amount` = reduction magnitude (e.g. amount 4 on "defense"
    /// subtracts 4 from the opponent's defense). Tracked on `CombatOpponent`.
    Debuff { stat: String, amount: i32, duration_ticks: u32 },
    /// Add `amount + stat_bonus + level_bonus` to the player's absorb shield.
    /// Incoming damage is subtracted from the shield before hitting HP.
    /// Stored as `Character::absorb_shield`.
    Absorb { amount: u32 },
    /// Apply a damage-over-time poison to the target. Stat debuff is optional.
    /// Out-of-combat: used for weapon-coating items (applied via `use_item`).
    /// In-combat: ticked every combat tick against the opponent.
    Poison { damage_per_tick: u32, duration_ticks: u32, stat_debuff: Option<(String, i32)> },
    /// Magically unlock a door. Used by the Knock spell.
    /// Handled via the dedicated `knock <direction>` command path, not inside combat.
    Unlock,
}

/// Which character stat scales the ability's damage, healing, or absorb amount.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum SpellStat {
    #[default]
    Intelligence,   // Wizard spells
    Wisdom,         // Cleric spells and maneuvers
    Strength,       // Fighter maneuvers
    Dexterity,      // Rogue maneuvers
}

/// A single spell or maneuver. Both types share this struct; the `Ability`
/// type alias documents call-sites where either is acceptable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spell {
    pub name: String,
    pub description: String,
    /// Mana cost paid on use.
    pub mp_cost: u32,
    /// World/combat ticks that must pass before this can be used again.
    pub cooldown_ticks: u32,
    /// The mechanical effect resolved on a successful cast.
    pub effect: SpellEffect,
    /// Where and how this ability can be learned.
    pub learn_source: LearnSource,
    /// If `true`, the ability can only be used inside combat.
    pub combat_only: bool,
    /// Stat used for bonus damage / healing scaling.
    #[serde(default)]
    pub scaling_stat: SpellStat,
}

impl Spell {
    pub fn new(
        name: &str,
        description: &str,
        mp_cost: u32,
        cooldown_ticks: u32,
        effect: SpellEffect,
        learn_source: LearnSource,
        combat_only: bool,
        scaling_stat: SpellStat,
    ) -> Self {
        Spell {
            name: name.to_string(),
            description: description.to_string(),
            mp_cost,
            cooldown_ticks,
            effect,
            learn_source,
            combat_only,
            scaling_stat,
        }
    }
}
