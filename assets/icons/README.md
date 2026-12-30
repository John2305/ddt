# Interface artwork

Each PNG is 256 by 256 with straight alpha. Use linear filtering and preserve
the transparent margin. The intended small size is 48 pixels.

| Folder | Lookup |
| --- | --- |
| item | double, fork, damage, ice, heal |
| boost | Boost identifier in the rules |
| signal | help, attack, box, wait |
| box | heal, plane, damage, stamina, shield |
| portrait | Model identifier. Keep mimic hidden until revealed. |
| status | shield, frozen, caged, ghost, stone, stuck, weakened, locked, heavy, thorns, invulnerable, rage, tired, marked, down, buff |
| intent | Actor identifier, underscore, move identifier. Use the whole actor name, including its underscores. |

The [intent catalogue](../../tools/voxel/sculpt/intents.py) lists the identifiers by dungeon.
For the forest, map toss to seed, jump to leap, stone to rock, burst to explode,
summon to swarm, vine to cage, charge_light to charge and tired or rest to exhaust.
The two tree icons share one clip. Show old_tree_charge as the tree lights
up and old_tree_release while holding charge at tick 78 before the blast.
The display should keep the short action label beside each intent.

Rebuild with the scripts in [sculpt](../../tools/voxel/sculpt/). The item, boost
and signal models live in emblems.py. Cases come from supplies.py. Portraits
and status reliefs live in portraits.py. Pass the directory containing the
forest model files to portraits.py with --forest when it is outside the asset
tree. All PNGs are self-contained at runtime.

## Expedition

Use the [school](school/) icon with its colour from
[expedition.toml](../themes/expedition.toml). Look up [relics](relic/)
by their stable catalogue IDs. Use [route](route/) icons for battle,
elite, camp (rest), event and boss. Use hidden in place of any unrevealed
type. Layer cleared over a completed station and current above the
occupied station. All of these icons have a transparent 256 px square
canvas. Keep a readable label available alongside them.

### Vault finds

The eight [flasks and scrolls](unknown/) are appearance slots. Use
potion_0 through potion_7 and scroll_0 through scroll_7 in red, orange,
yellow, green, cyan, blue, purple and pink order. Each slot has the
same raised mark on the flask and the ribbon. Assign effects separately
for each run. Use the letters_ prefix for vault relics.

Use the model ID in portrait and intent, including the exp_ prefix.
The special item is flare. Additional status keys are bound, lit and
amulet. The escape station has its own staircase in route.

### Relic catalogue

The 35 common icons include gather_ring, cracked_drum and ballast.
Eight local relics per region use the prefixes jungle_, temple_,
letters_, tower_, orchard_ and suits_. Preserve the full key, including
its prefix, when looking up an icon. Show names for small thumbnails.
