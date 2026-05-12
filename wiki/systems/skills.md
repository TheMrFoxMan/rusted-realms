# Skills System

## Overview

Skills supplement stats as a primary driver of combat effectiveness. They train automatically on use (chance-based) and can also be improved manually during level-up.

## Skill Levels

| Level | Description |
|-------|-------------|
| 0 | Untrained |
| 15 | Novice (starting racial/ability skills) |
| 25 | Apprentice (class starting skills) |
| 50 | Journeyman |
| 75 | Expert |
| 100 | Master (cap) |

## Skill Names

### Weapon Skills
| Skill | Applies To |
|-------|-----------|
| `Heavy Weapons` | `WeaponType::MeleeHeavy` (greatswords, axes) |
| `Light Weapons` | `WeaponType::MeleeLight` (daggers, short swords) |
| `Staves` | `WeaponType::Staff` |
| `Wands` | `WeaponType::Wand` |

### Armor Skills
| Skill | Applies To |
|-------|-----------|
| `Light Armor` | `ArmorTier::Light` and `ArmorTier::Robe` |
| `Medium Armor` | `ArmorTier::Medium` |
| `Heavy Armor` | `ArmorTier::Heavy` |

Higher armor skill reduces the dodge penalty imposed by wearing that tier of armor:
```
effective_penalty = base_penalty * (100 - skill_lvl) / 100
```

### Ability Skills
Every learned spell or maneuver has a corresponding skill with the same name (e.g., `"Fireball"`, `"Cleave"`, `"Fire Breath"`). These are initialized at 15 when the ability is learned.

### Miscellaneous Skills
| Skill | Used By |
|-------|---------|
| `Lockpicking` | `lockpick <dir>` command (Rogue) |
| `Poisons` | Weapon coating; higher skill extends poison duration |

## Class Starting Skills

| Class | Starting Skills |
|-------|----------------|
| Fighter | Heavy Weapons: 25, Light Weapons: 10, Medium Armor: 20, Heavy Armor: 10 |
| Rogue | Light Weapons: 25, Heavy Weapons: 5, Light Armor: 25, Lockpicking: 15, Poisons: 15 |
| Wizard | Wands: 20, Staves: 15 |
| Cleric | Heavy Weapons: 20, Light Armor: 15, Medium Armor: 20 |

All racial maneuver skills start at 15 at character creation.

## Auto-Training on Use

Each time a skill is exercised there is a **10% chance** to gain 1 skill point (capped at 100):

```rust
pub fn try_train_skill(&mut self, name: &str) {
    let entry = self.skills.entry(name.to_string()).or_insert(0);
    if *entry < 100 && rand::thread_rng().gen_range(0..10) == 0 {
        *entry += 1;
    }
}
```

Training happens on:
- Every weapon attack (trains the weapon skill)
- Every successful ability cast (trains the ability's skill)
- Every lockpick or knock attempt (trains Lockpicking / spell skill)
- Each successful poison application (trains Poisons)

## Level-Up Skill Points

On level-up, after stat allocation, the player receives **3 skill points** to assign manually:

```
Skills to allocate: 3 points
  Heavy Weapons    25
  Cleave           15
  Resilience       18
Enter skill name (or 'skip'): Heavy Weapons
  Heavy Weapons -> 26
```

Points are spent one at a time, capped per skill at 100. Type `skip` to save points for later (stored as `skill_points` on the character).

## Combat Formulas

### Damage (weapon attack)
```
base_roll + skill/8 + stat_mod/2 + damage_buff - effective_defense
```
- `stat_mod`: STR for Heavy/Staff, DEX for Light, INT for Wand
- `skill/8`: skill 25 → +3, skill 50 → +6, skill 100 → +12

### Damage (ability/spell)
```
base + skill/8 + stat_mod
```
Level bonus is replaced entirely by the skill bonus.

### Accuracy
```
40 + skill/2 + (dex-10)/2 + accuracy_buff
```
- Skill 0 → 40 base hit chance
- Skill 50 → 65 hit chance
- Skill 100 → 90 hit chance

### Evasion
```
max(0, 10 + (dex-10)/2 - armor_penalty + evasion_buff)
```
Where `armor_penalty` is reduced by armor skill mastery.

## Commands

| Command | Description |
|---------|-------------|
| `skills` / `sk` | Show all skill levels |
