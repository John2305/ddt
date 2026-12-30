# Display

## World coordinates

The simulation owns all collisions and masks. World X and Y follow its coordinates. Z points towards the eye. Actor anchors start on the plane Z = 0. During a rolling impact, the shell and players separate along the view axis so the shell does not cover a player it just struck. One model cell is 1/40 unit. The front and back lips of the stage are at +1 and -1. Floor cells share corner coordinates across 40-column strips. Moving only convex and re-entrant corners by at most 0.024 unit rounds the profile without moving collision checks. A two-column halo on each strip includes seam neighbors. Rebuilds compare the active tile data and retain all unaffected meshes.

The camera uses a 46-unit boom, a ten-degree downward pitch and a default 17-unit field width. UI guides use the same perspective divide as the camera. Input and flight timing are independent of frame rate. The renderer shares model loading, clip sampling, shadow and light-map conventions with the other local game. Default geometry is smooth, except for block-built player models. The three quality levels choose a shadow resolution of 1024, 2048 or 3072. High also enables four coverage samples.

The three players use the prone clips and the full 0.9 × 0.5 collision rectangle. A row of 19 samples supplies the inclination and a second pass fits the tilted model to the highest contact under its projected support line. The pitch eases up to 45 degrees in either direction. The unsupported rear legs hang over an edge. The release point always follows the simulation, 0.3 above the base, even as the pose bends. The same base carries the paper plane and its rider.

## Silent inspection

Run in a directory containing the release data. The same display plugin draws into a window or an offscreen image. The latter disables window creation and uses a fixed clock. The graphics card is opt-in with `--gpu`. Software rendering uses D3D12 WARP. Use the workspace resource wrappers to start local runs.

```text
ddt-game.exe --film shot --rate 60 --frames 270 --size 1280x720 --out frames
ddt-game.exe --film bench --gpu --rate 60 --bench 360 --size 3840x2160 --out frames
```

The client reads the models, bundled font and audio samples on a single worker while the renderer starts. Live play and capture both wait for these assets and compile the initial pipelines synchronously. Capture keeps the mixer offline. A black curtain covers the first six updates, then fades over 0.48 seconds, limiting how much a stalled frame can advance the fade. Use `--film opening` to record it. The `field` and `remap_all` walkthroughs use the same fade. Other inspection scenes start with the curtain removed.

Use `--map` for the dungeon code, `--stage` for a one-based level, `--at` for a starting time in seconds and `--quality low|medium|high` for detail. The benchmark records frame intervals without screenshot I/O. The console lists terrain rebuilds alongside the measured run. The first six initialization frames and twelve settling frames are excluded. A final GPU drain precedes reporting. The renderer reuses each panel independently, so changes in the trajectory, speech or hit count leave the unchanged controls alone. Lighting is refreshed when the solids, emitters or contact shadows change.

Use `--film field --map jungle --seed 57 --rate 60 --frames 1332 --raw` for a keyboard walkthrough from the title. A dungeon or duel map ID selects the menu path. It waits for the keyboard seat, moves, opens the roster, signals a target and charges a shot. Use `--fly` for a plane or `--clock` on a dungeon for a ten-second turn with an item conflict, pause and full charge. The `remap_all` scene tests every binding and restores the defaults. These scenes use the local Basic bot. Add `--save` only in a test copy to include settings or match writes.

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

The top rail shows the active objective, ten upcoming turns from `Game::order`, the wind and the clock. Slots track each unit occurrence as priority changes. The nearest occurrence of the acting unit has a gold outline. On wide maps, a terrain strip updates after digging and shows the current view, players, enemies, supplies and airborne shots. The vertical scale fits the occupied rows. Edge arrows locate teammates and targets outside the playable part of the screen. An offscreen boss shows a range and attack preview. During an enemy turn the range is to the closest living player. Otherwise it is measured from the active player. Team bubbles show the speaker even after the turn changes. Attack signals identify a visible target by name and mark the same badge with a sight. Damage labels share space with the badges and messages. A rolling hit names the player who took it. Dashed rings mark the positions in its shadow list.

The lower deck names the acting player and controller. Selected items show their count. A refused selection explains the conflict, limit or stamina shortfall. The charge pointer reverses after full power and the previous two settings have distinct ticks. A segmented clock counts down the last five seconds of a keyboard turn. Each new second sounds one short tone. Pausing stops the clock and resuming does not repeat the tone. The dial respects an angle lock except during a plane launch. Tab switches to a perspective ruler and a roster with horizontal distances from the actor. Cards get their effect values directly from the installed boost table. A choice changes the team list immediately. The draft shows the number of completed picks. Only keyboard seats display the selection keys and accept clicks.

The `panel`, `ruler` and `cards` inspection scenes include timed inputs. Use `--stage 3` for the tree preview in the first dungeon. The `error` scene expects a deliberately invalid **test copy** of the config and goes through the same loader as startup. F5 reloads the menu or restarts a fixed stage with fresh data. In a live expedition it saves the current trip.

## Front end

The live title uses the clean background and animated rigs from the title theme. Seat slots keep their own character and controller. Empty slots are omitted when building the party. The replay uses the same compact seat order. The client saves completed live matches under `replays/` with a small display section for character choices. A stage restart restores the action prefix and best shot at the start of that stage.

The results panel lists each controller and reads damage, healing and downs from simulation totals. Duels separate round statistics from series wins. For a highlight the client records the increase in that player's damage over an entire firing action. It retains both game states so the shot can be viewed again without changing the result or running a bot. The turn number appears during review. The previous power ticks come from the turns before that shot. The previous playback speed and controls return when the shot ends or the viewer skips it. The local record ranks runs by stages cleared, then by fewer turns. Live settings and local records never change combat progression.

For inspection, the `tour` scene navigates from the title to a game using keyboard input. `mouse` follows screen-space hit targets without a system cursor. `preferences` exercises control assignment, camera options, the three quality modes and help. `result --replay replays/dungeon-57.json` accepts a local tape, advances it to the score page and selects the best shot. Each scene takes the same capture arguments as a battle. Captures use separate in-memory preferences unless you explicitly request `--save` on a supported walkthrough.

## Windows gamepads

The focused game window reads up to two XInput controllers. A connected but idle pad leaves keyboard hints in place. Use a gamepad button, navigate with the left stick or aim on your turn to switch the prompts. Open **Settings → Gamepad Controls** with a pad to see the diagram. Use a key or move the mouse to restore the desktop prompts and keyboard binding editor. The two layouts are independent.

In the team lobby, press Start on pad 1 to take the first seat or Start on pad 2 to make both seats local. Pads follow the first two human players in order, skipping bots and empty seats. For a keyboard and pad duel, set the second seat to a human and leave the second pad disconnected. The keyboard and mouse can operate any local turn. A third human can use the keyboard.

| Control | Action |
| --- | --- |
| D-pad or left stick, A, B | Browse menus, confirm, go back |
| Right stick | Point toward the target to choose a side and elevation. Release to keep the angle. |
| Left stick | Move horizontally or fine-tune the angle vertically. A smaller tilt adjusts more slowly. |
| D-pad up or down | Tap to change elevation by one degree |
| RT | Hold to charge, release to fire. Press B while charging to cancel. |
| LB / RB, then X | Highlight an item or the plane and use it. Another press can stack an item. |
| LT | Hold for the ruler and unit information |
| B, Start | Skip a turn or animation, pause or resume |
| LB / RB during playback | Change speed |
| View, left or right | Hold View for the expedition journal and move between pages |
| Y, L3 | Select a flare when available, hold the left stick button to speed up an expedition |
| A, LT + X | Play a hand or confirm a mandatory discard. Hold LT, pick a card with left or right and press X to change its suit. |
| Hold R3 and press A / X / Y / B | Signal for help, attack, crate or wait |

Disconnecting an assigned pad pauses a live match and clears any pending charge. Continue with the keyboard or reconnect, center both sticks and release all buttons before resuming. The other pad keeps its player number. Input devices stay out of replay data.

For silent inspection, use `--film pads --switch --frames 2250 --until-result --raw` for a two-pad match with a disconnect, a keyboard adjustment and a mouse hold. Use `--film pads --solo --frames 2400 --until-result --raw` to face Basic or `--film pads --guide --frames 527 --raw` for the controls and help pages. These scenes feed virtual samples to the client at 60 Hz. They use the real menus and game rules. Example shots use a separate simulation to choose the aim and hold duration. The checks cover input handling and presentation. Physical controllers and their drivers still need a hands-on check.

## Languages

On first launch the game uses the Windows display language, with English as the fallback for unsupported languages. On other systems it checks the locale. In **Settings → Language**, click the arrows, press Left or Right, or press Enter. The current screen updates immediately. The selection is stored with the existing controls, levels and scores in `ddt.local.json`. Older settings keep those values and start in the system language. The client preserves unknown fields from the settings file. Unreadable settings are left untouched for that session. Completed games can still save replays.

Each catalog has its own `title`, `post`, `tide` and `star`. Edit [zh.toml](../config/zh.toml), [en.toml](../config/en.toml) or [ja.toml](../config/ja.toml) in the active configuration folder. Missing entries, blank strings and broken substitution fields fall back to that language's built-in text. A malformed TOML file uses the built-in catalog. Dungeon, map and monster IDs remain the same across languages. Replays store IDs, so you can watch them in another language. Custom bot names, bot messages, file names and technical diagnostics retain their original text.

Use `--film languages --lang zh --frames 1440 --rate 60 --raw` for a silent keyboard tour through all three settings and illustrated guides. Any scene accepts `--lang zh`, `--lang en` or `--lang ja`. The capture default is Chinese for reproducibility. For long spectator runs, `--skip-after 10` taps the configured skip key during animations after ten seconds. Normal AI decisions, choices and scoring still run.

For a short inspection of every campaign, a duel and its replay, use `--film survey --trace --lang en --save --rate 60 --frames 7400 --raw` in a disposable installation with the Basic bot. This writes local scores and tapes. The survey visits menus, samples the roster in each stage and skips most waiting and animation time between stops. The trace marks page transitions with `VIEW` and match results with `END`. A defeat still counts as a result. Increase the frame limit if a slower bot or machine needs more time.

## Expedition

Open **Expedition** from the title, choose the destination, then set up one to three seats. For a repeatable trip, select the seed row and type a decimal number. Backspace removes one digit and Delete restores a random seed. Use the arrow buttons for a one-step change. In the challenge grid, arrows move between entries, Enter toggles the highlighted rule, and Backspace clears the selection. The lower panel describes the rule under the cursor. The score multiplier does not unlock or gate anything.

| Action | Default control |
| --- | --- |
| Pick a route, reward or camp option | Left or Right, then Enter. Click the stop or the card to choose directly. |
| Inspect the party's build during combat, at a fork or after the run | Hold I or the journal button. Turn pages with Left and Right or the mouse wheel. The map is on the last page. |
| Speed up the action | Hold Shift or the speed strip for 3×. Release to return to the previous speed. |
| Walk or aim | Press Left and Right to face or walk, Up and Down to aim. You can also hold the on-screen arrows. |
| Fire | Hold Space, the power bar or its charge button. Release to fire, even if the pointer has left the bar. |
| Light up the dungeon | Press L or click the flare icon. Aim and fire a flare, then take your normal shot. |
| See the ruler and the target list | Hold Tab or the hints button. |
| Keep playing after saving | F5 during a live expedition. |
| Stop and resume later | Esc, then Save and leave. Choose Continue on the expedition screen. |

The first seat picks the next stop and the team's upgrades. The ring on the map traces the route taken so far. A thin dotted path indicates a future branch. At camp, choose between recovery and improving an item for this run. The four school badges have three pips each. Completing a set adds its signature card to the party's inventory. See the [rules](expedition.md) for theme and effect details.

In Letter Vault, light keeps the cage in place. A shot fired at the cage from inside it deals double damage. After the fight, follow the glowing amulet to the stairs on the right. A paper plane can carry the amulet past the pursuers. Once the party escapes, click or press Enter to move from the dedication to the summary.

During a group attack, the warning rings flash together. Walks finish before the attacks. The total over each target includes the whole wave. The animation clock groups events without changing the simulation or writing presentation timestamps into the recording. In the dark, an unseen enemy can still warn of an attack through a red ring. The journal only reveals potion identities the team has discovered.

A checkpoint in `saves/` holds recorded actions, the position, team setup, aim and last power values. Resume using the same game data and installed bot names. A new save supersedes the prior file for that run. Completing the run retires its save while keeping the action recording in `replays/`. A replay is read-only. A new expedition starts with a clean inventory, even with the same seed.

### House of Cards

The four lanes draw from a single 54-card deck. A soldier's shape tells you its suit. Its remaining pips tell you how much life it has left. Knock out a support to drop the cards above it. A long fall can finish a soldier that would take several shots. Hold **Tab** to see the remaining ranks. With Peek Mirror, gold marks the next number in each suit.

The party shares five cards. The bar shows what the current hand will do.

| Action | Default control |
| --- | --- |
| Play the displayed combination | Press H or click Play. It uses no stamina and empties the hand. |
| Drop an extra card | Choose with Left or Right, then H or Enter. Clicking a card drops it immediately. If time runs out, the newest cards go first. |
| Change a suit with Red Pen | Hold Tab and use Left or Right to preview the result. Release Tab and press G. You can also point to a card and click the suit button. |

A pair adds a volley to the next shot. Three of a kind adds two shells to each volley. A flush gives the party a bonus for the rest of the fight. Spades dig deeper, hearts heal on impact, diamonds bounce and clubs scatter leaves. The power bar separates the charge, shot count and previous power. Repeated hits show one running total for each target.

Take at least two courts. Break the Jack's guard before the Queen can deal reinforcements. Watch for the King to order an extra move. Any court left standing can lend a disguise to the Pale Joker.

Both Jokers draw on one health bar. Aim for the one in color. Shots pass through an undisguised Pale Joker. The panel shows the current rule and the one coming up. When damage and healing trade places, try a healing shot. As the Jokers change places, follow the stream of color. The lamp and red curtains fade with their shared health. At the very end aim at the red nose to bring color back to the table.

The [table theme](../assets/themes/suits.toml) sets the felt, wood and lamplight. The lamp lights the scenery from the moving shade. The gilt edge follows the destructible tiles. Chips and cards in the soil fall out of view when an explosion opens a hole under them. They have no collision.

### Inspect a route

Run these examples in a test copy. Use `--save` only in a disposable directory. It exercises the same save, menu and resume code as a player.

```text
ddt-game.exe --film expedition --theme letters --seed 810013 --save --rate 60 --frames 1200 --out frames
ddt-game.exe --film replay --replay replays/expedition-17.json --prompt route --rate 60 --frames 120 --out frames
ddt-game.exe --film replay --replay replays/expedition-17.json --cue wave_start --nth 2 --rate 60 --frames 180 --out frames
ddt-game.exe --film timings --replay replays/expedition-17.json
ddt-game.exe --film cadence --replay replays/expedition-17.json
ddt-game.exe --film replay --replay replays/expedition-17.json --jump-frames 1800 --frames 1800 --rate 60 --out frames
```

`--stop N` counts stops from one, including non-combat rooms. A seek replays the preceding inputs before starting the display clock. Use `--journal 1` or `--ruler` to hold an overlay, `--hurry-at S` for a speed change or `--film result --still` to inspect the summary. The timings pass advances the same playback events at 60 Hz without a renderer. It reports the number, sum and maximum duration in frames of each group, plus the accumulated waits for each seat. It excludes player thinking time and the time taken by external bot processes.

For a House of Cards recording, use `--prompt hand_play` or `--prompt hand_discard` to seek to a matching recorded input. Use `--prompt hand_paint` to find a legal Red Pen choice. These inspection modes rebuild the run up to that decision, then drive a separate keyboard session without modifying the source replay. Use `--cue court_flip`, `--cue joker_swap` or `--cue joker_last` for the corresponding animation.

Use `--film cadence` for the normal-speed input and animation clock. It counts frame numbers at 60 Hz for each seat's first and last shot, the longest wave, the end of play and the summary. Divide the span of the shots by the number of intervals, then by 60 for the mean time in seconds. A volley counts as one shot. For long captures, `--jump-frames N` skips the first N frames of a plain replay while advancing both game and sound. Use the same frame rate throughout. Add `--mouse-aim` to a single-player `--film expedition` capture to aim and release outside the power bar.

## Jungle encounters

During battle the short strip below the map gives a response to the active threat. The lower deck keeps its description until the cast finishes. A boss advertises its next move while the players act. Damage rises above both units' health tags after a close-range attack. The shell marker follows the captain's rear as it changes sides. A rear hit stays on the struck side through the flash. The captain then turns to face the shooter. The jump marker remains until landing. The tree sends seeds to the actual spawn positions and vines to the trapped character. Watch for a golden orb before its party-wide attack. A direct ice hit can interrupt the charge.

Use `--film campaign --map jungle --seed 57 --speed 4 --until-result --trace` with `--frames 12000` and the usual size and output options to drive three Basic seats from the title. Run from a separate installation with the example bot available. Add `--save` only when testing the local record and replay files. A trace gives frame numbers, times, stages, turns and events. The frame limit still applies if no result is reached. For a shorter recording, use `--film replay --replay replays/dungeon-57.json --turn 25` with the actual saved filename. The seek uses the replay actions and normal skip path to reach a global turn. The `discharge --stage 3` scene exercises the unbroken attack.

## Temple encounters

The lamp-lit approach, morning garden, paired pillars and volcanic ridge use the same temple architecture in different light. The wagon rolls according to distance traveled. The health panel switches to the replacement as soon as it spawns. Each successful ram removes one seal on the gate. A destroyed wagon only counts against the loss limit when it did not reach the gate. The green ring marks an ally that accepts healing rounds. Beetles show an approach until their bite starts. The nursery shows the remaining allowance for this round separately from the plant's total health. The stem grows with its hit area, while the leaves and petals retain their shape. The health tags on the two guardians remain through a knockout. The standing twin starts a recovery beam, then the fallen twin gets up on the revive event. The younger guardian's three throws follow the three actual launch times, including the flight interval between them.

During the dragon's warning, dashed lines show which players are still exposed. Ice raises a wall on the spring. During the breath, each fire trail starts at the animated mouth and ends at the cover or player reported for that ray. A wall can protect several seats before breaking. Its lost health is labeled separately in cyan. The dragon loses its front armor while panting. Scale strikes during armored phases, each individual pebble, the wagon ram and the last successful watering all have separate cues. Ice rising and the two totem effects have a brief lead-in timed from their spawn. The crown remains the target during its other phases.

Use `--film campaign --map temple --seed 801 --speed 4 --rate 60 --frames 12600 --until-result --trace` to exercise the four stages. Short inspection scenes on the same map include `sling`, `shove` and `repair` on stage 1, `gnaw --stage 2`, `revival --stage 3` and `breath --stage 4`. Each sets up a starting position, then uses the game rules for the action.

All 24 upgrades have card descriptions. The movement control uses free distance before stamina and the wind panel only shows a forecast when the player has one. Trajectory guides distinguish airborne travel from projectile perks, including ricochet and drilling.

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
* The red crosshairs in the two gullies follow the remaining plug. The sight turns green when a continuous run of columns exceeds the shell width and every column exceeds the roll depth. The roller follows its forecast and rebounds at stone walls. It takes one fifth of normal damage with an intact shell and double damage while trapped. Watch for the second struggle, the jump out of the pit and the partial refill.

Use `--film campaign --map orchard --seed 1101 --speed 4 --rate 60 --frames 12000 --until-result --trace` for a full run. The following controlled starts take `--map orchard`. Each runs through the same input and event playback as a match.

* Stage 1 supports `hanging`, `fruit_shot`, `windfall`, `kept_life`, `spikes`, `checkpoint`, `flag_teeth`, `door_run`, `wall_return` and `last_life`.
* Stage 2 supports `rain_down`, `rain_up` and `lockout`.
* Stage 3 supports `rebound`.

## Moonlit Harbor

The sixth cover opens [Moonlit Harbor](harbor.md). Watch the numbers above the pans, the bracketed note over the conductor and the two gold markers on the pier.

* Aim at the lighter pan. One shot adds one weight. Equal weights send a wave through both guards, then the pans reset.
* Ring the three shells in order. Each right note hurts the conductor. The third completes the chord for extra damage. A wrong note starts the phrase over. A volley plays just one note.
* Stand between the gold markers to hit the whale at full strength. Mist Breath hurts players outside the light, then the other lamp takes over. The tail wave reaches everyone.

## Night Kiln

The seventh cover opens [Night Kiln](kiln.md). Hold Tab for the room rules, distances and enemy plans.

* Follow the gold seam from lamp to lamp. When a shot lands it moves after the last shell of the volley.
* Shoot the jar to fill the shared glaze reserve. Each damaging shot at the elephant costs one drop, even if the shot fires several shells. The drops over its head show what the whole team has left.
* Match the marked band on the power bar. Blue accepts up to 60 and orange starts at 70. A hit in the band changes the flame for the next shot.

For a full run with three Basic players, use `--film campaign --map harbor --seed 1500001 --speed 2 --rate 60 --frames 10400 --until-result --trace` or substitute `--map kiln --seed 3400001`. Add `--raw` for RGB frames and the offline mix. With a recording from the same build, use `--film replay --replay <file> --stage 2 --speed 1 --rate 60 --frames 1800 --raw` to watch the middle room for 30 seconds.

## Duels

The archive lists the arena and format. In a series it also labels the round and the score at the start of that round. New files include the outcome, turn count and UTC save time in seconds since the Unix epoch in the optional `display` object. The archive shows the outcome and elapsed time. Older files keep their original names. Campaign rows show the dungeon, difficulty and player count. Only visible rows request metadata. Files over 2 MiB retain their filename and open normally. During playback, the power gauge holds the released shot, shows the previous setting separately and lists the viewing controls.

The selector samples the actual terrain for each map in `config/duels/`. Choose the hill, terraces, valley, floating islands or pillars, or let the rules select a map each round. The title and tip come from the chosen file. Each arena loads its own landscape, light and air settings. The players enter from opposite sides by crawling along a copy of the terrain. The original starting units and their first turn are unchanged.

A match can last one game or end at two or three wins. A draw ends a single game and awards no points. It requires another round in a longer match. When both seats are bots, the results stay open for 3.6 seconds between rounds. Move the selection to stay on the results. Enter continues immediately. Restarting the round keeps its original seed, resolved map and opening score.

The camera frames both players between moves, follows the shot and eases into the decisive contact. The presentation clock slows around the last knockout, including motion paths, hit effects and the terrain cut. The speed keys still work. Press P to skip the animation. High shots keep the ground in view and separate altitude cues show the airborne rounds. At 4× the mixer fades short bursts of fire and impacts after the initial attack, keeping the closing hit at its full length. A plane leaving the arena uses the last flight sample for the cutaway and exit effects. This changes only the drawing coordinates. Individual saved rounds retain the standard action list, including the resolved map in the start action. The optional `display.series` holds the starting wins, draw count and target. A tape without that section plays as a single round.

Use `--film versus --map random --best-of 3 --seed 1206 --speed 4 --until-result --trace --rate 60 --frames 6000` for a match between Basic players. Add `--save` to write each local round or use `--best-of 1` with a specific map ID for a single game. The seed selects the first round. Later rounds use fresh seeds just as in the live menu. Use `--film archive_play --replay replays/duel-1206.json` with an existing file to select it in the archive and exercise all three viewing speeds.
