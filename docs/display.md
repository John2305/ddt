# Display

## World coordinates

The simulation owns all collisions and masks. World X and Y follow its coordinates. Z points towards the eye and actors occupy the plane Z = 0. One model cell is 1/40 unit. The front and back lips of the stage are at +1 and -1. Floor cells share corner coordinates across 40-column strips. Moving only convex and re-entrant corners by at most 0.024 unit rounds the profile without moving collision checks. A two-column halo on each strip includes seam neighbors. Rebuilds compare the active tile data and retain all unaffected meshes.

The camera uses a 46-unit boom, a ten-degree downward pitch and a default 17-unit field width. UI guides use the same perspective divide as the camera. Input and flight timing are independent of frame rate. The renderer shares model loading, clip sampling, shadow and light-map conventions with the other local game. Default geometry is smooth, except for block-built player models. The three quality levels choose a shadow resolution of 1024, 2048 or 3072. High also enables four coverage samples.

The three players use the prone clips and the full 0.9 × 0.5 collision rectangle. A row of 19 samples supplies the inclination and a second pass fits the tilted model to the highest contact under its projected support line. The pitch eases up to 45 degrees in either direction. The unsupported rear legs hang over an edge. The release point always follows the simulation, 0.3 above the base, even as the pose bends. The same base carries the paper plane and its rider.

## Silent inspection

Run in a directory containing the release data. The same display plugin draws into a window or an offscreen image. The latter disables window creation and uses a fixed clock. The graphics card is opt-in with `--gpu`. Software rendering uses D3D12 WARP. Use the workspace resource wrappers to start local runs.

```text
ddt-game.exe --film shot --rate 60 --frames 270 --size 1280x720 --out frames
ddt-game.exe --film bench --gpu --rate 60 --bench 360 --size 3840x2160 --out frames
```

Use `--map` for the dungeon code, `--stage` for a one-based level, `--at` for a starting time in seconds and `--quality low|medium|high` for detail. The benchmark records frame intervals without screenshot I/O. The console lists terrain rebuilds alongside the measured run. The first six initialization frames and twelve settling frames are excluded. A final GPU drain precedes reporting.

## Timed actions

The display indexes fire and flight by shot number and plays each event at its action-local 120 Hz tick. The final flight point is the exact contact. A 45 ms freeze follows contact. Ground edits, health and positions change on the same clock. Skip switches to the session's resolved snapshot. Movement through a volley uses each recorded falling step. Debris count and size follow the removed soil area. The extra visual particles have no collision authority.

For a clip, add `--rate 60 --frames 270 --raw` to a film command. This writes packed RGB24 and a 24 kHz, stereo PCM16 WAV of the same name. The recorder never connects to a device. `shot`, `double`, `fork`, `ice`, `heal`, `plane`, `stone` and `drop` are controlled starting positions. The setups include an injured teammate, a stone shelf and a duellist on a narrow support. Presses, launches and impacts use the normal input and rule paths. Use `high` for a long lob. Add `--speed 2` or `--speed 4` to exercise the rate controls in flight, or `--skip-at 1.6` to exercise the skip key at a fixed time.

To review a runner tape without launching the bots again, run with the matching data files and a separate output folder. A five-second sample at four times normal speed takes the form below. Set `--at` in playback seconds to inspect a later passage. Each raw frame is width × height × 3 bytes.

```text
ddt-game.exe --film replay --replay replays/dungeon-5.json --speed 4 --rate 60 --frames 300 --size 960x540 --raw --out frames
```

The local mixer reads the PCM WAV library, pans relative to the camera, changes the charge and flight rates continuously and fades loops at both ends. A bounded queue sends the same PCM blocks to the default Windows output when a window is running. A missing output device leaves the game playable. No system controls are changed.

## Character animation

A character keeps its own stride, previous pose and contact profile. The authored walk distance drives the cycle, with four frames of easing when returning to aim. A legal step down never starts a separate human landing sequence. The normal fall timeline handles a larger drop. A luminous version of the same model marks a ghost. Shells follow their wearer and finish breaking before removal.

A monster clip's release frame aligns with its first damage, jump or outgoing shot. A short approach that ends out of range stays a walk. The boss camera includes the team through the wind-up. World labels avoid the aim guide and hide under passing shots. A message stays visible for 2.5 seconds of unpaused game time. A cleared stage remains on screen as the party rises.

Use the silent scenes `crawl` (also `--avatar star` or `--avatar tide`), `party`, `blocked`, `foe --stage 1` through `3`, and `cheer` for the ramp, disabled teammates, unavailable landing, enemy attacks and stage transition. These scenes build controlled starting states and do not modify the installed data.

## Battle deck

The top rail shows the active objective, ten upcoming turns from `Game::order`, the wind and the clock. Slots track each unit occurrence as priority changes. The strip under the rail shows the current view, players, enemies, supplies and airborne shots. An offscreen boss shows a range and attack preview at the nearest edge. During an enemy turn the range is to the closest living player. Otherwise it is measured from the active player. Team bubbles show the speaker even after the turn changes. Dashed rings mark the positions in its shadow list.

The lower deck stays with the actor. Human controls show remaining stamina, recent launch marks, direction and campaign items. The dial respects an angle lock except during a plane launch. Tab switches to a perspective ruler and a roster with horizontal distances from the actor. Cards get their effect values directly from the installed boost table. A choice changes the team list immediately.

The `panel`, `ruler` and `cards` inspection scenes include timed inputs. Use `--stage 3` for the tree preview in the first dungeon. The `error` scene expects a deliberately invalid **test copy** of the config and goes through the same loader as startup. F5 reloads the menu or restarts the current stage with fresh data.

## Front end

The live title uses the clean background and animated rigs from the title theme. Seat slots keep their own character and controller. Empty slots are omitted when building the party. The replay uses the same compact seat order. The client saves completed live matches under `replays/` with a small display section for character choices. A stage restart restores the action prefix and best shot at the start of that stage.

The results panel reads damage, healing and downs from simulation totals. For a highlight the client records the increase in that player's damage over an entire firing action. It retains both game states so the shot can be viewed again without changing the result or running a bot. The local record ranks runs by stages cleared, then by fewer turns. Live settings and local records never change combat progression.

For inspection, the `tour` scene navigates from the title to a game using keyboard input. `mouse` follows screen-space hit targets without a system cursor. `preferences` exercises control assignment, camera options, the three quality modes and help. `result --replay replays/dungeon-57.json` accepts a local tape, advances it to the score page and selects the best shot. Each scene takes the same capture arguments as a battle. The inspection scenes do not write settings or records.

## Jungle encounters

During battle the short strip below the map gives a response to the active threat. The lower deck keeps its description until the cast finishes. A boss advertises its next move while the players act. Damage rises above both units' health tags after a close-range attack. The shell marker follows the captain's rear as it changes sides. A rear hit stays on the struck side through the flash. The captain then turns to face the shooter. The jump marker remains until landing. The tree sends seeds to the actual spawn positions and vines to the trapped character. Watch for a golden orb before its party-wide attack. A direct ice hit can interrupt the charge.

Use `--film campaign --map jungle --seed 57 --speed 4 --until-result --trace` with `--frames 12000` and the usual size and output options to drive three Basic seats from the title. Run from a separate installation with the example bot available. Add `--save` only when testing the local record and replay files. A trace gives frame numbers, times, stages, turns and events. The frame limit still applies if no result is reached. For a shorter recording, use `--film replay --replay replays/dungeon-57.json --turn 25` with the actual saved filename. The seek uses the replay actions and normal skip path to reach a global turn. The `discharge --stage 3` scene exercises the unbroken attack.

## Temple encounters

The lamp-lit approach, morning garden, paired pillars and volcanic ridge use the same temple architecture in different light. The wagon rolls according to distance traveled. The health panel switches to the replacement as soon as it spawns. Each successful ram removes one seal on the gate. A destroyed wagon only counts against the loss limit when it did not reach the gate. The green ring marks an ally that accepts healing rounds. Beetles show an approach until their bite starts. The nursery shows the remaining allowance for this round separately from the plant's total health. The stem grows with its hit area, while the leaves and petals retain their shape. The health tags on the two guardians remain through a knockout. The standing twin starts a recovery beam, then the fallen twin gets up on the revive event. The younger guardian's three throws follow the three actual launch times, including the flight interval between them.

During the dragon's warning, dashed lines show which players are still exposed. Ice raises a wall on the spring. During the breath, each fire trail starts at the animated mouth and ends at the cover or player reported for that ray. A wall can protect several seats before breaking. Its lost health is labeled separately in cyan. The dragon loses its front armor while panting. Scale strikes during armored phases, each individual pebble, the wagon ram and the last successful watering all have separate cues. Ice rising and the two totem effects have a brief lead-in timed from their spawn. The crown remains the target during its other phases.

Use `--film campaign --map temple --seed 801 --speed 4 --rate 60 --frames 12600 --until-result --trace` to exercise the four stages. Short inspection scenes on the same map include `sling`, `shove` and `repair` on stage 1, `gnaw --stage 2`, `revival --stage 3` and `breath --stage 4`. Each sets up a starting position, then uses the game rules for the action.

All 24 upgrades have card descriptions. The movement control uses free distance before stamina and the wind panel only shows a forecast when the player has one. Trajectory guides distinguish airborne travel from projectile perks, including ricochet and drilling.

The live startup uses synchronous pipeline compilation just like capture. A black curtain covers the first six updates, then fades over 0.48 seconds, limiting how much a stalled frame can advance the fade. Use `--film opening` to record it. Other inspection scenes start with the curtain removed.

## Letter dungeon

Choose normal or hard on the atlas. The title, best result and replay use the chosen difficulty. A reload keeps it. Tapes carry friendly ice in their start action. Older display metadata still works when the start action has no setting.

Letter shapes face the camera on either heading. The floor readout shows the acting player or, on an enemy turn, the closest living player. Strength uses stamina, armor uses the shield and gold counts defeated enemies on this floor. Escape adds no gold. It is a display tally with no spending or progression.

The false healing box has a fixed cross. Only a reveal adds the X to the roster and turn order. A star follows the stolen boost and a lightning bolt follows stamina. The thief blinks away first, then runs toward the green stair sign. The loot trail reverses on recovery. A caught player can still turn and fire. A red sight line marks a player exposed to the gaze. The red ray strikes an exposed player, a green ray glances off a turned back and an amber ray stops at a wall. Each nameplate shows the player’s facing. The petrified player turns gray and loses one action.

The amulet's return shot uses each real launch. A portrait over the mirror identifies the player being copied. A second reply has its own release, independent of additional rounds and forks in the first shot. The camera frames the marked lanes together during a collapse. The brick count and warning radius come from the selected rules. Warning rings stay in place while the bricks fall.

Use `--film campaign --map letters --seed 901 --speed 4 --rate 60 --frames 15600 --until-result --trace`. The controlled scenes `disguise`, `pass_box` and `shoot_box` start with the same two boxes. Use `eye_line --stage 3` for the three sight lines. All four take `--map letters`. For the hard atlas, use `--film atlas --map letters --difficulty hard`.

## Tower

The camera climbs between landings. The sunset with its orreries gives way to hanging banners, bronze gears and stained glass. The tower uses a separate score for each landing and for the last fight. Room number, attack strength, hit count and affected players come from the game. The nameplate and deck describe the same attack until its animation finishes. The red rings on the ground can already show a fresh target during recovery.

* A clear shell reveals the key inside the large glob. A press is measured from the glob. A split has two blue marks. Both offspring inherit the remaining health at activation. Slime weakens one shot.
* The choir buffs the warden with every chant. The labels show the accumulated effect. A lob can travel over the warden to knock out the singers.
* An item, shot or flight advances the dial. The twelfth step shows the trigger, the permanent attack increase and the inserted clock turn. The pendulum and falling gears follow the timed paths and strike the marked positions.
* The heart has a separate damage allowance bar. Hits that reach the cap, shield absorption, reflected damage and the running sum of the spikes have different labels. A ghost can send a pickup to another player. The trail and receipt use the recipient in the event.

Use `--film campaign --map tower --seed 1001 --speed 4 --rate 60 --frames 12000 --until-result --trace` for a complete run. For the smaller setups, use `--map tower` and one of `--film tiny_globs`, `--film chorus --stage 2`, `--film clock_item --stage 3`, `--film clock_plane --stage 3`, `--film spike_hit --stage 4` or `--film gift --stage 4`.

## Orchard

The upper left plate tracks losses across the three rooms. Each lit segment is one life still available to the party. The totals also appear in the results. Only a recorded loss spends a life. Surviving at one hit point leaves the counter alone. The next action can return a fallen player to a lit flag or to safe ground beyond the thorns. A small flag on the next portrait marks a pending return. A gold trail follows a one-hit-point save back to safety if a trap sent the player to a checkpoint.

* Watch the red line on the obstacle course. The thorn wall sweeps to it at the end of a round. Flags stream with or against the wind. Hidden spikes appear on their first contact. A hanging orange fruit can be shot down. A green fruit launches at passing planes. The plane gauge reverses at the room's power limit. The door makes a single dash.
* Each shadow under the tree covers one lane. Four fruit follow each path in succession. The green gaps between lanes are safe. Rising waves lock flight. The camera widens during a wave, and the splashes sound once per impact time.
* The red crosshairs in the two gullies mark breakable soil. The roller follows its forecast and rebounds at stone walls. It takes one fifth of normal damage with an intact shell and double damage while trapped. Watch for the second struggle, the jump out of the pit and the partial refill.

Use `--film campaign --map orchard --seed 1101 --speed 4 --rate 60 --frames 12000 --until-result --trace` for a full run. The following controlled starts take `--map orchard`. Each runs through the same input and event playback as a match.

* Stage 1 supports `hanging`, `fruit_shot`, `windfall`, `kept_life`, `spikes`, `checkpoint`, `flag_teeth`, `door_run`, `wall_return` and `last_life`.
* Stage 2 supports `rain_down`, `rain_up` and `lockout`.
* Stage 3 supports `rebound`.

## Duels

The archive lists the arena, format, round and opening score beside a local file. Campaign rows show the dungeon, difficulty and player count. Only visible rows request metadata. Files over 2 MiB retain their filename and open normally. During playback, the power gauge holds the released shot, shows the previous setting separately and lists the viewing controls.

The selector samples the actual terrain for each map in `config/duels/`. Choose the hill, terraces, valley, floating islands or pillars, or let the rules select a map each round. The title and tip come from the chosen file. Each arena loads its own landscape, light and air settings. The players enter from opposite sides by crawling along a copy of the terrain. The original starting units and their first turn are unchanged.

A match can last one game or end at two or three wins. A draw ends a single game and awards no points. It requires another round in a longer match. When both seats are bots, the results stay open for 3.6 seconds between rounds. Move the selection to stay on the results. Enter continues immediately. Restarting the round keeps its original seed, resolved map and opening score.

The camera frames both players between moves, follows the shot and eases into the decisive contact. The presentation clock slows around the last knockout, including motion paths, hit effects and the terrain cut. The speed keys still work. Press P to skip the animation. Individual saved rounds retain the standard action list, including the resolved map in the start action. The optional `display.series` holds the starting wins, draw count and target. A tape without that section plays as a single round.

Use `--film versus --map random --best-of 3 --seed 1206 --speed 4 --until-result --trace --rate 60 --frames 6000` for a match between Basic players. Add `--save` to write each local round or use `--best-of 1` with a specific map ID for a single game. The seed selects the first round. Later rounds use fresh seeds just as in the live menu. Use `--film archive_play --replay replays/duel-1206.json` with an existing file to select it in the archive and exercise all three viewing speeds.
