# Expedition

A team of one to three players follows a seeded route. All themes and modifiers are available from the first run. A defeat ends that run. Starting another game clears its cards, relics, discoveries and upgrades.

## Play or replay

```text
ddt-runner --mode expedition --list
ddt-runner --mode expedition --seed 17 --theme letters
ddt-runner --mode expedition --theme mixed --curses storm,blind --games 20 --jobs 2 --summary on
ddt-runner --replay replays/expedition-17.json
```

The default team is `Basic,Basic,Basic`. Seat names are case-sensitive. The runner prints the actual replay path and keeps existing files. Reproduce a route with the same program, configuration, seed, theme, modifiers and team size. To reproduce the actions as well, use the saved replay.

Hosts can use `Data::expedition(seed, theme, &curses)?` or reuse an `ExpeditionPool::load(theme, &curses)?` and call `pool.draw(seed)?` for each match. Pass the result to `Game::new(data, false, seats, seed)` and use `"expedition"` for the session's dungeon ID.

## Pick a path

Outside the card house the [route](../config/expedition/route.toml) has twelve stops and eight battles. The letter dungeon adds a thirteenth stop and a ninth battle to escape with the amulet. Every node connects to the entire following row. Before the first battle the party starts at level one and chooses a card and a relic. One opening relic has both a benefit and a cost. The whole party can redraw cards twice per run. A redraw replaces the current offer and keeps the level reward. At a fork, the team captain in seat zero chooses one node. The preview shows three rows ahead. Rooms can have calm air, half gravity, regenerating soil or extra supplies. Enemy reinforcements arrive by round. On an elite route the team faces more enemies and earns a relic. Bosses guard the fifth and twelfth stops. The first elite fork is at stop three. Pick `plain` for the shorter relic offer or `gamble` to take a temporary curse (`elite_curse`) for that fight and gain an extra level on victory.

Four of the seven [schools](expedition-catalog.md) are available each run. Dealing damage, healing, taking hits for teammates, blocking and dropping monsters all award team experience. Each level increases maximum HP and grants one draft after the fight. Choose a third card in the same school to receive its major card immediately. Each card slot normally rolls 60% common, 30% uncommon and 10% rare. Elite slots raise the rare chance to 20%. After three drafts without a rare, the next one includes a rare if the pool still has one. The level budget per room limits repeated healing. Relics stack with each other and with cards. Rest to heal the whole party or improve a single item for the rest of the run. An encounter offers two different effects.

| Item | Rest upgrade |
| --- | --- |
| Double | Each use adds two volleys |
| Fork | Each use adds two pairs of projectiles |
| Ice | Freeze an area |
| Heal | Grant a shield with the heal |
| Plane | Blast enemies at the landing |
| Damage | Double the extra power per use |

## Combat

Two doubles and two forks launch three volleys of five shells before upgrades. The damage of an individual pellet is divided by the projectile count raised to the [spread exponent](../config/expedition/settings.toml). Mark and on-hit effects apply separately to each damaging pellet. A full mark counter defeats a common monster or bursts for a fraction of elite or boss health. A single salvo can trigger at most three mark bursts on an elite and two on a boss. Bonus damage from the on-hit effect stops after fifteen contacts on the same protected target. One action can break at most one boss bar, even with fragments and chain explosions. The middle boss has two bars and the final one has three. Breaking a bar brings the boss forward in the turn order.

Ordinary monsters due before the next player telegraph their targets together. One call to `Game::auto` resolves the group. Events share an action ID and a 120 Hz timeline. Warnings begin at tick zero, movement at 48 and attacks at 144. Equal moves start 12 ticks apart, nearest first. At 288, `wave_end.totals` gives one row per affected `id` with `damage`, `blocked` and `heal` totals. Display the sum until tick 360. Bosses get separate turns.

Deep rooms have twelve units of soil with a rock foundation. Read `stage.ground` for the starting height and `expedition.strata.layer` for each of the four equal layers. Shallow rooms have a layer thickness of zero. Dig through brick, stone, bone and ore to uncover supplies, nests and relic fragments. Two fragments buy a relic choice. Shooting through a raised boss platform breaks a bar. Watch `strata.glints` for nearby finds and `ditch` for the mouths of pits and remaining bridges. Small, medium and heavy walkers need depths of 0.8, 1.6 and 2.4 units and widths of 0, 1.2 and 2 units to stop. After two stops they can lob weaker attacks across. A trapped monster spends two actions climbing out. Watch for a flying, bridging, filling or digging specialist. The party can climb soil walls, use a plane or fire into the bank. In shallow rooms with no bedrock a crater can open a bottomless gap.

## Themes

| Theme | Rule |
| --- | --- |
| `letters` | Light fades with depth. Recover the amulet, then escort it to the staircase. |
| `jungle` | Vines bind ground enemies and grow bridges. A healing shot encourages a bridge. |
| `temple` | Alternating gravity changes the ice field. Fire into a frost crack to shatter it. |
| `tower` | Bank stamina on the first two turns to avoid a penalty on the third. |
| `orchard` | Each battle has a shared seed budget. Returning players gain speed and stamina. |
| `mixed` | Each room brings its source theme's rule. |

Watch for eyes or a chain in the dark. Danger circles stay visible. A free flare per player turn travels through units and pickups until it leaves the arena or hits terrain. Its trail fades over three rounds. Ordinary explosions light the impact briefly. Potion and scroll appearances change each run. Drinking or reading one affects the team. Throwing it weakens the strongest enemy in the next battle. Either choice reveals its identity for this run. Some potions are harmful. In the letter dungeon, up to three risky cards from the common pool can also appear as potions. A `drink_*` counter can therefore contain a common card ID. Drinking or reading adds that card to its school and keeps the effect for the run. Throwing consumes it without adding to the school.

| School | Thrown effect on the next enemy |
| --- | --- |
| Volley | Add six marks, stopping one short of a burst |
| Blast | Strip the shield and add up to three marks |
| Dig or tar | Slow by 25% |
| Frost or numb | Freeze once, or weaken a boss |
| Flight | Slow by 15% and illuminate the landing for four rounds |
| Guard or heal | Reduce attack strength by 25 percentage points, up to 65 in total |

Slow and attack penalties last for that battle. The target area stays lit for two rounds unless a longer light was applied.

The living cage moves after a player's turn unless lit. Cover the ledges and overhead rail with flares. Their trails last one round here. A trapped player can shoot the cage from inside for double damage. Allies can break the lock. The opening door releases letters. The carrier glows during the escape, and a surviving teammate takes the amulet if the carrier falls. Reach the right staircase to win.

## The card house

Choose `--theme suits` for a new, seeded deck of 54. Choose a suit after the opening draft. On the second and sixth stops you can continue or cross one lane. A depleted lane allows a wider crossing. Stop three pits you against an ace. At stops eight and nine, defeat two different courts. Each of the next two rests can be traded for one of the remaining courts. The number of battles therefore ranges from eight to ten. Untouched courts lend their abilities to the monochrome joker.

The [felt](../config/expedition/suits.toml) is destructible. Shoot through a paper upright to drop everything that loses contact with the table. Joined supports stay up until the last connection goes. Higher falls hurt more. Digging through the felt can eliminate anyone standing on the gap.

| Opponent | What to watch |
| --- | --- |
| Spade | A burrow has a visible destination. An advancing spade can refill a gap. |
| Heart | Heals one pip on a nearby ally. With nobody to heal, it throws a heart that tears paper cover on impact. Its king pays for group healing with his own HP. |
| Diamond | A shallow hit can rebound. Try a steep angle. |
| Club | Defeated cards split into three leaves. Each leaf acts independently. |
| Ace | A single hit must get at least 250 damage through the shield. |
| Jack | Steps in front of attacks aimed at the back row. |
| Queen | Deals more soldiers from the same deck. When the lane runs dry, her fan of cards cuts through paper cover and leaves the felt intact. |
| King | Warns before ordering his soldiers to take an extra action. |

Numbered soldiers have as many pips as their rank. Each hit that gets through their shield removes at least one pip, or one per 60 damage under ordinary conditions. A jack or king blocked by a paper stand can break through it when his attack falls short. The court turns upside down and reverses facing at half health. The spade jack, heart jack and diamond king take double damage from the blind side.

### Public deck and hand

Read `deck.remaining` for the undealt set in canonical order. Cards have a `suit` and a numeric `rank` from 1 to 13, with ace first. Jokers use suit `joker` and ranks 1 and 2. The low four bits of `deck.crowns` stand for spade, heart, diamond and club in that order. `deck.open` lists valid exits. With the `suits_peek` relic, `peek_by_suit` reveals the next soldier in each live lane. `peek` gives one candidate. A sleeve draw removes a real soldier from the same deck.

A defeated card joins the shared hand, even at the end of a fight. Leaves do not count. When `hand.discard` is positive, discard that many cards before the next shot. The count can exceed one after a volley. Only play or paint during a teammate's active turn. None of the following spends stamina or ends a turn.

```json
{"kind":"hand","command":"discard","index":5}
{"kind":"hand","command":"paint","index":2}
{"kind":"hand","command":"play"}
```

Indices are zero-based in `hand.cards`. The pen changes the indexed card to the suit shown by `paint_options[index]`. Consult `play_after_paint`, `play_after_discard` and `play` for the forecast and the current pattern. A blank supplies one missing card. Playing consumes the hand. A pending bonus waits for the next cannon. A voluntary skip requires a legal hand. On timeout or disconnection the host discards excess cards from the right before ending the turn.

| Pattern | Effect |
| --- | --- |
| Pair or two pair | Add one or two volleys |
| Three | Add two projectiles per volley |
| Straight | Add four volleys, each heavier than the previous one |
| Flush | Enable a suit ability for everyone until the battle ends |
| Full house | Add a volley and two projectiles per volley |
| Four | Add three volleys, four projectiles per volley and a power bonus |
| Straight flush | Combine an escalating straight, four extra projectiles per volley, a power bonus and the suit ability |

The four flush abilities are drilling, life on hit, ricochets and splitting on impact. Read `hand.flush` for active suits. See the [hand settings](../config/expedition/hand.toml) for the exact amounts.

### Last laugh

`jokers.colored` and `jokers.plain` identify the two bodies. They share HP. The monochrome one can only be hit while impersonating a court card. If every court was defeated it can only juggle. As color crosses over, the two swap places and speed up. The arena fades with `saturation`. Warnings stay visible.

The colored joker shows the next rule in advance. `wind` reverses drift, `gravity` halves gravity, `blast` doubles explosion and crater radii, and `exchange` swaps healing and damage. All four affect both teams. Use `jokers.physics` for current effective values. With a single point left, hit the red nose at `jokers.nose` within `nose_radius` to finish the battle.

## Changing boss rules

The next boss's [rule](../config/expedition/bosses.toml) also affects a leader in earlier rooms. Read `boss_rule` for the public description, practice flag and active effects. Try an alternating arc for `duet`, step sideways after a hit under `rime`, or keep a helper alive under `fury`. Effects on the enemy and its allies only last for that room.

For a paired balance check, add `--boss-rule none` to a Basic sample, then repeat with the same seeds and one of `tether`, `fury`, `brood`, `rime`, `duet`, `reprisal`, `plates`, `fuse`, `ring_guard`, `floor_raid`, `hoist`, `dazzle` or `wisps`. Ordinary runs draw their rules from the seed. The last five replace or delay an attack, so the moving prison normally draws from the first eight. Dazzle uses five health bands (six with endure), opens the whole shell for two turns and releases a flying minion.

## Reading a sample

`ddt-bot-basic --sample expedition 20 17 3 --theme letters` simulates 20 runs starting at seed 17 with three teammates. Each `N@R` entry means N teams entered that battle and played an average of R rounds there. The eighth entry is the cage and the ninth is the escape. Subtract the ninth count from the eighth to count teams lost before escaping the cage. Subtract wins from the ninth count for losses during the escort. If all runs end earlier, the remaining entries are omitted. `max` is the largest sum of rounds across battles in a single run. Treat `stalled` and `bad_*` as diagnostics when interpreting results. The sample has a guard at 60 rounds per battle. The process runner independently verifies saved replays.

## Damage settings

In [settings.toml](../config/expedition/settings.toml), an optional top-level `calamity_monster_damage` sets the monster hit separately. It must exceed `calamity_damage` and may be at most 1200. Omitting it keeps the original triple damage. The optional `[theme_pressure]` table multiplies ordinary enemy damage by the selected theme and starting party size. For example, `mixed = [0.8, 0.9, 1.1]` uses 0.8 for solo, 0.9 for a pair and 1.1 for three players, regardless of the current room or survivors. Each multiplier must be between 0.1 and 5. Missing themes use 1.

## Messages and saves

The [bot protocol](bot-protocol.md) uses `hello.mode = "expedition"`. A stage refreshes `rules` for that battle. Read the same public state from `stage.expedition`, `choose.expedition`, `turn.progress.expedition` or `Game::expedition_view()`. The view contains zero-based `position`, the route, history, current room rule, team inventory, school counts, public effects, level, experience and score. Only exposed monsters appear in the dark. Anonymous warnings live under `threats`. Follow `can_flare` and send an action such as `{"kind":"flare","facing":"right","angle":20,"power":60}`. This uses one step and leaves the cannon ready.

Reply to each `choose` using the zero-based index in `options`. Read `choice` for the prompt type. Node IDs select a route. Card, relic and event details appear in `perks`. Rest offers `recover` and `upgrade`. An upgrade prompt lists the remaining items. The `use` prompt offers `drink` and `throw`. The public journal contains only discoveries. The `redraw` option is an action with no perk entry. Use `rerolls` for the remaining count. A `toll` prompt asks which relic to give up.

Select any subset of [curses](../config/expedition/curses.toml) before departure. Each is worth one to three points. The final multiplier is one plus one tenth of their sum. The `wither` curse also removes the healing school from the draw. Watch for the announced terrain hazard with `calamity`. It hits monsters harder than players. No persistent progression depends on the score.

The `volatile` curse makes defeated monsters explode. Every blast uses the base damage shown in the curse preview, including chain reactions from newly spawned fragments. Enemy attack multipliers and party-size pressure do not amplify this hazard. Shields and defenses still apply.

For an aim preview, first recreate the current arena, visible units and effective rules from the public messages. Call `game.public_expedition(&view)?` to restore the public combat modifiers. This operation does not draw a route or spawn hidden monsters. It cannot forecast hidden information or future rewards.

Use `session.checkpoint().save(file)?` for an unfinished match. Read it with `Checkpoint::load(file)?`, supply the original number of seats, and call `Session::resume(checkpoint, bots, batch, label)?`. The checkpoint replays the recorded input prefix and trailing automatic actions, verifies the position and restores the active timer. Supply the same version and game data. Bot executables and their private memory are outside the save.
