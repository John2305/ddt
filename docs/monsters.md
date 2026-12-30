# Monsters and stages

For existing rooms, see [Jungle](#jungle), [Temple](#temple), [Letters](#letters), [Tower](#tower), [Orchard](#orchard), [Moonlit Harbor](harbor.md) and [Night kiln](kiln.md). For adding content, start with the [monster](#a-monster-in-one-file) and [dungeon](#one-new-dungeon) examples. The [stage files](../config/dungeons) select encounters and the [monster files](../config/monsters) supply their base numbers.

## A monster in one file

1. Add `config/monsters/scout.toml`. The filename stem is the kind.
2. Paste the complete definition below. Reusing a model is fine. The instance ID and the kind have separate namespaces.
3. Add `{kind="scout", x=7, id="guard"}` to a stage's spawns (or use the sample dungeon below), then reload the data. No registration code or separate text table is needed.

```toml
title = "侦察虫"
hp = 300
speed = 130
width = 0.65
height = 0.5
model = "crawler"
weak = [1,1.5,0.5]
traits = [{effect="haste",below=0.3,speed=160}]
moves = [
  {id="bite",title="咬",description="靠近了咬一口。",effect="approach",near=2,distance=1,range=0.2,damage=120},
  {id="toss",title="抛投",description="向最近的人投石。",effect="throw",error=0.8,damage=130}
]
```

The loader validates every monster file. Use positive HP, speed, width and height, a nonempty model, and three nonnegative `weak` multipliers in front, rear, top order. Health scales by the starting party size (45%, 75%, 100%) unless `fixed_hp=true`. Round to the nearest integer, with at least 1 HP. [Hard mode](rules.md#dungeons) changes monster definitions before party scaling.
Bosses (`boss=true`) ignore normal ice freezes. A positive `hover` gives the altitude above terrain on spawn and prevents settling.
By default a unit starts at maximum health. Set `initial_hp` to a positive value no higher than `hp` to start injured. The initial amount is rounded from the same fraction of the resolved maximum.

The default role is `monster`. Use `ally` for friendly objectives or `object` for scenery. Allies share the players' team. Set `passive=true` for units outside turn order (moves may then be empty), `passable=true` to allow players to walk through them. A passable unit can still intercept a shell, as a spring does. Players occupy the first `Game.seats` entries and have role `player`.

The first matching conditional move wins. Combine `every` (multiple), `activation` (exact one-based move number), `near` (maximum distance to the nearest living player), `below` (strict health fraction), `allies` (exact number of other living units with the same role and team), `status` (positive status on self) and `previous` (last move ID). All specified conditions on an entry must hold. Unconditional entries cycle, advancing only when no conditional move wins. Give each move a distinct nonblank ID and include an unconditional move unless passive. Use `min_players` with `fallback` (another move ID) for small surviving parties. The fallback threshold counts living players. Planning does not consume random numbers.

| Effect | Parameters and behavior |
| --- | --- |
| approach | Walk distance, then deal damage in range. A positive radius makes it a self-destruct attack |
| throw | Aim at the nearest player with bounded horizontal error. Setting `kind` targets only the first living unit of that kind. |
| jump | Move to the mirrored horizontal position |
| turn_back | Face the last attacker after the entire volley |
| haste | Use speed below the health fraction |
| quake | Damage grounded players and cut craters of the given radius |
| summon | Spawn up to `min(count, seats)` of `kind` on alternating sides at multiples of `distance` |
| cage | Hold one player in a cage of `hp` until broken or the owner's next move, then apply damage if intact |
| charge | Arm damage for the next activation. A direct ice hit cancels it |
| fatigue | After interruption, apply `scale` for `duration` activations. Without interruption the charge resolves at Start. |
| flutter | Fly a random horizontal distance from `distance` to `params.max`, then bite within `range` |
| escort | Gate damage filter, cart, sprout, mudling and beetle actions |
| brothers | Revive, restore totems and throw successive pebbles |
| drake | Gust, inhale, breath, fatigue and frozen springs |
| ambush | Immediate bite on contact with a disguised mimic |
| steal | Take an upgrade or stamina, flee or return the loot |
| gaze | Summon a snake, throw a stone, petrify or hold a player |
| mirror | Record and replay volleys, then drop bricks on marked lanes |
| split | Divide a glob or attack with pressure and slime |
| chant | Accumulate a shared attack bonus until the last chanter falls |
| dial | Advance the clock and strike marked columns |
| heart | Limit HP loss, reflect hits, beat, fire spikes and harden |
| gauntlet | Move the thorn wall and handle checkpoints, traps and the door |
| crown | Mark fruit columns and lock flight on rising waves |
| roller | Trace the rolling path, trap the roller, climb out and refill the pit |

Encounter-specific effects can depend on the unit kind, move ID, trait ID or map parameters. Start from the matching definition and [implementation](../core/src/mechanics/) when changing one.

## One new effect

Add a file with a lowercase identifier as its stem under [core/src/mechanics](../core/src/mechanics/). [The build script](../core/build.rs) generates both dispatch and validation. For example, save this as `brace.rs`, rebuild, and name it in a move as `effect="brace",hp=150`.

```rust
use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if matches!(phase, Phase::Act) {
        g.shield(i, m.hp);
        *g.units[i].counters.entry("braces".into()).or_default() += 1;
    }
}
```

The [dispatcher](../core/src/enemies.rs) plans the move, advances the owner's move count, then runs `Start` on every move and trait. If the owner and at least one player remain alive, the selected move and all traits receive `Act`. A frozen non-player skips the move entirely.

| Additional trait phase | When it runs |
| --- | --- |
| `Spawn` | After initial placement or on a later spawn |
| `Before {source, point}` | Before rounding and shield absorption. Change `g.pending_damage` here. |
| `Hit`, `Healed` | After damage (including lethal and shield hits) or a healing attempt on a living unit |
| `Ice(shooter)`, `HealShot(shooter)` | On eligible direct hits, before the usual ice or healing effect |
| `Contact(seat)` | A player awakens a mimic by contact or by flying overhead |
| `Fired {source, angle, power}` | Once per player shot before launching the volley |
| `Spent(kind)` | Once per accepted `item`, `plane` or `shoot`. Shots notify before launch and planes after flight. |
| `Pass {unit, point, above}` | During movement or plane flight, including orchard pushes. Test the trigger range inside the effect. |
| `Death`, `OtherDown(index)` | When the owner goes down or another unit goes down |
| `OtherEnd(index)` | After another unit finishes an activation, except when the door has already been reached |
| `Round` | Before incrementing the round and spawning reinforcements |

Use `m.params` for custom keys, `g.pick` or `g.rand` for randomness and `unit.counters` for integers. Unknown top-level fields are rejected. The stage `params` table takes numbers. Move parameters may also use other JSON-compatible values.

Use `g.fill_soil(point,radius)`, `g.wall(bottom_left,width,height)`, `g.push(index,dx)`, `g.teleport(index,feet)`, `g.status(index,key,value)`, `g.spawn(kind,x,id)` and `g.shadows(index,points)` to publish changes through [events](events.md). An empty spawn ID gets an automatic ID.
See [bat](../config/monsters/bat.toml) and [flutter](../core/src/mechanics/flutter.rs) for a working pair.

## One new dungeon

Save the following as `config/dungeons/practice.toml` after adding scout above. Alternatively substitute bat for scout.
Use `ddt-runner --list`, then `ddt-runner --dungeon practice`. The host uses `Data::dungeons()` sorted by order then filename stem. Repeat the stage table for additional maps. Each map needs three player x coordinates.

```toml
title = "练习场"
order = 99
[[stages]]
name = "outpost"
title = "前哨"
hint = "瞄准左边的守卫。"
size = [24,12]
ground = 3
surface = "grass"
blocks = [[0,0,24,0.4,2]]
players = [12,11,13]
spawns = [{kind="scout",x=5,id="guard"}]
clear = "guard"
fail = "party_down"
```

For terrain and seeded shapes see [terrain](terrain.md). Nonempty `solo_spawns` and `duo_spawns` replace `spawns` for one and two players. Each roster must include all target IDs. Use unique IDs, avoiding the reserved names `p0`, `p1`, `p2` and `all` and any goal names used as conditions. Always set `clear` and `fail`.

| `clear` | Requirement |
| --- | --- |
| `all` | All monsters defeated, including outstanding finite waves. An escaped thief does not count as defeated. |
| `empty` | No active monsters or outstanding finite waves. Escaped foes count toward progress. |
| A unit ID | The specified unit has zero HP. |
| `together` | All units in `targets` must be down at once. |
| `full` | All units in `targets` must have full HP. Progress sums their current and maximum HP. |
| `ram` or `reach` | The corresponding counter must reach the positive `required` number. |

Use `g.add_goal(key,amount)` in hooks to advance counters. `Game::progress()` provides the public view. The engine maintains `pending` for scheduled finite spawns. An untouched mimic is revealed before a room can clear.

With `fail="party_down"` the party loses when all players are down. `broken` also loses at `limit` destroyed allies, excluding spent carts. With `lives` the team may respawn until the shared death counter reaches `limit`. Set `params.solo_limit` and `params.duo_limit` to override that limit for small parties.

Optional top-level `hard` entries go before the first `[[stages]]`. Each has a monster `kind`, a move ID in `action`, a `field` (`distance`, `radius`, `error` or `count`), a positive replacement `value` and a nonblank `hint`. Counts must be integers from 1 through 100. The loader appends the hint to rooms listing that kind in a roster or wave. See the [temple file](../config/dungeons/temple.toml) for an example.

## Testing stages

Use `--stage 2` for the second stage alone, with full health and the opening boost draft. The stage selector travels with the replay. Omit it for a full run. In a stage table, waves can reserve reinforcements. This example adds crawlers on both sides.

```toml
waves = [{kind="crawler", x=[2,22], start=3, every=1, repeats=[2,3,3]}]
params = {solo_damage=0.55, duo_damage=0.85}
```

Start at round 2 or later and use a positive interval. Here the first wave arrives at the start of round 3, then at each new round until the repeat count for the starting party size is exhausted. The example adds four crawlers in solo and six in the other modes. A repeat count of −1 brings a new wave every interval without a limit. Use it only on objective stages other than `all` or `empty`. Reinforcements appear after round effects.

The stage parameters `solo_damage`, `duo_damage` and `trio_damage` multiply non-player attacks on players. Use `solo_ally`, `duo_ally` and `trio_ally` for attacks on friendly objectives. Missing factors default to 1. Read `next_value` and `shadows` for the current threat, including changes to cover and attack bonuses.

To compare tactics with identical seeds, run `ddt-runner --dungeon jungle --stage 3 --games 200 --seed 13001 --summary on` once normally and once with `--ignore rescue`. This disables the rescue policy for every Basic seat. The last column of each table gives the supported `--ignore` values. Each run takes a single value. Map numbers are one-based in the runner. The [bot protocol](bot-protocol.md) numbers stages from zero in the selected run.

## Jungle

| Stage | Objective and mechanics | Basic switches |
| --- | --- | --- |
| 1 · `swarm` | Clear both flanks and all reinforcements. Crawlers close the gap and bite. Pitchers throw at the nearest player. Spend early on repeated shots before the lanes fill. | `swarm` |
| 2 · `shell` | Defeat the captain. Front and top take 10% damage. Rear hits deal 150% or 112% in a duo. The captain turns toward the attacker after the whole volley. It jumps across the map on every third move. Split the party across its flanks. | `flank` |
| 3 · `grove` | Defeat the old tree. Break a 250 HP cage before the tree's next move. A direct ice hit during the glow cancels the charge and opens a double-damage window. Quakes cut holes, summoned sparks explode and the tree speeds up below 30% HP. | `rescue`, `ice` |

`duo_rear` is applied at spawn. The tree's `solo_summon_distance` sets the first spark's distance from the tree. Its vine move falls back to quake if only one player is still alive.

## Temple

| Stage | Objective and mechanics | Basic switches |
| --- | --- | --- |
| 1 · `escort` | Repair the cart with healing shells. Only carts damage the gate. Get two through before three break. A successful ram consumes a cart without counting as a loss. Block mudlings or destroy them. Check `slinger_round` on the gate for the slinger's return. | `escort` |
| 2 · `nursery` | Heal the sprout to full HP and keep it alive. Every healer and every repeat shares `heal_left` for the round. The allowance resets to `heal_limit`. Block beetles and shoot mudlings. | `grow` |
| 3 · `brothers` | Bring both brothers down together. A survivor revives the other at 40% HP on its next move. Solo adds one player interval of grace. The elder throws a boulder and the younger throws three stones. Every third move can raise or repair a totem. Heavy costs 30 stamina at turn start. Lock restricts each player to within 10° of their last shot. | `together` |
| 4 · `drake` | Defeat the dragon. Gust pushes left toward a cliff. The armored front takes 15% damage. Aim at the top or wait for `panting`. After the inhale, hide behind terrain or hit a spring with ice. Each breath tests rays to player centers and damages each blocking wall once after it has protected everyone. | `cover`, `lob` |

## Letters

| Stage | Objective and mechanics | Basic switches |
| --- | --- | --- |
| 1 · `ambush` | Clear the bats, snakes, club wielder and mimic. A stationary healing box conceals the mimic. A shot reveals it safely from a distance. Touching it or flying over it triggers an immediate bite. It also emerges if it would be the last foe. | `mimic` |
| 2 · `thieves` | Clear all active enemies. Orcs approach and smash. The nymph takes an upgrade. The leprechaun caps the victim's next stamina at 40. Both flee to the right stairs. Defeat the thief to recover loot and receive a bonus box, even over the normal drop limit. Escaped thieves leave the room with their loot. | `steal` |
| 3 · `medusa` | Defeat Medusa. After summoning a snake she throws a stone, then looks at every player. Turn away or put terrain between her eyes and your center. Stone doubles incoming damage until the forced pass. A flytrap within 1.2 units can block walking and flight. Destroy every plant holding you to release the grip. | `gaze` |
| 4 · `mirror` | Defeat the mirror. It copies the last shot, or the last two below half HP, older first. It preserves angle and items and adjusts power to aim at each shooter. End with a healing shot to receive healing. Consecutive ice or healing copies can be replaced by a stored attack. With no valid copy it throws a stone. Every third move drops bricks at marked columns, four normally or five on hard. Move more than 0.65 horizontally from each center. | `copy`, `bricks` |

In the mirror's statuses, `copy_*` and `second_*` hold the latest two player shots since its last action. `attack_*` remembers the last damaging shot. A `*_source` value is seat plus one, with zero meaning absent. Each repeat or fork belongs to one original shot. Planes are excluded. The normal copy cap of 290 applies per hit before shields. Collapse damage is separate.

## Tower

| Stage | Objective and mechanics | Basic switches |
| --- | --- | --- |
| 1 · `glob` | Clear all globs. At half HP or less a large or medium glob prepares to split on its next move. Kill it first or two children each inherit its remaining HP. Small globs cannot split. They press nearby players or spit slime. Slime reduces damage by 30% and clears on the next non-plane shot. | `split` |
| 2 · `choir` | Defeat the chanters and warden. Every chant adds 15 percentage points to their attack bonus. The full bonus disappears when the last chanter falls. Lob past the warden to stop the increase. | `chant` |
| 3 · `clock` | Defeat the clock. Buying an item, flying or shooting a whole volley advances the dial by one. The twelfth tick ends the activation after that action, raises attack by 20 percentage points and grants an immediate move if the clock survives. The pendulum and gears strike the previously marked lanes. Walk clear before ringing. | `clock`, `gears` |
| 4 · `heart` | Defeat the heart. Each heart move resets the party's HP damage allowance to 450, 720 or 900 for one, two or three seats. Shield absorption is free. Each shell hit reflects damage even at zero allowance, including direct ice and healing hits. A heartbeat hits the party. The barrage fires 12 spikes at one fixed mark. Move at least 1.5 horizontally from it. Hardening adds shield. | `heart`, `spikes` |

Check the clock's `counters.dial` and `counters.twelve`. Its `statuses.reach` is in thousandths of a world unit. The heart publishes `damage_left`, `damage_cap`, `reflect`, `harden_shield`, `barrage_target` (seat plus one), `barrage_count` and `barrage_radius` (thousandths) in `counters`.

## Orchard

All rooms use the same [life pool](rules.md#recovery-and-pickups). The limits are 4, 7 and 12 deaths for parties of one, two and three. Read `progress.lost` and `progress.limit`. The nearest activated real flag is shared. If the wall has passed it, the respawn search begins ahead of the wall.

| Stage | Objective and mechanics | Basic switches |
| --- | --- | --- |
| 1 · `gate` | Reach the door after it flees once. The wall advances up to 2.55 units each round. Fly over spikes, shoot hanging fruit before passing underneath and walk past ground fruit. Fake flags fly against the wind. The first spike contact reveals all spikes. Plane power is capped at 40. | `gate` |
| 2 · `crown` | Defeat the crown. Leave the marked columns before four fruit hit each lane. Every third wave rises from the ground and disables planes until the next warning. `progress.plane_locked` is a boolean. Each `shadows` point uses world coordinates. Divide `statuses.reach` by 1,000 to obtain the lane radius in world units. | `fruit` |
| 3 · `roller` | Defeat the roller. Blast the ridge inside a marked pit. The hole must be deeper than 0.8 and wider than the roller. It rebounds at the end walls and can strike a player only once per roll. While `stuck`, all sides take 200% damage instead of 20%. The second struggle brings it out and refills half the pit depth. | `pit` |

`progress.pits` marks dig sites. The actual catch depends on the current terrain. While trapped, `counters.pit_start` and `pit_end` bound the opening in terrain columns, with the end excluded.
