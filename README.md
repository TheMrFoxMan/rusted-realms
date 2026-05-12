# Rusted Realms

A MUD-inspired text adventure game written in Rust. Choose your race and class, then begin exploring.

## Installation

### Build and Run
```bash
git clone https://codeberg.org/drew/rusted-realms
cd rusted_realms
cargo run
# or for optimized build:
cargo run --release
```

## Controls

| Command | Action |
|---|---|
| `look` / `l` | Describe current room |
| `go <direction>` | Move (north/south/east/west/up/down) |
| `stats` | View character stats |
| `inventory` / `inv` | View inventory |
| `equip <item>` | Equip an item |
| `unequip <item>` | Unequip an item |
| `use <item>` | Use a consumable |
| `drop <item>` | Drop an item |
| `examine <thing>` | Examine something |
| `take <item>` | Pick up an item |
| `attack <enemy>` | Initiate combat |
| `talk <npc>` | Talk to an NPC |
| `save` | Save the game |
| `quit` | Quit (with optional save prompt) |

## Modding & Contributing

Rusted Realms is designed to be extensible. See the **[Contribution Guide](wiki/CONTRIBUTING.md)** for step-by-step instructions on how to add:

- New classes and starting kits
- New items, weapons, and armor
- New spells and maneuvers
- New creatures and NPCs
- New rooms and areas

## License

MIT - See [LICENCE](LICENSE) for details.

## Contributing

Pull requests and issues welcome on [Codeberg](https://github.com/TheMrFoxMan/rusted-realms)
If you add a cool race, dungeon, or mechanic — share it!