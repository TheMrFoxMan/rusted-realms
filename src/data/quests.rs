use crate::quest::{Quest, QuestObjective, QuestStatus, ObjectiveKind};
use crate::data::items;

// ── Quest definitions ─────────────────────────────────────────────────────────

/// Granted automatically when the player enters `tutorial_hall`.
pub fn soldiers_welcome() -> Quest {
    Quest {
        id: "soldiers_welcome".to_string(),
        title: "A Soldier's Welcome".to_string(),
        description: "Sergeant Aldric runs this training hall. Speak with him to begin your assessment.".to_string(),
        objectives: vec![
            QuestObjective {
                description: "Talk to Sergeant Aldric".to_string(),
                kind: ObjectiveKind::TalkToNpc { npc_id: "aldric".to_string(), done: false },
            },
        ],
        status: QuestStatus::Active,
        quest_points_reward: 5,
        xp_reward: 25,
        gold_reward: 0,
        item_rewards: vec![],
    }
}

/// Granted by Sergeant Aldric when the player talks to him.
pub fn first_blood() -> Quest {
    Quest {
        id: "first_blood".to_string(),
        title: "First Blood".to_string(),
        description: "Head to the Training Yard and defeat the training dummy to prove your combat readiness.".to_string(),
        objectives: vec![
            QuestObjective {
                description: "Defeat the Training Dummy".to_string(),
                kind: ObjectiveKind::KillNpc { npc_id: "training_dummy".to_string(), count: 1, current: 0 },
            },
        ],
        status: QuestStatus::Active,
        quest_points_reward: 10,
        xp_reward: 50,
        gold_reward: 10,
        item_rewards: vec![items::health_potion()],
    }
}

/// Granted by the Barkeep when the player first talks to him.
pub fn darkwood_warning() -> Quest {
    Quest {
        id: "darkwood_warning".to_string(),
        title: "Into the Darkwood".to_string(),
        description: "The barkeep says something foul is stirring in the forest south of the gate. Investigate by venturing into the Darkwood Forest Path.".to_string(),
        objectives: vec![
            QuestObjective {
                description: "Enter the Darkwood Forest Path".to_string(),
                kind: ObjectiveKind::EnterRoom { room_id: "forest_path".to_string(), done: false },
            },
        ],
        status: QuestStatus::Active,
        quest_points_reward: 15,
        xp_reward: 75,
        gold_reward: 15,
        item_rewards: vec![],
    }
}

// ── Grant lookup ──────────────────────────────────────────────────────────────

/// Returns a Quest to grant when the player talks to the named NPC, if any.
pub fn npc_talk_grant(npc_id: &str) -> Option<Quest> {
    match npc_id {
        "aldric"  => Some(first_blood()),
        "barkeep" => Some(darkwood_warning()),
        _ => None,
    }
}

/// Returns a Quest to grant when the player enters the named room, if any.
pub fn room_enter_grant(room_id: &str) -> Option<Quest> {
    match room_id {
        "tutorial_hall" => Some(soldiers_welcome()),
        _ => None,
    }
}
