# Poison System

## Overview

Poison deals damage-over-time and/or applies stat debuffs. Players can coat their weapons with poison items; some creatures inflict poison on successful hits.

## Poison Items

| Item | Effect | Value |
|------|--------|-------|
| Weak Poison | 3 dmg/tick, 5 ticks | 20 gp |
| Viper Venom | 2 dmg/tick, 8 ticks, -10 evasion | 35 gp |

Both items are consumables with weight 1. Use with `use <item name>`.

## Effect String Format

Consumable poison items use the `ItemKind::Consumable { effect }` field:

```
"poison:<dmg_per_tick>:<duration_ticks>"
"poison:<dmg_per_tick>:<duration_ticks>:<stat>:<amount>"
```

Examples:
- `"poison:3:5"` → 3 damage per tick, 5 ticks
- `"poison:2:8:evasion:-10"` → 2 damage/tick, 8 ticks, -10 evasion for the duration

The `stat` is the name of a buff/debuff stat string (e.g. `"evasion"`, `"defense"`, `"accuracy"`, `"damage"`).

## Weapon Coating

```
use weak poison
  → "You coat your weapon in Weak Poison. It will apply on your next hit."
```

The poison is stored as `weapon_poison: Option<ActivePoison>` on the player. It fires on the **next successful hit** in combat, then is consumed. If the weapon is already coated, the old poison is replaced.

The Rogue's `Poisons` skill extends the duration:
```
bonus_duration = skill_lvl / 25   // +1 tick per 25 skill points
```

## NPC Poison on Hit

NPCs can inflict poison with `poison_on_hit: Option<ActivePoison>` in their definition:

```rust
// data/npcs.rs — Giant Spider
poison_on_hit: Some(ActivePoison {
    name: "Spider Venom".to_string(),
    damage_per_tick: 3,
    remaining_ticks: 5,
    stat: None,
    stat_amount: 0,
})
```

This fires every time the NPC lands a successful hit on the player. The poison is applied to `player.active_poisons` and ticks down each regen interval.

## Poison Ticking

**During combat**: poison is applied to the opponent once per combat tick.

**Out of combat**: poison ticks down once per regen interval (every 5 world ticks ≈ 15 seconds) via `apply_world_effects()`. Messages are printed to the game log.

When all ticks are spent: `"The [name] has worn off."`

## Clearing Poison

`use antidote` clears all active poisons from the player.

## ActivePoison Struct

```rust
pub struct ActivePoison {
    pub name: String,
    pub damage_per_tick: u32,
    pub remaining_ticks: u32,
    pub stat: Option<String>,
    pub stat_amount: i32,
}
```

Defined in `src/character.rs`. Imported by `src/npc.rs` and `src/combat.rs`.
