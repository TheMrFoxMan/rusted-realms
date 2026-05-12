# Quests

## Overview

Quests are automatically granted via NPC dialogue or room entry. They track objectives and award XP, gold, and items on completion.

## Quest Struct

```rust
pub struct Quest {
    pub id: String,
    pub title: String,
    pub description: String,
    pub objectives: Vec<QuestObjective>,
    pub status: QuestStatus,
    pub quest_points_reward: u32,
    pub xp_reward: u32,
    pub gold_reward: u32,
    pub item_rewards: Vec<Item>,
}
```

## Objective Kinds

| Kind | Trigger |
|------|---------|
| `TalkToNpc { npc_id, done }` | Completed when the player talks to `npc_id` |
| `KillNpc { npc_id, count, current }` | Completed after killing `count` of `npc_id` |
| `EnterRoom { room_id, done }` | Completed when the player enters `room_id` |

## Quest Grant Triggers

| Function | Called When |
|----------|-------------|
| `room_enter_grant(room_id)` | Player enters a room |
| `npc_talk_grant(npc_id)` | Player talks to an NPC |

These return `Option<Quest>` and are called from `world.rs`.

## Reward Application

Quest event methods (`on_npc_killed`, `on_npc_talked`, `on_room_entered`) return `Vec<QuestReward>`. `world.rs` applies them via `apply_quest_rewards()`:

```rust
pub struct QuestReward {
    pub xp: u32,
    pub gold: u32,
    pub items: Vec<Item>,
}
```

This avoids a circular dependency between `quest.rs` and `character.rs`.

## Current Quests

| ID | Title | Grant Trigger | Rewards |
|----|-------|---------------|---------|
| `soldiers_welcome` | A Soldier's Welcome | Enter `tutorial_hall` | 25 XP |
| `first_blood` | First Blood | Talk to Aldric | 50 XP, 10 gold, Health Potion |
| `darkwood_warning` | Into the Darkwood | Talk to Barkeep | 75 XP, 15 gold |

## Commands

| Command | Description |
|---------|-------------|
| `quests` / `ql` | List all quests with status |
| `quest <id>` | Show quest details, objectives, and pending rewards |

## Adding a New Quest

1. Add a constructor in `src/data/quests.rs`.
2. Register it in `npc_talk_grant()` or `room_enter_grant()` as appropriate.
3. Add the quest ID to this document.
