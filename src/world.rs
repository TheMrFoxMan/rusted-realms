use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;
use colored::Colorize;
use rand::Rng;
use crate::room::Room;
use crate::npc::{Npc, Disposition};
use crate::character::Character;
use crate::item::{ItemKind, WeaponType, Item};
use crate::quest::QuestReward;
use crate::data::npcs;
use crate::data::rooms;
use crate::data::quests as quest_data;
use crate::shop::Shop;
use crate::data::shops;
use crate::combat::{run_combat, FightOutcome};
use crate::tui::Tui;

/// Ticks an NPC must wait after roaming before it can roam again.
/// At the default 3-second tick interval, 10 ticks ≈ 30 seconds.
const NPC_ROAM_COOLDOWN_TICKS: u32 = 10;

pub struct World {
    pub rooms: HashMap<String, Room>,
    pub shops: HashMap<String, Shop>,
    pub tick: u64,
    // (npc_id, home_room_id, ticks_remaining_until_respawn)
    pub dead_npcs: Vec<(String, String, u32)>,
}

pub enum CombatOutcome {
    Alive,
    Died,
}

impl World {
    pub fn new() -> Self {
        let mut shop_map = HashMap::new();
        shop_map.insert("grimtooth".to_string(), shops::grimtooth());
        shop_map.insert("barkeep".to_string(),   shops::barkeep());

        let mut rooms = rooms::build();

        // Populate npcs from each room's spawn_ids on startup
        for room in rooms.values_mut() {
            let spawned: Vec<Npc> = room.spawn_ids.iter()
                .filter_map(|id| npcs::get(id))
                .collect();
            room.npcs.extend(spawned);
        }

        World { rooms, shops: shop_map, tick: 0, dead_npcs: Vec::new() }
    }

    // ── World tick ────────────────────────────────────────────────────────────

    /// Advance the world by one tick. Handles NPC roaming and respawning.
    /// Returns pre-formatted notification strings for the player (entered/left/respawned).
    pub fn world_tick(&mut self, player_room_id: &str) -> Vec<String> {
        self.tick += 1;
        let mut notifications: Vec<String> = Vec::new();

        // ── Respawn step ──────────────────────────────────────────────────────
        let mut still_dead: Vec<(String, String, u32)> = Vec::new();
        for (npc_id, home_room, ticks_left) in self.dead_npcs.drain(..) {
            if ticks_left <= 1 {
                if let Some(npc) = npcs::get(&npc_id) {
                    if let Some(room) = self.rooms.get_mut(&home_room) {
                        let already = room.npcs.iter().filter(|n| n.id == npc_id).count();
                        let original = room.spawn_ids.iter().filter(|id| id.as_str() == npc_id).count();
                        if already < original {
                            if home_room == player_room_id && npc.disposition == Disposition::Hostile {
                                notifications.push(format!(
                                    "  {} has respawned nearby!",
                                    npc.name.red().bold()));
                            }
                            room.npcs.push(npc);
                        } else {
                            still_dead.push((npc_id, home_room, 10));
                        }
                    }
                }
            } else {
                still_dead.push((npc_id, home_room, ticks_left - 1));
            }
        }
        self.dead_npcs = still_dead;

        // ── Roam step (two-pass: collect movers, then apply) ──────────────────
        // Collecting before applying prevents an NPC from moving twice in one tick
        // when its destination room is processed later in the same iteration.
        // Each NPC that moves has its roam_cooldown_remaining set to NPC_ROAM_COOLDOWN_TICKS;
        // NPCs on cooldown have their counter decremented instead of being considered for roaming.
        let mut rng = rand::thread_rng();
        let room_ids: Vec<String> = self.rooms.keys().cloned().collect();
        // (npc, from_room_id, dest_room_id, exit_direction)
        let mut all_movers: Vec<(Npc, String, String, String)> = Vec::new();

        for room_id in &room_ids {
            // Collect unlocked exits as (direction, dest_id) pairs so we can
            // include the direction in roam notifications.
            let exits: Vec<(String, String)> = self.rooms.get(room_id)
                .map(|r| r.exits.iter()
                    .filter(|e| !e.locked)
                    .map(|e| (e.direction.clone(), e.destination_id.clone()))
                    .collect())
                .unwrap_or_default();

            if exits.is_empty() { continue; }

            let npcs_here: Vec<Npc> = self.rooms
                .get_mut(room_id)
                .map(|r| r.npcs.drain(..).collect())
                .unwrap_or_default();

            let mut stay: Vec<Npc> = Vec::new();
            for mut npc in npcs_here {
                if npc.roam_cooldown_remaining > 0 {
                    // Still on cooldown — tick down and stay put.
                    npc.roam_cooldown_remaining -= 1;
                    stay.push(npc);
                } else if npc.roam_chance > 0.0 && rng.gen_range(0.0..1.0_f32) < npc.roam_chance {
                    let (direction, dest_id) = exits[rng.gen_range(0..exits.len())].clone();
                    all_movers.push((npc, room_id.clone(), dest_id, direction));
                } else {
                    stay.push(npc);
                }
            }

            if let Some(room) = self.rooms.get_mut(room_id) {
                room.npcs = stay;
            }
        }

        // Apply all moves and generate player notifications
        for (mut npc, from_id, dest_id, direction) in all_movers {
            if npc.disposition == Disposition::Hostile && npc.roam_chance > 0.0 {
                if from_id == player_room_id {
                    notifications.push(format!(
                        "  {} wanders {}.",
                        npc.name.red(), direction.white()));
                }
                if dest_id == player_room_id {
                    notifications.push(format!(
                        "  {} has entered the area!",
                        npc.name.red().bold()));
                }
            }
            // Start the cooldown so the NPC doesn't immediately wander again.
            npc.roam_cooldown_remaining = NPC_ROAM_COOLDOWN_TICKS;
            if let Some(dest_room) = self.rooms.get_mut(&dest_id) {
                dest_room.npcs.push(npc);
            }
        }

        notifications
    }

    // ── Room description ──────────────────────────────────────────────────────

    pub fn describe_room(&self, room_id: &str, tui: &mut Tui) {
        match self.rooms.get(room_id) {
            Some(room) => room.describe(tui),
            None => tui.println(&format!("You are in a void. (Room '{}' not found)", room_id)),
        }
    }

    // ── Movement ──────────────────────────────────────────────────────────────

    pub fn move_player(&mut self, direction: &str, character: &mut Character, tui: &mut Tui) {
        if let Some(room) = self.rooms.get(&character.current_room_id) {
            if let Some(exit) = room.get_exit(direction) {
                if exit.locked {
                    let key = exit.key_name.as_deref().unwrap_or("a key");
                    tui.println(&format!("The way is locked. You need {}.", key));
                } else {
                    character.current_room_id = exit.destination_id.clone();
                    if character.current_room_id == "town_square" {
                        character.set_sanctuary(&character.current_room_id.clone());
                    }
                    self.describe_room(&character.current_room_id, tui);
                    // Quest: room-enter objectives
                    let room_id = character.current_room_id.clone();
                    let rewards = character.quest_log.on_room_entered(&room_id, tui);
                    apply_quest_rewards(rewards, character, tui);
                    // Quest: grant if entering this room triggers one
                    if let Some(quest) = quest_data::room_enter_grant(&room_id) {
                        character.quest_log.grant_quest(quest, tui);
                    }
                }
            } else {
                tui.println("You can't go that way.");
            }
        }
    }

    // ── Examine ───────────────────────────────────────────────────────────────

    pub fn examine(&self, target: &str, character: &Character, tui: &mut Tui) {
        if target.is_empty() {
            self.describe_room(&character.current_room_id, tui);
            return;
        }
        // Room items
        if let Some(room) = self.rooms.get(&character.current_room_id) {
            if let Some(item) = room.items.iter()
                .find(|i| i.name.to_lowercase().contains(target)) {
                print_item_examine(item, tui);
                return;
            }
            // Room NPCs
            if let Some(npc) = room.get_npc(target) {
                print_npc_examine(npc, character, tui);
                return;
            }
        }
        // Inventory items
        if let Some(item) = character.inventory.find_item(target) {
            print_item_examine(item, tui);
            return;
        }
        // Equipped items
        let equipped = [
            &character.equipment.main_hand, &character.equipment.offhand,
            &character.equipment.body,      &character.equipment.head,
            &character.equipment.hands,     &character.equipment.feet,
            &character.equipment.ring,      &character.equipment.neck,
        ];
        for slot in &equipped {
            if let Some(item) = slot {
                if item.name.to_lowercase().contains(target) {
                    print_item_examine(item, tui);
                    return;
                }
            }
        }
        tui.println(&format!("You don't see '{}' here.", target));
    }

    // ── Pick up / Drop ────────────────────────────────────────────────────────

    pub fn pick_up(&mut self, name: &str, character: &mut Character, tui: &mut Tui) {
        if let Some(room) = self.rooms.get_mut(&character.current_room_id) {
            if let Some(pos) = room.items.iter()
                .position(|i| i.name.to_lowercase().contains(name)) {
                let item = room.items.remove(pos);
                character.inventory.add_item(item, tui);
                return;
            }
        }
        tui.println(&format!("You don't see '{}' here.", name));
    }

    pub fn drop_item(&mut self, name: &str, character: &mut Character, tui: &mut Tui) {
        if let Some(item) = character.inventory.remove_item(name) {
            if let Some(room) = self.rooms.get_mut(&character.current_room_id) {
                tui.println(&format!("You drop the {} on the ground.", item.name.cyan()));
                room.items.push(item);
            }
        } else {
            tui.println(&format!("You don't have '{}'.", name));
        }
    }

    // ── Combat ────────────────────────────────────────────────────────────────

    pub fn initiate_combat(
        &mut self,
        target: &str,
        character: &mut Character,
        tui: &mut Tui,
    ) -> CombatOutcome {
        let room_id = character.current_room_id.clone();

        let npc_index = self.rooms.get(&room_id).and_then(|room| {
            room.npcs.iter().position(|n|
                n.name.to_lowercase().contains(target)
                || n.id.to_lowercase().contains(target))
        });

        let Some(idx) = npc_index else {
            tui.println(&format!("There's no '{}' here to fight.", target));
            return CombatOutcome::Alive;
        };

        {
            let npc = &self.rooms[&room_id].npcs[idx];

            if !npc.alive {
                tui.println(&format!("{} is already dead.", npc.name));
                return CombatOutcome::Alive;
            }

            match npc.disposition {
                Disposition::Friendly => {
                    tui.println(&format!(
                        "{} holds up their hands. \"Please, I mean no harm!\"", npc.name));
                    return CombatOutcome::Alive;
                }
                Disposition::Neutral => {
                    tui.println(&format!(
                        "Attack {} ({})? This may have consequences. [y/N]",
                        npc.name.yellow().bold(), "Neutral".dimmed()));
                    let answer = tui.read_line();
                    if answer.trim().to_lowercase() != "y" {
                        tui.println("You think better of it.");
                        return CombatOutcome::Alive;
                    }
                }
                Disposition::Hostile => {}
            }
        }

        let mut npc = self.rooms.get_mut(&room_id).unwrap().npcs.remove(idx);

        match run_combat(character, &mut npc, &mut self.tick, tui, None) {
            FightOutcome::Victory => {
                tui.println(&format!("\n{}", format!("{} defeated!", npc.name).green().bold()));
                if npc.xp_reward > 0 {
                    tui.println(&format!("   Gained {} XP.", npc.xp_reward));
                    character.gain_experience(npc.xp_reward, tui);
                }

                let mut rng = rand::thread_rng();
                if npc.gold_drop.1 > 0 {
                    let gold = rng.gen_range(npc.gold_drop.0..=npc.gold_drop.1);
                    if gold > 0 {
                        tui.println(&format!("   Found {} gold.", gold));
                        character.inventory.gold += gold;
                    }
                }
                for item in &npc.item_drops {
                    tui.println(&format!("   {} dropped: {}", npc.name, item.name.cyan()));
                    character.inventory.items.push(item.clone());
                }

                // Quest kill tracking
                let quest_rewards = character.quest_log.on_npc_killed(&npc.id, tui);
                apply_quest_rewards(quest_rewards, character, tui);

                if npc.respawn_ticks > 0 {
                    if npc.id == "training_dummy" {
                        tui.println("   The dummy shudders... and slowly rights itself.");
                    }
                    self.dead_npcs.push((npc.id.clone(), room_id, npc.respawn_ticks));
                } else {
                    npc.alive = false;
                    self.rooms.get_mut(&room_id).unwrap().npcs.insert(idx, npc);
                }

                CombatOutcome::Alive
            }
            FightOutcome::Defeated => {
                self.rooms.get_mut(&room_id).unwrap().npcs.insert(idx, npc);
                CombatOutcome::Died
            }
            FightOutcome::OpponentFled => {
                self.handle_npc_flee(npc, &room_id, tui);
                CombatOutcome::Alive
            }
            FightOutcome::PlayerFled => {
                self.rooms.get_mut(&room_id).unwrap().npcs.insert(idx, npc);
                CombatOutcome::Alive
            }
        }
    }

    /// Like `initiate_combat` but fires `spell_name` as the opening attack.
    /// Syntax: `cast <spell> at <target>` from the world map.
    pub fn initiate_combat_spell(
        &mut self,
        target: &str,
        spell_name: &str,
        character: &mut Character,
        tui: &mut Tui,
    ) -> CombatOutcome {
        let room_id = character.current_room_id.clone();

        let npc_index = self.rooms.get(&room_id).and_then(|room| {
            room.npcs.iter().position(|n|
                n.name.to_lowercase().contains(target)
                || n.id.to_lowercase().contains(target))
        });

        let Some(idx) = npc_index else {
            tui.println(&format!("There's no '{}' here.", target));
            return CombatOutcome::Alive;
        };

        {
            let npc = &self.rooms[&room_id].npcs[idx];
            if !npc.alive {
                tui.println(&format!("{} is already dead.", npc.name));
                return CombatOutcome::Alive;
            }
            match npc.disposition {
                Disposition::Friendly => {
                    tui.println(&format!(
                        "{} holds up their hands. \"Please, I mean no harm!\"", npc.name));
                    return CombatOutcome::Alive;
                }
                Disposition::Neutral => {
                    tui.println(&format!(
                        "Attack {} ({})? This may have consequences. [y/N]",
                        npc.name.yellow().bold(), "Neutral".dimmed()));
                    let answer = tui.read_line();
                    if answer.trim().to_lowercase() != "y" {
                        tui.println("You think better of it.");
                        return CombatOutcome::Alive;
                    }
                }
                Disposition::Hostile => {}
            }
        }

        let mut npc = self.rooms.get_mut(&room_id).unwrap().npcs.remove(idx);

        match run_combat(character, &mut npc, &mut self.tick, tui, Some(spell_name)) {
            FightOutcome::Victory => {
                tui.println(&format!("\n{}", format!("{} defeated!", npc.name).green().bold()));
                if npc.xp_reward > 0 {
                    tui.println(&format!("   Gained {} XP.", npc.xp_reward));
                    character.gain_experience(npc.xp_reward, tui);
                }

                let mut rng = rand::thread_rng();
                if npc.gold_drop.1 > 0 {
                    let gold = rng.gen_range(npc.gold_drop.0..=npc.gold_drop.1);
                    if gold > 0 {
                        tui.println(&format!("   Found {} gold.", gold));
                        character.inventory.gold += gold;
                    }
                }
                for item in &npc.item_drops {
                    tui.println(&format!("   {} dropped: {}", npc.name, item.name.cyan()));
                    character.inventory.items.push(item.clone());
                }

                // Quest kill tracking
                let quest_rewards = character.quest_log.on_npc_killed(&npc.id, tui);
                apply_quest_rewards(quest_rewards, character, tui);

                if npc.respawn_ticks > 0 {
                    if npc.id == "training_dummy" {
                        tui.println("   The dummy shudders... and slowly rights itself.");
                    }
                    self.dead_npcs.push((npc.id.clone(), room_id, npc.respawn_ticks));
                } else {
                    npc.alive = false;
                    self.rooms.get_mut(&room_id).unwrap().npcs.insert(idx, npc);
                }
                CombatOutcome::Alive
            }
            FightOutcome::Defeated => {
                self.rooms.get_mut(&room_id).unwrap().npcs.insert(idx, npc);
                CombatOutcome::Died
            }
            FightOutcome::OpponentFled => {
                self.handle_npc_flee(npc, &room_id, tui);
                CombatOutcome::Alive
            }
            FightOutcome::PlayerFled => {
                self.rooms.get_mut(&room_id).unwrap().npcs.insert(idx, npc);
                CombatOutcome::Alive
            }
        }
    }

    fn handle_npc_flee(&mut self, npc: Npc, from_room_id: &str, tui: &mut Tui) {
        let exits: Vec<(String, String)> = self.rooms
            .get(from_room_id)
            .map(|r| r.exits.iter()
                .filter(|e| !e.locked)
                .map(|e| (e.direction.clone(), e.destination_id.clone()))
                .collect())
            .unwrap_or_default();

        if exits.is_empty() {
            tui.println(&format!("{}", format!("{} looks for an escape but finds none!", npc.name).yellow()));
            if let Some(room) = self.rooms.get_mut(from_room_id) {
                room.npcs.push(npc);
            }
            return;
        }

        let mut rng = rand::thread_rng();
        let (direction, destination_id) = exits[rng.gen_range(0..exits.len())].clone();
        let dest_name = self.rooms.get(&destination_id)
            .map(|r| r.name.clone())
            .unwrap_or_else(|| "the unknown".to_string());

        tui.println(&format!("{}", format!("{} breaks away and flees {} toward {}!",
            npc.name.yellow().bold(), direction.cyan(), dest_name.white()).yellow()));

        if let Some(dest_room) = self.rooms.get_mut(&destination_id) {
            dest_room.npcs.push(npc);
        }
    }

    // ── Talk / Shop ───────────────────────────────────────────────────────────

    pub fn talk_to(&self, npc_name: &str, character: &mut Character, tui: &mut Tui) {
        // Collect NPC info inside a block so borrows are released before we
        // mutate the character with quest callbacks.
        enum TalkResult {
            Dead(String),
            Hostile(String),
            Ok { id: String, name: String, dialogue: String },
            NotFound,
        }
        let result = {
            let room = self.rooms.get(&character.current_room_id);
            match room.and_then(|r| r.get_npc(npc_name)) {
                None => TalkResult::NotFound,
                Some(npc) if !npc.alive => TalkResult::Dead(npc.name.clone()),
                Some(npc) if !npc.is_talkable() => TalkResult::Hostile(npc.name.clone()),
                Some(npc) => TalkResult::Ok {
                    id:       npc.id.clone(),
                    name:     npc.name.clone(),
                    dialogue: npc.dialogue.clone(),
                },
            }
        };

        match result {
            TalkResult::NotFound =>
                tui.println(&format!("There's nobody called '{}' here.", npc_name)),
            TalkResult::Dead(name) =>
                tui.println(&format!("You could try, but {} is dead.", name)),
            TalkResult::Hostile(name) =>
                tui.println(&format!("{} snarls at you.", name)),
            TalkResult::Ok { id, name, dialogue } => {
                tui.println(&format!("\n{}: \"{}\"", name.yellow().bold(), dialogue));
                // Quest: advance talk objectives
                let quest_rewards = character.quest_log.on_npc_talked(&id, tui);
                apply_quest_rewards(quest_rewards, character, tui);
                // Quest: grant if this NPC offers one
                if let Some(quest) = quest_data::npc_talk_grant(&id) {
                    character.quest_log.grant_quest(quest, tui);
                }
            }
        }
    }

    pub fn shop_command(&self, shopkeeper: &str, action: &str, character: &mut Character, tui: &mut Tui) {
        match self.shops.get(shopkeeper) {
            None => tui.println(&format!("There's no shopkeeper called '{}' here.", shopkeeper)),
            Some(shop) => {
                let in_room = self.rooms.get(&character.current_room_id)
                    .map(|r| r.get_npc(shopkeeper).is_some())
                    .unwrap_or(false);
                if !in_room {
                    tui.println(&format!("{} isn't here right now.", shopkeeper));
                    return;
                }
                let parts: Vec<&str> = action.splitn(2, ' ').collect();
                match parts.as_slice() {
                    ["list"] | [] => shop.list(character, tui),
                    ["buy", item] => shop.buy(item, character, tui),
                    _ => tui.println(&format!("Try '{} list' or '{} buy <item>'.", shopkeeper, shopkeeper)),
                }
            }
        }
    }

    // ── Lockpicking / Knock ───────────────────────────────────────────────────

    /// Attempt to pick a lock using the Lockpicking skill.
    pub fn try_lockpick(&mut self, direction: &str, character: &mut Character, tui: &mut Tui) {
        let room_id = character.current_room_id.clone();
        let exit_info = self.rooms.get(&room_id)
            .and_then(|r| r.get_exit(direction))
            .map(|e| (e.locked, e.lock_difficulty));

        match exit_info {
            None => { tui.println("No exit in that direction."); return; }
            Some((false, _)) => { tui.println("That door isn't locked."); return; }
            Some((true, difficulty)) => {
                let skill = *character.skills.get("Lockpicking").unwrap_or(&0) as i32;
                let chance = (skill - difficulty as i32 + 50).clamp(5, 95);
                character.try_train_skill("Lockpicking");

                if rand::thread_rng().gen_range(0..100) < chance {
                    if let Some(room) = self.rooms.get_mut(&room_id) {
                        if let Some(exit) = room.exits.iter_mut()
                            .find(|e| e.direction.to_lowercase() == direction.to_lowercase()
                                   || e.direction.to_lowercase().starts_with(&direction[..1].to_lowercase()))
                        {
                            exit.locked = false;
                        }
                    }
                    tui.println(&format!("You pick the lock and the {} door opens.", direction.green()));
                } else {
                    tui.println("You fiddle with the lock but can't get it open.");
                }
            }
        }
    }

    /// Attempt to unlock a door using the Knock spell (INT-scaled).
    pub fn try_knock(&mut self, direction: &str, character: &mut Character, tui: &mut Tui) {
        let room_id = character.current_room_id.clone();

        let spell = match character.get_spell("knock").or_else(|| character.get_spell("Knock")).cloned() {
            Some(s) => s,
            None => { tui.println("You don't know the Knock spell."); return; }
        };

        let cd = character.spell_cooldown_remaining(&spell.name);
        if cd > 0 {
            tui.println(&format!("{} is still on cooldown ({} ticks remaining).", spell.name.cyan(), cd));
            return;
        }
        if character.mp < spell.mp_cost as i32 {
            tui.println(&format!("Not enough MP to cast {} ({} needed).", spell.name.cyan(), spell.mp_cost));
            return;
        }

        let exit_info = self.rooms.get(&room_id)
            .and_then(|r| r.get_exit(direction))
            .map(|e| (e.locked, e.lock_difficulty));

        match exit_info {
            None => { tui.println("No exit in that direction."); return; }
            Some((false, _)) => { tui.println("That door isn't locked."); return; }
            Some((true, difficulty)) => {
                character.mp -= spell.mp_cost as i32;
                character.set_spell_cooldown(&spell.name.clone(), spell.cooldown_ticks);

                let skill_lvl = *character.skills.get(&spell.name).unwrap_or(&0) as i32;
                let int_bonus = crate::combat::stat_mod(character.stats.intelligence);
                let chance = (50 + skill_lvl / 2 + int_bonus * 3 - difficulty as i32).clamp(5, 95);
                character.try_train_skill(&spell.name.clone());

                if rand::thread_rng().gen_range(0..100) < chance {
                    if let Some(room) = self.rooms.get_mut(&room_id) {
                        if let Some(exit) = room.exits.iter_mut()
                            .find(|e| e.direction.to_lowercase() == direction.to_lowercase()
                                   || e.direction.to_lowercase().starts_with(&direction[..1].to_lowercase()))
                        {
                            exit.locked = false;
                        }
                    }
                    tui.println(&format!("{} — the lock clicks open!", "Knock".cyan().bold()));
                } else {
                    tui.println("The magic finds no purchase on the lock.");
                }
                tui.println(&format!("  {} {} MP remaining.", "MP:".dimmed(), character.mp.to_string().cyan()));
            }
        }
    }
}

// ── Quest reward helpers ──────────────────────────────────────────────────────

fn apply_quest_rewards(rewards: Vec<QuestReward>, character: &mut Character, tui: &mut Tui) {
    for reward in rewards {
        if reward.xp > 0 {
            character.gain_experience(reward.xp, tui);
        }
        if reward.gold > 0 {
            character.inventory.gold += reward.gold;
            tui.println(&format!("  +{} gold", reward.gold.to_string().yellow()));
        }
        for item in reward.items {
            character.inventory.add_item(item, tui);
        }
    }
}

// ── Examine helpers ───────────────────────────────────────────────────────────

fn print_item_examine(item: &Item, tui: &mut Tui) {
    tui.println(&format!("{}: {}", item.name.cyan().bold(), item.description));
    match &item.kind {
        ItemKind::Weapon { damage_min, damage_max, speed, weapon_type } => {
            let wtype = match weapon_type {
                WeaponType::MeleeHeavy => "Heavy (STR)",
                WeaponType::MeleeLight => "Finesse (STR/DEX)",
                WeaponType::Staff      => "Staff (INT)",
                WeaponType::Wand       => "Wand (INT)",
            };
            tui.println(&format!("  Damage: {}-{}  Speed: {}  Type: {}  Weight: {}  Value: {} gp",
                damage_min.to_string().yellow(),
                damage_max.to_string().yellow(),
                speed.to_string().yellow(),
                wtype.cyan(),
                item.weight,
                item.value.to_string().yellow()));
        }
        ItemKind::Armor { defense, dodge_penalty, .. } => {
            tui.println(&format!("  Defense: +{}  Dodge Penalty: -{}  Weight: {}  Value: {} gp",
                defense.to_string().green(),
                dodge_penalty.to_string().yellow(),
                item.weight,
                item.value.to_string().yellow()));
        }
        ItemKind::Consumable { effect } => {
            tui.println(&format!("  Effect: {}  Weight: {}  Value: {} gp",
                describe_consumable_effect(effect).green(),
                item.weight,
                item.value.to_string().yellow()));
        }
        _ => {}
    }
}

fn print_npc_examine(npc: &Npc, character: &Character, tui: &mut Tui) {
    let color_name = match npc.disposition {
        Disposition::Friendly => npc.name.green().bold().to_string(),
        Disposition::Neutral  => npc.name.yellow().bold().to_string(),
        Disposition::Hostile  => npc.name.red().bold().to_string(),
    };
    tui.println(&format!("{}: {}", color_name, npc.description));
    if npc.disposition != Disposition::Friendly {
        let diff = npc.level - character.level as i32;
        let label = match diff {
            i32::MIN..=-3 => "much weaker than you",
            -2 | -1       => "weaker than you",
            0             => "about as strong as you",
            1 | 2         => "stronger than you",
            _             => "much stronger than you",
        };
        tui.println(&format!("  Appears to be {}.", label.yellow()));
    }
}

fn describe_consumable_effect(effect: &str) -> String {
    let parts: Vec<&str> = effect.splitn(2, ':').collect();
    match parts[0] {
        "heal"  => format!("Restores {} HP",  parts.get(1).unwrap_or(&"?")),
        "mana"  => format!("Restores {} MP",  parts.get(1).unwrap_or(&"?")),
        "flee"  => "Escape from combat".to_string(),
        "cure"  => format!("Cures {}", parts.get(1).unwrap_or(&"ailment")),
        other   => other.to_string(),
    }
}

// ── Background tick thread ────────────────────────────────────────────────────

/// Spawns a thread that fires a world tick every `interval_secs` seconds.
///
/// `player_room` is updated by the game loop whenever the player moves.
/// The thread reads it each tick to determine whether any roaming NPC entered
/// the player's room, and sends formatted notification strings via the returned
/// `Receiver`. The game loop drains that receiver before each prompt.
pub fn spawn_world_tick_thread(
    world: Arc<Mutex<World>>,
    player_room: Arc<Mutex<String>>,
    interval_secs: u64,
) -> (thread::JoinHandle<()>, mpsc::Receiver<String>) {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(interval_secs));
            let current_room = player_room.lock().unwrap().clone();
            if let Ok(mut w) = world.lock() {
                let notifications = w.world_tick(&current_room);
                for msg in notifications {
                    let _ = tx.send(msg);
                }
            } else {
                break; // Mutex poisoned
            }
        }
    });
    (handle, rx)
}
