use serde::{Deserialize, Serialize};
use crate::tui::Tui;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaceBonus {
    pub strength: i32,
    pub dexterity: i32,
    pub intelligence: i32,
    pub constitution: i32,
    pub charisma: i32,
    pub wisdom: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Race {
    pub name: String,
    pub description: String,
    pub bonuses: RaceBonus,
    /// Internal key into `data::maneuvers::racial_maneuver_for`. The racial
    /// maneuver is granted at character creation and upgradeable via skills.
    pub racial_maneuver_id: String,
    /// Skill name for the racial maneuver (e.g. "Fire Breath"). Initialized at 15.
    pub racial_skill_name: String,
}

impl Race {
    pub fn select(tui: &mut Tui) -> Race {
        let races = crate::data::races::all();
        tui.println("\n── Choose Your Race ──────────────────────");
        for (i, race) in races.iter().enumerate() {
            tui.println(&format!("[{}] {} - {}", i + 1, race.name, race.description));
            tui.println(&format!("     Racial Ability: {}", race.racial_skill_name));
            tui.println(&format!("     STR:{:+} DEX:{:+} INT:{:+} CON:{:+} CHA:{:+} WIS:{:+}",
                race.bonuses.strength, race.bonuses.dexterity, race.bonuses.intelligence,
                race.bonuses.constitution, race.bonuses.charisma, race.bonuses.wisdom));
        }
        tui.println("──────────────────────────────────────────");

        loop {
            let input = tui.read_line();
            if let Ok(n) = input.trim().parse::<usize>() {
                if n >= 1 && n <= races.len() {
                    let race = races[n - 1].clone();
                    tui.println(&format!("You have chosen: {}", race.name));
                    return race;
                }
            }
            tui.println("Invalid choice, try again.");
        }
    }
}
