# Races

## Overview

Each race provides stat bonuses and a unique racial maneuver granted at character creation. The racial maneuver starts with a skill level of 15 and trains on use.

## Race Table

| Race | STR | DEX | INT | CON | CHA | WIS | Racial Maneuver | Effect |
|------|-----|-----|-----|-----|-----|-----|-----------------|--------|
| Human | +1 | +1 | +1 | +1 | +1 | +1 | Resilience | Absorb 10 damage |
| Dwarf | +2 | -1 | 0 | +3 | 0 | +1 | Stone Skin | +4 defense for 15 ticks |
| Elf | 0 | +2 | +1 | -1 | +1 | +2 | Keen Eye | +15 accuracy for 12 ticks |
| Orc | +3 | -1 | -1 | +2 | -1 | 0 | Bloodlust | +4 damage for 10 ticks |
| Halfling | 0 | +3 | 0 | 0 | +2 | 0 | Lucky | +20 evasion for 10 ticks |
| Draco | +2 | 0 | +2 | +1 | 0 | +1 | Fire Breath | 8–16 fire damage (INT scaling) |

## Racial Maneuver Details

### Resilience (Human)
- **Effect**: `Absorb { amount: 10 }` — absorbs the next 10 incoming damage
- **MP cost**: 6 | **Cooldown**: 15 ticks
- **Scales with**: Resilience skill (higher skill = higher absorb amount)

### Stone Skin (Dwarf)
- **Effect**: `Buff { stat: "defense", amount: 4, duration: 15 }` — flat defense buff
- **MP cost**: 5 | **Cooldown**: 12 ticks

### Keen Eye (Elf)
- **Effect**: `Buff { stat: "accuracy", amount: 15, duration: 12 }` — accuracy buff
- **MP cost**: 5 | **Cooldown**: 12 ticks

### Bloodlust (Orc)
- **Effect**: `Buff { stat: "damage", amount: 4, duration: 10 }` — flat damage bonus per hit
- **MP cost**: 4 | **Cooldown**: 12 ticks

### Lucky (Halfling)
- **Effect**: `Buff { stat: "evasion", amount: 20, duration: 10 }` — evasion spike
- **MP cost**: 5 | **Cooldown**: 12 ticks

### Fire Breath (Draco)
- **Effect**: `Damage { min: 8, max: 16 }` — direct fire damage (INT scaling)
- **MP cost**: 8 | **Cooldown**: 12 ticks
- Can be used to open combat from the overworld: `fire breath <target>`

## Race Data

Defined in `src/data/races.rs`. The `Race` struct fields:

```rust
pub struct Race {
    pub name: String,
    pub description: String,
    pub bonuses: RaceBonus,
    pub racial_skill_name: String,   // e.g. "Fire Breath"
    pub racial_maneuver_id: String,  // key for maneuver lookup
}
```

## Adding a New Race

1. Add a constructor in `src/data/races.rs` following the existing pattern.
2. Add the corresponding racial maneuver in `src/data/maneuvers.rs` and register it in `racial_maneuver_for()`.
3. Add the race to the `all()` list in `races.rs`.
4. Update this document.
