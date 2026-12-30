# Voxel workshop

Use Python 3.10 or later with Pillow, NumPy, SciPy and Numba. On 3.10,
install toml as well. Newer versions include tomllib. Run the commands in
this directory. Point NUMBA_CACHE_DIR outside the source tree. The contact sheet
uses the typeface in assets/font, falling back to DejaVu Sans when installed.

```text
python check.py
python preview.py model post --clip aim --tick 45 --turn 52 -o post.png
python preview.py sheet tide post star -o cast.png
python preview.py reel tide post star -o cast.rgb
ffmpeg -f rawvideo -pix_fmt rgb24 -s 960x320 -r 60 -i cast.rgb -an -c:v libx264 -pix_fmt yuv420p cast.mp4
```

Reels use one 320 by 320 column per model. Set the input width to 320 times the
number of models. An actor lacking the current clip idles. The yellow sphere in
the shooting test marks the launch trajectory. The ticks under a walking figure
are fixed to the ground. Pass --blind to sheet to omit captions.

* [voxels.py](voxels.py) reads and writes the [model format](../../assets/voxel/README.md).
* [studio.py](studio.py) rasterizes mixed cubic and smooth parts on the CPU.
  The default camera looks down 10 degrees. It returns a transparent RGBA image.
* [render.py](render.py) is the slower reference ray tracer for cubic parts.
* [sculpt](sculpt/) contains source scripts for the models. Running a sculpt
  overwrites its corresponding text assets. The cast generator uses prone.py
  to solve the crawl in camera space. It retains the existing cheer tracks.
* [check.py](check.py) samples motion, checks names and counts exposed quads,
  including faces on hidden parts. It checks boots and elbows during each
  support phase of the distance-driven crawl.

Use `python supplies_reel.py out.rgb` to render all pickups, projectiles,
bursts and status props in a single 1080 by 720 reel. Add `--still` and give
a PNG path for one frame. `python catalogue.py item boost box signal -o icons.png`
checks RGBA dimensions and compares the icons with the 48 pixel versions.

Smooth objects share corners between exposed faces. The net relaxes for two
iterations below 90 vertices and six otherwise. Displacement limits, averaged
normals, sharpened vertex colours and triangle diagonals follow the runtime
mesher. The preview uses its own CPU lighting and local occlusion approximation.

Rebuild the rainforest using sculpt/forest.py and sculpt/grove.py. Run
`capture.py sheet crawler pitcher spark captain old_tree -o cast.png`
for three angles and four poses per action. Use reel with an RGB24 output
instead of sheet for every tick at 60 Hz, one 240 by 272 column per actor.
Columns end independently. The marks track ground displacement. Use
`stage.py jungle -o stage.png` for a 24-unit-wide composition. Optional
`--compare reference.png panel.jpg` puts both games at the same resolution.

For temple rebuild sculpt/convoy.py, courtyard.py, twins.py, drake.py and
ruins.py. Larger reels wrap after at most five columns. Pass `--copy plain.jpg`
to the sheet command to save a second version with the labels hidden.

For letters rebuild sculpt/typeset.py, thieves.py, runes.py and vault.py.
Use the letters theme for a torchlit first encounter. The plate projects
an extra shadow away from the nearest torch in addition to contact shade.

For the tower use sculpt/jellies.py, chapel.py, timepieces.py and
observatory.py. The shot helper in preview.py composites translucent shells
using two depth-tested passes with premultiplied alpha. Stage names run
from tower to tower_4. The last two include the moon and fixed stars.

For the orchard rebuild sculpt/ambush.py, runaway.py, harvest.py and farm.py.
The three different layouts use the same daylight theme. Preview them with
stage.py and orchard, orchard_2 or orchard_3. The motion sheet includes a
short sample of the vertical travel after fruit release.

Rebuild the duel props with sculpt/duels.py. Use
`versus.py output_folder --plain blind.jpg -o boards.png` for five
individual lighting plates and two contact sheets. The folder must exist.

Use `covers.py jungle temple letters tower orchard title` for the menu art.
Rebuild the title first if the landscape or the cast changes. Use
`covers.py panel -o menu.jpg` to compare the six plates, or
`covers.py reel -o title.rgb` for a 960 by 540 RGB24 stream at 60 Hz.
The reel samples every tick of the six-second loop. See the
[placement guide](../../assets/themes/README.md).

## Expedition

Run sculpt/insignia.py, sculpt/relic_post.py, sculpt/relic_tools.py,
sculpt/stations.py and sculpt/strata.py to rebuild the cast and tokens.
Run atlas.py for the chart and cover. Use check_expedition.py for the
colours, loops, icons and all 35 sets of four schools.

Use `journey.py journey -o route.jpg` for an illustrative branching run.
The collection and strata commands render the icon guide and a deep cut.
Use `volley.py gear -o gear.jpg` for pins and projectiles. The reel command
writes 288 RGB24 frames, 960 by 592 at 60 Hz. It demonstrates three waves
of five shots on a sample trajectory.

For the letter vault, run living.py, arms.py, vault_items.py, eclipse.py,
relic_vault.py and underworld.py from sculpt, then `vault.py cover`.
Use `vault.py panel -o vault.jpg` for the lighting progression or
`vault.py icons -o finds.jpg` for the 45 icons. In room mode select
a single view with --phase 0 through 3. Use capture.py with exp_bat,
exp_snake, exp_t, exp_d, exp_z, shot_flare, amulet and exit_stair for
the short clips. Render eclipse separately for the longer sequence.

Run sculpt/relic_grove.py, sculpt/relic_palace.py and sculpt/relic_finds.py
for the other five regional collections and the three extra common
items. Use `shelf.py -o finds.jpg` for this set. The expedition checks
verify all 83 relics together.

For the table, run pips.py, courtiers.py, jesters.py and cardhouse.py
in sculpt, then pack.py, sculpt/table_signs.py and `tabletop.py publish`.
Run `tabletop.py panel -o table.jpg` for the four encounters. Use road
or deck in place of panel for the chart or the complete pack.
`curtain.py -o stage.rgb` writes 336 frames of the collapse, exchange
and finale at 960 by 540, RGB24, 60 Hz. Run check_expedition.py to
verify the printed deck, pips, 102 icons, release cues and materials.

Run check_workshop.py to exercise invalid preview requests and verify
that rejected clips leave existing output intact.

Run sculpt/trench.py, sculpt/hedgehog.py, sculpt/buried.py, then
sculpt/crossing.py, sculpt/odds.py and sculpt/perils.py for the
trench encounters and penalties. Use `journey.py banks -o bank.jpg`
for three examples at the lip and a geological section. The strata
command omits the stone foundation. Capture the trench_builder,
trench_worm, iron_hog, bridge_board and worm_mound clips together.

For harbor run sculpt/tidelands.py, ballast.py, refrain.py and
lamplight.py in sculpt, then sculpt/landings.py and sculpt/sonar.py.
Use `quay.py harbor --cover` for the menu card. Add
`--images encounters.jpg icons.jpg` for three example stagings and
a scale and contrast proof. This does not predict actual spawn points.
Use check_sets.py to check icon names, release ticks and state tracks.

For the kiln, run kiln_landscape.py, wicks.py, glaze.py, stoke.py,
sparks.py and pottery.py from sculpt. Use `quay.py kiln --cover` for
the card or `quay.py kiln --images kiln.jpg pottery.jpg` for a lighting
study on level ground and a scale proof. Run check_sets.py for both sets.
