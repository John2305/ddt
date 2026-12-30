# Procedural audio

This is a standalone Rust tool with no dependencies. Build its manifest
`tools/sound/Cargo.toml` and run from the game root. It writes files only.
The game does not need the tool at runtime.

- `ddt-sound common` writes the 31 shared cues.
- `ddt-sound jungle` writes title, select, jungle and jungle_boss as well as
  voices and gestures for five creatures. The move names are the **move IDs**
  in the monster definitions, not the names of the animations.
- `ddt-sound dub tools/sound/world.txt output.wav 240` scores the 60 Hz,
  four-second 57 degree capture with a 36-frame draw. It is a hand-timed
  audition of the first display build, including its terrain rebuild at
  frame 176. `audition.txt` with 1080 frames is a separate listening test.
- `ddt-sound dub tools/sound/discharge.txt output.wav 155` follows one
  uninterrupted light beam and its three targets in the forest arena.

## Format and mix

All files under `assets/sound/` are original 24 kHz PCM16. One-shots and
continuous effects are mono. Music is stereo and repeats at the end of the
file, including the room tail. Leave the left and right channels intact.
The title, selection and two jungle arrangements share a melody, with
different ensembles and rhythms. In the jungle, alternating calls are set
farther left or right than the melody.

Start with music at 0.27 relative to the effect bus. Use a short fade at the
start and end of a loop and smooth pitch and position changes. Wind should
only be audible in a strong gust. Numbers here are suggested linear gains
before the user's sliders.

| Keys | Trigger | Gain |
| --- | --- | --- |
| charge | While drawing, rate 0.72 + 0.75 times fraction of full power, even on the way down | 0.4 |
| full | Once per crossing to full | 0.75 |
| shoot_post, shoot_star, shoot_tide | Release on the actor's animation marker | 1 |
| fly | Loop while airborne, rate 0.78 to 1.45 according to speed | 0.32 |
| dive | High descending arc, start about 0.65 s before the impact | 0.44 |
| earth, stone, hit | Contact, choose the material at the hit point | 1 |
| debris | Dirt falling back about 8 frames later | 0.7 |
| ice, heal, plane | Ice, heal or paper flight | 0.85 |
| step, fall, land | By travel, then loss of footing and landing | 0.4, 0.7, 0.8 |
| turn | When the keyboard player takes control | 0.75 |
| flip, drop, collect | Flip upgrade, land crate, pick up crate | 0.76 |
| signal_0, signal_1, signal_2, signal_3 | Help, target, crate, wait | 0.8 |
| wind | Loop in strong wind | 0.2 |
| menu, confirm, back, win, lose | Menu or end of the match | 0.83 |

The other keys take the form `<kind>_call`, `<kind>_hit`, `<kind>_down`,
`<kind>_<move>_prep` and `<kind>_<move>_cast`. Play prep on windup and cast
on release. For the old tree, play charge_light_prep on the glowing warning
and charge_light_cast only if the light actually discharges. If interrupted,
use tired. Avoid retriggering a whole crowd of identical calls on spawn.

Cue sheet rows contain start frame, name, linear gain and pan (-1 to 1).
A positive fifth number gives a looping duration in frames. Optional
columns six to eight are initial playback rate, final rate and final pan.
Set duration to 0 for a one-shot with a custom rate.

## Old temple

Build `temple` and `temple_boss` using `ddt-sound temple`. A flute over plucked
strings trades phrases with the strings. The dragon uses the same theme
on bowed strings over a low drum. The two arrangements loop after 32 bars
at 94 and 129 BPM. Choose the boss track for the dragon.

There are 13 sets of `call`, `hit` and `down` cues and 17 pairs of move cues.
For props a material sound takes the place of a creature call.
Each release in the younger brother's volley plays one
`younger_pebbles_cast`. The prep plays once for the volley.

| Key | Moment |
| --- | --- |
| cart_impact | The wagon reaches the gate. Attenuate the stone collapse underneath. |
| sprout_grow | The final watering, when the last leaves unfurl. |
| drake_scale | A frontal shot glances off the scales. Use the normal hit when vulnerable. |
| spring_freeze_spring_cast | Ice rises from a spring. |
| drake_gust_cast, drake_inhale_cast, drake_breathe_cast, drake_pant_cast | A double wingbeat, intake, flame jet, then two uneven breaths. |

`ddt-sound dub tools/sound/temple.txt output.wav 1740` prints a 29-second
listening score with all four rooms. Timing is illustrative. In play, match
each release and impact to the live event, including ice breaking in the fire.

The 576-frame sheet `tools/sound/cistern.txt` follows the first 9.6 seconds
of a 60 Hz dragon encounter. It lets the breath continue under the two
quieter contacts of the ice wall.

## Letter dungeon

`ddt-sound letters` writes 75 cues. The 32-bar `letters` and `letters_boss`
arrangements play the same theme at 114 and 143 BPM. A triangle bass
supports a pulse lead. Its reflection in the boss room answers with
the notes of the same bar in reverse order.

The ten creatures have a voice, a hit, a defeat, and paired windups and
releases. The four passive triggers use the same convention as the 16
active ones. The chest should remain silent until revealed.

| Key or stem | Moment |
| --- | --- |
| mimic_ambush | The fake crate opens. Only release the bite if it connects. |
| nymph_recover, leprechaun_recover | Stolen property returns. |
| flytrap_grip | Roots lock onto a nearby player. |
| thief_escape | A thief reaches the stairs with the loot. |
| medusa_gaze, medusa_petrify | The gaze is global. Stone sounds only on an affected player. |
| mirror_copy_cast, mirror_copy_two_cast | One release for each shot, including the second shot. |
| mirror_collapse, mirror_brick | Windup marks the warning, release starts the fall. Time separate impacts to ground contact and group simultaneous bricks. |

For a listening score spanning the four rooms use
`ddt-sound dub tools/sound/letters.txt output.wav 1740`.
Its timing is independent of a recorded playthrough.

`ddt-sound dub tools/sound/chest.txt output.wav 684` follows a recorded
approach on foot, another by plane and a shot from outside the trigger.
Keep the takeoff short and leave room for the latch. Line the hit up
with the lid snapping shut four frames after the trigger. A shot into
the chest plays the hollow impact and loose chips without a latch.

## Tower

`ddt-sound tower` renders 65 tracks for seven enemy types and 15 moves.
Each creature has a call, hit and defeat. Each move has a prep and a
release. Match each warning to the visible intention, then wait for the
attack to play its release.

| Key | Moment |
| --- | --- |
| chanter_release | The final chanter falls and the accumulated bonus clears. |
| clock_tick | The hand moves one mark. |
| clock_chime | The twelfth mark gives the clock a turn. Play both tolls once. |
| clock_warning | The three future gear impacts are marked on the ground. |
| clock_gear | One impact of a falling gear. |
| heart_reflect | A projectile sends damage back to the shooter. |
| heart_limit | The tower heart reaches its damage limit. |
| heart_spike | One spike lands. Vary the pitch slightly between impacts. |
| heart_shield | The shell breaks. Use heart_harden_cast when it forms. |

The 32-bar variations `tower`, `tower_2`, `tower_3`, and `tower_4` share
a 112 BPM grid. Ascend from plucked strings and wooden mallets to a
bowed melody, ringing metal, and finally a few glass notes. Keep the
last version through the approach to the heart. Start `tower_boss` at the
opening of combat. A double pulse and bass return at 132 BPM.

`ddt-sound dub tools/sound/tower.txt output.wav 1770` prints a listening
example of the ascent, including one full twelve-spike volley.
`ddt-sound dub tools/sound/choir.txt output.wav 414` follows three turns
on the second landing. The warning is a pair of taps. At each increase
in damage, three staggered voices open a vowel and answer with a lower
hum. The warden strikes after the third turn.

## Orchard

`ddt-sound orchard` produces 59 one-shots and two stereo loops. The
nine inhabitants each have a call, a hit and a defeat. Each of their
eleven moves has a preparation and a release. The cloth sounds for
both flag calls and both preparations are identical. Leave hidden
spikes quiet until revealed.

| Key | Moment |
| --- | --- |
| flag_save_point_cast | The team activates a real checkpoint. |
| flag_false_snap_cast | The false flag bites. |
| orchard_life | One shared life is lost. Wait for the life event. |
| orchard_revive | A player returns at the start of their turn. |
| door_run_away_cast, door_reach | Follow the moving door with the running steps. Use the chord when someone finally reaches it. |
| crown_fruit_down_prep, crown_fruit_up_prep | A descending or ascending figure accompanies the shadow marks. The cast contains four passes for an entire wave. |
| orchard_lock | Planes are grounded for the rising wave. |
| fruit_splat | A fruit hits. Group simultaneous contacts. |
| roller_shell, roller_soft | A hit on the shell rings. When pinned, the flesh absorbs a hit. Use these in place of roller_hit when the state is available. |
| roller_rebound, roller_stuck, roller_climb | Wall contact, trapping, and release with the pit refill. |

The 32-bar orchard theme is a skipping whistle at 118 BPM. In
`orchard_boss`, a bassoon answers the whistle at 136 BPM.
`ddt-sound dub tools/sound/orchard.txt output.wav 1740` prints a staged
listening example covering all three rooms.
`ddt-sound dub tools/sound/rebound.txt output.wav 167` follows the turn
at the brick wall. The double knock and a scatter of grit distinguish
the rebound from two player hits and the drop into the pit.

## Expedition

`ddt-sound expedition` writes 64 effects and two stereo loops. For a route
chart, play `expedition` at 96 BPM. A low horn answers the plucked melody
in the middle two phrases. Upon taking the amulet switch from the dungeon
to `escape`, a 144 BPM variation on its music. Fade to silence on reaching
the stairs, before the final dedication. Use the existing dungeon tracks
in regular rooms and for the cage fight.

| Cue | Use |
| --- | --- |
| route_step, route_boss | Travel, approach to a boss |
| route_level, route_relic, route_camp, route_event | Improvement, relic, rest and encounter |
| route_wave, route_mark | Group turn, filled mark |
| hit_{school}_{tier} | One accent for each distinct impact. Use volley, blast, guard, dig, frost, flight or heal. Tiers 1, 2 and 3 add weight at matched energy. Cap at 3. |
| dark_step_a, dark_step_b | Alternate them. Pan left or right using the public direction. Keep hidden enemies anonymous. |
| flare_launch, flare_glow | Follow the flare, then let the light linger briefly. |
| blind_potion, blind_scroll | Drinking and reading. Use the same cues for good and bad items. |
| cage_shift, cage_lock, cage_free | Chain at the new side, latch under the light and release |
| amulet, exit_stair | Pickup and exit |

For visible creatures the names follow the usual call, hit, down and
move prep/cast pattern. Use `letter_t_club`, `letter_d_toss`,
`letter_z_smash`, `eclipse_cage_drop`, `eclipse_cage_swing` and
`eclipse_cage_open` for the new moves. Coalesce simultaneous sounds
within 60 ms and reduce repeated accents during rapid volleys to about
half the gain of the first one.

These are listening examples, timed by hand at 60 Hz. They require the
common and letters banks too.
For a long loop, an optional ninth column sets a fade-out length in
frames. The exit track fades over the last 55 frames before silence.

```
ddt-sound dub tools/sound/expedition.txt route.wav 1650
ddt-sound dub tools/sound/lockhouse.txt encounters.wav 1290
ddt-sound dub tools/sound/escape.txt escape-test.wav 1680
```

## The card table

`ddt-sound suits` builds 161 short cues and three original stereo loops.
Use `suits` for the garden (120 BPM), `suits_court` for the palace
(135 BPM in three), and `suits_boss` for the jokers (144 BPM). Give the
opening cue `cardhouse` a little room before fading the music in.

* Play `card_deal` once for a deal. Spread `card_pip` accents over the
  reveal, up to three at least 42 ms apart. Use `card_keep` or
  `card_discard` for a change of mind. Settle on a single `hand_*`
  chord for the completed hand, including the suit for a flush.
* Use the monster identifier followed by `_call`, `_hit` or `_down`.
  For moves use `<monster>_<move>_prep` and `<monster>_<move>_cast`.
  Aces can reuse their suit's voice at 0.8 speed. Duck repeated impacts
  so the next wind-up stays clear.
* In the palace, use `court_flip` on the face change. The fan and the
  king's two commands are each one cast cue. Play it at the first
  release. Three juggled cards also share a single cue.
  Use `boss_rule` before announcing a change to the rules.

The following listening examples use 60 frames per second. They are
hand-timed arrangements for reference. A pitch change on a one-shot
now preserves the whole attack and tail. For an inventory without
writing any samples, run `ddt-sound suits --dry-run`.

```
ddt-sound dub tools/sound/suits.txt table.wav 1532
ddt-sound dub tools/sound/soldiers.txt garden.wav 314
ddt-sound dub tools/sound/court.txt palace.wav 513
ddt-sound dub tools/sound/jokers.txt masks.wav 670
```

## Expedition rules and trenches

`ddt-sound depths` renders 53 one-shots. Use one centered cue for a
public `boss_rule` or `boss_practice` announcement. The first eight
rules have short calls named `rule_<id>` for tether, fury, brood, rime,
duet, reprisal, plates and fuse. Keep `boss_rule` as a fallback.
The later rules have their own action cues.

- `raid_lower` and `raid_upper` sound two octaves apart. Play the one
  matching the threatened floor. Use `ring_guard` when the guard changes
  its target.
- `hoist_rise` and `hoist_fall` mark movement. Use the matching
  `hoist_pin`, `hoist_pair`, `hoist_arc`, `hoist_sweep` or `hoist_storm`
  for the attack. A lift and an attack can occur in the same turn.
- `dazzle` marks a stun. Use `wisp_bolt`, `wisp_drain`, `wisp_rest`,
  `wisp_collapse` or `wisp_shield` when that effect happens.
- The sign of `boss_volley.percent` selects `boss_volley_gain` or
  `boss_volley_loss`. Play once per volley. `plates_break` marks the last
  plate and `shell_drop` marks the delayed shell landing.
- Use `bridge_board`, `trench_climb`, `trench_stone` and `trench_stop`
  for crossing and stopping. `worm_mound`, `worm_emerge`, `worm_break`
  and `hog_plate` follow visible changes in the ground or armor.

## Harbor and kiln

Both banks follow the same creature and move naming pattern as the
earlier rooms. Each includes two stereo loops with a shared melody.
Use one move cue for the whole group when several copies cast together.

| Bank | Music | Action cues |
| --- | --- | --- |
| `ddt-sound harbor` (53 files) | `harbor` and `harbor_boss`, 6/8 at 96 and 120 dotted quarters per minute | `ballast_drop` and `ballast_even` distinguish adjusting a pan from balancing both. `lamp_lit` and `lamp_out` mark the lamps. `lamplight` is a softer change at the player. |
| `ddt-sound kiln` (51 files) | `kiln` and `kiln_boss`, 4/4 at 100 and 128 BPM | Use `kiln_wick` for the seam. The jar uses `kiln_glaze`, `kiln_spend` and `kiln_empty`. The furnace uses `kiln_stoke`, `kiln_miss` and `kiln_brick`. |

For a correct `shell_ring`, use `shell_1`, `shell_2` or `shell_3` at
normal pitch (E-flat, G, C). For a wrong note play only `shell_error`.
Let the final correct note lead into `shell_phrase`. Keep the visible
score available to players who have muted the game.
