# Models and poses

Each text model contains a hierarchy of rigid parts. See [the reader](../../tools/voxel/voxels.py)
and [the preview tools](../../tools/voxel/README.md). Text files are the runtime assets.
The palette uses one ASCII character per swatch, with sRGB and optional emission.
A dot means empty. Hash at the start of a line introduces a comment.

Coordinates are right-handed. X points right, y up, z towards the viewer.
One game unit measures 40 voxels. The origin is at the feet. Use the side camera
10 degrees above horizontal. Keep the three player models cubic in every theme.
Round other objects when the theme specifies smooth surfaces.

## File format

```text
model sample
part body
joint 0 1 0
pivot 1 1 1
size 2 2 2
layer 0-1
ww
ww
```

Layers run bottom to top. A range repeats one layer inclusively. Each layer contains
z rows running from back to front and x characters per row. Omitted layers are empty.
The optional `parent NAME` precedes the joint. Joint is relative to the parent joint
or model origin. Pivot is the same point measured from the grid's minimum corner.
A `hidden` part appears only when a scale track addresses it. Skip near-zero scales.

Motion lives in `anim/NAME.txt`. All times are in 60 Hz ticks. Each channel of each
part is sampled independently. The later key specifies the interpolation to that key
with `linear`, `step`, `in`, `out` or the default cubic smoothstep. A loop wraps to
key zero. A key at the length can finish a full turn without reversing it.
Scale comes first, then Euler rotation YXZ in degrees (roll, pitch, yaw applied in
that order), then joint plus position. Apply the root transform to the whole tree.
Root-level scales on large actors are part of the pose. Always sample a clip for
animated actors, including idle portraits. Lines beginning with `note` or `event`
are metadata. `event release T` marks the contact or launch tick of a motion.

## Players

| Model | Native turn about y | Stride in voxels |
| --- | ---: | ---: |
| tide | -52 | 12 |
| post | +52 | 12 |
| star | -52 | 12 |

Reflect the whole posed figure across world x to reverse its direction while keeping
the near shoulder in view. Reverse winding for reflected meshes if back faces are
culled. Use the native turns in every clip. The crawl already lies along the
ground. Sample walk at distance / stride times 24. The boots hold through tick
12, then both elbows hold to tick 24. Fit status objects to 36 by 20 voxels.
Blend regular transitions over about four ticks. Take hidden parts from the incoming
clip and skip blending for the first frame of shoot. A motion reel cuts between
clips to expose both endpoints.

| Clip | Timing and placement |
| --- | --- |
| idle, walk | Loop. Walk follows displacement. |
| aim | Sample at the angle in degrees, keys at 0, 45 and 90. |
| charge | Loop. Add the difference between the selected aim pose and aim at 20 degrees to the upper body while holding. |
| shoot | Release at tick zero. Spawn the projectile at ground origin plus (0,12,0) before any pose transform. |
| item, hurt, land | Play once, then return to idle. |
| fall, fly | Loop in the air. For fly, also draw plane at the same origin with the nose along the flight axis (yaw +/-90). |
| ghost, frozen, caged | Loop. The display owns opacity and status props. |
| cheer, down | Stand and jump only for the victory loop. Hold the final collapse pose on defeat. |

The loose envelopes, fork and elastic are hidden at rest. The paper plane's top
ridge supports a prone rider. Its origin needs no additional rider offset.

## Shared objects

| Names | Position and motion |
| --- | --- |
| shot_normal, shot_double, shot_fork, shot_ice, shot_heal | Center on the flight point. Rotate local +x along the velocity and play idle. A split or repeated shot is a single silhouette at the current flight point. |
| blast_fire, blast_smoke, blast_debris | At the contact point, play burst once. Delay smoke and debris by 4 ticks. |
| blast_scorch | Rest on the newly exposed surface, aligned to its slope. |
| blast_ice, blast_heal | Play burst once instead of fire. |
| box_heal, box_plane, box_damage, box_stamina, box_shield | Origin at the base. Face +z. Play enter, idle, break in order. Only box_heal has a spinning badge, one revolution in 360 ticks. Use its still clip for the disguised mimic. |
| balloon | Same origin, facing and sequence as its airborne box. |
| cage, ice_block, shield | Face +z at the feet, independently of the player's facing. Play enter, idle, break. Open centers preserve the face and shooting hand. |

See [icons](../icons/README.md) for the corresponding interface assets.

## Rainforest

Show crawler, pitcher, spark, captain and old_tree at +52 degrees, reflected
as a group for leftward travel. Play walk by distance using its stride in
finished cubes. Root tracks already include the boss scales. Keep the
captain's glowing rump on the unarmoured side when turning.

* crawler bites. At pitcher's seed release use the separate seed model.
  At spark's explode release play blast_fire at the old centre.
* Captain can ram, throw a rock (instance rock at scale 1.64) or leap.
* For old_tree, quake is the ground hit, swarm opens three buds, and cage
  launches the vine. Place the cage prop at the victim's feet. Hold charge
  at tick 78 for the warning state. On interruption or fatigue hold exhaust
  at tick 23 through the vulnerable turn and resume from tick 60 to stand.
  Play rage in place of idle for the wounded stance.

Attack clips carry a release event. The simulation owns projectile motion,
damage and target placement. See [scene layout](../themes/README.md).

## Temple

Face the three small enemies, both guardians and drake at +52 degrees and
reflect the assembled pose for left. Use +90 for cart, zero for props.

* cart uses roll by distance. Overlay blast_fire on down at tick 13 and
  on mudling explode at 30. The gate sequence is idle, crack, damaged, down.
  Each hit breaks one seal. At slinger shoot release use a half-size rock.
* Sample sprout grow from 0 through 96 at steps of 24, or hold the equivalent
  loops idle, stage_2, stage_3, stage_4, stage_5. The fifth opens the flower.
* elder throws at 36. younger throws at 21, 30 and 39. Summon totem_heavy
  and totem_lock at 34. Play enter, idle and break on the totem. While a
  guardian is incapacitated hold down. The standing twin uses revive. The
  fallen twin plays recover starting at the helper's release, tick 41.
* The dragon's blue crown marks the vulnerable spot. Its belly is hot
  only for the fire warning. The wind push starts at 38. Hold inhale at 54
  until fire starts. Extend fire from the flame joint at 25 towards the
  victims. Loop rest ticks 40 to 62 during vulnerability, then play to end.
* A spring stays visible. Begin ice_wall enter five ticks into spring freeze.
  Keep spring frozen under the wall during idle and break, then restore idle.

## Letter dungeon

Face +z with zero yaw. Keep glyphs readable when moving left by sampling
walk backwards, without reflecting the letters. Track travel by stride.
Only O rolls a full turn in 48 ticks over a distance of 100.53 cubes.
F stays rooted. Horizontal reach and projectile paths follow the target.

| Glyph | Model | Action timing in ticks |
| --- | --- | --- |
| B | bat | Hover about the flight point and bite at 21. |
| S | snake | Bite at 17. |
| H | hob | Smash at 29. |
| X | mimic | Show box_heal still. At reveal tick 6 play box_heal break on the same spot. Bite at 16. |
| N / L | nymph / leprechaun | Steal at 26, then escape at 24. The star is an upgrade, the bolt is stamina. |
| O | orc | Smash at 27. |
| M | medusa | Summon at 39, spit stone at 32, hold closed eyes at 44. Gaze at 36. |
| F | flytrap | Bite at 21. |
| @ | mirror | Aim by degrees, copy at 34. Double fires at 34 and 58. Rock at 31 and collapse at 40. |

Use loose_brick for the actual falling masonry. The small falling pieces
in collapse telegraph the attack. The [tile table](../themes/letters.toml)
maps the five scenery marks to their sculptures. Keep the stair pointing right.

## Tower

Open tower, tower_2, tower_3 and tower_4 for the four landings. Use +52
degrees for chanter and warden. Mirror their whole pose for travel to the
left. The other five face +z. Keep the clock readable in both directions.

* glob, glob_mid and glob_small hop by distance over 32 ticks. Only their
  shell part needs transparency. Draw it at 45 percent over opaque eyes,
  highlights, mouth and swallowed objects. Mirror x when spitting left.
  Slam lands at 36. Spit releases at 26. Continue the local drop with
  glue_drop. Split releases at 37, with the two new bodies grounded at 43.
* Chant applies its bonus at 34. Smash hits at 31.
* For clock, sample dial at the current counter from 0 through 12 and
  replace minute and hour on the active pose, except during strike.
  The pendulum strikes at 32. Send three brass_gear instances to the real
  targets at gears tick 36. Strike rings at 24.
* Heart floats. Override available from limit at spent damage divided by ten,
  from 0 to 90. It exposes a dark track as the allowance runs out. Pulse
  releases at 24. Spikes dispatches two groups of six at 31 and 40. At the
  target use thorn_ray. Shield closes at 27, fully closed from 33 to 50.

For separate projectile instances, suppress the associated local drop,
rain or thorn parts as they leave the actor. The full tracks include a
short flight for inspection.

## Orchard

All nine actors face +z. Reflect both flags together if wind reverses.
The real flag flies right by default. The false one flies left and opens
its jaw at 18, biting at 28. The flag pole is the placement origin.

* Door grows feet, takes off at run tick 20 and brakes at 84. Move the
  root right by four units over those 64 ticks. Its 16 tick walk travels
  40 cubes. Leave it closed and stationary after the end of run.
* Thorn wall reaches right at advance tick 15. Start spike on buried and
  play stab on discovery. Its points come out at 12. Keep idle after that.
* Use fruit_down for a hanging orange and fruit_up for a green windfall.
  Both change expression over 13 to 15. Start the actual vertical travel
  at 19, adding the clip's short impulse. Crown releases its fruit at 29,
  using drop for descending and rise for ascending lanes.
* Roller rolls right. Mirror x for the opposite direction. Use roll up to
  tick 18, then drive walk by distance using 201.06 cubes per revolution.
  Continue the last orientation through braking or align for the stuck
  pose at the bottom of the pit. Loop stuck while the four hands flail.
  Escape releases at tick 24.

## Expedition

The seven school IDs match [the chart](../themes/expedition.toml).
Stack up to four trim_ID models in the local frame of shot_normal.
Their idle loops last 48 ticks and point along +x. Keep the unmodified
projectile for collision. The small golden escorts are decorative.

Pin badge_ID near the back of a right-facing prone actor. A single pin
uses offset (-8, 13, 13.8) and multiplier 0.76. For several, use
(-14 + 6.5 column, 15.6 - 5.8 row, 13.8) and 0.53 in a two-column grid
starting at zero. Mirror the group with the player. Run idle on each pin
for a 96-tick shimmer. See [the flight study](../../tools/voxel/volley.py)
for example combinations.

### The letter vault

The expedition uses exp_bat, exp_snake, exp_t, exp_d and exp_z. Keep
their strokes legible by reversing the walk cycle when travelling left.
All five face +Z. Their release ticks are bite 21 and 17, club 24,
toss 26 and smash 28 respectively.

* Set eclipse at the centre of the cage floor. Its top ring is 80 cubes
  above this point. Use cage_shift tick 18 for a change of platform,
  cage_lock 12 when the light arrests it and cage_swing 40 for the
  pendulum strike. Allow a full unit of air under the suspended cage.
* Play cage_drop with the slam at 32, then loop bound with the captive
  inside the bars. Play cage_open to 32 to release a monster and hold
  the open loop afterwards. The prize is part of the cage until down
  tick 24. At that tick, add a separate amulet on its drop track.
* Place amulet at its resting centre, ten cubes above ground. It starts
  24 cubes higher, lands at 24 and can be raised with lift to rest
  another 18 cubes above its anchor. Play idle there while carried.
* shot_flare points along +x. On impact use burst, with peak light at
  tick 6. Repeat vault_rail at 80-cube intervals along x. The bottom
  centre of exit_stair is its anchor. Open lights the steps at tick 30
  and stays lit on frame 50.

### The card table

All four suits face +Z. Keep the rank and suit upright when the target
changes sides. Override visibility after sampling the action.

* On suit_spade, suit_heart, suit_diamond and suit_club, show pip_1
  through pip_N and hide the rest. On aces hide all ten and show
  pip_ace at unit scale. Enlarge the actor by 1.5. A lost card_pip
  lands at drop 14 and can continue with roll.
* Spade releases thrust, burrow and fill at 20, 24 and 26. Move
  underground on ticks 24 through 30. Heart uses mend 26 and toss 21,
  diamond dash 20 and glint 13. Club swings on 16, 26 and 36. Split
  into club_leaf actors on down 18. Their spin releases at 18.
* Prefix the suit with jack_, queen_ or king_ for the twelve court
  cards. Guard 23, lunge 22, deal 32, fan 26/29/32, order 33 and
  strike 29 are the handoff ticks. Hide the dealt cards individually
  when switching to live projectiles. Trigger court_flip at 23 and
  keep the card part at roll 180 after tick 46 until turned again.
* joker_color and joker_plain share geometry and tracks. Crossfade
  their materials after lighting. Preserve the last red nose and the
  danger marks in colour. Reveal the rule on joker_rule 31 and release
  juggling balls at 28, 36 and 44. Swap positions on joker_swap 24.
  On joker_wild 27, substitute a court card during the hidden interval
  through tick 56 and resume at 57.
* joker_last 26 leaves only the nose, settling at 55. The independent
  red_nose sits 40.6 cubes above the foot anchor at scale 1.965.
  At down 15 restore the room colour and scatter the pack.
* The 18 by 28 by 2 card_face and card_back are centre-anchored.
  Use roll 90 for the deck above two inclined braces. Remove the
  three pieces separately when a support breaks. card_token and
  card_confetti are also centred. Suspend card_lamp from its top.
  The four palaces and other furniture stand on their base.

### At the trench

The three specialists face +Z, moving toward +X. On trench_stone,
release trench_pebble for the builder, worm and hedgehog on ticks 33,
29 and 34 respectively. Use the launch points in [capture](../../tools/voxel/capture.py).

* trench_builder has a 32 tick stride of 22.08 cubes. Hide board_1
  through board_3 as spent. Hide the next at tick 14 of bridge_board.
  At 44, place the separate bridge_board over the gap. Its top centre
  is 35.88 cubes ahead in the sample. Scale its 40 cube span to the
  actual banks. Use down 6 for the break.
* trench_worm advances 10.16 cubes per 32 ticks. At worm_mound 32
  spawn the separate worm_mound prop at the destination. Depart on
  worm_emerge 18 or eject the worm on worm_break 12. Break the mound
  on down 6 as the worm exits.
* iron_hog advances 14 cubes per 32 ticks. Sample hog_plate at
  0/10/20/30/40 for zero to four hits. Apply just plate_1 through
  plate_4 and lock_1 through lock_4 over the current pose. Clear on
  the next action. During hog_roll use its own tracks and move the
  root 87.96 cubes per turn from ticks 20 to 56.
* buried_chest, buried_nest and buried_shard are foot-centred. Their
  status portraits are rendered from these same three pieces.

### Harbor

Native right for directed moves. Mirror the assembled rig for left.
All launch times below are local ticks. Use each attack's release tag
to align with its simulation event.

* tide_pan has four weight sockets. Use ballast at the current count
  clamped to 0..4 for weight_1 to weight_4 only. Display the full
  number alongside. Use light as the base loop on the lighter side.
  The load response lands one weight on tick 15.
* balloon_ray inflates the sac and blows bubble_arc at 32. brass_crab
  opens both jets for clamp_spray at 28.
* bell_shell carries peg, peg_l and peg_r. Replace just these tracks
  from pitch at ticks 1, 2 or 3. The pearl hits the bell on ring 19.
  baton conducts downbeat at 31. whistler whistles at 28.
* harbor_lamp is stationary. Use idle for dark, lit for illuminated,
  ignite and fade at 14 to switch. Use the real play radius for the pool.
* fog_whale opens the lower jaw for mist_breath at 36, swings the tail
  down at tail_wave 39 and grows gold brows in rage. ink_puff squirts
  ink_splash at 23.

### Kiln

* Overlay the wick clip only on the marked lamp. Keep its wick_line,
  wick_notch, wick_spark and wick_ember tracks during attacks. The cat,
  heron and toad launch oil_drop, tile_beak and wick_pop at 34, 37 and 36.
* The jar releases glaze_spout at 24. Show glaze_1 through glaze_N on the
  elephant for N remaining drops. It launches clay_ball at 33 and lands
  potter_stamp at 40. The finch launches tea_seed at 25.
* Sample gate, pilot, blaze_l, blaze_mid and blaze_r from soft or hard
  on kiln_maw. Its kiln_coal and kiln_draft events are at 36 and 38.
  The badger releases coal_puff at 32.
