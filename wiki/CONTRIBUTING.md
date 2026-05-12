# Rusted Realms — Contribution Guide

This guide explains how and where to add new content to Rusted Realms. Most additions only require editing files in `src/data/` without touching core game logic.

**See also:**
- [QUESTS.md](QUESTS.md) — Quest system: adding quests, objectives, and triggers
- [MAP.md](MAP.md) — World map: all room IDs, connections, NPCs, and items
- [systems/skills.md](systems/skills.md) — Skills system, formulas, class starting skills
- [systems/poison.md](systems/poison.md) — Poison items, effect string format, NPC poison_on_hit
- [systems/races.md](systems/races.md) — All races including Draco, racial maneuvers
- [systems/quests.md](systems/quests.md) — Quest struct fields, reward configuration
- [systems/lockpicking.md](systems/lockpicking.md) — Lock difficulty, Lockpicking vs Knock

---

## Table of Contents

1. [Adding a New Class](#adding-a-new-class)
2. [Adding Starting Gear / Kits](#adding-starting-gear--kits)
3. [Adding New Items](#adding-new-items)
4. [Adding New Spells](#adding-new-spells)
5. [Adding New Maneuvers](#adding-new-maneuvers)
6. [Adding New Creatures / NPCs](#adding-new-creatures--npcs)
7. [Adding New Rooms](#adding-new-rooms)
8. [Adding Quests](#adding-quests)
9. [Key File Map](#key-file-map)

---

## Adding a New Class

### 1. Define the class in `src/data/classes.rs`

Add a new `Class` entry to the `all()` function:

```rust
Class {
    name: "Sorcerer".to_string(),
    description: "Born of wild magic. Powerful but unpredictable.".to_string(),
    primary_stat: "Charisma".to_string(),
    hp_per_level: 11,
    starting_items: vec![],  // Kit handled interactively
},
```

### 2. Add starting spells in `src/data/spells.rs`

Update `starting_spells_for()` to return guaranteed spells:

```rust
"Sorcerer" => vec![surge_bolt()],
```

Add level-up spells in `levelup_spells_for()`:

```rust
"Sorcerer" => match level {
    2 => vec![wild_surge()],
    _ => vec![],
},
```

### 3. Add starting maneuvers in `src/data/maneuvers.rs`

Update `starting_maneuvers_for()` and `levelup_maneuvers_for()` similarly.

### 4. Add kit selection in `src/character.rs` → `create_character()`

Inside the big `match class.name.as_str()` block, add a new arm:

```rust
"Sorcerer" => {
    // weapon kit selection, spell choices, etc.
}
```

---

## Adding Starting Gear / Kits

Starting gear is handled inside `create_character()` in `src/character.rs`. Within the class-specific match arm, push items to `kit_items`, spells to `kit_spells`, and maneuvers to `kit_maneuvers`. These are merged with the guaranteed starting items (health potion, mana potion, 12 gold) at creation.

All items must exist as functions in `src/data/items.rs` (see below).

---

## Adding New Items

### 1. Write the item function in `src/data/items.rs`

```rust
pub fn silver_dagger() -> Item {
    Item::new(
        "Silver Dagger",
        "A blade forged in moonlight. Effective against undead.",
        4, 50,
        ItemKind::Weapon { damage_min: 3, damage_max: 8, speed: 1, weapon_type: WeaponType::MeleeLight },
        Some(EquipSlot::MainHand),
    )
}
```

#### Item kinds:
| Kind | Fields | Notes |
|------|--------|-------|
| `Weapon` | `damage_min`, `damage_max`, `speed`, `weapon_type` | `speed` = attack timer (lower = faster) |
| `Armor`  | `defense`, `dodge_penalty`, `tier` | `dodge_penalty > 0` makes wearer easier to hit; `tier: ArmorTier` is required — use `Light`, `Medium`, `Heavy`, or `Robe`. Affects armor skill training and dodge penalty reduction. |
| `Consumable` | `effect: String` | See effect strings below |
| `QuestItem` | — | Not usable, just held |
| `Misc` | — | General-purpose (signs, lore items, etc.) |

#### Consumable effect strings:
- `"heal:N"` — restore N HP
- `"mana:N"` — restore N MP
- `"flee"` — escape combat
- `"cure:poison"` — cure poison
- `"poison:dmg:dur"` — coat weapon (dmg/tick for dur ticks)
- `"poison:dmg:dur:stat:amount"` — coat weapon with stat debuff (e.g. `"poison:2:8:evasion:-10"`)

See [systems/poison.md](systems/poison.md) for full details.

#### Weapon types (`WeaponType`):
| Type | Scaling | Notes |
|------|---------|-------|
| `MeleeHeavy` | STR | Swords, axes, maces |
| `MeleeLight` | max(STR, DEX) | Daggers, short swords |
| `Staff` | INT | High damage, slow speed |
| `Wand` | INT | Fast speed, lower damage |

#### Equipment slots (`EquipSlot`):
`MainHand`, `Offhand`, `Body`, `Head`, `Hands`, `Feet`, `Ring`, `Neck`

### 2. Reference the item in kit selection or world data

Use `items::silver_dagger()` to add it to a kit, place it in a room's `items: vec![...]`, or add it to an NPC's `item_drops`.

---

## Adding New Spells

### 1. Write the spell function in `src/data/spells.rs`

```rust
pub fn lightning_storm() -> Spell {
    Spell::new(
        "Lightning Storm",
        "A cascading storm of lightning strikes.",
        18, 14,
        SpellEffect::Damage { min: 18, max: 30 },
        LearnSource::LevelUp(6),
        true,                  // combat_only
        SpellStat::Intelligence,
    )
}
```

#### `SpellEffect` variants:
| Variant | Fields | Description |
|---------|--------|-------------|
| `Damage` | `min`, `max` | Deals damage scaled by `scaling_stat` |
| `Heal` | `amount` | Restores HP scaled by `scaling_stat` |
| `Buff` | `stat`, `amount`, `duration_ticks` | Buffs a player stat temporarily |
| `Flee` | — | Guaranteed escape from combat |
| `Stun` | `duration_ticks` | Skips N of the enemy's attacks |
| `Debuff` | `stat`, `amount`, `duration_ticks` | Reduces enemy stat for N attacks |
| `Absorb` | `amount` | Absorbs next `amount + level_bonus` damage |

#### `LearnSource` variants:
| Source | Args | Notes |
|--------|------|-------|
| `Starting` | — | Given at character creation |
| `LevelUp(N)` | level | Auto-learned at level N |
| `Teacher(id)` | NPC id | Taught by an NPC |
| `Spellbook(name)` | item name | Learned from a held item |

#### `SpellStat` variants:
`Intelligence`, `Wisdom`, `Strength`, `Dexterity`

### 2. Register in helpers

- Add to `starting_spells_for()` or `levelup_spells_for()` in `src/data/spells.rs`
- Add to `get_by_name()` so it can be found by name (for spellbooks/shops)
- For character creation choices, add to a pool inside `create_character()` in `src/character.rs`

---

## Adding New Maneuvers

Maneuvers are implemented as `Spell` objects stored in `character.known_maneuvers`. They work identically to spells but are listed separately in the UI.

### 1. Write the maneuver function in `src/data/maneuvers.rs`

```rust
pub fn war_stomp() -> Spell {
    Spell::new(
        "War Stomp",
        "Slam the ground to stagger nearby enemies.",
        9, 8,
        SpellEffect::Stun { duration_ticks: 1 },
        LearnSource::LevelUp(4),
        true,
        SpellStat::Strength,
    )
}
```

### 2. Register in helpers

- Add to `starting_maneuvers_for()` if given at start
- Add to `levelup_maneuvers_for()` with the appropriate level

### 3. Usage in game

- Outside combat: `<maneuver>` triggers it (if `combat_only: false`)
- Outside combat with target: `<maneuver> <target>` starts combat with it as the opener
- Inside combat: type the maneuver name directly (no `cast` prefix needed)

---

## Adding New Creatures / NPCs

### 1. Add a spawnable creature in `src/data/npcs.rs`

Add a match arm to the `get(id: &str)` function **and** call your constructor function there:

```rust
"forest_troll" => Some(forest_troll()),
```

Then write the constructor below the `get` function:

```rust
fn forest_troll() -> Npc {
    Npc {
        id: "forest_troll".to_string(),
        name: "Forest Troll".to_string(),
        description: "A moss-covered troll lurking between the trees.".to_string(),
        dialogue: String::new(),
        disposition: Disposition::Hostile,
        hp: 35, max_hp: 35,
        damage_min: 8, damage_max: 12,
        defense: 4, speed: 3,
        accuracy: 60, evasion: 5,
        xp_reward: 150, gold_drop: (20, 50),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.0,
        roam_chance: 0.1,
        roam_cooldown_remaining: 0,
        respawn_ticks: 200,
        level: 6,
    }
}
```

#### Key NPC fields:
| Field | Type | Notes |
|-------|------|-------|
| `hp` / `max_hp` | `i32` | Hit points |
| `damage_min/max` | `u32` | Attack damage range |
| `defense` | `u32` | Subtracts from incoming damage |
| `speed` | `u32` | Attack timer ticks between attacks (higher = slower) |
| `accuracy` | `u32` | Hit chance base (0–100). Use `0` for a target that never hits (e.g. training dummy). |
| `evasion` | `u32` | Dodge rating subtracted from attacker accuracy |
| `xp_reward` | `u32` | XP granted on kill (use `0` for non-combat NPCs) |
| `gold_drop` | `(u32, u32)` | Min/max gold dropped |
| `item_drops` | `Vec<Item>` | Items dropped on death |
| `flee_chance` | `f32` | 0.0–1.0 chance to flee when near death |
| `roam_chance` | `f32` | 0.0–1.0 chance to move rooms each world tick |
| `roam_cooldown_remaining` | `u32` | Always initialize to `0` |
| `respawn_ticks` | `u32` | World ticks until respawn; `0` = never respawns |
| `level` | `i32` | Shown on examine for relative-strength label |
| `disposition` | `Disposition` | `Hostile`, `Neutral`, or `Friendly` |
| `poison_on_hit` | `Option<ActivePoison>` | Poison applied to player on successful hit; `None` = no poison. See [systems/poison.md](systems/poison.md) |

### 2. Add a named NPC (shopkeeper, quest-giver)

Named NPCs are standalone `pub fn` below `get()`. They are placed in rooms directly by calling the function in the room's `npcs` vec:

```rust
pub fn elder_sage() -> Npc {
    Npc {
        id: "elder_sage".to_string(),
        name: "Elder Sage".to_string(),
        dialogue: "Seek the crypt to the east. What lies within must be contained.".to_string(),
        disposition: Disposition::Friendly,
        // ... other fields ...
        respawn_ticks: 0,  // never respawns — use 0 for named NPCs
        roam_cooldown_remaining: 0,
    }
}
```

Then reference it in `src/data/rooms.rs`:

```rust
npcs: vec![npcs::elder_sage()],
```

---

## Adding New Rooms

### Edit `src/data/rooms.rs`

All rooms are inserted into the `HashMap<String, Room>` in `build()`. Each room uses `Exit` structs for connections, not a map.

```rust
rooms.insert("dark_forest".to_string(), Room {
    id: "dark_forest".to_string(),
    name: "Dark Forest".to_string(),
    description: "Ancient trees block the sky. Something watches from the shadows.".to_string(),
    exits: vec![
        Exit { direction: "north".to_string(), destination_id: "forest_clearing".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        Exit { direction: "south".to_string(), destination_id: "south_gate".to_string(),      locked: false, key_name: None, lock_difficulty: 0 },
    ],
    items: vec![],
    npcs: vec![npcs::elder_sage()],          // named NPCs placed directly
    spawn_ids: vec!["forest_troll".to_string()],  // spawnable creatures by id
});
```

**Don't forget** to add a matching exit in the adjacent room so players can navigate back.

**Locked exits:**
```rust
Exit { direction: "east".to_string(), destination_id: "vault".to_string(),
       locked: true, key_name: Some("Iron Key".to_string()), lock_difficulty: 50 },
```
`lock_difficulty` controls Lockpicking/Knock success odds. See [systems/lockpicking.md](systems/lockpicking.md) for the scale.

**Adding to the map reference:** After adding a room, update [MAP.md](MAP.md) with the new room's entry.

---

## Adding Quests

See **[QUESTS.md](QUESTS.md)** for the full reference. Quick summary:

1. Define a `Quest` constructor in `src/data/quests.rs`
2. Wire a trigger in `npc_talk_grant()` or `room_enter_grant()` — or call `character.grant_quest()` directly from code
3. Objective tracking is automatic: `on_npc_killed`, `on_npc_talked`, and `on_room_entered` are already called by the world
4. Add the quest to the "Current Quests" table in QUESTS.md

---

## Key File Map

| File | Purpose |
|------|---------|
| `src/data/classes.rs` | Class definitions (name, stats, HP/level) |
| `src/data/items.rs` | All item constructors |
| `src/data/spells.rs` | All spell definitions + starting/levelup helpers |
| `src/data/maneuvers.rs` | All maneuver definitions + starting/levelup helpers |
| `src/data/npcs.rs` | Spawnable creatures + named NPCs |
| `src/data/rooms.rs` | Room layout and connections |
| `src/data/shops.rs` | Shop definitions (what NPCs sell) |
| `src/data/quests.rs` | Quest definitions + grant-trigger lookup tables |
| `src/quest.rs` | `Quest`, `QuestObjective`, `ObjectiveKind`, `QuestStatus` structs + `QuestLog` runtime logic |
| `src/spell.rs` | `SpellEffect`, `SpellStat`, `Spell` struct |
| `src/item.rs` | `ItemKind`, `WeaponType`, `EquipSlot`, `Item` struct |
| `src/npc.rs` | `Npc` struct + `Disposition` enum |
| `src/combat.rs` | Combat loop and effect resolution |
| `src/character.rs` | Character struct + `create_character()` + quest methods |
| `src/world.rs` | World state, movement, world tick thread |
| `wiki/MAP.md` | World map reference — update when adding rooms |
| `wiki/QUESTS.md` | Quest system developer reference |
| `wiki/systems/skills.md` | Skills system — formulas, class starting skills, training |
| `wiki/systems/poison.md` | Poison items, effect string format, NPC poison configuration |
| `wiki/systems/races.md` | All races, racial maneuvers, adding new races |
| `wiki/systems/quests.md` | Quest struct fields, reward configuration, current quests |
| `wiki/systems/lockpicking.md` | Lock difficulty scale, Lockpicking vs Knock |
