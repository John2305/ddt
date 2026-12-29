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
