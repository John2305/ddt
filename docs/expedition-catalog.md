# Expedition content

The [cards](../config/expedition/cards.toml), [relics](../config/expedition/relics.toml) and [encounters](../config/expedition/encounters.toml) share a [loader](../core/src/catalog.rs). The order of each list matters to a seeded draw. Keep existing entries in place and append new ones. Store IDs in replays instead of translated names. Use the same build and tables for playback.

## Theme packs

`Catalog::load()` reads the common pool. `Catalog::for_theme("letters")` appends only the [letter dungeon](../config/expedition/themes/letters.toml). `Catalog::for_theme("mixed")` appends all installed packs in ascending filename order. Each pool keeps the same common encounters and majors. Reproduce a mixed draft with the same set of packs and their original order. A seed alone cannot restore an edited pool.

To add a pack, put one TOML file under [themes](../config/expedition/themes). Its stem is the theme ID. Reserve `mixed` for the combined draw. Prefix each entry ID with the theme and an underscore. Include at least twelve ordinary cards and eight relics. Use the same fields as the common files, with no additional major cards. Only the selected pack is validated in a single-theme draw.

The letter dungeon includes seven potions and seven scrolls. The catalog contains their **identified** names, descriptions and effects. Some potions are harmful. Keep the shuffled appearances and discoveries with the run. Until discovery, public offers should carry the appearance and kind only. A stable ID, index, school, rarity or effect can reveal the contents. Identify the item's effect before deciding whether to use another dose or throw it at a monster.

| Pack | What to look for |
| --- | --- |
| [Jungle](../config/expedition/themes/jungle.toml) | Pair cheap healing with a wider crater to cut off a path and grow a way back. Pull a group together before repeating a shot. |
| [Temple](../config/expedition/themes/temple.toml) | Spread ice during one gravity phase and spend a single heavy shot on a frozen target during the next. |
| [Tower](../config/expedition/themes/tower.toml) | Save stamina on two shots before the third. A bent pendulum trades aim for a stronger third shot. |
| [Orchard](../config/expedition/themes/orchard.toml) | Spend maximum HP on a stronger volley or carry opening shields and healing for a safer route. |
| [Card house](../config/expedition/themes/suits.toml) | Spend small shells on numbered soldiers. Reserve a single heavy shot for an ace or aim beneath a support to bring the stack down. |

## Drafts and choices

| School | Build around | Three-card reward |
| --- | --- | --- |
| `volley` | Spend less on repeats and forks, add marks on each hit | `woven_rain` adds a repeat round and a fork pair per purchase |
| `blast` | Gather enemies at one impact or commit to single shells | `maelstrom` pulls enemies together and detonates fallen enemies |
| `guard` | Cover another seat and store damage for a reply | `breakwater` combines interception and stored damage |
| `dig` | Cut a trench, push enemies in and hit them below ground | `buried_thunder` mines the trench and adds fall damage |
| `frost` | Freeze a group, then aim at a frozen enemy | `whiteout` increases freeze reach and damage against frozen enemies |
| `flight` | Move often, then use the landing to attack | `thunderbird` grants more flights, faster recovery and a landing blast |
| `heal` | Spread healing and shield a target | `second_skin` makes healing cheaper and adds a shield |

Each school has at least eight regular cards and exactly one major. Draw regular cards from the active schools. On earning the third card in a school, award its major once and include its ID in the selection history. Each encounter offers two options. Record only the selected option ID. Relics and options have no school and do not count towards a major.

Every regular card in the shipped pools has a `rarity` of `common`, `uncommon` or `rare`. Each school covers all three in the common pool. The loader accepts an omitted rarity in older files. Major cards, relics and encounter options have no rarity. Offer probabilities and the guaranteed rare draw belong to the run.

For the opening choice, draw two different relics with no stated cost and a third with `risky = true`. Keep at least that many of each kind in the common pool. A cracked drum buys another repeat and cheaper forks at the expense of shot damage. Ballast costs stamina each turn in exchange for a stronger single shot and an inward pull. Mark relics that restrict aim, increase a cost or cooldown, or reduce HP, damage, healing, stamina or flights. Apply all costs through `effects` exactly once.

## Editing data

Use the plural table name in each file. For example, append this card to the card list to trade shot damage for an extra repeat round.

```toml
[[cards]]
id = "long_train"
rarity = "rare"
title = "Long train"
description = "Each repeat buys one more round. Shot damage drops by 15%."
school = "volley"
effects = { double_extra = 1, damage_pct = -15 }
```

A relic uses `[[relics]]` and omits `school`. An encounter uses `[[encounters]]` with an ID, title and description, then two distinct `[[encounters.options]]` entries shaped like relics. IDs must begin with a lowercase ASCII letter. Use lowercase letters, digits and underscores. IDs are unique across all lists, including the options. Keep at least 30 relics in the common pool.

`Catalog::load()` checks the files in the active configuration. Resolve offers with `card`, `relic`, `encounter` and `option`. The caller checks ownership, mutually exclusive choices and the sequence of offers before passing the three lists of awarded IDs to `effects(cards, relics, options)`. This function ignores unknown IDs, counts each major once, adds other sources and uses the largest setting for `lob`, `reverse` and `wild`. Limits on actual stamina costs, HP, cooldowns and damage apply in combat after combining effects.

## Effect units

Values are nonzero integers. Distances use hundredths of a world unit, so `pull = 85` means 0.85 units. Percentage changes use whole points. The numbers below are **changes** unless the effect specifies a setting.

| Keys | Meaning |
| --- | --- |
| `double_cost`, `fork_cost`, `ice_cost`, `heal_cost`, `damage_cost` | Stamina per purchase. Negative costs reduce the price. |
| `stamina`, `shield`, `hp_pct` | Stamina per turn, shield at room entry, maximum HP percentage |
| `double_extra`, `fork_extra` | Extra rounds per repeat and extra pairs per fork |
| `fork_angle` | Change in degrees between adjacent fork shells. The gathering ring reduces six degrees to three. Keep a positive angle after combining effects. |
| `mark`, `hit` | Extra marks and flat damage per shell hit. Each hit already adds one mark. At 15 marks a normal monster falls, an elite loses 12% HP or a boss loses 5%. A shot can trigger up to three bursts on an elite and two on a boss. Flat bonuses apply to at most 15 hits per shot on an elite or boss. |
| `damage_pct`, `single_pct` | Shot damage percentage, the latter only for a single shell |
| `blast`, `pull`, `push` | Blast radius, inward movement before the blast and outward movement after impact |
| `crater`, `drill` | Crater radius and distance into soil before exploding |
| `depth`, `trench` | Damage per unit of pit depth or trench width |
| `fall_hit`, `mine` | Entering a trench deals extra damage. A shell landing above surviving ground below the original surface plants one mine per cell. A grounded monster stepping on a mine sets it off. |
| `guard_pct`, `return_pct` | Percentage intercepted for an ally and percentage of damage taken stored for the next shot |
| `ice_radius`, `shatter` | Freeze radius and extra damage on each shell hitting a target that is still frozen |
| `planes`, `interval`, `landing` | Flights per room, cooldown turns and landing damage |
| `heal`, `ward` | HP restored and shield granted with healing |
| `bounce`, `reverse` | Ground bounces and reversed wind for shells. A second source of reversed wind keeps the wind reversed. |
| `split`, `death` | Damage per wall fragment and per enemy death explosion |
| `lob`, `wild` | Minimum angle in degrees and damage multiplier for a deflected third shot |
| `sight`, `flare_radius` | Personal vision radius and flare trail radius in hundredths of a unit |
| `flare_turns` | Extra rounds of flare light outside the moving cage battle. Light there lasts one round. |
| `wild_card`, `sleeve`, `paint`, `peek` | A wild card, an opening card, a suit change and advance sight of a deal, respectively. Use 1 per entry. Totals count sources. |

Hand effects require a card table. Each of the four matching relics also grants a combat benefit in rooms without a hand. For example, the red pen saves five stamina on a damage item even when there are no suits to change.
