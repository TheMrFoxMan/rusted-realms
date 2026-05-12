use serde::{Deserialize, Serialize};
use crate::tui::Tui;
use crate::item::Item;
use colored::Colorize;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum QuestStatus {
    Active,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ObjectiveKind {
    TalkToNpc  { npc_id: String, done: bool },
    KillNpc    { npc_id: String, count: u32, current: u32 },
    EnterRoom  { room_id: String, done: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestObjective {
    /// Short label shown in the quest log.
    pub description: String,
    pub kind: ObjectiveKind,
}

impl QuestObjective {
    pub fn is_complete(&self) -> bool {
        match &self.kind {
            ObjectiveKind::TalkToNpc { done, .. }            => *done,
            ObjectiveKind::KillNpc   { count, current, .. } => *current >= *count,
            ObjectiveKind::EnterRoom { done, .. }            => *done,
        }
    }

    /// Display string with inline progress where applicable.
    pub fn display(&self) -> String {
        match &self.kind {
            ObjectiveKind::KillNpc { count, current, .. } =>
                format!("{} ({}/{})", self.description, current, count),
            _ => self.description.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quest {
    pub id: String,
    pub title: String,
    pub description: String,
    pub objectives: Vec<QuestObjective>,
    pub status: QuestStatus,
    pub quest_points_reward: u32,
    /// XP awarded on completion. 0 = no XP reward.
    #[serde(default)]
    pub xp_reward: u32,
    /// Gold awarded on completion. 0 = no gold reward.
    #[serde(default)]
    pub gold_reward: u32,
    /// Items added to player inventory on completion.
    #[serde(default)]
    pub item_rewards: Vec<Item>,
}

impl Quest {
    pub fn all_objectives_done(&self) -> bool {
        self.objectives.iter().all(|o| o.is_complete())
    }

    /// Returns the first incomplete objective, if any.
    pub fn next_objective(&self) -> Option<&QuestObjective> {
        self.objectives.iter().find(|o| !o.is_complete())
    }
}

/// Reward data returned from `complete_quest` so callers can apply XP/gold/items
/// to the Character without creating a circular dependency.
#[derive(Debug)]
pub struct QuestReward {
    pub xp: u32,
    pub gold: u32,
    pub items: Vec<Item>,
}

// ── Quest Log ─────────────────────────────────────────────────────────────────

/// Tracks all of the player's quests and quest points.
/// Holds the runtime logic for granting, advancing, and completing quests.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuestLog {
    pub quests: Vec<Quest>,
    pub quest_points: u32,
}

impl QuestLog {
    pub fn has_quest(&self, id: &str) -> bool {
        self.quests.iter().any(|q| q.id == id)
    }

    /// Grant a quest if the player doesn't already have it.
    pub fn grant_quest(&mut self, quest: Quest, tui: &mut Tui) {
        if self.has_quest(&quest.id) {
            return;
        }
        tui.println(&format!("\n  {} New Quest: {}",
            "!".yellow().bold(), quest.title.white().bold()));
        tui.println(&format!("  {}", quest.description.dimmed()));
        if let Some(obj) = quest.next_objective() {
            tui.println(&format!("  Next: {}", obj.display().cyan()));
        }
        self.quests.push(quest);
    }

    /// List all quests in the log.
    pub fn list_quests(&self, tui: &mut Tui) {
        if self.quests.is_empty() {
            tui.println("  You have no quests. Talk to NPCs to find work.");
            return;
        }
        tui.println("\n── Quest Log ────────────────────────────────");
        tui.println(&format!("  Quest Points: {}", self.quest_points.to_string().yellow()));
        tui.println("");
        for q in &self.quests {
            let status = match q.status {
                QuestStatus::Active    => "[ACTIVE]".yellow().to_string(),
                QuestStatus::Completed => "[DONE]  ".green().to_string(),
            };
            tui.println(&format!("  {} {}  ({})", status, q.title.white(), q.id.dimmed()));
        }
        tui.println("");
        tui.println("  Type 'quest <id>' for details.");
        tui.println("─────────────────────────────────────────────");
    }

    /// Show detailed status for a single quest by id or partial title match.
    pub fn show_quest(&self, query: &str, tui: &mut Tui) {
        let found = self.quests.iter().find(|q|
            q.id == query
            || q.id.contains(query)
            || q.title.to_lowercase().contains(query));
        match found {
            None => tui.println(&format!("  No quest matching '{}'.", query)),
            Some(q) => {
                let status = match q.status {
                    QuestStatus::Active    => "Active".yellow().to_string(),
                    QuestStatus::Completed => "Complete".green().to_string(),
                };
                tui.println(&format!("\n── {} ── [{}]", q.title.white().bold(), status));
                tui.println(&format!("  {}", q.description.dimmed()));
                tui.println("");
                for obj in &q.objectives {
                    let marker = if obj.is_complete() {
                        "[x]".green().to_string()
                    } else {
                        "[ ]".dimmed().to_string()
                    };
                    tui.println(&format!("  {} {}", marker, obj.display()));
                }
                // Show rewards
                let has_rewards = q.xp_reward > 0 || q.gold_reward > 0 || !q.item_rewards.is_empty();
                if has_rewards || q.quest_points_reward > 0 {
                    let mut parts = Vec::new();
                    if q.xp_reward > 0   { parts.push(format!("{} XP", q.xp_reward)); }
                    if q.gold_reward > 0 { parts.push(format!("{} gold", q.gold_reward)); }
                    for item in &q.item_rewards { parts.push(format!("[{}]", item.name)); }
                    if q.quest_points_reward > 0 {
                        parts.push(format!("{} Quest Points", q.quest_points_reward));
                    }
                    tui.println(&format!("\n  Rewards: {}", parts.join("  ").yellow()));
                }
                tui.println("─────────────────────────────────────────────");
            }
        }
    }

    /// Called after an NPC is killed — advances kill objectives and checks completion.
    /// Returns rewards to apply to Character (XP, gold, items).
    pub fn on_npc_killed(&mut self, npc_id: &str, tui: &mut Tui) -> Vec<QuestReward> {
        let mut completed_ids: Vec<String> = Vec::new();
        for quest in self.quests.iter_mut().filter(|q| q.status == QuestStatus::Active) {
            for obj in quest.objectives.iter_mut() {
                if let ObjectiveKind::KillNpc { npc_id: ref target, count, ref mut current } = obj.kind {
                    if target.as_str() == npc_id && *current < count {
                        *current += 1;
                        tui.println(&format!("  [Quest: {}]  {} ({}/{})",
                            quest.title.yellow(), obj.description, current, count));
                    }
                }
            }
            if quest.all_objectives_done() {
                completed_ids.push(quest.id.clone());
            }
        }
        let mut rewards = Vec::new();
        for id in completed_ids {
            rewards.push(self.complete_quest(&id, tui));
        }
        rewards
    }

    /// Called after talking to an NPC — advances talk objectives and checks completion.
    /// Returns rewards to apply to Character.
    pub fn on_npc_talked(&mut self, npc_id: &str, tui: &mut Tui) -> Vec<QuestReward> {
        let mut completed_ids: Vec<String> = Vec::new();
        for quest in self.quests.iter_mut().filter(|q| q.status == QuestStatus::Active) {
            for obj in quest.objectives.iter_mut() {
                if let ObjectiveKind::TalkToNpc { npc_id: ref target, ref mut done } = obj.kind {
                    if target.as_str() == npc_id && !*done {
                        *done = true;
                        tui.println(&format!("  [Quest: {}]  {} — complete!",
                            quest.title.yellow(), obj.description.green()));
                    }
                }
            }
            if quest.all_objectives_done() {
                completed_ids.push(quest.id.clone());
            }
        }
        let mut rewards = Vec::new();
        for id in completed_ids {
            rewards.push(self.complete_quest(&id, tui));
        }
        rewards
    }

    /// Called when the player enters a room — advances room-enter objectives.
    /// Returns rewards to apply to Character.
    pub fn on_room_entered(&mut self, room_id: &str, tui: &mut Tui) -> Vec<QuestReward> {
        let mut completed_ids: Vec<String> = Vec::new();
        for quest in self.quests.iter_mut().filter(|q| q.status == QuestStatus::Active) {
            for obj in quest.objectives.iter_mut() {
                if let ObjectiveKind::EnterRoom { room_id: ref target, ref mut done } = obj.kind {
                    if target.as_str() == room_id && !*done {
                        *done = true;
                        tui.println(&format!("  [Quest: {}]  {} — complete!",
                            quest.title.yellow(), obj.description.green()));
                    }
                }
            }
            if quest.all_objectives_done() {
                completed_ids.push(quest.id.clone());
            }
        }
        let mut rewards = Vec::new();
        for id in completed_ids {
            rewards.push(self.complete_quest(&id, tui));
        }
        rewards
    }

    fn complete_quest(&mut self, id: &str, tui: &mut Tui) -> QuestReward {
        if let Some(quest) = self.quests.iter_mut().find(|q| q.id == id) {
            quest.status = QuestStatus::Completed;
            let points = quest.quest_points_reward;
            let title  = quest.title.clone();
            let xp     = quest.xp_reward;
            let gold   = quest.gold_reward;
            let items  = quest.item_rewards.clone();
            self.quest_points += points;
            tui.println(&format!("\n  {} Quest Complete: {}",
                "★".yellow().bold(), title.white().bold()));
            if points > 0 {
                tui.println(&format!("  +{} Quest Points  (Total: {})",
                    points.to_string().yellow(),
                    self.quest_points.to_string().yellow()));
            }
            QuestReward { xp, gold, items }
        } else {
            QuestReward { xp: 0, gold: 0, items: vec![] }
        }
    }
}
