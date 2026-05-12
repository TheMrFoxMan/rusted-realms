use std::fs;
use std::io;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::character::Character;
use crate::world::World;
use crate::item::Item;
use crate::npc::Npc;

#[derive(Serialize, Deserialize)]
struct RoomState {
    items: Vec<Item>,
    npcs: Vec<Npc>,
}

#[derive(Serialize, Deserialize)]
struct SaveData {
    character: Character,
    room_states: HashMap<String, RoomState>,
    dead_npcs: Vec<(String, String, u32)>,
    tick: u64,
}

pub fn save_game(character: &Character, world: &World, path: &str) -> io::Result<()> {
    let room_states = world.rooms.iter()
        .map(|(id, room)| (id.clone(), RoomState {
            items: room.items.clone(),
            npcs: room.npcs.clone(),
        }))
        .collect();

    let data = SaveData {
        character: character.clone(),
        room_states,
        dead_npcs: world.dead_npcs.clone(),
        tick: world.tick,
    };

    let json = serde_json::to_string_pretty(&data)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn load_game(path: &str) -> Result<(Character, World), Box<dyn std::error::Error>> {
    let json = fs::read_to_string(path)?;
    let data: SaveData = serde_json::from_str(&json)?;

    let mut world = World::new();
    for (room_id, state) in data.room_states {
        if let Some(room) = world.rooms.get_mut(&room_id) {
            room.items = state.items;
            room.npcs = state.npcs;
        }
    }
    world.dead_npcs = data.dead_npcs;
    world.tick = data.tick;

    Ok((data.character, world))
}
