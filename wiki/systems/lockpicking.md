# Lockpicking & Knock

## Overview

Locked exits can be opened with either the `lockpick` command (Rogue Lockpicking skill) or the `knock` command (Wizard spell). Both scale probabilistically with the respective skill vs. the door's `lock_difficulty`.

## Lock Difficulty Scale

| Value | Tier | Notes |
|-------|------|-------|
| 0 | No lock | Door is unlocked; commands return "That door isn't locked." |
| 25 | Easy | New Rogue (skill 15) has a ~40% success chance |
| 50 | Medium | Journeyman lockpicker (skill 50) has ~50% |
| 75 | Hard | Expert (skill 75) needed for reliable success |
| 100 | Impossible | Cannot be picked or knocked; key required |

## Lockpicking (Rogue)

**Command**: `lockpick <direction>` or `lp <direction>`

Success chance formula:
```
chance = clamp(skill - difficulty + 50, 5, 95)
```

- Skill 15, difficulty 25 → 40% chance
- Skill 50, difficulty 50 → 50% chance
- Skill 100, difficulty 50 → 100% clamped to 95%

The Lockpicking skill trains on every attempt (10% auto-train). Rogues start with Lockpicking: 15.

## Knock (Wizard)

**Command**: `knock <direction>`

The Wizard must know the `Knock` spell (granted at character creation). It costs MP and has a cooldown.

Success chance formula:
```
chance = clamp(50 + skill/2 + int_bonus*3 - difficulty, 5, 95)
```

The Knock spell skill trains on every attempt.

## Exit Definition

Locked exits are defined in `src/data/rooms.rs`:

```rust
Exit {
    direction: "north".to_string(),
    destination_id: "dungeon".to_string(),
    locked: true,
    key_name: Some("Iron Key".to_string()),
    lock_difficulty: 50,
}
```

`lock_difficulty` defaults to 0 (`#[serde(default)]`) for old save compatibility.

## Implementation

- `World::try_lockpick()` — `src/world.rs`
- `World::try_knock()` — `src/world.rs`
- Commands added in `src/main.rs`
