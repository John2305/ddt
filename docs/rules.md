# Rules

[The rules file](../config/rules.toml) supplies the defaults compiled into the library and the runtime overrides. Each stage defines its ground and spawns. Each monster file supplies its dimensions, speed, health and move parameters. The loader reads the file in the working directory when present, falling back to the compiled rules only when the file is absent. `Game::reload` rebuilds the current stage from a new data set. To keep the current difficulty or arena, select it on that data set before reloading.

## Space and time

World coordinates use rightward x and upward y. Unit positions are at the center of the feet. Terrain cells are 0.05 units across. Empty, soil and stone have codes 0, 1 and 2. A prone player occupies a 0.9 by 0.5 rectangle, measured from the center of its lower edge. A player can climb a three-cell step, or up to 16 cells from a pit. For the pit test both surfaces one ordinary crater diameter (1.1 units) away must rise more than half a cell above the feet. Walking costs 20 stamina per unit at 1.5 units per second. A walk must be affordable in full. Only the distance actually moved costs stamina. Solid enemies can stop a walk. Turning in place reverses facing at no cost. Losing support causes a fall. Landing costs no health. Falling below the map downs the unit.

Both the preview and the live shot start 0.3 above the base of the player. Choose a facing, whole degrees from 0 to 90 and whole power from 1 to 100. Speed is 0.2525 times power. Gravity is 10.6, linear drag is 0.26 and horizontal acceleration is 0.318 times wind. Wind starts at zero before each stage's first activation. At the start of every activation, including monster and ghost turns, add a random number of tenths from −15 through 15 and clamp to ±5. A deterministic generator supplies wind changes, boosts, drops and monster choices.

Each 1/120 second step uses the closed form of linear drag. For step length t, drag k and external acceleration a, let u = (1 − exp(−kt)) / k. Displacement is v u + a (t − u) / k. The next velocity is v exp(−kt) + a u. The zero-drag case uses uniform acceleration. The swept radius of 0.08 is tested against cell edges, rounded corners, other living bodies (except nonblocking scenery) and boxes. The shooter is excluded from direct contact. The closest contact wins. At an exact tie terrain precedes bodies, then boxes. The upper edge is open. Crossing a side or the bottom ends flight.

Normal damage is 200 within 0.2 units of a body's nearest point. It falls linearly to 30% at exactly 0.9 units (60 damage). Any distance greater than 0.9 deals zero damage. A damaging shell that reaches an ally's cage hits the cage. Excess damage does not carry through to the captive. Friendly damage and friendly freezing are separate switches, both off by default. An ally can still intercept a projectile and a crater can drop anyone. Impacts in one step resolve damage before circular soil removal and settling. Craters have radius 0.55. Stone survives. Ice and healing leave the terrain intact.

For ordinary shells, multiply base damage by the range factor, the double and fork factors, `1 + 0.4 × damage purchases`, `1 + strong bonus`, `1 + pickup bonus`, the first-volley factor and `1 − slime / 100`. The pickup bonus and slime are consumed by the next non-plane shot, even if it uses special ammunition. Each projectile resolves separately. For example, one double and one fork fire six shells worth 70 base damage each before falloff. Two damage purchases alone give 360.

On a monster, a burst at or above the top edge uses the top multiplier. Other hits use the front multiplier on the facing side, including the center line, and the rear multiplier otherwise. The fatigue multiplier is `max(tired, 1)`. For players, petrification doubles damage and pit protection can reduce it. Apply stage and attack modifiers and any special defenses before rounding positive damage to the nearest integer, halves up. Then apply the mirror's copy cap, subtract shields first and limit HP loss to the remaining HP. A lethal save can leave 1 HP.

## Turns

Each player starts with 1,000 HP, speed 100 and 100 stamina. Initial due times are zero. Select the lowest due time, then the lowest unit index. Players precede monsters. Passive units and defeated non-players have no slot. New non-player spawns normally start one base interval after the current unit's due time.

A normal activation adds `10000 / speed` to the unit's due time. For a living, unfrozen and uncaged player, multiply this by `1 − 0.30 × clamp(stamina / stamina_max, 0, 1)`. A player ending at 60 of 100 stamina and speed 100 waits 82. A qualifying `hunter` kill reduces that to 57.4. The queue predicts ten activations using current spending for this turn and full spending in future turns. The clock, roller and high-damage warden leave a living player a response before their next normal action. An immediate clock action has priority and preserves the normal appointment, subject to that response rule.

At turn start, refill stamina to the current maximum plus the stored pickup, less tax, then apply any theft cap. Reset purchases, free walking distance and ghost range, and reduce the plane cooldown by one. Frozen, caged and petrified turns pass automatically with no stamina savings. The default keyboard time setting is 20 seconds. The configured choices are 10, 15, 20, 30 and unlimited. An action timeout skips the turn. See [bot timing](bot-protocol.md#retries-and-restarts) for process budgets.

| Item | Cost | Effect |
| --- | ---: | --- |
| double | 40 | Add a volley at 0.35-second intervals. All damaging shells, including the first, deal 70% each |
| fork | 50 | Add a shell on either side, spaced by 6 degrees. All damaging shells, including the center shot, deal 50% each |
| damage | 35 | Add 40% per use, at most twice |
| ice | 50 | Freeze the next activation on a direct hit. Bosses resist freezing but charging can be interrupted |
| heal | 50 | Restore 250 health to allies within the blast |

Repeat and fork combine. Additional purchases add another volley or another pair at successive offsets without compounding the scale factors. Damage, ice and healing are mutually exclusive types. Ice and healing can each be bought once. Healing affects living allies, including the shooter, without falloff or volley penalties. Direct ice hits also activate special reactions such as freezing a spring. After thawing, a monster resists another freeze through its next action. For a player the protection ends on the next accepted action. Items last through a plane flight. A regular launch or a skip ends the activation. A clock chime, reaching an exit or being downed can end it earlier.

A plane follows the shot equations. It collects ordinary boxes without stopping and ignores ricochet, drill and shot purchases. At terrain contact it searches within 0.5 for a free landing, then settles under gravity. On body contact it searches beside both edges of the body with the same tolerance. Check for overlap at both dismount and floor height. If no landing fits, the player stays at the original position. Leaving the map downs the flyer unless saved. A flight is initially available, with a three-activation cooldown and three uses per stage. For example, flying on personal turn 1 allows another flight on turn 4. The preview shows up to 1.5 units along the center path.

## Duel arenas

Select an ID from [config/duels](../config/duels) or choose `random`. The five built-in stages place the players on opposite sides of the same mirrored terrain.

| ID | Terrain |
| --- | --- |
| [mound](../config/duels/mound.toml) | A 2.5-unit hill of destructible soil blocks low shots. |
| [steps](../config/duels/steps.toml) | Four stone terraces on each side with a 0.8-unit soil cap. |
| [bowl](../config/duels/bowl.toml) | A deep central basin with destructible rims. |
| [isles](../config/duels/isles.toml) | Two unsupported islands. A hole through an island can drop a player out of the match. |
| [pillars](../config/duels/pillars.toml) | Four stone columns shelter the gaps between them. |

Use `Data::duel_maps()` for sorted IDs and `data.select_duel(id, seed)` before creating or reloading a duel. The selected stage is in `data.r.duel`. The runner accepts `--mode duel --list`, `--mode duel --map isles` and `--mode duel --map random`. Its default map is mound. Paired games share the same seed and map. A recording stores the resolved ID and the friendly ice setting. Older recordings without an ID use the inline duel stage in the rules file.

Duels have no draft, monsters or periodic pickup drops. The last survivor wins. If both are down at the end of an activation the result is a draw. Use `--friendly-ice on` or `off` to override the rules. The runner defaults to `--swap on` in a duel. Each pair swaps bot assignments and uses one independent seed. With `--swap off` every game advances the seed.

Basic opens with double while both players have full health, then conserves stamina. When a clear low trajectory can hit the target it sometimes chooses an angle of 40° or less, using the public wind and turn number. Its general aiming policy prefers arcs near 55° beyond 5.5 horizontal units when top hits are suitable. Rescue and rear hits use other priorities. The final aim varies by up to 1 degree and 2 power, clipped to the allowed range. Player controls use the full legal range.

## Dungeons

One to three players share a team. Use `--list` for the available dungeons, `--dungeon temple` to play a particular one and `--stage 2` to isolate its second room. Without `--stage` a run starts in the first room and progresses through the entire dungeon. A round ends when each surviving player has acted at least once. A fast player can act multiple times. The orchard counts all seats, including players waiting to respawn. At the end of an activation, failure takes priority over clearing the stage.

Normal is the default. `--difficulty hard` multiplies monster HP by 1.3 and damage by 1.25. HP is rounded once for difficulty, then again for party size. Allies and objects retain their base stats. Mirrored volleys and their damage cap also scale. Extra move changes come from each [dungeon file](../config/dungeons). `Data::load_difficulty(name, hard)` applies them before stage selection. Recordings preserve the difficulty. An omitted flag means normal.

| Dungeon | Rooms | Additional change on hard |
| --- | ---: | --- |
| [jungle](../config/dungeons/jungle.toml) | 3 | Pitcher horizontal error shrinks to 0.35. |
| [temple](../config/dungeons/temple.toml) | 4 | The dragon can push players 3.8 units. |
| [letters](../config/dungeons/letters.toml) | 4 | The mirror drops five bricks per collapse. |
| [tower](../config/dungeons/tower.toml) | 4 | The clock's gear radius grows to 0.9. |
| [orchard](../config/dungeons/orchard.toml) | 3 | The roller travels up to 6.25 units. |

### Expedition

The seeded [expedition](expedition.md) has its own route, team upgrades and checkpoints. Fixed dungeons retain their usual rules.

### Upgrades

Each seat chooses one of three distinct random upgrades at the start of each dungeon stage. Basic takes the first entry in the randomized offer. Picks persist for this run and cannot repeat on that seat, even if stolen. Separate seats may pick the same upgrade. Item costs have a floor of 15.

| ID | Effect |
| --- | --- |
| big_crater | Increase crater radius by 40%. |
| strong | Increase shot damage by 20%. |
| cheap_double | Reduce double cost by 15. |
| endurance | Add 20 maximum stamina. |
| quick | Add 7 speed. |
| extra_plane | Add two plane uses per stage. |
| fast_plane | Reduce the plane cooldown by one personal turn. |
| medic | Increase healing from a shell by 50% and reduce its item cost by 15. |
| sight | Double the length of the preview. |
| steady | Halve wind acceleration for this seat. |
| padded | Start each stage with 200 shield. Any old shield expires. |
| opener | Double the first damaging volley per stage, including its repeats and forks. Ice, healing and planes leave this available. |
| lucky | Set the shared drop period to two living party actions. Multiple copies give the same period. |
| ricochet | Reflect each shell once at stone. The next stone contact detonates it. |
| breather | Recover 120 health on a skip, including a timeout. Forced passes do not count. |
| light_feet | The first two units of walking each turn are free across all walk commands. |
| mole | Reduce incoming damage by 30% when both sides rise above the feet. Test the floor one ordinary crater diameter to either side. |
| hunter | A personal monster kill shortens the next wait by 30% after the stamina discount. Multiple kills give the same discount. |
| drill | Move the burst point up to 0.5 along the incoming direction on soil. Stop at stone. Applies to damaging shells. |
| sticky | Delay a monster by 20% of the remaining wait on a damaging or shield hit, or a direct ice hit. Cannot repeat before that monster acts. |
| guardian | Healing shells give each affected ally 100 shield, even at full health. |
| rough_landing | A successful plane landing deals 100 base damage to monsters within one unit of the feet and pushes them up to one unit away. |
| stubborn | Survive a first lethal hit or hazard at 1 health. A fall or orchard trap moves the player to safe ground. Spent for the rest of the run. |
| weather_eye | Reveal the actual wind on the next activation in this stage. Random drops cannot change the forecast. |

### Recovery and pickups

Surviving players recover 30% of maximum health between stages, capped at full health. Downed players return at half health, or full health in the orchard. Plane supplies reset.

Every third party activation that ends with the acting player alive can produce a random rotating box. The timed drop stops when two rotating boxes are already present. A defeated thief can still add a bonus box. Each box is 0.4 units square. Touch it, fly through it or hit it to collect 300 HP, one flight, +50% damage for the next shot, 40 extra stamina on the next activation or 200 shield. A stationary healing box in the letter dungeon is a mimic.

Normally the party loses when everyone is down. While an ally survives, a downed player becomes an untargetable ghost. A ghost can float a total of ten units per activation and pass genuine pickups to the living ally with the least HP, breaking ties by seat. Skip to end a ghost turn.

The orchard uses a shared allowance of 4, 7 or 12 deaths for one, two or three players across all three rooms. Reaching the limit loses the run. Below it, even a full wipe is recoverable. Downed players return at full HP at the start of their next slot, near a lit checkpoint or starting position. The return clears shield, temporary statuses, stored bonuses and plane cooldown, preserving remaining plane uses. See [monsters](monsters.md) for individual goals and hazards.

## Replay stress test

Build the [soak example](../protocol/examples/soak.rs) in `ddt-protocol` with the release profile. From the project root, run `soak 1 100000 4` with the path to the executable. The three arguments are the first seed, game count and worker count. To reproduce one case, keep the same configuration and run `soak SEED 1 1`.

The test mixes complete dungeons, isolated rooms, duels and expeditions without extra curses. Actions include random shots, aimed shots with varied flight times, movement, items and upgrade choices. Each input takes a JSON round trip before replay in a second game. The test compares both games after each input and automatic step, including events, terrain, unit state and flight paths. It also checks for nonfinite values. Most starts reuse parsed configuration. A sample of starts reloads it through the replay reader.

A mismatch, invalid action, game exceeding 10,000 steps or worker without progress for 90 seconds fails the test and reports the seed. These limits apply only to the test. Use the per-stage and upgrade counts to check coverage. Win rates from random inputs do not measure difficulty.
