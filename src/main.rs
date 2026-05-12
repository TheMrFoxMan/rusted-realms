mod character;
mod race;
mod class;
mod combat;
mod inventory;
mod item;
mod world;
mod room;
mod npc;
mod quest;
mod save;
mod ui;
mod tui;
mod shop;
mod data;
mod spell;

use std::sync::{Arc, Mutex};
use character::Character;
use save::{save_game, load_game};
use tui::Tui;
use world::{World, CombatOutcome, spawn_world_tick_thread};
use data::quests as quest_data;
use colored::Colorize;
use ui::health_bar;

fn main() {
    let mut tui = Tui::start();

    tui.println("╔══════════════════════════════════════╗");
    tui.println("║         W E L C O M E   T O          ║");
    tui.println("║       R U S T E D  R E A L M S       ║");
    tui.println("║      A Rust-Powered Text Adventure    ║");
    tui.println("╚══════════════════════════════════════╝");
    tui.println("");
    tui.println("[1] New Game");
    tui.println("[2] Load Game");
    tui.println("[3] Quit");

    let choice = tui.read_line();

    match choice.trim() {
        "1" => {
            let character = character::create_character(&mut tui);
            let world = Arc::new(Mutex::new(World::new()));
            game_loop(character, world, tui);
        }
        "2" => {
            match load_game("save.json") {
                Ok((character, world_data)) => {
                    tui.println("Game loaded successfully!");
                    let world = Arc::new(Mutex::new(world_data));
                    game_loop(character, world, tui);
                }
                Err(e) => {
                    tui.println(&format!("Failed to load save: {}", e));
                    tui.println("Starting a new game...");
                    let character = character::create_character(&mut tui);
                    let world = Arc::new(Mutex::new(World::new()));
                    game_loop(character, world, tui);
                }
            }
        }
        "3" => tui.println("Farewell, adventurer."),
        _ => tui.println("Invalid choice."),
    }
}

fn world_status(character: &Character, room_name: &str) -> String {
    format!(
        "  {}  {} {}  {}   {} {}  {}   {} gold",
        format!("[{}]", room_name).bold().white(),
        "HP:".dimmed(),
        format!("{}/{}", character.hp, character.max_hp).green(),
        health_bar(character.hp, character.max_hp),
        "MP:".dimmed(),
        format!("{}/{}", character.mp, character.max_mp).cyan(),
        health_bar(character.mp, character.max_mp),
        character.inventory.gold.to_string().yellow(),
    )
}

fn game_loop(mut character: Character, world: Arc<Mutex<World>>, mut tui: Tui) {
    tui.println(&format!("\nWelcome, {}! Your adventure begins...\n", character.name));

    let mut current_room_name = {
        let w = world.lock().unwrap();
        w.describe_room(&character.current_room_id, &mut tui);
        w.rooms.get(&character.current_room_id)
            .map(|r| r.name.clone())
            .unwrap_or_default()
    };
    tui.set_status(&world_status(&character, &current_room_name));

    // Grant any quest triggered by the starting room (e.g. tutorial_hall for new games).
    // Loaded games already have their quests serialised so this is a no-op for them.
    let start_room = character.current_room_id.clone();
    if let Some(quest) = quest_data::room_enter_grant(&start_room) {
        character.quest_log.grant_quest(quest, &mut tui);
    }

    // Shared player-room reference so the background tick thread can send
    // targeted notifications when an enemy roams into the player's room.
    let player_room_ref = Arc::new(Mutex::new(character.current_room_id.clone()));

    let world_tick_ref = Arc::clone(&world);
    let (_tick_thread, notify_rx) =
        spawn_world_tick_thread(world_tick_ref, Arc::clone(&player_room_ref), 3);

    loop {
        // Drain any world-event notifications from the tick thread
        while let Ok(msg) = notify_rx.try_recv() {
            tui.println(&msg);
        }

        // Apply passive HP/MP regen — fires once every REGEN_INTERVAL world ticks
        // (default 5 × 3s = every 15 seconds). Remainder ticks are carried forward
        // so no regen time is lost between checks.
        {
            const REGEN_INTERVAL: u64 = 5;
            let current_tick = world.lock().unwrap().tick;
            if current_tick >= character.last_regen_tick + REGEN_INTERVAL {
                let intervals = (current_tick - character.last_regen_tick) / REGEN_INTERVAL;
                character.apply_regen(intervals);
                for msg in character.apply_world_effects(intervals) {
                    tui.println(&msg);
                }
                character.last_regen_tick += intervals * REGEN_INTERVAL;
            }
        }

        // Refresh the status bar so regen and world-tick events are reflected
        // immediately, before the player types their next command.
        tui.set_status(&world_status(&character, &current_room_name));

        let raw = tui.read_line();
        let raw = raw.trim().to_string();

        if raw.is_empty() {
            continue;
        }

        let lower = raw.to_lowercase();
        let parts: Vec<&str> = lower.splitn(2, ' ').collect();
        let command = parts[0];
        let args = parts.get(1).copied().unwrap_or("");

        match command {
            "look" | "l" => {
                let w = world.lock().unwrap();
                w.describe_room(&character.current_room_id, &mut tui);
            }

            "go" | "move" | "north" | "south" | "east" | "west" | "up" | "down" => {
                let dir = if command == "go" || command == "move" { args } else { command };
                {
                    let mut w = world.lock().unwrap();
                    w.move_player(dir, &mut character, &mut tui);
                }
                *player_room_ref.lock().unwrap() = character.current_room_id.clone();
            }

            "stats" | "stat" => character.print_stats(&mut tui),

            "inventory" | "inv" | "i" => character.inventory.list_items(&mut tui),

            "worn" => character.print_worn(&mut tui),

            "equip" => character.equip_item(args, &mut tui),

            "unequip" => character.unequip_item(args, &mut tui),

            "use" => character.use_item(args, &mut tui),

            "cast" => {
                let (spell_name, target) = character.parse_spell_and_target(args);
                if !target.is_empty() {
                    let outcome = {
                        let mut w = world.lock().unwrap();
                        w.initiate_combat_spell(&target, &spell_name, &mut character, &mut tui)
                    };
                    if let CombatOutcome::Died = outcome {
                        character.respawn(&mut tui);
                    }
                } else {
                    character.use_ability_world(&spell_name, &mut tui);
                }
            }

            "spells" | "sp" => character.list_spells(&mut tui),

            "maneuvers" | "mn" => character.list_maneuvers(&mut tui),

            "skills" | "sk" => character.list_skills(&mut tui),

            "lockpick" | "lp" => {
                let dir = if args.is_empty() {
                    tui.println("Lockpick which direction? Usage: lockpick <direction>");
                    continue;
                } else { args };
                let mut w = world.lock().unwrap();
                w.try_lockpick(dir, &mut character, &mut tui);
            }

            "knock" => {
                let dir = if args.is_empty() {
                    tui.println("Knock which direction? Usage: knock <direction>");
                    continue;
                } else { args };
                let mut w = world.lock().unwrap();
                w.try_knock(dir, &mut character, &mut tui);
            }

            "drop" => {
                let mut w = world.lock().unwrap();
                w.drop_item(args, &mut character, &mut tui);
            }

            "examine" | "x" => {
                let w = world.lock().unwrap();
                w.examine(args, &character, &mut tui);
            }

            "attack" | "fight" => {
                let outcome = {
                    let mut w = world.lock().unwrap();
                    w.initiate_combat(args, &mut character, &mut tui)
                };
                if let CombatOutcome::Died = outcome {
                    character.respawn(&mut tui);
                }
            }

            "take" | "get" | "pick" => {
                let mut w = world.lock().unwrap();
                w.pick_up(args, &mut character, &mut tui);
            }

            "talk" => {
                let w = world.lock().unwrap();
                w.talk_to(args, &mut character, &mut tui);
            }

            "quests" | "ql" => character.quest_log.list_quests(&mut tui),

            "quest" => {
                if args.is_empty() {
                    character.quest_log.list_quests(&mut tui);
                } else {
                    // Strip optional "status " prefix: "quest status first_blood"
                    let query = args.strip_prefix("status ").unwrap_or(args);
                    character.quest_log.show_quest(query, &mut tui);
                }
            }

            "save" => {
                let w = world.lock().unwrap();
                match save_game(&character, &w, "save.json") {
                    Ok(_)  => tui.println("Game saved."),
                    Err(e) => tui.println(&format!("Save failed: {}", e)),
                }
            }

            "help" | "?" => print_help(&mut tui),

            "quit" | "exit" => {
                tui.println("Save before quitting? [y/n]");
                let yn = tui.read_line();
                if yn.trim().to_lowercase() == "y" {
                    let w = world.lock().unwrap();
                    let _ = save_game(&character, &w, "save.json");
                }
                tui.println(&format!("Farewell, {}.", character.name));
                break;
            }

            // Maneuver dispatch — `<maneuver> <target>` or `<maneuver>` alone for buff maneuvers.
            // Checked before shop commands so multi-word maneuver names work correctly.
            _ => {
                if let Some((maneuver_name, target)) = character.parse_maneuver_and_target(&lower) {
                    if !target.is_empty() {
                        let outcome = {
                            let mut w = world.lock().unwrap();
                            w.initiate_combat_spell(&target, &maneuver_name, &mut character, &mut tui)
                        };
                        if let CombatOutcome::Died = outcome {
                            character.respawn(&mut tui);
                        }
                    } else {
                        // Out-of-combat buff maneuver (combat_only: false)
                        character.use_ability_world(&maneuver_name, &mut tui);
                    }
                } else {
                    // Shop / NPC commands — single lock acquisition prevents TOCTOU.
                    let w = world.lock().unwrap();
                    if w.shops.contains_key(command) {
                        w.shop_command(command, args, &mut character, &mut tui);
                    } else {
                        tui.println(&format!("Unknown command '{}'. Type 'help' for a list of commands.", command));
                    }
                }
            }
        }

        // Refresh room name and status bar after every command
        current_room_name = world.lock().unwrap()
            .rooms.get(&character.current_room_id)
            .map(|r| r.name.clone())
            .unwrap_or_default();
        tui.set_status(&world_status(&character, &current_room_name));
    }
}

fn print_help(tui: &mut Tui) {
    tui.println("\n── Commands ──────────────────────────────");
    tui.println("  look / l             - Describe current room");
    tui.println("  go <dir>             - Move (north/south/east/west/up/down)");
    tui.println("  stats                - View character stats");
    tui.println("  inventory / inv      - View inventory");
    tui.println("  worn                 - View equipped gear");
    tui.println("  equip <item>         - Equip an item");
    tui.println("  unequip <item>       - Unequip an item");
    tui.println("  use <item>           - Use a consumable");
    tui.println("  drop <item>          - Drop an item");
    tui.println("  examine / x <thing>  - Examine something");
    tui.println("  take <item>          - Pick up an item");
    tui.println("  attack <target>            - Attack a target");
    tui.println("  talk <npc>                 - Talk to an NPC");
    tui.println("  cast <spell>               - Cast a spell (out of combat)");
    tui.println("  cast <spell> <target>      - Open combat with a spell");
    tui.println("  spells / sp                - List known spells and cooldowns");
    tui.println("  maneuvers / mn             - List known maneuvers");
    tui.println("  skills / sk                - List skill levels");
    tui.println("  <maneuver> <target>        - Use a maneuver to start or fight in combat");
    tui.println("  <maneuver>                 - Use a buff maneuver out of combat");
    tui.println("  lockpick / lp <dir>        - Pick a lock (Rogue skill)");
    tui.println("  knock <dir>                - Magically unlock a door (Wizard)");
    tui.println("  quests / ql                - List all quests");
    tui.println("  quest <id>                 - Show quest details (also: quest status <id>)");
    tui.println("  <npc> list           - Browse a shopkeeper's wares");
    tui.println("  <npc> buy <item>     - Purchase an item");
    tui.println("  save                 - Save the game");
    tui.println("  quit                 - Quit the game");
    tui.println("──────────────────────────────────────────");
}
