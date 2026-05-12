use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use rand::Rng;
use crate::race::Race;
use crate::class::Class;
use crate::inventory::Inventory;
use crate::item::{Item, ItemKind, EquipSlot, WeaponType, ArmorTier};
use crate::spell::{Spell, SpellEffect, SpellStat};
use crate::data::spells as spell_data;
use crate::data::maneuvers as maneuver_data;
use crate::ui::health_bar;
use crate::tui::Tui;
use crate::quest::QuestLog;
use colored::Colorize;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub strength: i32,
    pub dexterity: i32,
    pub intelligence: i32,
    pub constitution: i32,
    pub charisma: i32,
    pub wisdom: i32,
}

impl Stats {
    pub fn base() -> Self {
        Stats { strength: 8, dexterity: 8, intelligence: 8, constitution: 8, charisma: 8, wisdom: 8 }
    }

    pub fn apply_race(&mut self, race: &Race) {
        self.strength     += race.bonuses.strength;
        self.dexterity    += race.bonuses.dexterity;
        self.intelligence += race.bonuses.intelligence;
        self.constitution += race.bonuses.constitution;
        self.charisma     += race.bonuses.charisma;
        self.wisdom       += race.bonuses.wisdom;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Equipment {
    pub main_hand: Option<Item>,
    pub offhand: Option<Item>,
    pub body: Option<Item>,
    pub head: Option<Item>,
    pub hands: Option<Item>,
    pub feet: Option<Item>,
    pub ring: Option<Item>,
    pub neck: Option<Item>,
}

impl Equipment {
    pub fn empty() -> Self {
        Equipment {
            main_hand: None, offhand: None, body: None, head: None,
            hands: None, feet: None, ring: None, neck: None,
        }
    }

    pub fn total_defense(&self) -> u32 {
        let slots = [&self.body, &self.head, &self.hands, &self.feet, &self.offhand];
        slots.iter().filter_map(|s| s.as_ref()).map(|item| {
            if let ItemKind::Armor { defense, .. } = item.kind { defense } else { 0 }
        }).sum()
    }

    /// Sum of dodge_penalty across all worn armour pieces. Higher = easier to hit.
    pub fn total_dodge_penalty(&self) -> i32 {
        let slots = [&self.body, &self.head, &self.hands, &self.feet, &self.offhand];
        slots.iter().filter_map(|s| s.as_ref()).map(|item| {
            if let ItemKind::Armor { dodge_penalty, .. } = item.kind { dodge_penalty } else { 0 }
        }).sum()
    }

    pub fn weapon_damage(&self) -> (u32, u32) {
        if let Some(weapon) = &self.main_hand {
            if let ItemKind::Weapon { damage_min, damage_max, .. } = weapon.kind {
                return (damage_min, damage_max);
            }
        }
        (1, 3)
    }

    pub fn weapon_speed(&self) -> u32 {
        if let Some(weapon) = &self.main_hand {
            if let ItemKind::Weapon { speed, .. } = weapon.kind {
                return speed;
            }
        }
        1
    }

    pub fn weapon_type(&self) -> WeaponType {
        if let Some(weapon) = &self.main_hand {
            if let ItemKind::Weapon { ref weapon_type, .. } = weapon.kind {
                return weapon_type.clone();
            }
        }
        WeaponType::MeleeHeavy
    }

    pub fn slot_mut(&mut self, slot: &EquipSlot) -> &mut Option<Item> {
        match slot {
            EquipSlot::MainHand => &mut self.main_hand,
            EquipSlot::Offhand  => &mut self.offhand,
            EquipSlot::Body     => &mut self.body,
            EquipSlot::Head     => &mut self.head,
            EquipSlot::Hands    => &mut self.hands,
            EquipSlot::Feet     => &mut self.feet,
            EquipSlot::Ring     => &mut self.ring,
            EquipSlot::Neck     => &mut self.neck,
        }
    }
}

/// An active buff applied to the character
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBuff {
    pub stat: String,
    pub amount: i32,
    pub remaining_ticks: u32,
}

/// An active poison effect on the character or coated on a weapon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivePoison {
    pub name: String,
    pub damage_per_tick: u32,
    pub remaining_ticks: u32,
    /// Optional stat debuff: (stat_name, amount) while poison is active
    pub stat: Option<String>,
    pub stat_amount: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub race: Race,
    pub class: Class,
    pub level: u32,
    pub experience: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub mp: i32,
    pub max_mp: i32,
    pub stats: Stats,
    pub inventory: Inventory,
    pub equipment: Equipment,
    pub current_room_id: String,
    pub respawn_room_id: String,
    #[serde(default)]
    pub last_regen_tick: u64,
    // ── Spell system ──────────────────────────────────────────────────────────
    pub known_spells: Vec<Spell>,
    pub spell_cooldowns: HashMap<String, u32>,  // spell name → ticks remaining
    pub active_buffs: Vec<ActiveBuff>,
    // ── Maneuver system ───────────────────────────────────────────────────────
    #[serde(default)]
    pub known_maneuvers: Vec<Spell>,
    // ── Shield / absorb ───────────────────────────────────────────────────────
    /// Remaining damage absorption from Shield spell. Reduces incoming hits.
    #[serde(default)]
    pub absorb_shield: i32,
    // ── Quest system ──────────────────────────────────────────────────────────
    #[serde(default)]
    pub quest_log: QuestLog,
    // ── Skills system ─────────────────────────────────────────────────────────
    /// skill_name → proficiency level (0–100). Auto-trains on use; level-up grants
    /// manual allocation points. `#[serde(default)]` preserves old save files.
    #[serde(default)]
    pub skills: HashMap<String, u32>,
    /// Unspent skill points from level-up.
    #[serde(default)]
    pub skill_points: u32,
    // ── Poison system ─────────────────────────────────────────────────────────
    /// Poisons currently affecting this character (damage ticks out of combat).
    #[serde(default)]
    pub active_poisons: Vec<ActivePoison>,
    /// Poison coated on weapon; applied on next successful hit.
    #[serde(default)]
    pub weapon_poison: Option<ActivePoison>,
}

impl Character {
    // ── Derived combat stats ──────────────────────────────────────────────────

    /// Base hit chance before comparing against target evasion (0–100 scale).
    /// Scales with weapon skill (primary) and Dexterity (secondary).
    pub fn accuracy(&self) -> i32 {
        let wtype = self.equipment.weapon_type();
        let skill_name = crate::combat::weapon_skill_name(&wtype);
        let skill_lvl = *self.skills.get(skill_name).unwrap_or(&0) as i32;
        let dex_bonus = (self.stats.dexterity - 10) / 2;
        40 + skill_lvl / 2 + dex_bonus + self.buff_bonus("accuracy")
    }

    /// Dodge rating subtracted from attacker accuracy when enemies attack.
    /// Scales with Dexterity; penalty from worn armour is reduced by armor skills.
    pub fn evasion(&self) -> i32 {
        let slots = [&self.equipment.body, &self.equipment.head, &self.equipment.hands,
                     &self.equipment.feet, &self.equipment.offhand];
        let armor_penalty: i32 = slots.iter().filter_map(|s| s.as_ref()).map(|item| {
            if let ItemKind::Armor { dodge_penalty, ref tier, .. } = item.kind {
                let skill_name = match tier {
                    ArmorTier::Light | ArmorTier::Robe => "Light Armor",
                    ArmorTier::Medium => "Medium Armor",
                    ArmorTier::Heavy  => "Heavy Armor",
                };
                let skill_lvl = *self.skills.get(skill_name).unwrap_or(&0) as i32;
                // Reduce penalty by skill mastery: skill 0 → full penalty, skill 100 → 0
                (dodge_penalty * (100 - skill_lvl)) / 100
            } else { 0 }
        }).sum();
        (10 + (self.stats.dexterity - 10) / 2 - armor_penalty + self.buff_bonus("evasion")).max(0)
    }

    // ── Ability management (spells and maneuvers share the same Spell struct) ──

    fn add_to_ability_list(list: &mut Vec<Spell>, ability: Spell, tui: &mut Tui) {
        if list.iter().any(|a| a.name == ability.name) {
            tui.println(&format!("You already know {}.", ability.name.cyan()));
            return;
        }
        tui.println(&format!("{} {}!",
            "You have learned".yellow(),
            ability.name.cyan().bold()));
        tui.println(&format!("   {}", ability.description.dimmed()));
        list.push(ability);
    }

    pub fn learn_spell(&mut self, spell: Spell, tui: &mut Tui) {
        Self::add_to_ability_list(&mut self.known_spells, spell, tui);
    }

    pub fn learn_maneuver(&mut self, m: Spell, tui: &mut Tui) {
        Self::add_to_ability_list(&mut self.known_maneuvers, m, tui);
    }

    fn find_in_list<'a>(list: &'a [Spell], name: &str) -> Option<&'a Spell> {
        let lower = name.to_lowercase();
        list.iter().find(|a| a.name.to_lowercase().contains(&lower))
    }

    pub fn get_spell(&self, name: &str) -> Option<&Spell> {
        Self::find_in_list(&self.known_spells, name)
    }

    pub fn get_maneuver(&self, name: &str) -> Option<&Spell> {
        Self::find_in_list(&self.known_maneuvers, name)
    }

    pub fn get_ability(&self, name: &str) -> Option<&Spell> {
        self.get_spell(name).or_else(|| self.get_maneuver(name))
    }

    fn parse_prefix_and_target(list: &[Spell], args: &str) -> Option<(String, String)> {
        let lower = args.trim().to_lowercase();
        let mut best_name   = String::new();
        let mut best_target = String::new();
        let mut best_len    = 0usize;
        for ability in list {
            let name_lower = ability.name.to_lowercase();
            if lower.starts_with(&name_lower) && name_lower.len() > best_len {
                best_len    = name_lower.len();
                best_name   = ability.name.clone();
                best_target = lower[name_lower.len()..].trim().to_string();
            }
        }
        if best_len > 0 { Some((best_name, best_target)) } else { None }
    }

    pub fn parse_spell_and_target(&self, args: &str) -> (String, String) {
        Self::parse_prefix_and_target(&self.known_spells, args)
            .unwrap_or_else(|| (args.trim().to_string(), String::new()))
    }

    pub fn parse_maneuver_and_target(&self, args: &str) -> Option<(String, String)> {
        Self::parse_prefix_and_target(&self.known_maneuvers, args)
    }

    pub fn list_maneuvers(&self, tui: &mut Tui) {
        tui.println(&format!("\n{}", "── Known Maneuvers ───────────────────────".bold().white()));
        if self.known_maneuvers.is_empty() {
            tui.println("  (none)");
        } else {
            for m in &self.known_maneuvers {
                let cd = self.spell_cooldown_remaining(&m.name);
                let cd_str = if cd > 0 {
                    format!(" [CD: {} seconds]", cd).red().to_string()
                } else {
                    " [Ready]".green().to_string()
                };
                let tag = if m.combat_only { " [combat]".dimmed().to_string() } else { String::new() };
                tui.println(&format!("  {} {}  {} MP  {}{}{}",
                    "◆".yellow(),
                    m.name.yellow().bold(),
                    m.mp_cost.to_string().yellow(),
                    m.description.dimmed(),
                    tag,
                    cd_str));
            }
            tui.println(&"  Usage: <maneuver> <target>  or  <maneuver> (for buff maneuvers)".dimmed().to_string());
        }
        tui.println(&format!("  {} MP: {}/{}",
            "Current".dimmed(),
            self.mp.to_string().cyan(),
            self.max_mp.to_string().cyan()));
        tui.println(&"──────────────────────────────────────────".white().to_string());
    }

    pub fn spell_cooldown_remaining(&self, spell_name: &str) -> u32 {
        self.spell_cooldowns.get(spell_name).copied().unwrap_or(0)
    }

    pub fn set_spell_cooldown(&mut self, spell_name: &str, ticks: u32) {
        if ticks == 0 {
            self.spell_cooldowns.remove(spell_name);
        } else {
            self.spell_cooldowns.insert(spell_name.to_string(), ticks);
        }
    }

    /// Tick down all cooldowns and buff durations. Call once per combat tick.
    /// Returns messages for any buffs that expired, to be displayed by the caller.
    pub fn tick_cooldowns(&mut self) -> Vec<String> {
        for val in self.spell_cooldowns.values_mut() {
            *val = val.saturating_sub(1);
        }
        self.spell_cooldowns.retain(|_, v| *v > 0);

        for buff in self.active_buffs.iter_mut() {
            buff.remaining_ticks = buff.remaining_ticks.saturating_sub(1);
        }
        let expired: Vec<String> = self.active_buffs.iter()
            .filter(|b| b.remaining_ticks == 0)
            .map(|b| format!("  {} Your {} buff has worn off.", "↓".dimmed(), b.stat.dimmed()))
            .collect();
        self.active_buffs.retain(|b| b.remaining_ticks > 0);
        expired
    }

    /// Generalised buff lookup: returns sum of all active buffs for the named stat.
    pub fn buff_bonus(&self, stat: &str) -> i32 {
        self.active_buffs.iter()
            .filter(|b| b.stat == stat && b.remaining_ticks > 0)
            .map(|b| b.amount.max(0))
            .sum()
    }

    /// Returns the current defense bonus from active buffs (delegates to buff_bonus).
    pub fn buff_defense(&self) -> u32 {
        self.buff_bonus("defense").max(0) as u32
    }

    /// Try to improve a skill by 1 point (~10% chance per call, capped at 100).
    pub fn try_train_skill(&mut self, name: &str) {
        let entry = self.skills.entry(name.to_string()).or_insert(0);
        if *entry < 100 && rand::thread_rng().gen_range(0..10) == 0 {
            *entry += 1;
        }
    }

    /// Tick out-of-combat poison effects for the given number of regen intervals.
    /// Returns formatted messages to display (damage dealt, poison expiry).
    pub fn apply_world_effects(&mut self, intervals: u64) -> Vec<String> {
        let mut msgs = Vec::new();
        if intervals == 0 || self.active_poisons.is_empty() { return msgs; }

        let mut total_damage = 0i32;
        for poison in self.active_poisons.iter_mut() {
            let ticks_to_apply = (intervals as u32).min(poison.remaining_ticks);
            if ticks_to_apply > 0 {
                let dmg = (poison.damage_per_tick * ticks_to_apply) as i32;
                total_damage += dmg;
                msgs.push(format!("  Poison ({}) deals {} damage.",
                    poison.name.red(), dmg.to_string().red()));
                poison.remaining_ticks -= ticks_to_apply;
                if poison.remaining_ticks == 0 {
                    msgs.push(format!("  The {} has worn off.", poison.name.dimmed()));
                }
            }
        }
        if total_damage > 0 {
            self.hp -= total_damage;
        }
        self.active_poisons.retain(|p| p.remaining_ticks > 0);
        msgs
    }

    /// Passively regenerate HP and MP for the given number of regen intervals.
    pub fn apply_regen(&mut self, intervals: u64) {
        if intervals == 0 { return; }
        let hp_rate = (1 + crate::combat::stat_mod(self.stats.constitution)).max(1) as i32;
        let mp_rate = (1 + crate::combat::stat_mod(self.stats.charisma)).max(1) as i32;
        self.hp = (self.hp + hp_rate * intervals as i32).min(self.max_hp);
        self.mp = (self.mp + mp_rate * intervals as i32).min(self.max_mp);
    }

    /// Show the player's current skill list.
    pub fn list_skills(&self, tui: &mut Tui) {
        tui.println(&format!("\n{}", "── Skills ────────────────────────────────".bold().white()));
        if self.skills.is_empty() {
            tui.println("  (none)");
        } else {
            let mut skill_list: Vec<(&String, &u32)> = self.skills.iter().collect();
            skill_list.sort_by_key(|(k, _)| k.as_str());
            for (name, level) in &skill_list {
                let bar = "█".repeat((*level / 10) as usize);
                tui.println(&format!("  {:20} {:3}  {}",
                    name.cyan(), level.to_string().yellow(), bar.green()));
            }
        }
        if self.skill_points > 0 {
            tui.println(&format!("\n  Unspent skill points: {}", self.skill_points.to_string().yellow()));
        }
        tui.println(&"──────────────────────────────────────────".white().to_string());
    }

    /// Use any out-of-combat ability (spell or buff maneuver) by name.
    pub fn use_ability_world(&mut self, spell_name: &str, tui: &mut Tui) -> bool {
        let spell = match self.get_ability(spell_name) {
            Some(s) => s.clone(),
            None => {
                tui.println(&format!("You don't know a spell called '{}'.", spell_name));
                return false;
            }
        };

        if spell.combat_only {
            tui.println(&format!("{} requires the heat of combat to cast.", spell.name.cyan()));
            return false;
        }

        let cd = self.spell_cooldown_remaining(&spell.name);
        if cd > 0 {
            tui.println(&format!("{} is still on cooldown ({} seconds remaining).",
                spell.name.cyan(), cd));
            return false;
        }

        if self.mp < spell.mp_cost as i32 {
            tui.println(&format!("Not enough MP to cast {} ({} needed, {} available).",
                spell.name.cyan(),
                spell.mp_cost.to_string().yellow(),
                self.mp.to_string().yellow()));
            return false;
        }

        self.mp -= spell.mp_cost as i32;
        self.set_spell_cooldown(&spell.name.clone(), spell.cooldown_ticks);

        let scaling_stat = match spell.scaling_stat {
            SpellStat::Intelligence => self.stats.intelligence,
            SpellStat::Wisdom       => self.stats.wisdom,
            SpellStat::Strength     => self.stats.strength,
            SpellStat::Dexterity    => self.stats.dexterity,
        };
        let skill_lvl  = *self.skills.get(&spell.name).unwrap_or(&0) as i32;
        let skill_bonus = skill_lvl / 8;
        let stat_bonus  = crate::combat::stat_mod(scaling_stat).max(0);

        match &spell.effect {
            SpellEffect::Heal { amount } => {
                let total_heal = (*amount as i32 + skill_bonus + stat_bonus).max(1);
                let healed = total_heal.min(self.max_hp - self.hp);
                self.hp = (self.hp + total_heal).min(self.max_hp);
                tui.println(&format!("{} {} {} {}  {}",
                    spell.name.cyan().bold(),
                    "restores".white(),
                    healed.to_string().green(),
                    "HP.".white(),
                    health_bar(self.hp, self.max_hp)));
                self.try_train_skill(&spell.name.clone());
            }
            SpellEffect::Buff { stat, amount, duration_ticks } => {
                tui.println(&format!("{} {} {} for {} ticks.",
                    spell.name.cyan().bold(),
                    "grants".white(),
                    format!("+{} {}", amount, stat).green(),
                    duration_ticks));
                self.active_buffs.push(ActiveBuff {
                    stat: stat.clone(),
                    amount: *amount,
                    remaining_ticks: *duration_ticks,
                });
                self.try_train_skill(&spell.name.clone());
            }
            SpellEffect::Absorb { amount } => {
                let total = (*amount as i32 + skill_bonus + stat_bonus).max(1);
                self.absorb_shield += total;
                tui.println(&format!("{} — a magical barrier forms, absorbing up to {} damage.",
                    spell.name.cyan().bold(), total.to_string().cyan()));
                self.try_train_skill(&spell.name.clone());
            }
            SpellEffect::Unlock => {
                // Unlock is handled via the 'knock <direction>' command, not by casting the spell directly.
                tui.println(&format!("{}: use 'knock <direction>' to unlock a door.",
                    spell.name.cyan()));
                // Refund MP since Unlock requires a direction argument
                self.mp = (self.mp + spell.mp_cost as i32).min(self.max_mp);
                self.spell_cooldowns.remove(&spell.name);
                return false;
            }
            _ => {
                tui.println(&format!("{} requires the heat of combat to cast.", spell.name.cyan()));
                self.mp = (self.mp + spell.mp_cost as i32).min(self.max_mp);
                self.spell_cooldowns.remove(&spell.name);
                return false;
            }
        }

        tui.println(&format!("  {} {} MP remaining.", "MP:".dimmed(), self.mp.to_string().cyan()));
        true
    }

    pub fn list_spells(&self, tui: &mut Tui) {
        tui.println(&format!("\n{}", "── Known Spells ──────────────────────────".bold().white()));
        if self.known_spells.is_empty() {
            tui.println("  (none)");
        } else {
            for spell in &self.known_spells {
                let cd = self.spell_cooldown_remaining(&spell.name);
                let cd_str = if cd > 0 {
                    format!(" [CD: {} seconds]", cd).red().to_string()
                } else {
                    " [Ready]".green().to_string()
                };
                let combat_tag = if spell.combat_only {
                    " [combat]".dimmed().to_string()
                } else {
                    String::new()
                };
                tui.println(&format!("  {} {}  {} MP  {}{}{}",
                    "◆".cyan(),
                    spell.name.cyan().bold(),
                    spell.mp_cost.to_string().yellow(),
                    spell.description.dimmed(),
                    combat_tag,
                    cd_str));
            }
        }
        tui.println(&format!("  {} MP: {}/{}",
            "Current".dimmed(),
            self.mp.to_string().cyan(),
            self.max_mp.to_string().cyan()));
        tui.println(&"──────────────────────────────────────────".white().to_string());
    }

    // ── Everything else ───────────────────────────────────────────────────────

    pub fn print_stats(&self, tui: &mut Tui) {
        tui.println(&format!("\n{}", "──────────────────────────────────────────".white()));
        tui.println(&format!("  {} the {} {}",
            self.name.bold().white(),
            self.race.name.yellow(),
            self.class.name.cyan()));
        tui.println(&format!("  Level: {}  |  XP: {}/{}",
            self.level.to_string().white(),
            self.experience,
            self.level * 100));
        tui.println(&format!("  HP: {}/{}  {}  |  MP: {}/{}  {}",
            self.hp, self.max_hp,
            health_bar(self.hp, self.max_hp),
            self.mp, self.max_mp,
            health_bar(self.mp, self.max_mp)));
        tui.println(&format!("  STR: {}  DEX: {}  INT: {}  CON: {}  CHA: {}  WIS: {}",
            self.stats.strength, self.stats.dexterity, self.stats.intelligence,
            self.stats.constitution, self.stats.charisma, self.stats.wisdom));
        let (dmin, dmax) = self.equipment.weapon_damage();
        let spd = self.equipment.weapon_speed();
        let def = self.equipment.total_defense() + self.buff_defense();
        tui.println(&format!(
            "  Damage: {}-{}  |  Speed: {}  |  Defense: {}{}  |  Accuracy: {}  |  Evasion: {}",
            dmin, dmax, spd, def,
            if self.buff_defense() > 0 {
                format!(" (+{} buffed)", self.buff_defense()).green().to_string()
            } else { String::new() },
            self.accuracy(),
            self.evasion()));
        if !self.known_spells.is_empty() {
            let spell_names: Vec<&str> = self.known_spells.iter().map(|s| s.name.as_str()).collect();
            tui.println(&format!("  Spells: {}", spell_names.join(", ").cyan()));
        }
        if !self.known_maneuvers.is_empty() {
            let names: Vec<&str> = self.known_maneuvers.iter().map(|m| m.name.as_str()).collect();
            tui.println(&format!("  Maneuvers: {}", names.join(", ").yellow()));
        }
        // Skills
        if !self.skills.is_empty() {
            let mut skill_list: Vec<(&String, &u32)> = self.skills.iter().collect();
            skill_list.sort_by_key(|(k, _)| k.as_str());
            let skill_strs: Vec<String> = skill_list.iter()
                .map(|(k, v)| format!("{} {}", k.cyan(), v.to_string().yellow()))
                .collect();
            tui.println(&format!("  Skills: {}", skill_strs.join("  ")));
        }
        // Active buffs
        if !self.active_buffs.is_empty() {
            tui.println("\n  Active Buffs:");
            for b in &self.active_buffs {
                tui.println(&format!("    {}  {:+}  ({} ticks remaining)",
                    b.stat.cyan(), b.amount, b.remaining_ticks));
            }
        }
        // Active poisons
        if !self.active_poisons.is_empty() {
            tui.println("\n  Active Poisons:");
            for p in &self.active_poisons {
                tui.println(&format!("    {}  {} dmg/tick  ({} ticks remaining)",
                    p.name.red(), p.damage_per_tick, p.remaining_ticks));
            }
        }
        tui.println(&"──────────────────────────────────────────".white().to_string());
    }

    pub fn gain_experience(&mut self, xp: u32, tui: &mut Tui) {
        self.experience += xp;
        let xp_needed = self.level * 100;
        if self.experience >= xp_needed {
            self.experience -= xp_needed;
            self.level_up(tui);
        }
    }

    fn level_up(&mut self, tui: &mut Tui) {
        self.level += 1;
        let hp_gain = (self.class.hp_per_level as i32 + ((self.stats.constitution - 10) / 2)).max(1);
        self.max_hp += hp_gain;
        self.hp = self.max_hp;
        self.max_mp += 5 + ((self.stats.intelligence - 10) / 2);
        self.mp = self.max_mp;
        tui.println(&format!("\n{}", "-- LEVEL UP! --".yellow().bold()));
        tui.println(&format!("   You are now level {}!", self.level.to_string().white().bold()));
        tui.println(&format!("   HP +{}  |  You have 2 stat points to allocate.", hp_gain));
        allocate_stat_points(&mut self.stats, 2, tui);

        // Skill point allocation
        self.skill_points += 3;
        tui.println(&format!("   You have {} skill points to allocate.", 3.to_string().yellow()));
        allocate_skill_points(&mut self.skills, self.skill_points, tui);
        self.skill_points = 0;

        let new_spells = spell_data::levelup_spells_for(&self.class.name.clone(), self.level);
        for spell in new_spells {
            self.skills.entry(spell.name.clone()).or_insert(15);
            self.learn_spell(spell, tui);
        }
        let new_maneuvers = maneuver_data::levelup_maneuvers_for(&self.class.name.clone(), self.level);
        for m in new_maneuvers {
            self.skills.entry(m.name.clone()).or_insert(15);
            self.learn_maneuver(m, tui);
        }
    }

    pub fn print_worn(&self, tui: &mut Tui) {
        tui.println(&format!("\n{}", "── Equipped Gear ─────────────────────────".bold().white()));
        let slots: &[(&str, &Option<Item>)] = &[
            ("Head     ", &self.equipment.head),
            ("Body     ", &self.equipment.body),
            ("Hands    ", &self.equipment.hands),
            ("Feet     ", &self.equipment.feet),
            ("Main Hand", &self.equipment.main_hand),
            ("Off Hand ", &self.equipment.offhand),
            ("Ring     ", &self.equipment.ring),
            ("Neck     ", &self.equipment.neck),
        ];
        for (label, slot) in slots {
            match slot {
                Some(item) => {
                    let stats = match &item.kind {
                        ItemKind::Weapon { damage_min, damage_max, speed, .. } =>
                            format!("DMG {}-{}  SPD {}", damage_min, damage_max, speed)
                                .dimmed().to_string(),
                        ItemKind::Armor { defense, dodge_penalty, .. } =>
                            format!("DEF +{}  Dodge -{}", defense, dodge_penalty)
                                .dimmed().to_string(),
                        _ => String::new(),
                    };
                    tui.println(&format!("  {} │ {}  {}", label.yellow(), item.name.cyan(), stats));
                }
                None => tui.println(&format!("  {} │ {}", label.yellow(), "— empty —".dimmed())),
            }
        }
        let (dmin, dmax) = self.equipment.weapon_damage();
        let spd = self.equipment.weapon_speed();
        let def = self.equipment.total_defense() + self.buff_defense();
        tui.println(&"──────────────────────────────────────────".white().to_string());
        tui.println(&format!("  Total  │ DMG {}-{}  SPD {}  DEF {}  ACC {}  EVA {}",
            dmin.to_string().cyan(),
            dmax.to_string().cyan(),
            spd.to_string().cyan(),
            def.to_string().cyan(),
            self.accuracy().to_string().cyan(),
            self.evasion().to_string().cyan()));
        tui.println("");
    }

    pub fn equip_item(&mut self, name: &str, tui: &mut Tui) {
        if let Some(item) = self.inventory.remove_item(name) {
            if let Some(slot) = item.equip_slot.clone() {
                let slot_ref = self.equipment.slot_mut(&slot);
                if let Some(old) = slot_ref.take() {
                    self.inventory.items.push(old);
                }
                tui.println(&format!("Equipped: {}", item.name.cyan()));
                *slot_ref = Some(item);
            } else {
                tui.println(&format!("{} cannot be equipped.", item.name));
                self.inventory.items.push(item);
            }
        } else {
            tui.println(&format!("You don't have '{}'.", name));
        }
    }

    pub fn unequip_item(&mut self, name: &str, tui: &mut Tui) {
        let slots: Vec<EquipSlot> = vec![
            EquipSlot::MainHand, EquipSlot::Offhand, EquipSlot::Body,
            EquipSlot::Head, EquipSlot::Hands, EquipSlot::Feet,
            EquipSlot::Ring, EquipSlot::Neck,
        ];
        for slot in &slots {
            let slot_ref = self.equipment.slot_mut(slot);
            if slot_ref.as_ref()
                .map(|i| i.name.to_lowercase().contains(name))
                .unwrap_or(false)
            {
                if let Some(item) = slot_ref.take() {
                    tui.println(&format!("Unequipped: {}", item.name.cyan()));
                    self.inventory.items.push(item);
                    return;
                }
            }
        }
        tui.println(&format!("You don't have '{}' equipped.", name));
    }

    pub fn use_item(&mut self, name: &str, tui: &mut Tui) {
        if let Some(item) = self.inventory.remove_item(name) {
            match &item.kind {
                ItemKind::Consumable { effect } => {
                    let effect = effect.clone();
                    let item_name = item.name.clone();
                    apply_effect(self, &effect, &item_name, tui);
                }
                _ => {
                    tui.println(&format!("You can't use {} like that.", item.name));
                    self.inventory.items.push(item);
                }
            }
        } else {
            tui.println(&format!("You don't have '{}'.", name));
        }
    }

    pub fn is_alive(&self) -> bool { self.hp > 0 }

    pub fn set_sanctuary(&mut self, room_id: &str) {
        self.respawn_room_id = room_id.to_string();
    }

    pub fn respawn(&mut self, tui: &mut Tui) {
        self.current_room_id = self.respawn_room_id.clone();
        self.hp = self.max_hp;
        self.mp = self.max_mp;
        self.active_buffs.clear();
        self.spell_cooldowns.clear();
        self.active_poisons.clear();
        self.weapon_poison = None;

        let gold_lost = (self.inventory.gold as f32 * 0.2) as u32;
        self.inventory.gold = self.inventory.gold.saturating_sub(gold_lost);

        tui.println(&"\n╔══════════════════════════════════╗".red().to_string());
        tui.println(&"║           YOU HAVE DIED           ║".red().bold().to_string());
        tui.println(&"╚══════════════════════════════════╝".red().to_string());
        tui.println("");
        if gold_lost > 0 {
            tui.println(&format!(
                "  {} gold slips from your lifeless hand as strangers rifle your pockets.",
                gold_lost.to_string().yellow()));
        }
        tui.println(&format!("  You wake up at {}.",
            self.respawn_room_id.replace('_', " ").cyan()));
        tui.println("  HP and MP have been restored.\n");
    }

}

fn apply_effect(character: &mut Character, effect: &str, item_name: &str, tui: &mut Tui) {
    let parts: Vec<&str> = effect.split(':').collect();
    match parts[0] {
        "heal" => {
            let amount: i32 = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
            character.hp = (character.hp + amount).min(character.max_hp);
            tui.println(&format!("You recover {} HP. ({}/{})",
                amount.to_string().green(), character.hp, character.max_hp));
        }
        "mana" => {
            let amount: i32 = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
            character.mp = (character.mp + amount).min(character.max_mp);
            tui.println(&format!("You recover {} MP. ({}/{})",
                amount.to_string().cyan(), character.mp, character.max_mp));
        }
        "flee" => {
            tui.println("You wave the smoke bomb around. Nothing to escape from.");
        }
        "cure" => {
            let had_poison = !character.active_poisons.is_empty() || character.weapon_poison.is_some();
            character.active_poisons.clear();
            character.weapon_poison = None;
            if had_poison {
                tui.println("You feel the poison leave your body. Your weapon coating dissolves.");
            } else {
                tui.println("You feel refreshed. (No active poisons to cure.)");
            }
        }
        "poison" => {
            // Format: "poison:dmg_per_tick:duration" or "poison:dmg:dur:stat:amount"
            let dmg_per_tick: u32 = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(2);
            let duration:     u32 = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(5);
            let stat:   Option<String> = parts.get(3).map(|s| s.to_string());
            let stat_amount: i32 = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);

            let poison = ActivePoison {
                name: item_name.to_string(),
                damage_per_tick: dmg_per_tick,
                remaining_ticks: duration,
                stat,
                stat_amount,
            };

            if character.weapon_poison.is_some() {
                tui.println(&format!("Your weapon was already coated. The old poison is replaced."));
            } else {
                tui.println(&format!("You coat your weapon in {}. It will apply on your next hit.",
                    item_name.cyan()));
            }
            character.weapon_poison = Some(poison);
            // Train Poisons skill
            character.try_train_skill("Poisons");
        }
        _ => tui.println("The item has an unknown effect."),
    }
}

fn allocate_stat_points(stats: &mut Stats, mut points: u32, tui: &mut Tui) {
    while points > 0 {
        tui.println(&format!("\n  Stat points remaining: {}", points.to_string().yellow()));
        tui.println(&format!(
            "  [1] STR ({})  [2] DEX ({})  [3] INT ({})  [4] CON ({})  [5] CHA ({})  [6] WIS ({})",
            stats.strength, stats.dexterity, stats.intelligence,
            stats.constitution, stats.charisma, stats.wisdom));
        let input = tui.read_line();
        match input.trim() {
            "1" => { stats.strength     += 1; points -= 1;
                     tui.println(&format!("  STR increased to {}!", stats.strength)); }
            "2" => { stats.dexterity    += 1; points -= 1;
                     tui.println(&format!("  DEX increased to {}!", stats.dexterity)); }
            "3" => { stats.intelligence += 1; points -= 1;
                     tui.println(&format!("  INT increased to {}!", stats.intelligence)); }
            "4" => { stats.constitution += 1; points -= 1;
                     tui.println(&format!("  CON increased to {}!", stats.constitution)); }
            "5" => { stats.charisma     += 1; points -= 1;
                     tui.println(&format!("  CHA increased to {}!", stats.charisma)); }
            "6" => { stats.wisdom       += 1; points -= 1;
                     tui.println(&format!("  WIS increased to {}!", stats.wisdom)); }
            _   => tui.println("  Invalid choice. Enter 1-6."),
        }
    }
}

fn allocate_skill_points(skills: &mut HashMap<String, u32>, mut points: u32, tui: &mut Tui) {
    while points > 0 {
        tui.println(&format!("\n  Skill points remaining: {}", points.to_string().yellow()));
        let mut skill_list: Vec<(&String, &u32)> = skills.iter().collect();
        skill_list.sort_by_key(|(k, _)| k.as_str());
        for (name, level) in &skill_list {
            tui.println(&format!("    {} — {}", name.cyan(), level.to_string().yellow()));
        }
        tui.println("  Type a skill name to improve it (or 'skip' to skip):");
        let input = tui.read_line();
        let trimmed = input.trim().to_lowercase();
        if trimmed == "skip" { break; }
        let matched_key: Option<String> = skills.keys()
            .find(|k| k.to_lowercase() == trimmed || k.to_lowercase().contains(&trimmed))
            .cloned();
        if let Some(key) = matched_key {
            let val = skills.get_mut(&key).unwrap();
            if *val < 100 {
                *val += 1;
                tui.println(&format!("  {} increased to {}!", key.cyan(), (*val).to_string().yellow()));
                points -= 1;
            } else {
                tui.println(&format!("  {} is already at maximum (100).", key.cyan()));
            }
        } else {
            tui.println("  Unknown skill. Type the skill name exactly as shown.");
        }
    }
}

/// Populate starting skills based on class and grant the racial skill.
/// Called after all spells/maneuvers are learned so ability skills are included.
fn init_skills(character: &mut Character) {
    match character.class.name.as_str() {
        "Fighter" => {
            character.skills.insert("Heavy Weapons".to_string(), 25);
            character.skills.insert("Light Weapons".to_string(), 10);
            character.skills.insert("Medium Armor".to_string(), 20);
            character.skills.insert("Heavy Armor".to_string(), 10);
        }
        "Rogue" => {
            character.skills.insert("Light Weapons".to_string(), 25);
            character.skills.insert("Heavy Weapons".to_string(), 5);
            character.skills.insert("Light Armor".to_string(), 25);
            character.skills.insert("Lockpicking".to_string(), 15);
            character.skills.insert("Poisons".to_string(), 15);
        }
        "Wizard" => {
            character.skills.insert("Wands".to_string(), 20);
            character.skills.insert("Staves".to_string(), 15);
        }
        "Cleric" => {
            character.skills.insert("Heavy Weapons".to_string(), 20);
            character.skills.insert("Light Armor".to_string(), 15);
            character.skills.insert("Medium Armor".to_string(), 20);
        }
        _ => {}
    }
    // Racial skill
    character.skills.insert(character.race.racial_skill_name.clone(), 15);
    // Ability skills (spells + maneuvers) seeded at 15 if not already set
    let spell_names: Vec<String> = character.known_spells.iter().map(|s| s.name.clone()).collect();
    let maneuver_names: Vec<String> = character.known_maneuvers.iter().map(|m| m.name.clone()).collect();
    for name in spell_names.into_iter().chain(maneuver_names) {
        character.skills.entry(name).or_insert(15);
    }
}

pub fn create_character(tui: &mut Tui) -> Character {
    use crate::data::items;

    tui.println("\nEnter your character's name:");
    let name = tui.read_line();
    let name = name.trim().to_string();

    let race = Race::select(tui);
    let class = Class::select(tui);

    let mut stats = Stats::base();
    stats.apply_race(&race);

    tui.println("\nYou have 15 stat points to allocate.");
    allocate_stat_points(&mut stats, 15, tui);

    let max_hp = (class.hp_per_level as i32 + ((stats.constitution - 10) / 2)).max(6);
    let max_mp = (10 + ((stats.intelligence - 10) / 2)).max(1);

    // Universal starting items for all classes
    let mut inventory = Inventory::new(100);
    inventory.gold = 12;
    inventory.items.push(items::health_potion());
    inventory.items.push(items::mana_potion());

    // ── Guaranteed starting spells & maneuvers (class baseline) ────────────────
    let starting_spells     = spell_data::starting_spells_for(&class.name);
    let starting_maneuvers  = maneuver_data::starting_maneuvers_for(&class.name);

    // ── Kit-specific items, spells, and maneuvers (collected below) ────────────
    let mut kit_items:     Vec<Item>  = Vec::new();
    let mut kit_spells:    Vec<Spell> = Vec::new();
    let mut kit_maneuvers: Vec<Spell> = Vec::new();

    match class.name.as_str() {
        "Fighter" => {
            // ── Weapon kit ────────────────────────────────────────────────────
            tui.println("\n── Fighter Kit ──────────────────────────────────────");
            tui.println("  [A] Two-Handed Warrior — Greatsword, high damage");
            tui.println("  [B] Sword & Shield     — Iron Sword and Wooden Shield");
            tui.println("  [C] Dual Wield         — Two Short Swords, fast attacks");
            tui.println("─────────────────────────────────────────────────────");

            let kit = loop {
                let input = tui.read_line();
                match input.trim().to_lowercase().as_str() {
                    "a" | "1" => break 'A',
                    "b" | "2" => break 'B',
                    "c" | "3" => break 'C',
                    _ => tui.println("  Enter A, B, or C."),
                }
            };

            match kit {
                'A' => {
                    tui.println("  → Two-Handed: Greatsword + Leather Armor");
                    kit_items.push(items::greatsword());
                    kit_items.push(items::leather_armor());
                    tui.println("\n── Starting Maneuver ─────────────────────────────");
                    tui.println("  [1] Battlecry   — War cry that hardens your defenses");
                    tui.println("  [2] Power Attack — Wind up for a devastating overhead swing");
                    tui.println("─────────────────────────────────────────────────────");
                    let choice = loop {
                        let input = tui.read_line();
                        match input.trim() {
                            "1" => break maneuver_data::battlecry(),
                            "2" => break maneuver_data::power_attack(),
                            _ => tui.println("  Enter 1 or 2."),
                        }
                    };
                    kit_maneuvers.push(maneuver_data::cleave());
                    kit_maneuvers.push(choice);
                }
                'B' => {
                    tui.println("  → Sword & Shield: Iron Sword + Wooden Shield + Leather Armor");
                    kit_items.push(items::iron_sword());
                    kit_items.push(items::wooden_shield());
                    kit_items.push(items::leather_armor());
                    tui.println("\n── Starting Maneuver ─────────────────────────────");
                    tui.println("  [1] Cleave      — Brutal downward strike through armor");
                    tui.println("  [2] Battlecry   — War cry that hardens your defenses");
                    tui.println("─────────────────────────────────────────────────────");
                    let choice = loop {
                        let input = tui.read_line();
                        match input.trim() {
                            "1" => break maneuver_data::cleave(),
                            "2" => break maneuver_data::battlecry(),
                            _ => tui.println("  Enter 1 or 2."),
                        }
                    };
                    kit_maneuvers.push(maneuver_data::bash());
                    kit_maneuvers.push(choice);
                }
                'C' => {
                    tui.println("  → Dual Wield: Two Short Swords + Leather Vest");
                    kit_items.push(items::short_sword());
                    kit_items.push(items::short_sword_offhand());
                    kit_items.push(items::leather_vest());
                    tui.println("\n── Starting Maneuver ─────────────────────────────");
                    tui.println("  [1] Cleave      — Brutal downward strike through armor");
                    tui.println("  [2] Battlecry   — War cry that hardens your defenses");
                    tui.println("─────────────────────────────────────────────────────");
                    let choice = loop {
                        let input = tui.read_line();
                        match input.trim() {
                            "1" => break maneuver_data::cleave(),
                            "2" => break maneuver_data::battlecry(),
                            _ => tui.println("  Enter 1 or 2."),
                        }
                    };
                    kit_maneuvers.push(maneuver_data::twin_strike());
                    kit_maneuvers.push(choice);
                }
                _ => unreachable!(),
            }
        }

        "Rogue" => {
            kit_items.push(items::daggers());
            kit_items.push(items::leather_vest());
            kit_items.push(items::smoke_bomb());

            tui.println("\n── Additional Maneuver ───────────────────────────────");
            tui.println("  [1] Off Guard  — Feint that reduces enemy defense");
            tui.println("  [2] Strike     — Quick precise strike to vulnerable spots");
            tui.println("  [3] Backstab   — Strike a vital spot for massive damage");
            tui.println("─────────────────────────────────────────────────────");
            let choice = loop {
                let input = tui.read_line();
                match input.trim() {
                    "1" => break maneuver_data::off_guard(),
                    "2" => break maneuver_data::strike(),
                    "3" => break maneuver_data::backstab(),
                    _ => tui.println("  Enter 1, 2, or 3."),
                }
            };
            kit_maneuvers.push(choice);
        }

        "Wizard" => {
            tui.println("\n── Wizard Arcane Focus ──────────────────────────────");
            tui.println("  [A] Staff  — High damage, slower auto-attacks (INT scaling)");
            tui.println("  [B] Wand & Orb — Fast attacks, better accuracy, lower damage");
            tui.println("─────────────────────────────────────────────────────");

            let kit = loop {
                let input = tui.read_line();
                match input.trim().to_lowercase().as_str() {
                    "a" | "1" => break 'A',
                    "b" | "2" => break 'B',
                    _ => tui.println("  Enter A or B."),
                }
            };

            kit_items.push(items::mage_robes());
            match kit {
                'A' => {
                    tui.println("  → Staff + Mage Robes");
                    kit_items.push(items::apprentice_staff());
                }
                'B' => {
                    tui.println("  → Wand + Arcane Orb + Mage Robes");
                    kit_items.push(items::apprentice_wand());
                    kit_items.push(items::orb());
                }
                _ => unreachable!(),
            }

            let spell_pool = vec![
                ("Shock Bolt",  "Crackling bolt of lightning",          spell_data::shock_bolt()),
                ("Flare Bolt",  "Blazing burst of fire, high damage",   spell_data::flare_bolt()),
                ("Chill Bolt",  "Piercing shard of frost",              spell_data::chill_bolt()),
                ("Arcane Bolt", "Reliable bolt of pure arcane energy",  spell_data::arcane_bolt()),
                ("Shield",      "Magical barrier that absorbs damage",  spell_data::shield_spell()),
            ];
            tui.println("\n── Choose 2 Starting Spells ─────────────────────────");
            for (i, (name, desc, _)) in spell_pool.iter().enumerate() {
                tui.println(&format!("  [{}] {} — {}", i + 1, name, desc));
            }
            tui.println("─────────────────────────────────────────────────────");
            tui.println("  Pick your first spell:");
            let first_idx = loop {
                let input = tui.read_line();
                if let Ok(n) = input.trim().parse::<usize>() {
                    if n >= 1 && n <= spell_pool.len() { break n - 1; }
                }
                tui.println(&format!("  Enter 1–{}.", spell_pool.len()));
            };
            kit_spells.push(spell_pool[first_idx].2.clone());
            tui.println("  Pick your second spell (different from first):");
            let second_idx = loop {
                let input = tui.read_line();
                if let Ok(n) = input.trim().parse::<usize>() {
                    if n >= 1 && n <= spell_pool.len() && n - 1 != first_idx {
                        break n - 1;
                    } else if n >= 1 && n <= spell_pool.len() && n - 1 == first_idx {
                        tui.println("  That spell is already chosen.");
                        continue;
                    }
                }
                tui.println(&format!("  Enter 1–{}.", spell_pool.len()));
            };
            kit_spells.push(spell_pool[second_idx].2.clone());
        }

        "Cleric" => {
            tui.println("\n── Cleric Weapon & Focus ────────────────────────────");
            tui.println("  [A] Mace & Shield  — Sturdy melee with strong defense");
            tui.println("  [B] Talisman & Shield — Sacred relic that amplifies divine magic");
            tui.println("─────────────────────────────────────────────────────");

            let kit = loop {
                let input = tui.read_line();
                match input.trim().to_lowercase().as_str() {
                    "a" | "1" => break 'A',
                    "b" | "2" => break 'B',
                    _ => tui.println("  Enter A or B."),
                }
            };

            match kit {
                'A' => {
                    tui.println("  → Mace + Wooden Shield + Chain Mail");
                    kit_items.push(items::mace());
                    kit_items.push(items::wooden_shield());
                    kit_items.push(items::chain_mail());
                }
                'B' => {
                    tui.println("  → Talisman + Wooden Shield + Chain Mail");
                    kit_items.push(items::talisman());
                    kit_items.push(items::wooden_shield());
                    kit_items.push(items::chain_mail());
                }
                _ => unreachable!(),
            }

            tui.println("\n── Choose an Additional Ability ──────────────────────");
            tui.println("  [1] Bash        (maneuver) — Shield slam that stuns the enemy");
            tui.println("  [2] Divine Bolt  (spell)   — Bolt of holy energy vs. unholy foes");
            tui.println("  [3] Light        (spell)   — Illuminate and sharpen your awareness");
            tui.println("─────────────────────────────────────────────────────");
            loop {
                let input = tui.read_line();
                match input.trim() {
                    "1" => { kit_maneuvers.push(maneuver_data::bash()); break; }
                    "2" => { kit_spells.push(spell_data::divine_bolt()); break; }
                    "3" => { kit_spells.push(spell_data::light()); break; }
                    _ => tui.println("  Enter 1, 2, or 3."),
                }
            }
        }

        _ => {}
    }

    let mut character = Character {
        name,
        race: race.clone(),
        class,
        level: 1,
        experience: 0,
        hp: max_hp,
        max_hp,
        mp: max_mp,
        max_mp,
        stats,
        inventory,
        equipment: Equipment::empty(),
        current_room_id: "tutorial_hall".to_string(),
        respawn_room_id: "tutorial_hall".to_string(),
        last_regen_tick: 0,
        known_spells: Vec::new(),
        spell_cooldowns: HashMap::new(),
        active_buffs: Vec::new(),
        known_maneuvers: Vec::new(),
        absorb_shield: 0,
        quest_log: QuestLog::default(),
        skills: HashMap::new(),
        skill_points: 0,
        active_poisons: Vec::new(),
        weapon_poison: None,
    };

    // Add kit items to inventory
    for item in kit_items {
        character.inventory.items.push(item);
    }

    // Learn starting spells
    let all_starting_spells: Vec<_> = starting_spells.into_iter().chain(kit_spells).collect();
    if !all_starting_spells.is_empty() {
        tui.println("\n── Starting Spells ───────────────────────");
        for spell in all_starting_spells {
            character.learn_spell(spell, tui);
        }
    }

    // Learn starting maneuvers
    let all_starting_maneuvers: Vec<_> = starting_maneuvers.into_iter().chain(kit_maneuvers).collect();
    if !all_starting_maneuvers.is_empty() {
        tui.println("\n── Starting Maneuvers ────────────────────");
        for m in all_starting_maneuvers {
            character.learn_maneuver(m, tui);
        }
    }

    // Grant racial maneuver
    tui.println("\n── Racial Ability ────────────────────────");
    if let Some(racial) = maneuver_data::racial_maneuver_for(&race.racial_maneuver_id) {
        character.learn_maneuver(racial, tui);
    }

    // Initialize skills based on class and race (must happen after all abilities learned)
    init_skills(&mut character);

    // Auto-equip all gear
    tui.println("\n── Auto-equipping starting gear ──");
    let item_names: Vec<String> = character.inventory.items.iter()
        .map(|i| i.name.clone())
        .collect();
    for name in item_names {
        let has_slot = character.inventory.find_item(&name)
            .map(|i| i.equip_slot.is_some())
            .unwrap_or(false);
        if has_slot {
            character.equip_item(&name.clone(), tui);
        }
    }

    tui.println("\nCharacter created!");
    character.print_stats(tui);
    character
}
