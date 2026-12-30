**English** | [简体中文](README.zh.md) | [日本語](README.ja.md)

# DDT

A turn-based artillery game: angle, power, wind, and a ground that every shell digs away. Clear dungeons full of odd
monsters with one to three seats, each held by a person or a computer player, set out on an expedition that is different
every time, or fight one against one.

![Three against the old tree](docs/images/play.jpg)

What makes it its own game:

- **Every stage has one trick.** The captain is only hard in front. The old tree can be interrupted while it glows.
  Medusa announces when she opens her eyes, so turn your back in time. What a monster does next stands above its head.
- **The expedition.** Twelve stops on a map with forks, cards and relics that stack, and a shell that repeats and forks until
  eighty-one of them are in the air. More below.
- **Nothing is carried over.** No equipment, no levels that stay. Before each stage everybody picks one of three boosts, a box with
  supplies drops in now and then, and the next run starts from nothing.
- **The paper plane.** Every third turn, three times a stage, you fly to another place and still have your shot.
- **You learn to aim.** Only the first piece of the path is shown. The trace of your last shot stays, and the power bar
  remembers the last two.
- **Computer players are separate programs.** They get what a person can see and answer over a small text protocol. Write
  one in any language.

There are the expedition, seven dungeons with twenty-four stages, each of them normal or hard, and five arenas for one against one. Every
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
| ![Moonlit Harbor](docs/images/harbor.jpg) | ![The night kiln](docs/images/kiln.jpg) |
| Moonlit Harbor: get into the light before the whale breathes fog | The night kiln: a low fire wants a soft shot, a high fire a hard one |
| ![Two islands](docs/images/islands.jpg) | ![A round hill](docs/images/mound.jpg) |
| One against one on two floating islands | And over a hill you may dig through |

## The expedition

![Eighty-one shells on their way to the cage](docs/images/expedition.jpg)

Choose Expedition on the title, a place to go, and the team. The map shows the next three rows: fights, elites, camps,
encounters, a boss halfway and one at the end. The whole team gains experience together, and every level offers three cards.
They belong to schools: volleys, blasts, digging, guarding, frost, flying and healing, four of the seven on each run, and the third
card of a school brings a big one along. Relics from elites and bosses change what a shell does. Everything stacks, and it is
meant to get out of hand. With the run it is all gone, and the next one starts from nothing.

The Letter Vault leads down into the dark. A flare lights the way it flies, potions and scrolls only tell what they do when
you use them, and at the bottom waits a cage that runs away from whoever does not shine on it. Break it, take the amulet, and
then get out again.

The House of Cards stands on a card table, and a whole deck is dealt against you. The pips on a soldier are its lives, and every
suit has a trick. The towers are built of cards: shoot away one at the bottom and what stands on it comes down. A beaten card
goes into your hand, and a pair, a straight or a flush can be played with the next shot. Four lanes lead to four courts, each held
by a jack, a queen and a king. Take at least two of them, the others will side with the two Jokers at the end. Those share one
life, and it is the color of the whole room.

The jungle, the temple, the tower and the orchard have rules of their own, Hot Pot mixes them all.

If that is too easy, choose hazards before you leave, as many as you like out of twenty-four. A run can be saved and
continued later. Computer players take it on as well: one, two or three of the example ones get through about one time in five,
wherever they go.

| | |
|---|---|
| ![The map](docs/images/route.jpg) | ![An unknown potion](docs/images/potion.jpg) |
| The way through the Letter Vault, almost at the end | An unknown potion: drink it, or throw it |
| ![The way out](docs/images/escape.jpg) | ![Three cards](docs/images/choice.jpg) |
| Out again with the amulet, before the rest catches up | One of three before the first fight, one of them nobody knows yet |
| ![Four lanes](docs/images/lanes.jpg) | ![The court of spades](docs/images/court.jpg) |
| House of Cards: four suits, four lanes, two Jokers | The court of spades, on towers that can be shot down |
| ![Two Jokers](docs/images/jokers.jpg) | ![A red nose](docs/images/nose.jpg) |
| Two Jokers with one life: the color of the room | Almost over. Aim at the red nose |

## Running it (Windows)

Download `DDT-v0.6.0-windows.zip` from the [Releases page](../../releases), unzip it and double-click `ddt-game.exe`. On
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
| L | Expedition, in the dark: a flare, once a turn and free |
| I | Expedition: hold to see the cards, the relics and the map |
| Shift | Expedition: hold for three times the speed |
| Tab | Hold for a ruler and everybody's health |
| Esc | Pause |

- A turn gives 100 stamina for crawling and for the five extras. What you save brings your next turn forward. The row at
  the top shows who comes next.
- The closer a shell lands, the more it hurts. It digs a crater either way, and whoever loses the ground falls.
- When you are down you float on as a ghost and can carry boxes to the living.
- The language and all keys can be changed under Settings, and menus also work with the mouse.
- Gamepads work too, two at once: point the right stick where you want to shoot, hold RT and let go to fire, LB and RB choose
  an item and X takes it. The second player joins with Start. All buttons are shown under Settings, Gamepad Controls.

![The buttons of a gamepad](docs/images/gamepad.jpg)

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

That line is for the unpacked download. After building it yourself, in the folder of the repository, the program is
`.\target\release\ddt-runner.exe`.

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
