use crate::class::Class;

pub fn all() -> Vec<Class> {
    vec![
        Class {
            name: "Fighter".to_string(),
            description: "Masters of combat. High HP, heavy armor, and weapon mastery.".to_string(),
            primary_stat: "Strength".to_string(),
            hp_per_level: 15,
            starting_items: vec![],  // Kit selected interactively during character creation
        },
        Class {
            name: "Rogue".to_string(),
            description: "Cunning and fast. High dexterity, stealth attacks, twin blades.".to_string(),
            primary_stat: "Dexterity".to_string(),
            hp_per_level: 12,
            starting_items: vec![],  // Kit selected interactively during character creation
        },
        Class {
            name: "Wizard".to_string(),
            description: "Wielder of arcane power. Fragile but devastating from range.".to_string(),
            primary_stat: "Intelligence".to_string(),
            hp_per_level: 10,
            starting_items: vec![],  // Kit selected interactively during character creation
        },
        Class {
            name: "Cleric".to_string(),
            description: "Holy warrior. Wields both sword and scripture; can heal and fight.".to_string(),
            primary_stat: "Wisdom".to_string(),
            hp_per_level: 14,
            starting_items: vec![],  // Kit selected interactively during character creation
        },
    ]
}
