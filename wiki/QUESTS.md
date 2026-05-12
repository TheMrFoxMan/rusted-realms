# Quest System — Developer Reference

## Overview

Quests are tracked in a `QuestLog` on the `Character` struct and serialized with the save file.
Each quest has one or more objectives that advance automatically when the player
takes relevant in-game actions (killing an NPC, talking to an NPC, entering a room).
When all objectives are complete the quest auto-completes and the player earns Quest
Points (QP), a currency reserved for future use.

---

## File Locations

| File | Purpose |
|------|---------|
| `src/quest.rs` | Core structs (`Quest`, `QuestObjective`, `ObjectiveKind`, `QuestStatus`) + `QuestLog` with all runtime logic |
| `src/data/quests.rs` | Quest definitions (constructors) + grant-trigger lookup tables (`npc_talk_grant`, `room_enter_grant`) |
| `src/character.rs` | `Character` struct — holds `quest_log: QuestLog` |
| `src/world.rs` | Calls `character.quest_log.*` methods after talk / kill / move |

---

## Data Structures

### `Quest`
```rust
pub struct Quest {
    pub id: String,                      // unique codename, e.g. "first_blood"
    pub title: String,                   // display name
    pub description: String,             // flavour shown on grant and in quest log
    pub objectives: Vec<QuestObjective>, // all must complete to finish the quest
    pub status: QuestStatus,             // Active | Completed
    pub quest_points_reward: u32,        // QP awarded on completion
}
```

### `QuestObjective`
```rust
pub struct QuestObjective {
    pub description: String,   // short label, e.g. "Defeat the Training Dummy"
    pub kind: ObjectiveKind,
}
```

### `ObjectiveKind`
```rust
pub enum ObjectiveKind {
    TalkToNpc  { npc_id: String, done: bool },
    KillNpc    { npc_id: String, count: u32, current: u32 },
    EnterRoom  { room_id: String, done: bool },
}
```

---

## Adding a New Quest

### Step 1 — Define the quest in `src/data/quests.rs`

```rust
pub fn my_new_quest() -> Quest {
    Quest {
        id: "my_new_quest".to_string(),
        title: "A New Beginning".to_string(),
        description: "Something has happened. Find out what.".to_string(),
        objectives: vec![
            QuestObjective {
                description: "Talk to the Wounded Traveler".to_string(),
                kind: ObjectiveKind::TalkToNpc {
                    npc_id: "traveler".to_string(),
                    done: false,
                },
            },
            QuestObjective {
                description: "Kill 3 Goblins".to_string(),
                kind: ObjectiveKind::KillNpc {
                    npc_id: "goblin".to_string(),
                    count: 3,
                    current: 0,
                },
            },
        ],
        status: QuestStatus::Active,
        quest_points_reward: 20,
    }
}
```

**Rules:**
- `id` must be unique across all quests.
- `npc_id` must match the `id` field on the `Npc` struct (not the display name).
- `room_id` must match the room's `id` field in `data/rooms.rs`.
- Multiple objectives are all tracked in parallel; completion fires when **all** are done.

---

### Step 2 — Wire up a grant trigger

Quests are granted by one of three mechanisms. Choose whichever fits the design.

#### A. Talking to an NPC

In `npc_talk_grant()` in `data/quests.rs`:

```rust
pub fn npc_talk_grant(npc_id: &str) -> Option<Quest> {
    match npc_id {
        "aldric"  => Some(first_blood()),
        "barkeep" => Some(darkwood_warning()),
        "traveler" => Some(my_new_quest()),   // ← add your line here
        _ => None,
    }
}
```

The quest is offered every time the player talks to that NPC, but `grant_quest`
silently ignores it if the player already has a quest with that `id`.

#### B. Entering a room

In `room_enter_grant()` in `data/quests.rs`:

```rust
pub fn room_enter_grant(room_id: &str) -> Option<Quest> {
    match room_id {
        "tutorial_hall" => Some(soldiers_welcome()),
        "crypt_entrance" => Some(my_new_quest()),   // ← add your line here
        _ => None,
    }
}
```

This fires every time the player moves into that room. The duplicate-guard in
`grant_quest` prevents re-granting an already active/completed quest.

#### C. Triggered by code (e.g. on quest completion)

Call `character.quest_log.grant_quest(my_new_quest(), tui)` directly from anywhere that
has `&mut Character` and `&mut Tui`. Example: chaining quests after completion
by calling it inside `complete_quest`, or from a special event handler.

---

## How Objectives Advance

All tracking is automatic — no manual wiring per quest. The world already calls:

| Action | Method called | Advances |
|--------|--------------|---------|
| Player kills an NPC | `character.quest_log.on_npc_killed(npc_id, tui)` | `KillNpc` objectives |
| Player talks to an NPC | `character.quest_log.on_npc_talked(npc_id, tui)` | `TalkToNpc` objectives |
| Player enters a room | `character.quest_log.on_room_entered(room_id, tui)` | `EnterRoom` objectives |

Each method iterates all **Active** quests, finds matching objectives, updates
them, then checks if all objectives are complete and calls `complete_quest` if so.

---

## Quest Completion

`complete_quest` is called automatically. It:
1. Sets `quest.status = QuestStatus::Completed`
2. Awards `quest.quest_points_reward` to `quest_log.quest_points`
3. Prints a completion banner to the TUI

Quest Points are stored on the character and serialized with the save. They have
no mechanical use yet — they are reserved for a future vendor or unlock system.

---

## Player Commands

| Command | Effect |
|---------|--------|
| `quests` or `ql` | List all quests (id, title, active/done) |
| `quest <id>` | Show objectives and status for a specific quest |
| `quest status <id>` | Same as above (the `status` prefix is stripped) |

Partial `id` matching is supported: `quest first` will match `first_blood`.

---

## Current Quests

| ID | Title | Trigger | Objectives | QP |
|----|-------|---------|------------|----|
| `soldiers_welcome` | A Soldier's Welcome | Enter `tutorial_hall` | Talk to Aldric | 5 |
| `first_blood` | First Blood | Talk to Aldric | Kill Training Dummy ×1 | 10 |
| `darkwood_warning` | Into the Darkwood | Talk to Barkeep | Enter `forest_path` | 15 |

---

## World Map

See **[MAP.md](MAP.md)** for the full room reference including exits, NPCs, items, and spawns.

---

## Tips & Gotchas

- **NPC ids** are set in `npc.id`, not `npc.name`. Check `data/npcs.rs`.
- The `training_dummy` is special: `accuracy: 0` (never hits), `xp_reward: 0`, `respawn_ticks: 1`. It is registered in `npcs::get("training_dummy")` so the world tick can respawn it.
- `#[serde(default)]` on `Character.quest_log` ensures old save files load without the quest field (it defaults to an empty `QuestLog`).
- Quests with multi-step `KillNpc` objectives show inline progress: `Defeat Goblins (1/3)`.
- `grant_quest` is idempotent — safe to call on every NPC talk or room entry.
