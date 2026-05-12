//! Real-time combat engine.
//!
//! # Ability dispatch
//! Both spells and maneuvers are `Spell` objects (see `spell.rs`). When the
//! player types an ability name in combat, `parse_combat_input` routes it to
//! `handle_player_action`, which calls `try_cast_ability`. That function uses
//! `player.get_ability()` — a single lookup that searches `known_spells` then
//! `known_maneuvers` — so the rest of the combat code never needs to
//! distinguish between the two.
//!
//! # Timing
//! One world tick = `TICK_MS` milliseconds. Both the player auto-attack timer
//! and the enemy attack timer count down in ticks. Stun consumes the enemy's
//! *attack opportunities* (timer fires but attack is skipped), not raw ticks.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use rand::Rng;
use colored::Colorize;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crate::character::{Character, ActivePoison, ActiveBuff};
use crate::item::WeaponType;
use crate::npc::Npc;
use crate::spell::{SpellEffect, SpellStat};
use crate::tui::Tui;
use crate::ui;

/// Stat modifier for combat damage/healing. Base 8 = +0, every 2 above = +1.
pub fn stat_mod(stat: i32) -> i32 { (stat - 8) / 2 }

/// Map a WeaponType to its governing skill name.
pub fn weapon_skill_name(wtype: &WeaponType) -> &'static str {
    match wtype {
        WeaponType::MeleeHeavy => "Heavy Weapons",
        WeaponType::MeleeLight => "Light Weapons",
        WeaponType::Staff      => "Staves",
        WeaponType::Wand       => "Wands",
    }
}

// ── Input thread (real-time combat only) ──────────────────────────────────────

enum InputEvent {
    Key(char),
    Backspace,
    Line,
}

fn spawn_input_thread() -> mpsc::Receiver<InputEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        loop {
            if event::poll(Duration::from_millis(50)).unwrap_or(false) {
                if let Ok(Event::Key(KeyEvent { code, modifiers, kind: KeyEventKind::Press, .. })) = event::read() {
                    match code {
                        KeyCode::Enter     => { if tx.send(InputEvent::Line).is_err() { break; } }
                        KeyCode::Backspace => { if tx.send(InputEvent::Backspace).is_err() { break; } }
                        KeyCode::Char(c)   => {
                            if modifiers.contains(KeyModifiers::CONTROL) && c == 'c' { break; }
                            if tx.send(InputEvent::Key(c)).is_err() { break; }
                        }
                        _ => {}
                    }
                }
            }
        }
    });
    rx
}

// ── Combat opponent abstraction ───────────────────────────────────────────────

struct CombatOpponent {
    name: String,
    description: String,
    hp: i32,
    max_hp: i32,
    damage_min: u32,
    damage_max: u32,
    defense: u32,
    speed: u32,
    accuracy: u32,
    evasion: u32,
    flee_chance: f32,
    flee_threshold: i32,
    stunned_attacks: u32,
    defense_debuff: i32,
    defense_debuff_attacks: u32,
    /// Poisons currently affecting the opponent (applied by player's weapon coating).
    active_poisons: Vec<ActivePoison>,
    /// Poison the NPC applies on a successful hit against the player.
    npc_poison_on_hit: Option<ActivePoison>,
}

// ── Fight outcome ─────────────────────────────────────────────────────────────

pub enum FightOutcome {
    Victory,
    Defeated,
    PlayerFled,
    OpponentFled,
}

// ── Hit calculation ───────────────────────────────────────────────────────────

fn calc_hit(acc: i32, eva: i32, rng: &mut impl rand::RngCore) -> bool {
    if acc <= 0 { return false; }
    let chance = (acc - eva).clamp(5, 95);
    rng.gen_range(0..100) < chance
}

// ── Status line ───────────────────────────────────────────────────────────────

fn status_line(player: &Character, opp_name: &str) -> String {
    format!(
        "  [vs {}]  {} {}  {}   {} {}  {}   {}",
        opp_name.red().bold(),
        "HP:".dimmed(),
        format!("{}/{}", player.hp, player.max_hp).green(),
        ui::health_bar(player.hp, player.max_hp),
        "MP:".dimmed(),
        format!("{}/{}", player.mp, player.max_mp).cyan(),
        ui::health_bar(player.mp, player.max_mp),
        "[ flee | defend | use <item> | cast <spell> | <maneuver> ]".dimmed(),
    )
}

// ── Player action ─────────────────────────────────────────────────────────────

enum PlayerAction {
    UseItem(String),
    Flee,
    Defend,
    Cast(String),
    Unknown(String),
}

fn parse_combat_input(input: &str) -> Option<PlayerAction> {
    let trimmed = input.trim().to_lowercase();
    if trimmed.is_empty() { return None; }
    let parts: Vec<&str> = trimmed.splitn(2, ' ').collect();
    Some(match parts[0] {
        "flee" | "run" | "escape" => PlayerAction::Flee,
        "defend" | "block" | "d"  => PlayerAction::Defend,
        "use"  => PlayerAction::UseItem(parts.get(1).unwrap_or(&"").to_string()),
        "cast" => PlayerAction::Cast(parts.get(1).unwrap_or(&"").to_string()),
        _      => PlayerAction::Unknown(trimmed.to_string()),
    })
}

const TICK_MS: u64 = 1000;

// ── Shared input dispatcher ───────────────────────────────────────────────────

enum CombatSignal {
    Fled,
    EnemyDead,
    Continue,
}

fn handle_player_action(
    action: PlayerAction,
    player: &mut Character,
    opp: &mut CombatOpponent,
    player_defending: &mut bool,
    rng: &mut impl rand::RngCore,
    tui: &mut Tui,
) -> CombatSignal {
    match action {
        PlayerAction::Flee => {
            if attempt_flee(player, &opp.name, tui) {
                return CombatSignal::Fled;
            }
        }
        PlayerAction::Defend => {
            *player_defending = true;
            tui.println("  You brace for the next attack.");
        }
        PlayerAction::UseItem(n) => {
            if n.is_empty() {
                tui.println("  Use what? Try: use <item name>");
            } else {
                player.use_item(&n, tui);
            }
        }
        PlayerAction::Cast(spell_name) => {
            if spell_name.is_empty() {
                let spell_names: Vec<&str> = player.known_spells.iter().map(|s| s.name.as_str()).collect();
                let m_names: Vec<&str> = player.known_maneuvers.iter().map(|m| m.name.as_str()).collect();
                let msg = if spell_names.is_empty() && m_names.is_empty() {
                    "  You don't know any spells or maneuvers.".to_string()
                } else {
                    let mut parts = Vec::new();
                    if !spell_names.is_empty() { parts.push(format!("Spells: {}", spell_names.join(", ").cyan())); }
                    if !m_names.is_empty() { parts.push(format!("Maneuvers: {}", m_names.join(", ").yellow())); }
                    format!("  {}", parts.join("  "))
                };
                tui.println(&msg);
            } else {
                let (ok, is_flee) = try_cast_ability(player, &spell_name, opp, rng, tui);
                if ok && is_flee  { return CombatSignal::Fled; }
                if ok && opp.hp <= 0 { return CombatSignal::EnemyDead; }
            }
        }
        PlayerAction::Unknown(full_cmd) => {
            if player.get_ability(&full_cmd).is_some() {
                let (ok, fled) = try_cast_ability(player, &full_cmd, opp, rng, tui);
                if ok && fled      { return CombatSignal::Fled; }
                if ok && opp.hp <= 0 { return CombatSignal::EnemyDead; }
            } else {
                tui.println(&format!("  Unknown: '{}'. Try: flee, defend, use, cast, <maneuver>", full_cmd));
            }
        }
    }
    CombatSignal::Continue
}

// ── Unified combat loop ───────────────────────────────────────────────────────

fn run_combat_inner(
    player: &mut Character,
    opp: &mut CombatOpponent,
    tick: &mut u64,
    tui: &mut Tui,
    opening_spell: Option<&str>,
) -> FightOutcome {
    let mut rng = rand::thread_rng();
    let mut input_buf = String::new();
    let mut player_defending = false;

    let status = status_line(player, &opp.name);
    tui.set_status(&status);
    tui.println(&format!("-- {} vs {} --", player.name, opp.name).bold().red().to_string());
    tui.println(&format!("  {}", opp.description.dimmed()));
    tui.println(&format!("  {}", "Commands: flee  defend  use <item>  cast <spell>  <maneuver>".dimmed().italic()));
    tui.println("");

    if let Some(spell_name) = opening_spell {
        if let Some(action) = parse_combat_input(&format!("cast {}", spell_name)) {
            match handle_player_action(action, player, opp, &mut player_defending, &mut rng, tui) {
                CombatSignal::Fled      => { tui.set_status(""); return FightOutcome::PlayerFled; }
                CombatSignal::EnemyDead => { tui.set_status(""); return FightOutcome::Victory; }
                CombatSignal::Continue  => {}
            }
            tui.set_status(&status_line(player, &opp.name));
        }
    }

    let rx = spawn_input_thread();
    let player_weapon_speed = player.equipment.weapon_speed();
    let mut player_timer: u32 = 0;
    let mut enemy_timer: u32 = 0;

    let outcome = 'combat: loop {
        thread::sleep(Duration::from_millis(TICK_MS));
        *tick += 1;

        // Buff/cooldown tick
        for msg in player.tick_cooldowns() {
            tui.println(&msg);
        }

        // Tick opponent poisons
        tick_opponent_poisons(opp, tui);
        if opp.hp <= 0 {
            break 'combat FightOutcome::Victory;
        }

        tui.set_status(&status_line(player, &opp.name));

        // ── Input ─────────────────────────────────────────────────────────────
        while let Ok(ev) = rx.try_recv() {
            match ev {
                InputEvent::Key(c) => {
                    input_buf.push(c);
                    tui.set_input_preview(&input_buf);
                }
                InputEvent::Backspace => {
                    input_buf.pop();
                    tui.set_input_preview(&input_buf);
                }
                InputEvent::Line => {
                    let line = input_buf.clone();
                    input_buf.clear();
                    tui.set_input_preview("");
                    if !line.is_empty() {
                        tui.println(&format!("  {} {}", ">".dimmed(), line.dimmed()));
                    }
                    if let Some(action) = parse_combat_input(&line) {
                        match handle_player_action(
                            action, player, opp, &mut player_defending, &mut rng, tui,
                        ) {
                            CombatSignal::Fled      => break 'combat FightOutcome::PlayerFled,
                            CombatSignal::EnemyDead => break 'combat FightOutcome::Victory,
                            CombatSignal::Continue  => {}
                        }
                    }
                    tui.set_status(&status_line(player, &opp.name));
                }
            }
        }

        // ── Opponent attack ───────────────────────────────────────────────────
        if enemy_timer == 0 {
            if opp.stunned_attacks > 0 {
                opp.stunned_attacks -= 1;
                tui.println(&format!("  {} is stunned and cannot attack!", opp.name.yellow().bold()));
            } else {
                if opp.defense_debuff_attacks > 0 {
                    opp.defense_debuff_attacks -= 1;
                    if opp.defense_debuff_attacks == 0 {
                        tui.println(&format!("  {} shakes off the debuff.", opp.name.yellow()));
                        opp.defense_debuff = 0;
                    }
                }

                let player_evasion = player.evasion();
                if calc_hit(opp.accuracy as i32, player_evasion, &mut rng) {
                    let base = rng.gen_range(opp.damage_min..=opp.damage_max) as i32;
                    let dm  = if player_defending { 2 } else { 1 };
                    let def = (player.equipment.total_defense() + player.buff_defense()) as i32;
                    let mut dmg = (base - (def * dm)).max(1);

                    let mut absorb_msg = String::new();
                    if player.absorb_shield > 0 {
                        let absorbed = dmg.min(player.absorb_shield);
                        player.absorb_shield -= absorbed;
                        dmg -= absorbed;
                        if absorbed > 0 {
                            absorb_msg = format!(" [{} absorbed]", absorbed).cyan().to_string();
                        }
                    }

                    if dmg > 0 {
                        player.hp -= dmg;
                    }
                    let shield = if player_defending {
                        " (blocked)".dimmed().to_string()
                    } else {
                        String::new()
                    };
                    if dmg == 0 {
                        tui.println(&format!("  {} attacks — your barrier absorbs it all!{}",
                            opp.name.red().bold(), absorb_msg));
                    } else {
                        tui.println(&format!("  {} hits you for {} damage.  {}{}{}",
                            opp.name.red().bold(), dmg.to_string().yellow(),
                            ui::health_bar(player.hp.max(0), player.max_hp), shield, absorb_msg));
                    }

                    // Apply NPC poison on hit
                    if let Some(ref poison) = opp.npc_poison_on_hit.clone() {
                        player.active_poisons.push(poison.clone());
                        tui.println(&format!("  {} venom courses through your veins!", opp.name.red()));
                    }
                } else {
                    tui.println(&format!("  {} swings at you but misses!", opp.name.red().bold()));
                }
                player_defending = false;
            }
            enemy_timer = opp.speed;
            tui.set_status(&status_line(player, &opp.name));

            if !player.is_alive() {
                tui.println(&format!("  {} has slain you...", opp.name.red().bold()));
                thread::sleep(Duration::from_millis(1500));
                break 'combat FightOutcome::Defeated;
            }
        } else {
            enemy_timer -= 1;
        }

        // ── Player auto-attack ────────────────────────────────────────────────
        if player_timer == 0 {
            do_player_attack(player, opp, &mut rng, tui);
            player_timer = player_weapon_speed;

            if opp.hp <= 0 {
                break 'combat FightOutcome::Victory;
            }

            if opp.flee_chance > 0.0 && opp.hp <= opp.flee_threshold {
                if rng.gen_range(0.0..1.0_f32) < opp.flee_chance {
                    break 'combat FightOutcome::OpponentFled;
                } else {
                    tui.println(&format!("  {} tries to flee but stumbles!", opp.name.yellow()));
                }
            }
        } else {
            player_timer -= 1;
        }
    };

    tui.set_status("");
    outcome
}

// ── Public combat entry point ─────────────────────────────────────────────────

pub fn run_combat(
    player: &mut Character,
    npc: &mut Npc,
    tick: &mut u64,
    tui: &mut Tui,
    opening_spell: Option<&str>,
) -> FightOutcome {
    let flee_threshold = (npc.max_hp as f32 * 0.3) as i32;
    let mut opp = CombatOpponent {
        name: npc.name.clone(),
        description: npc.description.clone(),
        hp: npc.hp,
        max_hp: npc.max_hp,
        damage_min: npc.damage_min,
        damage_max: npc.damage_max,
        defense: npc.defense,
        speed: npc.speed,
        accuracy: npc.accuracy,
        evasion: npc.evasion,
        flee_chance: npc.flee_chance,
        flee_threshold,
        stunned_attacks: 0,
        defense_debuff: 0,
        defense_debuff_attacks: 0,
        active_poisons: Vec::new(),
        npc_poison_on_hit: npc.poison_on_hit.clone(),
    };
    let outcome = run_combat_inner(player, &mut opp, tick, tui, opening_spell);
    npc.hp = opp.hp;
    outcome
}

// ── Shared helpers ────────────────────────────────────────────────────────────

fn attempt_flee(player: &Character, enemy_name: &str, tui: &mut Tui) -> bool {
    let mut rng = rand::thread_rng();
    let dex_bonus = ((player.stats.dexterity - 10) as f32 * 0.05).max(0.0);
    if rng.gen_range(0.0..1.0_f32) < 0.4 + dex_bonus {
        tui.println(&format!("{}", format!("You escape from {}!", enemy_name).yellow().bold()));
        true
    } else {
        tui.println(&format!("{}", format!("{} cuts off your escape!", enemy_name).red()));
        false
    }
}

/// Tick all poisons on the opponent and apply damage.
fn tick_opponent_poisons(opp: &mut CombatOpponent, tui: &mut Tui) {
    if opp.active_poisons.is_empty() { return; }
    let mut total_dmg = 0i32;
    for poison in opp.active_poisons.iter_mut() {
        if poison.remaining_ticks > 0 {
            total_dmg += poison.damage_per_tick as i32;
            poison.remaining_ticks -= 1;
        }
    }
    if total_dmg > 0 {
        opp.hp -= total_dmg;
        tui.println(&format!("  Poison deals {} damage to {}!  [{}]",
            total_dmg.to_string().red(),
            opp.name.red().bold(),
            format!("{}/{}", opp.hp.max(0), opp.max_hp).dimmed()));
    }
    opp.active_poisons.retain(|p| p.remaining_ticks > 0);
}

/// Resolve the player's automatic weapon attack for one attack-timer tick.
fn do_player_attack(
    player: &mut Character,
    opp: &mut CombatOpponent,
    rng: &mut impl rand::RngCore,
    tui: &mut Tui,
) {
    if !calc_hit(player.accuracy(), opp.evasion as i32, rng) {
        tui.println(&format!("  You swing at {} but miss!", opp.name.red().bold()));
        return;
    }

    let (dmin, dmax) = player.equipment.weapon_damage();
    let wtype = player.equipment.weapon_type();
    let skill_name = weapon_skill_name(&wtype);
    let skill_lvl = *player.skills.get(skill_name).unwrap_or(&0) as i32;
    let skill_bonus = skill_lvl / 8;

    let stat_bonus = match wtype {
        WeaponType::MeleeHeavy => stat_mod(player.stats.strength),
        WeaponType::MeleeLight => stat_mod(player.stats.strength.max(player.stats.dexterity)),
        WeaponType::Staff | WeaponType::Wand => stat_mod(player.stats.intelligence),
    };
    let damage_buff = player.buff_bonus("damage");
    let base  = rng.gen_range(dmin..=dmax) as i32;
    let effective_defense = (opp.defense as i32 - opp.defense_debuff).max(0);
    let total = (base + skill_bonus + stat_bonus + damage_buff - effective_defense).max(1);
    opp.hp -= total;
    tui.println(&format!("  You hit {} for {} damage.  [{}]  {}",
        opp.name.red().bold(),
        total.to_string().white(),
        format!("{}/{}", opp.hp.max(0), opp.max_hp).dimmed(),
        ui::health_bar(opp.hp.max(0), opp.max_hp)));

    // Train weapon skill on hit
    player.try_train_skill(skill_name);

    // Apply weapon poison on successful hit
    if let Some(poison) = player.weapon_poison.take() {
        tui.println(&format!("  The poison takes hold of {}!", opp.name.red().bold()));
        opp.active_poisons.push(poison);
        player.try_train_skill("Poisons");
    }
}

/// Attempt to use any ability (spell or maneuver) during combat.
///
/// Returns `(applied, is_flee)`.
fn try_cast_ability(
    player: &mut Character,
    spell_name: &str,
    opp: &mut CombatOpponent,
    rng: &mut impl rand::RngCore,
    tui: &mut Tui,
) -> (bool, bool) {
    let spell = match player.get_ability(spell_name) {
        Some(s) => s.clone(),
        None => {
            tui.println(&format!("  {} You don't know '{}'.", "✗".red(), spell_name));
            return (false, false);
        }
    };

    let cd = player.spell_cooldown_remaining(&spell.name);
    if cd > 0 {
        tui.println(&format!("  {} {} on cooldown ({} ticks).", "✗".red(), spell.name.cyan(), cd));
        return (false, false);
    }

    if player.mp < spell.mp_cost as i32 {
        tui.println(&format!("  {} Not enough MP ({} needed, {} have).",
            "✗".red(),
            spell.mp_cost.to_string().yellow(),
            player.mp.to_string().yellow()));
        return (false, false);
    }

    player.mp -= spell.mp_cost as i32;
    let cooldown = spell.cooldown_ticks;
    let spell_name_owned = spell.name.clone();
    let is_flee = matches!(spell.effect, SpellEffect::Flee);

    let scaling_stat = match spell.scaling_stat {
        SpellStat::Intelligence => player.stats.intelligence,
        SpellStat::Wisdom       => player.stats.wisdom,
        SpellStat::Strength     => player.stats.strength,
        SpellStat::Dexterity    => player.stats.dexterity,
    };
    let skill_lvl  = *player.skills.get(&spell.name).unwrap_or(&0) as i32;
    let skill_bonus = skill_lvl / 8;

    match &spell.effect.clone() {
        SpellEffect::Damage { min, max } => {
            let base = rng.gen_range(*min..=*max) as i32;
            let total = (base + stat_mod(scaling_stat) + skill_bonus).max(1);
            opp.hp -= total;
            tui.println(&format!("  {} hits {} for {} damage!  {}",
                spell_name_owned.cyan().bold(),
                opp.name.red().bold(), total.to_string().white(),
                format!("[{}/{}]", opp.hp.max(0), opp.max_hp).dimmed()));
            player.try_train_skill(&spell_name_owned);
        }
        SpellEffect::Heal { amount } => {
            let heal_bonus = stat_mod(scaling_stat).max(0) + skill_bonus;
            let total_heal = (*amount as i32 + heal_bonus).max(1);
            let healed = total_heal.min(player.max_hp - player.hp);
            player.hp = (player.hp + total_heal).min(player.max_hp);
            tui.println(&format!("  {} restores {} HP.",
                spell_name_owned.cyan().bold(), healed.to_string().green()));
            player.try_train_skill(&spell_name_owned);
        }
        SpellEffect::Buff { stat, amount, duration_ticks } => {
            tui.println(&format!("  {} grants +{} {} for {} ticks.",
                spell_name_owned.cyan().bold(),
                amount.to_string().green(), stat.green(), duration_ticks));
            player.active_buffs.push(ActiveBuff {
                stat: stat.clone(), amount: *amount, remaining_ticks: *duration_ticks,
            });
            player.try_train_skill(&spell_name_owned);
        }
        SpellEffect::Flee => {
            tui.println(&format!("{}", format!("{} — you vanish in a flash of light!", spell_name_owned).cyan().bold()));
        }
        SpellEffect::Stun { duration_ticks } => {
            opp.stunned_attacks = opp.stunned_attacks.saturating_add(*duration_ticks);
            tui.println(&format!("  {} stuns {} for {} attack(s)!",
                spell_name_owned.cyan().bold(),
                opp.name.red().bold(), duration_ticks));
            player.try_train_skill(&spell_name_owned);
        }
        SpellEffect::Debuff { stat, amount, duration_ticks } => {
            if stat == "defense" {
                opp.defense_debuff = opp.defense_debuff.saturating_add(*amount);
                opp.defense_debuff_attacks = opp.defense_debuff_attacks.saturating_add(*duration_ticks);
                tui.println(&format!("  {} reduces {}'s defense by {} for {} attacks!",
                    spell_name_owned.cyan().bold(),
                    opp.name.red().bold(), amount.to_string().yellow(), duration_ticks));
                player.try_train_skill(&spell_name_owned);
            }
        }
        SpellEffect::Absorb { amount } => {
            let total = (*amount as i32 + stat_mod(scaling_stat).max(0) + skill_bonus).max(1);
            player.absorb_shield += total;
            tui.println(&format!("  {} — a barrier forms, absorbing up to {} damage.",
                spell_name_owned.cyan().bold(), total.to_string().cyan()));
            player.try_train_skill(&spell_name_owned);
        }
        SpellEffect::Poison { .. } => {
            tui.println(&format!("  {} Poison effects cannot be applied in this way during combat.",
                "✗".red()));
            // Refund MP
            player.mp = (player.mp + spell.mp_cost as i32).min(player.max_mp);
            return (false, false);
        }
        SpellEffect::Unlock => {
            tui.println(&format!("  {} Unlock cannot be used in combat.", "✗".red()));
            player.mp = (player.mp + spell.mp_cost as i32).min(player.max_mp);
            return (false, false);
        }
    }

    player.set_spell_cooldown(&spell_name_owned, cooldown);
    (true, is_flee)
}
