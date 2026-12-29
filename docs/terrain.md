# Stage terrain

Use these fields inside a stage table in a [dungeon](monsters.md) or a
duel map. Coordinates are in world units, with the origin at the bottom
left. This example draws the terrain and starting positions for a duel.

```toml
size = [24, 12]
players = [4, 20]
ground = 3
surface = "loam"
blocks = [[0, 0, 24, 0.5, 2]]
shapes = [
  { kind = "hill", x = 9, y = 3, width = 6, height = 2.5, surface = "moss" },
  { kind = "noise", x = 0, width = 24, height = 0.1, wavelength = 1.5, mirror = true },
]
```

The builder fills soil up to `ground`, then writes each entry of `blocks`
as `[x, y, width, height, tile]`. Tile 0 is air, 1 is destructible soil
and 2 is indestructible rock. The optional `shapes` array runs last, in
file order. The original rectangle format and handling remain unchanged.

## Shapes

Give each shape a `kind`, positive `width` and positive `height`. The
left edge `x` and anchor `y` default to zero. The builder snaps the left
and right edges to the nearest grid lines, samples at column centers and
rounds the resulting vertical edges to the nearest grid lines. Portions
outside the map are clipped. A shape narrower than a cell can vanish.

| Kind | Meaning of `y`, dimensions and options |
| --- | --- |
| `rect` | Lower edge of a solid rectangle. Useful for a block with its own material. |
| `slope` | Base of a ramp rising to the right. Set `reverse = true` to rise to the left. |
| `hill` | Base of a rounded mound. Its highest point is `y + height`. |
| `pit` | Rim of a rounded scoop. It clears soil down to `y - height` at the center and preserves rock. Omit `surface`. |
| `steps` | Base of a staircase. Set `count` to the number of treads, at least two. Each rises by `height / count`. Use `reverse = true` to descend to the right. |
| `island` | Flat top of a platform with an elliptical underside. Its maximum thickness is `height`. Set `ground = 0` and omit floor blocks to leave a void underneath. |
| `noise` | Displace the uppermost soil by up to `height` in either direction. Supply positive `wavelength` for the distance between random samples. Omit `y`. Set `mirror = true` to reflect the left half. |

Solid shapes overwrite the cells they cover. Set `tile = 2` for rock or
omit it for soil. Use a block with tile 0 to open a rectangular gap.
Pits and noise operate only on soil. Noise skips columns topped by rock
and empty columns. When lowering soil it stops at the next rock or gap.

For example, these shapes place a stairway and a platform above a pit.

```toml
shapes = [
  { kind = "slope", x = 0, y = 3, width = 4, height = 0.6, reverse = true },
  { kind = "steps", x = 4, y = 3, width = 4, height = 0.6, count = 4, tile = 2 },
  { kind = "rect", x = 8, y = 3, width = 1, height = 0.6, surface = "brick" },
  { kind = "pit", x = 9, y = 3, width = 6, height = 2 },
  { kind = "island", x = 10, y = 5, width = 4, height = 0.8, surface = "turf" },
]
```

## Determinism and display

`Ground::seeded(rules, stage, seed)` uses a separate SplitMix64 sequence
for each noise layer. The first uses the supplied seed, the next adds one
with wrapping arithmetic. Cubic smoothstep blends neighboring samples.
Nonrandom shapes consume no samples. `Ground::new` uses seed zero.
The [implementation](../core/src/shapes.rs) includes tests for mirrored
maps, stone floors, clipping and reproducibility.

The stage's `surface` names its default soil. Each solid shape can provide
its own label. A noise layer inherits the top soil's label when adding
cells, or can specify a label for the raised cells and exposed soil.
`Ground::surface_name(col, row)` reads these labels using zero-based cell
indices from the bottom left. Unlabeled soil and rock return `soil` and
`rock`. Air and out-of-bounds cells return an empty string. Digging and
refilling the same material restores the cell's label.

Labels only affect rendering. The [protocol](bot-protocol.md) still
encodes rows from the top down using runs of tile codes 0, 1 and 2.
Decoding those rows restores collision geometry with the default labels.
