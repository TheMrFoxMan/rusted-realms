use crate::race::{Race, RaceBonus};

pub fn all() -> Vec<Race> {
    vec![
        Race {
            name: "Human".to_string(),
            description: "Versatile and adaptable. +1 to all stats.".to_string(),
            bonuses: RaceBonus { strength: 1, dexterity: 1, intelligence: 1, constitution: 1, charisma: 1, wisdom: 1 },
            racial_maneuver_id: "resilience".to_string(),
            racial_skill_name: "Resilience".to_string(),
        },
        Race {
            name: "Dwarf".to_string(),
            description: "Sturdy mountain folk. High constitution and strength, lower dexterity.".to_string(),
            bonuses: RaceBonus { strength: 2, dexterity: -1, intelligence: 0, constitution: 3, charisma: 0, wisdom: 1 },
            racial_maneuver_id: "stone_skin".to_string(),
            racial_skill_name: "Stone Skin".to_string(),
        },
        Race {
            name: "Elf".to_string(),
            description: "Ancient and graceful. High intelligence and dexterity.".to_string(),
            bonuses: RaceBonus { strength: -1, dexterity: 2, intelligence: 3, constitution: -1, charisma: 1, wisdom: 2 },
            racial_maneuver_id: "keen_eye".to_string(),
            racial_skill_name: "Keen Eye".to_string(),
        },
        Race {
            name: "Orc".to_string(),
            description: "Powerful and fearsome. Enormous strength, lower charisma.".to_string(),
            bonuses: RaceBonus { strength: 4, dexterity: 0, intelligence: -1, constitution: 2, charisma: -2, wisdom: -1 },
            racial_maneuver_id: "bloodlust".to_string(),
            racial_skill_name: "Bloodlust".to_string(),
        },
        Race {
            name: "Halfling".to_string(),
            description: "Small but nimble. High dexterity and charisma.".to_string(),
            bonuses: RaceBonus { strength: -1, dexterity: 3, intelligence: 1, constitution: 0, charisma: 2, wisdom: 1 },
            racial_maneuver_id: "lucky".to_string(),
            racial_skill_name: "Lucky".to_string(),
        },
        Race {
            name: "Draco".to_string(),
            description: "Ancient draconic blood grants powerful elemental abilities. High STR and INT.".to_string(),
            bonuses: RaceBonus { strength: 2, dexterity: 0, intelligence: 2, constitution: 1, charisma: 0, wisdom: 1 },
            racial_maneuver_id: "fire_breath".to_string(),
            racial_skill_name: "Fire Breath".to_string(),
        },
    ]
}
