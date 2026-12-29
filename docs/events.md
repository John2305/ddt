# Action timeline

Read `Game.events` after construction and once after every successful `choose`, `act`, `auto` or `reload`. Event recording is on by default. Consume the list before submitting another action, including a transition to the next stage. An accepted purchase may leave it empty. A rejected attempt can clear the list and leave a gap in the action numbers.
The host may finish simulation immediately. Play the list against the previous view in array order
when the playback clock reaches each tick. Switch to the new snapshot at `Game.tick`.
Do not play the same path twice via both events and `Game.motion`.

Each JSON object has `kind`, `action_id`, `turn_id`, `tick` (zero-based, 120 Hz within this action),
`source` and `target` (stage-local unit IDs or null for world/area events), and `at` ([x,y], y up).
Unit positions are feet, projectile positions are centers. Equal ticks retain array order.
Skip unknown kinds and fields. Construction uses action 0. An action can contain the end of one activation and the start of another, so `turn_id` can change within it. A stage transition can reuse unit IDs. Process `clear` before replacing the stage, including when their ticks match. The optional `id` on unit effects repeats `target`. A shot ID is local to the action. Use `(action_id, shot)` to join launch and flight samples, even when multiple shots start at once.

For example, at 60 frames per second advance two simulation ticks per frame. Process all events due through that tick, including tick 0 on the first frame. A double with one fork launches shots 0, 1 and 2 at tick 0 and shots 3, 4 and 5 at tick 42. Concurrent falls and projectiles share the clock.
Pre-index route events before advancing the clock. Start their animation at `start`, before consuming the endpoint event. For `walk`, `float`, `fall`, `jump` and `push` interpolate the target from `from` at `start` to `at` at `tick` with the supplied `facing`. A jump can use an arc between those endpoints. Use recorded `flight` samples for projectiles. Some monster shots use zero power or negative angles.
The public snapshot also supplies Unit.times, counters, frozen, cage, charging, interrupted,
tired, turns_left, next_move, next_value, next_count, shadows (world points), and Game.progress() (goal, done, total).
The snapshot supplies current state, including changes that have no separate event such as an item purchase. The [bot feed](bot-protocol.md#read-the-turn) accumulates events per seat between turn requests. It drops events marked `hidden=true` and skips `flight`, `walk`, `float`, `fall`, `dig`, `fill` and `stage`. A stage transition clears pending events. Use the host timeline for playback.

| kind | Meaning and extra fields |
| --- | --- |
| stage | Replace the map from `terrain`, clear units and boxes and set zero-based `stage`. Rows are top first, each a sequence of [tile, length] runs from the left. |
| spawn | Add target with `unit` kind and `hp`. Non-players also carry `role` and `hidden`. Suppress a hidden spike until reveal, including its name and position. |
| revive | Return target to life at the new position with hp and unit kind. In-room orchard revivals set checkpoint to true. |
| choose | Target chose boost. |
| face | Apply `facing` to the target. Includes the player's free `turn` action. |
| turn | Target becomes current. |
| wind | New `wind` and `previous` wind. |
| intent | The source changed its plan. Read `move`, `shadows`, `value` and `count`. The value usually gives damage before defenses. An escort threat uses the ally multiplier. Split gives the parent's current HP, chant gives percentage points, and harden gives shield. |
| move | Source begins `move`. Start-of-turn reactions can resolve first. |
| walk | Walking segment, also used for a roll or a fleeing door. |
| float | Ghost, bat or hovering heart movement segment. |
| fall | Gravity segment. |
| push | Forced movement segment, including the orchard wall. |
| status | Set the target's `status` key to `value`. Zero removes the key. |
| teleport | Instant move from the given origin. |
| shadow | Replace source warning points with shadows. The spike barrage also gives target, count and radius. Crown warnings give move, fruit count per column and radius. |
| clock_tick | The source advanced the clock through `action` (item, plane or shoot). `value` is the count before any reset. `ring=true` on the last step. A whole volley advances it once. |
| chime | `action` triggered the bell. Finish that action. If the clock survives it gets an extra turn with the cumulative `attack_pct` bonus. |
| heart_limit | Target's damage_cap, remaining damage_left and per-projectile reflect value. |
| shield | Shield gained (value) and resulting shield total. |
| jump | Jump segment. |
| fire | Start `shot` at the launch point with `ammo`, `facing`, `angle` in degrees and `power`. A mirror copy can identify its intended target. |
| takeoff | As fire, with plane ammo. |
| flight | Position of `shot` one tick after launch and at every subsequent integration tick until it ends. |
| ricochet | The indicated shot reflected at this stone contact and continues. |
| drill | The shot entered soil at from and will explode at the event position. |
| survive | Stubborn was spent. Target remains alive with the reported hp. |
| impact | Contact by shot with what (tile, body, box or out). A plane continues through boxes. |
| touchdown | Successful plane dismount before gravity. Absent if no landing fits. |
| land | Final seat position after plane. `out` indicates a missed map. Optional `aborted=true` marks an interruption in flight, including a lethal save. |
| explosion | Center, `radius`, `ammo` and optional `shot`. A spent cart uses `cart`, a mudling uses `mud` and a self-destructing attacker uses `burst`. |
| breath | One fire ray per living player. From the dragon's mouth (`from`) to the first obstacle or target center (`at`). The `blocked` value is ground, ice_wall or an empty string. |
| dig | Radius and cells [column,row,old,new], zero-based from bottom left, 0 air, 1 soil, 2 rock. |
| fill | As dig, restoring soil. Rectangular fills give width and height in place of radius. |
| damage | HP lost in `value`, shield absorbed in `blocked`, remaining `hp` and the `impact` point. `at` is the target's feet. `warned` is true if the source or target began the action with shadows, a charge or a cage. |
| heal | Recovered value, remaining hp. |
| box | A box containing item appeared. Only genuine boxes have `rotating=true`. |
| reveal | Unmask the source with `spec` and `reason`. A mimic replaces the box at `at` on shot, plane, contact or last. First contact with a spike reveals every hidden spike in the room with `unit=spike`. |
| box_lost | A box was broken without an eligible recipient. |
| steal | Source stole loot (boost identifier or stamina) from target. |
| recover | Target recovered loot after the thief died. |
| escape | The thief left through the stairs with its `stolen` upgrades. Remove from play, `hp` is zero. |
| gaze | Sight ray from the eyes to the player or shelter. The blocked field is back, ground or an empty string. |
| pickup | Source collected item for target seat. |
| freeze | Target frozen. |
| thaw | Frozen turn consumed. |
| interrupt | Target lost its charge. |
| cage | Target trapped, hp belongs to cage. |
| cage_hit | Remaining cage hp after a hit. |
| release | Target freed. |
| down | Target down with zero hp and cause. |
| life | Orchard party deaths (lost) and shared limit, including earlier rooms. |
| trap | The target encountered the source hazard named in `trap`. Wait for `life` before charging the party or `survive` for a save. |
| checkpoint | Player source activated the target flag. |
| reach | Player source touched the target door after its escape. |
| clear | Cleared `stage`, `final` indicates dungeon victory. |
| loss | Dungeon lost. |
| result | Duel `winner` seat (2 for draw). Do not infer the winner from `target`. |

## Playback check

In a fresh working directory with the game data and Basic available, run `ddt-runner --mode duel --games 100 --seed 1 --swap off` and `ddt-runner --mode dungeon --games 100 --seed 1`. Use unpaired duels so both sets have replay names ending in 1 through 100. In that directory, run the protocol test executable with `--ignored --nocapture play_200_tapes`. The [independent consumer](../protocol/src/timeline.rs) compares terrain, unit positions, HP and projectile samples after each action and checks tick order and bounds.
