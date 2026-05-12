use std::collections::HashMap;
use crate::room::{Room, Exit};
use crate::data::items;
use crate::data::npcs;

pub fn build() -> HashMap<String, Room> {
    let mut rooms = HashMap::new();

    rooms.insert("tutorial_hall".to_string(), Room {
        id: "tutorial_hall".to_string(),
        name: "Iron Company Training Hall".to_string(),
        description: "A high-ceilinged hall with worn practice dummies in the corners \
and racks of training weapons along the walls. A large notice board is mounted near the \
entrance. Morning light streams through tall windows. This is where new arrivals are \
processed before being admitted to Ironhaven.".to_string(),
        exits: vec![
            Exit { direction: "north".to_string(), destination_id: "training_yard".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
            Exit { direction: "east".to_string(),  destination_id: "town_square".to_string(),   locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![items::welcome_notice()],
        npcs: vec![npcs::sergeant_aldric()],
        spawn_ids: vec![],
    });

    rooms.insert("training_yard".to_string(), Room {
        id: "training_yard".to_string(),
        name: "Training Yard".to_string(),
        description: "An open courtyard behind the hall used for combat drills. A thick-padded \
training dummy stands in the center, its surface marked with countless impact points. \
A sign on the post gives instructions. The yard feels like a safe place to practice \
without consequence.".to_string(),
        exits: vec![
            Exit { direction: "south".to_string(), destination_id: "tutorial_hall".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![items::training_sign()],
        npcs: vec![],
        spawn_ids: vec!["training_dummy".to_string()],
    });

    rooms.insert("town_square".to_string(), Room {
        id: "town_square".to_string(),
        name: "Ironhaven Town Square".to_string(),
        description: "The weathered cobblestones of Ironhaven's central square stretch before you. \
A rusted iron fountain, long dry, stands in the center. Merchants hawk their wares from crumbling \
stalls. The air smells of woodsmoke and something vaguely metallic.".to_string(),
        exits: vec![
            Exit { direction: "north".to_string(), destination_id: "market".to_string(),       locked: false, key_name: None, lock_difficulty: 0 },
            Exit { direction: "south".to_string(), destination_id: "south_gate".to_string(),   locked: false, key_name: None, lock_difficulty: 0 },
            Exit { direction: "east".to_string(),  destination_id: "tavern".to_string(),       locked: false, key_name: None, lock_difficulty: 0 },
            Exit { direction: "west".to_string(),  destination_id: "tutorial_hall".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![],
        npcs: vec![npcs::town_guard()],
        spawn_ids: vec![],
    });

    rooms.insert("tavern".to_string(), Room {
        id: "tavern".to_string(),
        name: "The Rusted Flagon Tavern".to_string(),
        description: "Low beams hang heavy with smoke above a taproom filled with rough-hewn tables. \
A bulletin board near the door is pinned with faded bounty notices and crumpled job postings.".to_string(),
        exits: vec![
            Exit { direction: "west".to_string(), destination_id: "town_square".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![items::health_potion()],
        npcs: vec![npcs::barkeep()],
        spawn_ids: vec![],
    });

    rooms.insert("blacksmith".to_string(), Room {
        id: "blacksmith".to_string(),
        name: "Grimtooth's Forge".to_string(),
        description: "Heat radiates from a roaring forge. Weapons and armor hang along every wall. \
The floor is black with soot.".to_string(),
        exits: vec![
            Exit { direction: "east".to_string(), destination_id: "market".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![],
        npcs: vec![npcs::grimtooth()],
        spawn_ids: vec![],
    });

    rooms.insert("south_gate".to_string(), Room {
        id: "south_gate".to_string(),
        name: "South Gate of Ironhaven".to_string(),
        description: "Massive iron-banded gates stand open, groaning slightly in the wind. \
Beyond them, a dirt road winds south into a darkening forest. The guards here look nervous.".to_string(),
        exits: vec![
            Exit { direction: "north".to_string(), destination_id: "town_square".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
            Exit { direction: "south".to_string(), destination_id: "forest_path".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![],
        npcs: vec![npcs::wounded_traveler()],
        spawn_ids: vec![],
    });

    rooms.insert("forest_path".to_string(), Room {
        id: "forest_path".to_string(),
        name: "Darkwood Forest Path".to_string(),
        description: "Twisted trees press close on either side of the narrow path. Strange sounds \
come from the undergrowth. Something with too many legs skitters across the dirt ahead of you.".to_string(),
        exits: vec![
            Exit { direction: "north".to_string(), destination_id: "south_gate".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
            Exit { direction: "south".to_string(), destination_id: "forest_clearing".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![],
        npcs: vec![],
        spawn_ids: vec!["goblin".to_string()],
    });

    rooms.insert("forest_clearing".to_string(), Room {
        id: "forest_clearing".to_string(),
        name: "Forest Clearing".to_string(),
        description: "A break in the canopy lets pale moonlight fall on a circular clearing. \
Bones of past travelers litter the edges. At the center, a crumbling stone pedestal holds \
something that glints in the light. This place feels watched.".to_string(),
        exits: vec![
            Exit { direction: "north".to_string(), destination_id: "forest_path".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![items::old_coin()],
        npcs: vec![],
        spawn_ids: vec!["goblin".to_string(), "wolf".to_string()],
    });

    rooms.insert("market".to_string(), Room {
        id: "market".to_string(),
        name: "Ironhaven Market District".to_string(),
        description: "Stalls crowd together selling everything from dried fish to questionable \
alchemical supplies. The noise is considerable.".to_string(),
        exits: vec![
            Exit { direction: "south".to_string(), destination_id: "town_square".to_string(), locked: false, key_name: None, lock_difficulty: 0 },
            Exit { direction: "west".to_string(),  destination_id: "blacksmith".to_string(),  locked: false, key_name: None, lock_difficulty: 0 },
        ],
        items: vec![items::torch()],
        npcs: vec![npcs::merchant(), npcs::pickpocket()],
        spawn_ids: vec![],
    });

    rooms
}
