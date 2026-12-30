# Night kiln

The [kiln](../config/dungeons/kiln.toml) uses three rooms with a separate puzzle in each. All three use the same [shot hooks](../core/src/mechanics/kiln.rs). A shot includes every shell from all its repeats and forks. One damaging impact is enough to trigger a change. Impacts that round to zero or are fully absorbed by a shield do not count. The jar checks this before canceling the damage. Read the updated state after the last shell.

| Room | What to do | Basic comparison |
| --- | --- | --- |
| 1 · `kiln_wick` | Break all three lamps. Follow the gold seam as it moves. | `--stage 1 --ignore wick` |
| 2 · `kiln_glaze` | Shoot the jar on the left, then spend the party's glaze on the elephant on the right. Defeat the elephant. | `--stage 2 --ignore glaze` |
| 3 · `kiln_fire` | Match the requested power. Defeat the kiln beast. | `--stage 3 --ignore stoke` |

On hard difficulty the heron's tile and the beast's coal land closer to their intended targets. Check the next attack and spread out before the projectile lands. Single players face the elephant and kiln beast without their assistants.

## Follow the seam

The [cat](../config/monsters/wick_cat.toml), [heron](../config/monsters/wick_heron.toml) and [toad](../config/monsters/wick_toad.toml) throw hot oil, a roof tile and a spark. The seed chooses the first lit lamp. Look for `statuses.wick = 1`. Dark lamps take 17% of the usual damage.

A damaging cannon shot that hits the lit lamp moves the seam to a different surviving lamp after the last shell. A miss leaves it in place. The last lamp stays lit. If the lit lamp breaks in mid-volley, remaining shells still meet the original defenses. A plane landing that breaks it transfers the seam before the player's next action.

## Share the glaze

The [jar](../config/monsters/glaze_jar.toml) is a permanent fixture. A damaging cannon shot on it refills `statuses.glaze` on the [elephant](../config/monsters/bisque_elephant.toml) to `counters.glaze_max`, normally three. Each damaging shot on the elephant uses one drop, even for a volley. Without a drop its ceramic shell absorbs 80% of the damage.

Every shell uses the reserve at the start of the shot. If a shot catches both the jar and elephant, spend the old drop first and refill last, regardless of impact order. Ice, healing and plane landings leave the reserve unchanged. The elephant shakes the ground on its second action and hurls clay on the others. The [finch](../config/monsters/spoon_finch.toml) throws seeds.

## Match the fire

The [beast](../config/monsters/kiln_maw.toml) starts with a low flame. Read a missing status as zero. A low flame (`statuses.stoke = 0`) accepts power at or below `counters.soft_max`, normally 60. A high flame (`statuses.stoke = 1`) accepts power at or above `counters.hard_min`, normally 70. Power between the two thresholds never matches. Walk closer if a headwind keeps a gentle shot from reaching the target.

A matching hit toggles the flame once when the shot ends. A miss, an off-band shot, a heal or an ice shell leaves it unchanged. An off-band shot deals 6% of the usual damage. The beast blows hot air at the whole team on its second action and spits coal on the others. Its hot-air warning tracks the feet of living players. A [bellows badger](../config/monsters/bellows_badger.toml) targets the nearest player with a smaller coal.

## Reproduce a comparison

Run a dungeon session with three Basic seats and the stage number. Repeat with the same starting seed, game count, difficulty and the corresponding `--ignore` value in the table. The [Basic policy](../bot-basic/src/kiln.rs) keeps aiming at a valid objective with the usual hand error. The runner records each session and compares the replay with the final state. Keep the same rules and configuration when checking the tape.
