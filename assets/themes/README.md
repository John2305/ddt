# Stage art

All distances are in world units. The ground line has local height zero.
Every file is one complete theme. `world` selects a family, `style` selects
the finish, and `sky` is the weather above the furthest models.

* Palette values are sRGB integers. Sky grades from zenith down to horizon.
  Keep actors in the light. Tint only scenery. The light section gives a
  direction towards the key light, linear RGB gains and cloud/wind factors.
* Ground names a surface, its strata in descending order, small dressing at
  the grass line and inclusions in the destructible soil. Respect the rules'
  map, holes, ledges and stone masks. Never add collision for decorations.
* Layers are listed from back to front. Each layout row is a zero-based
  model index followed by global x, height relative to the ground and target
  model height, in world units. Depth goes into the scene. A scroll of one
  tracks the terrain. Reflect alternate instances. Blend towards the named
  palette tone by the layer fog factor.
* Air gives the particle model, mist colour and relative emission density.
  Keep the foreground sparse and behind the aiming marks.

[stage.py](../../tools/voxel/stage.py) produces an offline composition.
[Model and animation keys](../voxel/README.md) apply in these scenes.

## Duel backdrops

Use the map key directly. The five skies have independent light and particle
settings. The [offline boards](../../tools/voxel/versus.py) illustrate the
art on symmetric sample profiles. The rules provide all terrain geometry.

| Key | Environment | Ground |
| --- | --- | --- |
| mound | Dawn over a mill | Grass, flowers, kernels and acorns |
| steps | Rain around a mountain shrine | Moss over wet stone |
| bowl | Sunset in a red sandstone canyon | Sand, cacti and fossils |
| isles | Midday above the clouds | Snow crust over crystal-bearing ice |
| pillars | Moonlit court | Paving and brass. Fit ground.column to existing stone pillars. |

## Menu art

Read [title.toml](title.toml) for ground, distant silhouettes and the title
loop. Draw [the still](covers/title.png) directly or start with the
[clean stage](covers/title_back.png) and add the live actors. Both images
are 1920 by 1080. Use normalized screen coordinates measured from the upper
left. Keep the left 36 percent free for menu text and controls.

The three idle phases are offsets in ticks at 60 Hz. `positions` gives
the ground origin of each actor. Use native turns and the indicated
reflections. The 360-tick loop returns to the same idle poses. The plane
banks on its way to the right and emerges from behind the menu. Sample
[title_frame](../../tools/voxel/covers.py) for the path and angles.

The five landscape covers measure 1200 by 675. Keep the 16:9 aspect ratio
and overlay captions in the bottom quarter. The lookup key is the dungeon ID.

| [Jungle](covers/jungle.png) | [Temple](covers/temple.png) | [Letters](covers/letters.png) | [Tower](covers/tower.png) | [Orchard](covers/orchard.png) |
| --- | --- | --- | --- | --- |
| Ancient tree | Fire and ice | Mirror | Clock | Trapped roller |

## Expedition

[The expedition menu image](covers/expedition.png) uses the same crop.
Place live nodes over [the empty chart](covers/route.png) within the
insets in [expedition.toml](expedition.toml). The chart is 1600 by 720.
Draw completed connections in gold, available ones in mint and other
branches as dotted lines. Use paired rings and a separate marker so
colour is optional. See [the layout study](../../tools/voxel/journey.py).

For deep terrain, depth.threshold measures the fraction of the original
destructible thickness below the uncut surface. Each band sets the colour
of the soil and upper seam, its buried object and its glow. Clip the
objects with the active terrain mask.

The [vault cover](covers/exp_letters.png) is for the expedition variant
of [letters](letters.toml). Keep its lower quarter free for the caption.
The example [lighting study](../../tools/voxel/vault.py) draws gold
direction marks on light paths, a soft circle around the carrier and
threat rings under the party. In darkness show only permitted cues.

[The table](suits.toml) uses four layers behind the green felt.
Match the brass pendant to the warm light above mid-table. Show the
matching card_palace behind each court. The [cover](covers/suits.png)
keeps the lower quarter dark. The [route](covers/suits_route.png)
is an empty 1600 by 960 cloth. Draw live paths at the lane_x and
road_y coordinates, then the four palaces and the two jokers. Use
a check and faded face for cleared nodes. For depleted lanes break
the path, leave empty sockets and point to the last exit.

The 192 by 288 [cards](cards/) use spade, heart, diamond or club,
an underscore and a lowercase rank (a, 2 through 10, j, q, k).
Use joker_color, joker_plain and back separately. Keep unrevealed
cards face down. See the [layout study](../../tools/voxel/tabletop.py).

The trench table in [expedition.toml](expedition.toml) maps the five
decorative bands to four equal strata. The last two form one ore layer.
Use bed_colour and bed_edge only on actual solid foundations. A deep
room may have no such foundation. The inspection plate exposes the
three finds together. In play show only their faint halo within the
reveal range until the simulation uncovers them. Light the corresponding
tracks with a small barricade if a walker of that size would stop.

[Harbor](harbor.toml) layers a crescent, distant islands, a headland
with lighthouse, boats and a quay. Use the waterline behind the
headland and a moving reflection beneath the crescent. In the last
fight dim the inlet outside active lights, preserving the silhouettes.
Draw the full lit interval on the ground and mark the players in it.
See the [cover](covers/harbor.png) and [lighting study](../../tools/voxel/quay.py).

[Kiln](kiln.toml) layers a crescent and stars, distant stacks, terraced
furnaces, working sheds and a pottery shelf. The three rooms share the
night sky and clay bank. Keep the drifting embers behind the fighters.
Use the stage blocks for the brick platforms. The [cover](covers/kiln.png)
shows the three flames of the hot furnace.
