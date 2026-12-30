**English** | [简体中文](README.zh.md) | [日本語](README.ja.md)

# DDT

A turn-based artillery game: angle, power, wind, and a ground that every shell digs away. Clear dungeons full of odd
monsters with one to three seats, each held by a person or a computer player, or fight one against one.

![Three against the old tree](docs/images/play.jpg)

What makes it its own game:

- **Every stage has one trick.** The captain is only hard in front. The old tree can be interrupted while it glows.
  Medusa announces when she opens her eyes, so turn your back in time. What a monster does next stands above its head.
- **Nothing is carried over.** No equipment, no levels. Before each stage everybody picks one of three boosts, a box with
  supplies drops in now and then, and the next run starts from nothing.
- **The paper plane.** Every third turn, three times a stage, you fly to another place and still have your shot.
- **You learn to aim.** Only the first piece of the path is shown. The trace of your last shot stays, and the power bar
  remembers the last two.
- **Computer players are separate programs.** They get what a person can see and answer over a small text protocol. Write
  one in any language.

There are five dungeons with eighteen stages, each of them normal or hard, and five arenas for one against one. Every
fight is recorded and can be watched again. The game speaks English, Chinese and Japanese and starts in the language of
your Windows. DDT is a working title.

| | |
|---|---|
| ![Title](docs/images/title.jpg) | ![Choosing a dungeon](docs/images/dungeons.jpg) |
| The title | Choosing a dungeon |
| ![Boosts](docs/images/cards.jpg) | ![The swarm](docs/images/swarm.jpg) |
| One of three boosts before each stage | The first stage, bugs from both sides |
| ![The temple](docs/images/temple.jpg) | ![The letter dungeon](docs/images/letters.jpg) |
| The old temple: a wall of ice against the dragon's fire | The letter dungeon, a bow to the first dungeon games |
| ![The tower](docs/images/tower.jpg) | ![The orchard](docs/images/orchard.jpg) |
| The tower: its heart only takes so much a round | The unreasonable orchard, where the fruit falls on you |
| ![Two islands](docs/images/islands.jpg) | ![A round hill](docs/images/mound.jpg) |
| One against one on two floating islands | And over a hill you may dig through |

## Running it (Windows)

Download `DDT-v0.2.0-windows.zip` from the [Releases page](../../releases), unzip it and double-click `ddt-game.exe`. On
the title choose Adventures, take a dungeon, then Pick a Team and Start. The first seat is you, the other two are computer
players. The very first stage may take up to ten seconds to begin, while Windows looks at the new files.

To build it yourself, install [Rust](https://rustup.rs/) 1.100.1 with the MSVC toolchain and run in PowerShell, in the
folder of the repository:

```powershell
cargo build --release --locked --workspace --bins
target/release/ddt-game.exe
```

## How to play

| Key | |
|---|---|
| Left, Right | Tap to turn round, hold to crawl |
| Up, Down | Angle |
| Space | Hold to build up power, let go to fire |
| 1 2 3 4 5 | Second volley, fork, more damage, ice, healing |
| F | Take the paper plane with the next launch |
| Z X C V | Call to the team: help, attack this, I take the box, wait |
| P | Skip what is happening, or end the turn |
| Tab | Hold for a ruler and everybody's health |
| Esc | Pause |

- A turn gives 100 stamina for crawling and for the five extras. What you save brings your next turn forward. The row at
  the top shows who comes next.
- The closer a shell lands, the more it hurts. It digs a crater either way, and whoever loses the ground falls.
- When you are down you float on as a ghost and can carry boxes to the living.
- The language and all keys can be changed under Settings, and menus also work with the mouse.

The numbers are in [config/rules.toml](config/rules.toml), every monster and every dungeon is a file of its own in
[config](config).

## Write your own computer player

Put a program and a [bot.toml](bots/basic/bot.toml) into a folder under `bots/` and it shows up in the menu. When its turn
comes it gets a line of JSON with the ground, the units and what the monsters are about to do, and answers with actions:
walk, aim, use, fly, fire. The [protocol](docs/bot-protocol.md) has it all, the
[example player](bot-basic/src/main.rs) uses it.

`ddt-runner.exe` plays hundreds of fights without a picture and counts:

```powershell
.\ddt-runner.exe --mode dungeon --dungeon jungle --seats Basic,Basic,Basic --games 100 --seed 1 --jobs 2
```

## Technical notes

- Written in Rust. The [rules](docs/rules.md) are a library of their own. The same seed and the same actions always give
  the same fight, so a replay is just those, and every saved fight is played again to check it.
- The picture is made with [Bevy](https://bevyengine.org/) 0.20.1. It plays back the [events](docs/events.md) of an action
  on their own clock and never changes the rules.
- The [models and movements](assets/voxel/README.md) are text files. The three players are built from little cubes,
  everything else gets a rounded surface from the same kind of text.
- A new monster is a data file and, if it can do something new, one file of code. [How](docs/monsters.md).
- Every sound and all music are [made by a program](tools/sound/README.md) in this repository, without recordings.

`core/` rules, `protocol/` connection to computer players, `runner/` fights without a picture, `bot-basic/` the example
player, `game/` the game itself, `assets/` models, scenery and sounds, `tools/` small programs for making them.

Tests: `cargo test --release --locked`

## How this was made

The code was written together with AI coding assistants. The author decides on the rules, on what stays and what changes.

## License

[MIT](LICENSE). The libraries in the Windows program and their licenses are listed in
[LICENSES/libraries.txt](LICENSES/libraries.txt). The font is Noto Sans SC under the
[SIL Open Font License](assets/font/OFL.txt).
