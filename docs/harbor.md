# Moonlit Harbor

[Room data](../config/dungeons/harbor.toml) · [Mechanics](../core/src/mechanics/harbor.rs) · [Basic bot](../bot-basic/src/harbor.rs)

Use dungeon `harbor`, order 6. All rooms use the `harbor` surface and a thin layer of soil over stone. The party loses if everyone falls. Base values below describe a normal three-seat run. For smaller parties the loader applies the usual HP scaling and the room's incoming damage multipliers. Hard mode raises enemy HP and attack damage, and narrows the aim errors on the ray and the ink puff. Instrument damage stays fixed.

| Stage | Clear condition | Basic policy to disable |
| --- | --- | --- |
| 1 · `harbor_balance` | Defeat both guards | `--ignore balance` |
| 2 · `harbor_melody` | Defeat `conductor` | `--ignore melody` |
| 3 · `harbor_mist` | Defeat `whale` | `--ignore lamplight` |

## Weigh the tide

The two `tide_pan` objects begin with one and three weights in spawn order. Each shot adds one weight to the struck pan, up to four. Aim for the smaller number. When both match, a wave deals 450 damage to each living guard. The struck pan then holds three and the opposite one holds one. Direct fire on either guard deals 19% damage.

| Kind | HP | Attack |
| --- | ---: | --- |
| `brass_crab` | 2420 | `clamp_spray` targets the nearest player for up to 395 |
| `balloon_ray` | 1720 | `bubble_arc` targets the nearest player for up to 420 |

Read each pan's `statuses.ballast` and `statuses.light_pan`. A `ballast_drop` event carries the new `ballast`. A match also emits `ballast_even` before the wave and reset.

## Play the gull's part

Each `bell_shell` has a `statuses.pitch` from 1 to 3 in spawn order. The `baton` conductor shows a seeded permutation in `counters.melody`. For example, 213 means middle, low, high. Its `statuses.beat` gives the number of completed notes and `statuses.next_pitch` the requested pitch. Zero status values are omitted.

A correct note deals 175 damage to the conductor. A wrong note resets progress on the same score. The third correct note deals an extra 1050 and the surviving conductor selects a different score. Direct fire deals 24% damage to the conductor. The `shell_ring` event contains `pitch` and `ok`. The corresponding cue is `shell_1`, `shell_2`, `shell_3` or `shell_error`. The conductor emits `shell_phrase` on completion.

| Kind | HP | Attack |
| --- | ---: | --- |
| `baton` | 4650 | `downbeat` strikes every living player for 182 |
| `whistler` | 950 | `whistle` targets the nearest player for up to 425 |

Both rooms use the first damaging contact with an instrument in each shot. The response comes after the whole volley, including repeat and forked rounds. Healing, ice, landings and misses leave the instruments alone. The instrument deals the damage and the shooter gets credit for health actually lost.

## Take the last watch

The first `harbor_lamp` starts lit. Both lanterns let projectiles pass. A player stands in the light when the horizontal distance from the lit lamp is at most `counters.reach / 1000` (3.14). Read the lamp's `statuses.lit` and the player's `statuses.lamplight` or `statuses.mist`. Movement refreshes both the light and the attack preview. Events are `lamp_lit`, `lamp_out` and `lamplight` with a player `value` of 0 or 1.

| Kind | HP | Attack |
| --- | ---: | --- |
| `fog_whale` | 4540 | Alternates `mist_breath` for 490 outside the beam and `tail_wave` for 255 to everyone |
| `ink_puff` | 810 | `ink_splash` targets the nearest player for up to 640 |

A shot fired from outside the light deals 10% damage to the whale. A breath resolves against the current unlit players, then the lamps switch even if nobody was hit. Move into the beam before the next shot. At half health or below, the whale gains `statuses.rage` and `statuses.attack_pct` of 25. Check `next_move`, `next_value` and `shadows` for incoming attacks. Spread out to limit splash, freeze a threatening attacker, or remove the ink puff before focusing on the whale.
