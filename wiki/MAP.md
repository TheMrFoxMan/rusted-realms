# World Map Reference

Update this file whenever a room is added, removed, or reconnected.

---

## Overview Map

```
                          [Training Yard]
                                |
                           (N) | (S)
                                |
                        [Tutorial Hall]
                                |
                           (E) | (W)
                                |
[Grimtooth's Forge] --W-- [Market District] --S-- [Town Square] --E-- [Rusted Flagon Tavern]
                                                       |
                                                  (S) | (N)
                                                       |
                                               [South Gate]
                                                       |
                                                  (S) | (N)
                                                       |
                                              [Darkwood Forest Path]
                                                       |
                                                  (S) | (N)
                                                       |
                                              [Forest Clearing]
```

**Direction key:** N = north, S = south, E = east, W = west

---

## Room Reference

Rooms are listed in rough order from start to endgame. Add new rooms to the section that best fits their location in the world, or create a new section.

---

### Tutorial Area

---

#### `tutorial_hall` — Iron Company Training Hall

> A high-ceilinged hall with worn practice dummies in the corners and racks of training weapons along the walls.

| | |
|-|-|
| **Exits** | N → `training_yard` · E → `town_square` |
| **NPCs** | Sergeant Aldric (friendly, quest-giver) |
| **Items** | Notice Board (examine to read tutorial instructions) |
| **Spawns** | — |
| **Sanctuary** | Starting respawn for new characters only |
| **Quests granted** | *A Soldier's Welcome* (on room entry) |

---

#### `training_yard` — Training Yard

> An open courtyard used for combat drills. A thick-padded training dummy stands in the center.

| | |
|-|-|
| **Exits** | S → `tutorial_hall` |
| **NPCs** | Training Dummy (hostile, spawned) |
| **Items** | Training Sign |
| **Spawns** | `training_dummy` |
| **Notes** | Training dummy has `accuracy: 0` (never hits), `xp_reward: 0`, `respawn_ticks: 1` |

---

### Ironhaven

---

#### `town_square` — Ironhaven Town Square

> The weathered cobblestones of Ironhaven's central square stretch before you.

| | |
|-|-|
| **Exits** | N → `market` · S → `south_gate` · E → `tavern` · W → `tutorial_hall` |
| **NPCs** | Town Guard (neutral) |
| **Items** | — |
| **Spawns** | — |
| **Sanctuary** | Becomes player respawn point on first visit |

---

#### `market` — Ironhaven Market District

> Stalls crowd together selling everything from dried fish to questionable alchemical supplies.

| | |
|-|-|
| **Exits** | S → `town_square` · W → `blacksmith` |
| **NPCs** | Merchant (friendly), Pickpocket (hostile) |
| **Items** | Torch |
| **Spawns** | — |

---

#### `blacksmith` — Grimtooth's Forge

> Heat radiates from a roaring forge. Weapons and armor hang along every wall.

| | |
|-|-|
| **Exits** | E → `market` |
| **NPCs** | Grimtooth (friendly, shopkeeper) |
| **Items** | — |
| **Spawns** | — |
| **Shop** | `grimtooth list` / `grimtooth buy <item>` |

---

#### `tavern` — The Rusted Flagon Tavern

> Low beams hang heavy with smoke above a taproom filled with rough-hewn tables.

| | |
|-|-|
| **Exits** | W → `town_square` |
| **NPCs** | Barkeep (friendly, quest-giver, shopkeeper) |
| **Items** | Health Potion |
| **Spawns** | — |
| **Shop** | `barkeep list` / `barkeep buy <item>` |
| **Quests granted** | *Into the Darkwood* (on talk to Barkeep) |

---

#### `south_gate` — South Gate of Ironhaven

> Massive iron-banded gates stand open, groaning slightly in the wind.

| | |
|-|-|
| **Exits** | N → `town_square` · S → `forest_path` |
| **NPCs** | Wounded Traveler (friendly) |
| **Items** | — |
| **Spawns** | — |

---

### The Darkwood

---

#### `forest_path` — Darkwood Forest Path

> Twisted trees press close on either side of the narrow path.

| | |
|-|-|
| **Exits** | N → `south_gate` · S → `forest_clearing` |
| **NPCs** | — |
| **Items** | — |
| **Spawns** | `goblin` |
| **Quests** | Completes *Into the Darkwood* objective on entry |

---

#### `forest_clearing` — Forest Clearing

> A break in the canopy lets pale moonlight fall on a circular clearing. Bones of past travelers litter the edges.

| | |
|-|-|
| **Exits** | N → `forest_path` |
| **NPCs** | — |
| **Items** | Old Coin |
| **Spawns** | `goblin`, `wolf` |

---

## Spawnable Creatures Quick Reference

| ID | Name | Level | HP | Respawn | Location(s) |
|----|------|-------|----|---------|-------------|
| `training_dummy` | Training Dummy | 0 | 10 | 1 tick | `training_yard` |
| `goblin` | Goblin | 1 | 7 | 30 ticks | `forest_path`, `forest_clearing` |
| `wolf` | Forest Wolf | 2 | 10 | 45 ticks | `forest_clearing` |
| `bandit` | Bandit | 2 | 12 | 60 ticks | *(not placed yet)* |
| `skeleton` | Skeleton | 3 | 10 | 90 ticks | *(not placed yet)* |
| `giant_spider` | Giant Spider | 3 | 20 | 40 ticks | *(not placed yet)* |
| `troll` | Cave Troll | 5 | 30 | 300 ticks | *(not placed yet)* |

To place a spawnable in a room, add its ID to the room's `spawn_ids` vec in `src/data/rooms.rs`.

---

## Adding a New Room — Checklist

1. Add the `Room` entry to `build()` in `src/data/rooms.rs`
2. Add a matching return exit in every adjacent room
3. If the room triggers a quest, add it to `room_enter_grant()` in `src/data/quests.rs`
4. If the room is a sanctuary, add it to the sanctuary check in `world.rs → move_player()`
5. Add the room to this file (MAP.md) in the appropriate section
6. Update the Overview Map ASCII art above
