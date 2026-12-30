# Bot protocol 1

A bot is a separate program. See [the example](../bot-basic/src/main.rs) and [its manifest](../bots/basic/bot.toml). Never read private engine state. All decisions use the public messages.

## Discovery

Create a folder under `bots/` with a UTF-8 `bot.toml`.

```toml
name = "Example"
command = "example.exe"
args = []
author = "Example"
version = "1.0"
```

The working directory is the manifest directory. Commands resolve there first, then beside the host executable, then by executable search. Put arguments in the array. To keep a bot elsewhere, list its manifest directory in the untracked `bots.local.toml` in the working directory of the host.

```toml
folders = ["../example-bot"]
```

Use one UTF-8 JSON object per line. Flush each reply. Standard output carries protocol messages only. Standard error goes to a per-match, per-seat log under `logs/`.

The host scans built-in folders in sorted order, then the local list in file order. The four strings are required and must be nonblank. Omit `args` for an empty list. Unknown manifest keys are errors. The first valid bot with a given name wins.

## Conversation

Only `hello`, `choose` and `turn` ask for a reply. Read continuously, including between your own turns. Match messages by `type` and ignore unknown fields. Seat and stage numbers start at zero. A `turn` request and the action named `turn` have different meanings.

| Host → bot | Bot → host | When |
| --- | --- | --- |
| `hello` | `ready` | Once per process, including restarts |
| `stage` | — | Start of a stage or a fresh process joining it |
| `choose` | `choose` | Dungeon upgrade choice, in seat order |
| `turn` | `do` | One action from the current player |
| `signal` | — | Broadcast to all connected bots, including the sender |
| `stage_end` | — | End of each stage, including the last |
| `match_end` | — | Final result, then exit |

The JSON blocks below are individual wire lines from a completed solo jungle run, with one extra draft request from a two-player run. A logging build of [Basic](../bot-basic/src/main.rs) attached a `wait` signal and note to its first action. The host accepted all replies and verified the replay. The transcript skips intervening messages. The expandable blocks retain the full rules, units and terrain.

## Start and choose

The host sends protocol 1 for game `ddt`. Read `seat`, `mode` (`duel`, `dungeon` or `expedition`), `hard`, `keyboard_seats`, `timing.turn_think_ms` and the active [rules](../config/rules.toml). A duel includes the resolved arena in `rules.duel`. Reply within `rules.ready_ms` (30 seconds by default) with a string name and version.

The `stage` message includes `ground`, the original ground height in world units. Use `terrain` to find the current surface after digging or filling. The expedition view also reports `strata.layer`, the thickness of each deep layer, or zero on shallow ground.

In `expedition`, use the regular cooperative turn and choice messages. During a card-house turn send `{"kind":"hand","command":"play"}` to spend a pattern or use `discard` and `paint` with a zero-based `index`. Discard until the shared hand fits before moving or firing. See [expedition](expedition.md) for the fields shared by stage, turn and choice messages.

<details>
<summary>Host → bot · hello</summary>

```json
{"game":"ddt","hard":false,"keyboard_seats":[],"mode":"dungeon","protocol":1,"rules":{"angle":[0,90],"angle_rate":40.0,"batch_ms":60000,"blast":0.9,"boosts":{"big_crater":{"crater":0.4},"breather":{"skip_heal":120.0},"cheap_double":{"double_cost":-15.0},"drill":{"drill":0.5},"endurance":{"stamina":20.0},"extra_plane":{"planes":2.0},"fast_plane":{"interval":-1.0},"guardian":{"heal_shield":100.0},"hunter":{"kill_early":0.3},"light_feet":{"free_walk":2.0},"lucky":{"box_period":2.0},"medic":{"heal_cost":-15.0,"healing":0.5},"mole":{"pit_guard":0.3},"opener":{"first_damage":1.0},"padded":{"start_shield":200.0},"quick":{"speed":7.0},"ricochet":{"bounce":1.0},"rough_landing":{"landing_damage":100.0,"landing_push":1.0,"landing_range":1.0},"sight":{"preview":1.0},"steady":{"wind":-0.5},"sticky":{"hit_late":0.2},"strong":{"damage":0.2},"stubborn":{"hold_hp":1.0},"weather_eye":{"forecast":1.0}},"bot_angle_error":1,"bot_heal_ratio":0.4,"bot_lob_angle":55,"bot_lob_range":5.5,"bot_pause":0.55,"bot_pickup":1.0,"bot_power_error":2,"box_limit":2,"box_period":3,"box_size":0.4,"boxes":{"damage":0.5,"heal":300.0,"plane":1.0,"shield":200.0,"stamina":40.0},"cell":0.05,"charge_time":2.5,"climb_cells":16,"crater":0.55,"damage":200.0,"default_seconds":20,"delay":10000.0,"double_delay":0.35,"double_scale":0.7,"drag":0.26,"duel":{"blocks":[[0.0,0.0,24.0,0.5,2.0],[11.0,4.0,2.0,0.75,1.0]],"clear":"","duo_spawns":[],"fail":"","ground":4.0,"hint":"","limit":0,"name":"","params":{},"players":[6.0,18.0],"required":0,"shapes":[],"size":[24.0,12.0],"solo_spawns":[],"spawns":[],"surface":"","targets":[],"title":"","waves":[]},"early":0.3,"edge":0.3,"errors":5,"fork_angle":6.0,"fork_scale":0.5,"friendly_fire":false,"friendly_ice":false,"full_range":0.2,"ghost_range":10.0,"gravity":10.6,"hard_damage":1.25,"hard_hp":1.3,"heal":250.0,"height":0.5,"hp":1000,"hp_scale":[0.45,0.75,1.0],"impact_pause":0.55,"initial_angle":45,"items":{"damage":35.0,"double":40.0,"fork":50.0,"heal":50.0,"ice":50.0},"landing":0.5,"min_item_cost":15.0,"move_cost":20.0,"note_length":40,"options":3,"origin":0.3,"plane_interval":3,"plane_limit":3,"power":[1,100],"power_bonus":0.4,"power_limit":2,"preview":1.5,"queue":10,"radius":0.08,"ready_ms":30000,"recovery":0.3,"revive":0.5,"speed":100.0,"stairs":3,"stamina":100.0,"think_ms":5000,"turn_seconds":[10,15,20,30,0],"velocity":0.2525,"view_width":17.0,"walk":1.5,"width":0.9,"wind_change":1.5,"wind_factor":0.318,"wind_limit":5.0},"seat":0,"timing":{"turn_think_ms":60000},"type":"hello"}
```

</details>

Bot → host · `ready`

```json
{"name":"Basic","type":"ready","version":"0.1"}
```

Use `stage.name` for the map ID and `title` and `hint` for the display strings. `index` is relative to this run. An isolated stage has index 0. `clear`, `fail` and `progress` describe the objectives. `kinds` maps visible kinds, scheduled waves and their referenced kinds to definitions for the current difficulty. Actual HP after party scaling is on each unit. A hidden enemy can supply its definition later through `reveal.spec`.

<details>
<summary>Host → bot · stage</summary>

```json
{"boxes":[],"clear":"all","fail":"party_down","ground":3.0,"hard":false,"hint":"挡住两侧的虫群，连发配增伤，别让虫群贴身。","index":0,"kinds":{"crawler":{"boss":false,"fixed_hp":false,"height":0.5,"hover":0.0,"hp":300,"initial_hp":null,"model":"crawler","moves":[{"activation":0,"allies":null,"below":0.0,"count":0,"damage":190.0,"description":"靠近最近的人，贴身撕咬。","distance":3.0,"duration":0,"effect":"approach","error":0.0,"every":0,"fallback":"","hp":0,"id":"bite","kind":"","min_players":0,"near":0.0,"params":{},"previous":"","radius":0.0,"range":0.1,"scale":0.0,"speed":0.0,"status":"","title":"咬一口"}],"passable":false,"passive":false,"role":"monster","speed":130.0,"title":"爬虫","traits":[],"weak":[1.0,1.0,1.0],"width":0.65},"pitcher":{"boss":false,"fixed_hp":false,"height":0.9,"hover":0.0,"hp":350,"initial_hp":null,"model":"pitcher","moves":[{"activation":0,"allies":null,"below":0.0,"count":0,"damage":220.0,"description":"向最近的人抛一颗会爆炸的种子。","distance":0.0,"duration":0,"effect":"throw","error":0.55,"every":0,"fallback":"","hp":0,"id":"toss","kind":"","min_players":0,"near":0.0,"params":{},"previous":"","radius":0.0,"range":0.0,"scale":0.0,"speed":0.0,"status":"","title":"投种子"}],"passable":false,"passive":false,"role":"monster","speed":90.0,"title":"投手","traits":[],"weak":[1.0,1.0,1.0],"width":0.65}},"monsters":[{"bonus":0.0,"boosts":[],"boss":false,"cage":0,"charging":false,"counters":{},"due":0.0,"extra":0.0,"facing":"right","free_walk":0.0,"frozen":false,"height":0.5,"hover":0.0,"hp":135,"hp_max":135,"id":"m0","interrupted":false,"items":[],"kind":"crawler","next_count":1,"next_move":"bite","next_value":105,"passable":false,"passive":false,"plane_left":0,"plane_wait":0,"previous":"","role":"monster","shadows":[],"shield":0,"speed":130.0,"stamina":0.0,"stamina_max":0.0,"state":"alive","statuses":{},"stubborn_used":false,"team":1,"thaw_guard":false,"times":0,"tired":0.0,"turns_left":0,"weak":[1.0,1.0,1.0],"width":0.65,"x":5.5,"y":3.0},{"bonus":0.0,"boosts":[],"boss":false,"cage":0,"charging":false,"counters":{},"due":0.0,"extra":0.0,"facing":"left","free_walk":0.0,"frozen":false,"height":0.5,"hover":0.0,"hp":135,"hp_max":135,"id":"m1","interrupted":false,"items":[],"kind":"crawler","next_count":1,"next_move":"bite","next_value":105,"passable":false,"passive":false,"plane_left":0,"plane_wait":0,"previous":"","role":"monster","shadows":[],"shield":0,"speed":130.0,"stamina":0.0,"stamina_max":0.0,"state":"alive","statuses":{},"stubborn_used":false,"team":1,"thaw_guard":false,"times":0,"tired":0.0,"turns_left":0,"weak":[1.0,1.0,1.0],"width":0.65,"x":18.5,"y":3.0},{"bonus":0.0,"boosts":[],"boss":false,"cage":0,"charging":false,"counters":{},"due":0.0,"extra":0.0,"facing":"left","free_walk":0.0,"frozen":false,"height":0.9,"hover":0.0,"hp":158,"hp_max":158,"id":"m2","interrupted":false,"items":[],"kind":"pitcher","next_count":1,"next_move":"toss","next_value":121,"passable":false,"passive":false,"plane_left":0,"plane_wait":0,"previous":"","role":"monster","shadows":[],"shield":0,"speed":90.0,"stamina":0.0,"stamina_max":0.0,"state":"alive","statuses":{},"stubborn_used":false,"team":1,"thaw_guard":false,"times":0,"tired":0.0,"turns_left":0,"weak":[1.0,1.0,1.0],"width":0.65,"x":22.5,"y":3.0}],"name":"swarm","progress":{"counts":{"pending":4},"done":0,"fail":"party_down","goal":"all","hard":false,"limit":0,"lost":0,"pits":[],"plane_locked":false,"plane_power":100,"round":1,"total":7},"surface":"grass","terrain":{"cell":0.05,"height":240,"rows":[[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]]],"width":480},"title":"虫潮","type":"stage"}
```

</details>

Host → bot · `choose`. Each `options` entry is an object whose `id` is a string. Each `team` entry describes an earlier choice in this stage with an integer `seat` and a string `chosen`. The first seat sees an empty array.

```json
{"error":null,"options":[{"id":"mole"},{"id":"big_crater"},{"id":"endurance"}],"team":[],"type":"choose"}
```

Bot → host · `choose`. Send the zero-based index in the offered array.

```json
{"index":0,"type":"choose"}
```

For comparison, this `choose` request went to seat 1 in a separate two-player jungle game. Seat 0 had already taken `padded`. All subsequent examples return to the solo run.

```json
{"error":null,"options":[{"id":"light_feet"},{"id":"weather_eye"},{"id":"quick"}],"team":[{"chosen":"padded","seat":0}],"type":"choose"}
```

## Read the turn

<details>
<summary>Host → bot · turn · first action of the first activation</summary>

```json
{"actors":[{"bonus":0.0,"boosts":["mole"],"boss":false,"cage":0,"charging":false,"counters":{},"due":0.0,"extra":0.0,"facing":"right","free_walk":-0.0,"frozen":false,"height":0.5,"hover":0.0,"hp":1000,"hp_max":1000,"id":"p0","interrupted":false,"items":[],"kind":"player","next_count":0,"next_move":"","next_value":0,"passable":false,"passive":false,"plane_left":3,"plane_wait":0,"previous":"","role":"player","shadows":[],"shield":0,"speed":100.0,"stamina":100.0,"stamina_max":100.0,"state":"alive","statuses":{},"stubborn_used":false,"team":0,"thaw_guard":false,"times":0,"tired":0.0,"turns_left":0,"weak":[0.0,0.0,0.0],"width":0.9,"x":12.0,"y":3.0}],"boxes":[],"error":null,"events":[{"action_id":1,"at":[12.0,3.0],"boost":"mole","id":"p0","kind":"choose","source":"p0","target":"p0","tick":0,"turn_id":0},{"action_id":1,"at":[12.0,3.0],"id":"p0","kind":"turn","source":"p0","target":"p0","tick":0,"turn_id":1},{"action_id":1,"at":[12.0,3.0],"kind":"wind","previous":0.0,"source":null,"target":null,"tick":0,"turn_id":1,"wind":0.5}],"ghost_left":10.0,"keyboard_seats":[],"last_paths":[],"last_shot":[],"monsters":[{"bonus":0.0,"boosts":[],"boss":false,"cage":0,"charging":false,"counters":{},"due":0.0,"extra":0.0,"facing":"right","free_walk":0.0,"frozen":false,"height":0.5,"hover":0.0,"hp":135,"hp_max":135,"id":"m0","interrupted":false,"items":[],"kind":"crawler","next_count":1,"next_move":"bite","next_value":105,"passable":false,"passive":false,"plane_left":0,"plane_wait":0,"previous":"","role":"monster","shadows":[],"shield":0,"speed":130.0,"stamina":0.0,"stamina_max":0.0,"state":"alive","statuses":{},"stubborn_used":false,"team":1,"thaw_guard":false,"times":0,"tired":0.0,"turns_left":0,"weak":[1.0,1.0,1.0],"width":0.65,"x":5.5,"y":3.0},{"bonus":0.0,"boosts":[],"boss":false,"cage":0,"charging":false,"counters":{},"due":0.0,"extra":0.0,"facing":"left","free_walk":0.0,"frozen":false,"height":0.5,"hover":0.0,"hp":135,"hp_max":135,"id":"m1","interrupted":false,"items":[],"kind":"crawler","next_count":1,"next_move":"bite","next_value":105,"passable":false,"passive":false,"plane_left":0,"plane_wait":0,"previous":"","role":"monster","shadows":[],"shield":0,"speed":130.0,"stamina":0.0,"stamina_max":0.0,"state":"alive","statuses":{},"stubborn_used":false,"team":1,"thaw_guard":false,"times":0,"tired":0.0,"turns_left":0,"weak":[1.0,1.0,1.0],"width":0.65,"x":18.5,"y":3.0},{"bonus":0.0,"boosts":[],"boss":false,"cage":0,"charging":false,"counters":{},"due":0.0,"extra":0.0,"facing":"left","free_walk":0.0,"frozen":false,"height":0.9,"hover":0.0,"hp":158,"hp_max":158,"id":"m2","interrupted":false,"items":[],"kind":"pitcher","next_count":1,"next_move":"toss","next_value":121,"passable":false,"passive":false,"plane_left":0,"plane_wait":0,"previous":"","role":"monster","shadows":[],"shield":0,"speed":90.0,"stamina":0.0,"stamina_max":0.0,"state":"alive","statuses":{},"stubborn_used":false,"team":1,"thaw_guard":false,"times":0,"tired":0.0,"turns_left":0,"weak":[1.0,1.0,1.0],"width":0.65,"x":22.5,"y":3.0}],"notes":[],"order":["m0","m1","m2","p0","m0","m1","m2","m0","m1","p0"],"progress":{"counts":{"pending":4},"done":0,"fail":"party_down","goal":"all","hard":false,"limit":0,"lost":0,"pits":[],"plane_locked":false,"plane_power":100,"round":1,"total":7},"signals":[],"step":0,"terrain":{"cell":0.05,"height":240,"rows":[[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[0,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[1,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]],[[2,480]]],"width":480},"time_left_ms":60000,"turn_id":1,"type":"turn","wind":0.5,"wind_next":null,"wind_prev":0.0,"you":0}
```

</details>

| Field | Meaning |
| --- | --- |
| `turn_id`, `step`, `you` | Activation number, accepted action count in that activation and acting seat. Monsters and forced passes advance the activation number too. |
| `time_left_ms` | Remaining budget in milliseconds, bounded by both the host turn timer and the bot budget. |
| `keyboard_seats` | Zero-based human seats, as in `hello`. An older host may omit the list. |
| `wind`, `wind_prev`, `wind_next` | Current and previous wind. Only `weather_eye` reveals the next activation's wind in this stage. Otherwise `wind_next` is null. |
| `order` | Predicted future activations as unit IDs, including ghosts. Spending or an interruption can change the prediction. |
| `actors` | All players in seat order. `actors[you]` is your unit. Check `hp`, `stamina`, `free_walk`, `items`, `plane_left`, `plane_wait`, `boosts` and `statuses` before acting. |
| `monsters` | Living, visible non-players. Check `role` (`monster`, `ally` or `object`), `team`, `passive`, `passable`, `weak`, `counters`, `statuses`, `next_move`, `next_value`, `next_count` and `shadows`. |
| `progress` | `hard`, `goal`, `done`, `total`, `fail`, `lost`, `limit`, `round`, `counts`, `plane_power`, `plane_locked` and `pits`. Totals can change on a spawn. |
| `boxes` | Center `x` and `y`, `kind` and `rotating`. Only rotating boxes are genuine pickups. |
| `terrain` | Cell size in world units and grid width, height and rows. Rows go top to bottom. Each row lists `[tile, length]` runs left to right. Codes are 0 air, 1 soil and 2 stone. |
| `last_shot`, `last_paths` | First path and all paths of the seat's most recent non-plane shot in this stage. Paths are arrays of `[x,y]` samples. Both fields start empty. |
| `ghost_left` | Remaining distance for ghost movement. |
| `signals`, `notes` | Latest messages by seat. Notes have `seat` and `text`. Signals have `seat`, `turn_id` and `kind`. An `attack` signal also carries `target`. |
| `events` | Filtered [events](events.md) accumulated since this seat's last turn request in the stage. No separate event message. Refresh from the snapshot, especially on retries and stage changes. |
| `error` | Null on success or the reason for rejection. Draft requests also carry this field. |

World coordinates increase right and up. Units stand at their lower edge's midpoint. Unit IDs are strings, distinct from numeric seats. Status or counter keys may disappear at zero. No seed or future pickup positions are sent.

A positive `cage` is remaining cage HP. A direct ice hit can interrupt `charging`. For the sapling, `statuses.heal_left` and `statuses.heal_limit` are shared by all healers this round. When `angle_lock` and `last_angle` are positive in the player's statuses, subtract one from `last_angle` and stay within `angle_lock` degrees of that angle. Planes are exempt. The current stamina already includes any tax applied at turn start. Dragon breath warnings use the exposed players' feet and can change after movement or terrain damage. See [stage mechanics](monsters.md) for the other encounters.

## Reply and listen

Reply once to each `turn` with `type` set to `do`. Echo `turn_id` and `step` exactly. The next request in the same activation increments `step` after an accepted action. Always wait for the host. A trap, a clock chime or a stage change can end an activation early.

| `action.kind` | Other fields | Effect |
| --- | --- | --- |
| `walk` | `dx`, a nonzero signed distance | Move as far as allowed. Budget for the requested distance even if blocked. |
| `turn` | None | Reverse facing for free. |
| `item` | `id` | Buy `double`, `fork`, `damage`, `ice` or `heal` for this activation. |
| `plane` | `facing`, `angle`, `power` | Fly, normally keeping the activation. Check the stage power limit and lock first. |
| `shoot` | `facing`, `angle`, `power` | Fire the volley and end the activation. |
| `float` | `x`, `y` | Move a ghost to an absolute point inside the map. |
| `skip` | None | End the activation, including a ghost's. |

Use `left` or `right` for facing and integers for angle and power. Only `float` and `skip` are available to ghosts. A trapped player cannot walk or fly. See [rules](rules.md) for costs and combinations.

Bot → host · `do`. A note is optional and limited to `rules.note_length` Unicode scalar values (default 40). To send a signal, include a `signal` object alongside `action`. Use `kind` set to `help`, `box` or `wait` without a target. For `attack` the `target` field is required. Use a string ID from the current stage's units, such as `actors[0].id`. The host checks ID membership without testing team or HP. A seat number or an unknown ID causes a `signal` error and the action is rejected.

```json
{"action":{"id":"double","kind":"item"},"note":"Hold position","signal":{"kind":"wait"},"step":0,"turn_id":1,"type":"do"}
```

Host → bot · `signal`. Read the broadcast without replying, even outside your turn. A note appears in later turn snapshots.

```json
{"kind":"wait","seat":0,"turn_id":1,"type":"signal"}
```

The next two replies came after separate `turn` requests for steps 1 and 2. They completed the same activation.

```json
{"action":{"id":"damage","kind":"item"},"step":1,"turn_id":1,"type":"do"}
```

```json
{"action":{"angle":53,"facing":"left","kind":"shoot","power":36},"step":2,"turn_id":1,"type":"do"}
```

## Stage and match results

Host → bot · `stage_end`. `won` is relative to the receiving side. Both duel seats receive false on a draw. An intermediate victory has a null `winner` and leads to the next `stage`.

```json
{"index":0,"type":"stage_end","winner":null,"won":true}
```

At the end of this run the last `stage_end` was followed by `match_end`. A winner of 0 means the party or duel seat 0, 1 means the monsters or duel seat 1, and 2 means a duel draw.

```json
{"index":2,"type":"stage_end","winner":0,"won":true}
```

```json
{"type":"match_end","winner":0}
```

## Retries and restarts

The default budget is five seconds per activation, or sixty seconds in a batch. Only time waiting for replies counts. All steps and retries in an activation share the budget. A draft choice has its own budget.

A wrong type, stale ID or wrong step yields `bad_response`. A correctly addressed reply whose action or index cannot be decoded yields `bad_action`. Other errors include `bad_choice`, `stamina`, `incompatible`, `aim`, `angle_lock`, `trapped`, `plane_locked`, `plane_power`, `plane_unavailable`, `ghost`, `float_range`, `signal` and `note_length`. Retry using the new request. A rejected action keeps the same step. Reaching `rules.errors` (default five rejected replies) skips the turn or selects option 0.

A decision timeout ends the activation or selects option 0. The host closes that process to discard late lines and starts a fresh handshake when needed. A process failure, including an invalid or late `ready`, forfeits the seat's remaining choices and actions for the stage. The host tries again next stage.
