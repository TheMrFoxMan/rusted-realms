use crate::npc::{Npc, Disposition};
use crate::character::ActivePoison;
use crate::data::items;

/// Spawnable creature definitions (former enemies). Used by the world tick to
/// populate rooms from `spawn_ids` and to respawn after death.
pub fn get(id: &str) -> Option<Npc> {
    match id {
        "goblin" => Some(Npc {
            id: "goblin".to_string(),
            name: "Goblin".to_string(),
            description: "A wiry green creature with a rusty knife.".to_string(),
            dialogue: String::new(),
            disposition: Disposition::Hostile,
            hp:7, max_hp: 7,
            damage_min: 2, damage_max: 5,
            defense: 1, speed: 2,
            accuracy: 60, evasion: 15,
            xp_reward: 25, gold_drop: (5, 15),
            item_drops: vec![],
            alive: true,
            flee_chance: 0.0,
            roam_chance: 0.15,
            roam_cooldown_remaining: 0,
            respawn_ticks: 30,
            level: 1,
            poison_on_hit: None,
        }),
        "wolf" => Some(Npc {
            id: "wolf".to_string(),
            name: "Forest Wolf".to_string(),
            description: "A large grey wolf with amber eyes.".to_string(),
            dialogue: String::new(),
            disposition: Disposition::Hostile,
            hp: 10, max_hp: 10,
            damage_min: 3, damage_max: 7,
            defense: 2, speed: 2,
            accuracy: 65, evasion: 20,
            xp_reward: 35, gold_drop: (0, 5),
            item_drops: vec![],
            alive: true,
            flee_chance: 0.0,
            roam_chance: 0.2,
            roam_cooldown_remaining: 0,
            respawn_ticks: 45,
            level: 2,
            poison_on_hit: None,
        }),
        "bandit" => Some(Npc {
            id: "bandit".to_string(),
            name: "Bandit".to_string(),
            description: "A grizzled human with a scarred face.".to_string(),
            dialogue: String::new(),
            disposition: Disposition::Hostile,
            hp: 12, max_hp: 12,
            damage_min: 4, damage_max: 6,
            defense: 3, speed: 2,
            accuracy: 70, evasion: 10,
            xp_reward: 50, gold_drop: (10, 30),
            item_drops: vec![],
            alive: true,
            flee_chance: 0.0,
            roam_chance: 0.2,
            roam_cooldown_remaining: 0,
            respawn_ticks: 60,
            level: 2,
            poison_on_hit: None,
        }),
        "skeleton" => Some(Npc {
            id: "skeleton".to_string(),
            name: "Skeleton".to_string(),
            description: "Animated bones clatter with each step.".to_string(),
            dialogue: String::new(),
            disposition: Disposition::Hostile,
            hp: 10, max_hp: 10,
            damage_min: 3, damage_max: 6,
            defense: 6, speed: 3,
            accuracy: 55, evasion: 5,
            xp_reward: 40, gold_drop: (3, 10),
            item_drops: vec![],
            alive: true,
            flee_chance: 0.0,
            roam_chance: 0.15,
            roam_cooldown_remaining: 0,
            respawn_ticks: 90,
            level: 3,
            poison_on_hit: None,
        }),
        "giant_spider" => Some(Npc {
            id: "giant_spider".to_string(),
            name: "Giant Spider".to_string(),
            description: "A spider the size of a dog, mandibles dripping.".to_string(),
            dialogue: String::new(),
            disposition: Disposition::Hostile,
            hp: 20, max_hp: 20,
            damage_min: 5, damage_max: 7,
            defense: 2, speed: 4,
            accuracy: 65, evasion: 20,
            xp_reward: 45, gold_drop: (0, 8),
            item_drops: vec![],
            alive: true,
            flee_chance: 0.0,
            roam_chance: 0.15,
            roam_cooldown_remaining: 0,
            respawn_ticks: 40,
            level: 3,
            poison_on_hit: Some(ActivePoison {
                name: "Spider Venom".to_string(),
                damage_per_tick: 3,
                remaining_ticks: 5,
                stat: None,
                stat_amount: 0,
            }),
        }),
        "troll" => Some(Npc {
            id: "troll".to_string(),
            name: "Cave Troll".to_string(),
            description: "A hulking grey troll that smells of wet stone.".to_string(),
            dialogue: String::new(),
            disposition: Disposition::Hostile,
            hp: 30, max_hp: 30,
            damage_min: 7, damage_max: 10,
            defense: 5, speed: 4,
            accuracy: 60, evasion: 0,
            xp_reward: 120, gold_drop: (15, 45),
            item_drops: vec![],
            alive: true,
            flee_chance: 0.0,
            roam_chance: 0.0,
            roam_cooldown_remaining: 0,
            respawn_ticks: 300,
            level: 5,
            poison_on_hit: None,
        }),
        "training_dummy" => Some(training_dummy()),
        _ => None,
    }
}

pub fn grimtooth() -> Npc {
    Npc {
        id: "grimtooth".to_string(),
        name: "Grimtooth".to_string(),
        description: "Grimtooth, the dwarven blacksmith, hammers at the forge without looking up.".to_string(),
        dialogue: "The dwarf barely glances up. \"I can sharpen your blade and mend your armor. \
Got some stock on the wall. Don't touch anything you can't afford. \
And yes, I'm Grimtooth. My parents had a sense of humor.\"".to_string(),
        disposition: Disposition::Friendly,
        hp: 80, max_hp: 80,
        damage_min: 8, damage_max: 14,
        defense: 5, speed: 2,
        accuracy: 75, evasion: 10,
        xp_reward: 0, gold_drop: (0, 0),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.0,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 0,
        level: 5,
        poison_on_hit: None,
    }
}

pub fn barkeep() -> Npc {
    Npc {
        id: "barkeep".to_string(),
        name: "Barkeep".to_string(),
        description: "A one-eyed barkeep polishes a tankard behind the counter.".to_string(),
        dialogue: "The barkeep squints at you. \"Haven't seen your face before. Welcome to \
Ironhaven — what's left of it. Watch yourself south of the gate. \
Something's been stirring in the Darkwood.\"".to_string(),
        disposition: Disposition::Friendly,
        hp: 30, max_hp: 30,
        damage_min: 2, damage_max: 5,
        defense: 0, speed: 2,
        accuracy: 75, evasion: 10,
        xp_reward: 0, gold_drop: (0, 0),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.0,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 0,
        level: 1,
        poison_on_hit: None,
    }
}

pub fn town_guard() -> Npc {
    Npc {
        id: "guard".to_string(),
        name: "Town Guard".to_string(),
        description: "A town guard stands at attention, watching the square.".to_string(),
        dialogue: "The guard grips his spear. \"Move along, stranger. The town's on edge. \
Caravans have gone missing on the south road. Captain Mira's offering good coin \
for anyone willing to investigate.\"".to_string(),
        disposition: Disposition::Neutral,
        hp: 40, max_hp: 40,
        damage_min: 5, damage_max: 9,
        defense: 4, speed: 2,
        accuracy: 75, evasion: 10,
        xp_reward: 60, gold_drop: (5, 15),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.1,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 0,
        level: 3,
        poison_on_hit: None,
    }
}

pub fn merchant() -> Npc {
    Npc {
        id: "merchant".to_string(),
        name: "Merchant".to_string(),
        description: "A harried-looking merchant with ink-stained fingers shuffles through papers.".to_string(),
        dialogue: "\"Buying and selling, that's my business. I've got a shipment of supplies \
I need moved north, if you're looking for coin. The road's too dangerous for my usual runners.\"".to_string(),
        disposition: Disposition::Friendly,
        hp: 20, max_hp: 20,
        damage_min: 1, damage_max: 3,
        defense: 0, speed: 2,
        accuracy: 75, evasion: 10,
        xp_reward: 0, gold_drop: (0, 0),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.0,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 0,
        level: 1,
        poison_on_hit: None,
    }
}

pub fn pickpocket() -> Npc {
    Npc {
        id: "pickpocket".to_string(),
        name: "Pickpocket".to_string(),
        description: "A shifty figure eyes your coin purse from beside a bolt of cloth.".to_string(),
        dialogue: "The pickpocket backs away. \"Easy now, I wasn't doing nothing...\"".to_string(),
        disposition: Disposition::Hostile,
        hp: 18, max_hp: 18,
        damage_min: 2, damage_max: 6,
        defense: 1, speed: 2,
        accuracy: 65, evasion: 20,
        xp_reward: 30, gold_drop: (8, 22),
        item_drops: vec![items::stolen_coin_purse()],
        alive: true,
        flee_chance: 0.2,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 0,
        level: 1,
        poison_on_hit: None,
    }
}

pub fn sergeant_aldric() -> Npc {
    Npc {
        id: "aldric".to_string(),
        name: "Sergeant Aldric".to_string(),
        description: "A weathered soldier in worn but well-kept armor, clipboard in hand.".to_string(),
        dialogue: "The sergeant looks you over. \"Another new arrival. Good. Here's what you need to \
know: examine things with EXAMINE, talk to people with TALK, and fight with ATTACK. \
Head north to the Training Yard when you're ready — there's a dummy up there. Hit it \
until it falls. Don't worry, it won't hit back. Much. Once you're done, head east into \
Ironhaven proper. And read the notice board before you go — it's there for a reason.\"".to_string(),
        disposition: Disposition::Friendly,
        hp: 60, max_hp: 60,
        damage_min: 6, damage_max: 10,
        defense: 4, speed: 2,
        accuracy: 75, evasion: 10,
        xp_reward: 0, gold_drop: (0, 0),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.0,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 0,
        level: 4,
        poison_on_hit: None,
    }
}

pub fn training_dummy() -> Npc {
    Npc {
        id: "training_dummy".to_string(),
        name: "Training Dummy".to_string(),
        description: "A straw-stuffed dummy mounted on a post, worn smooth from countless strikes.".to_string(),
        dialogue: String::new(),
        disposition: Disposition::Hostile,
        hp: 10, max_hp: 10,
        damage_min: 0, damage_max: 0,
        defense: 0, speed: 3,
        accuracy: 0,   // never hits — see calc_hit special case
        evasion: 0,
        xp_reward: 0, gold_drop: (0, 0),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.0,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 1,  // respawns after 1 world tick (~3 seconds)
        level: 0,
        poison_on_hit: None,
    }
}

pub fn wounded_traveler() -> Npc {
    Npc {
        id: "traveler".to_string(),
        name: "Wounded Traveler".to_string(),
        description: "A wounded traveler slumps against the gate, clutching a bandaged arm.".to_string(),
        dialogue: "The traveler winces. \"Thank the gods, another soul. I barely made it out of \
the forest. There's something out there — not just wolves. Something worse. \
Please, if you go south... be careful.\"".to_string(),
        disposition: Disposition::Friendly,
        hp: 10, max_hp: 10,
        damage_min: 1, damage_max: 2,
        defense: 0, speed: 2,
        accuracy: 75, evasion: 10,
        xp_reward: 0, gold_drop: (0, 0),
        item_drops: vec![],
        alive: true,
        flee_chance: 0.0,
        roam_chance: 0.0,
        roam_cooldown_remaining: 0,
        respawn_ticks: 0,
        level: 1,
        poison_on_hit: None,
    }
}
