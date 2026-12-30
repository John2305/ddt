use super::*;
use std::collections::BTreeSet;

include!(concat!(env!("OUT_DIR"), "/mechanic_names.rs"));

type Check = Result<(), String>;

macro_rules! ensure {
    ($ok:expr, $($message:tt)+) => {
        if !($ok) {
            return Err(format!($($message)+));
        }
    };
}

// Keep the same field names in diagnostics as in the source data.
macro_rules! numbers {
    ($object:ident, $op:tt, $($key:ident),+ $(,)?) => {
        $(
            let v = $object.$key as f64;
            ensure!(v.is_finite() && v $op 0.,
                "{}: expected a finite number {} 0", stringify!($key), stringify!($op));
        )+
    };
}

pub(super) fn check(data: &Data, root: &Path, dungeon: &Path) -> Check {
    let file = root.join("rules.toml");
    rules(&data.r).map_err(|e| format!("{}: {e}", file.display()))?;
    for (kind, monster) in &data.monsters {
        let file = root.join("monsters").join(format!("{kind}.toml"));
        check_monster(data, monster).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    stage(data, &data.r.duel, true).map_err(|e| format!("{}: duel.{e}", file.display()))?;
    data.validate_hard_moves()
        .map_err(|e| format!("{}: {e}", dungeon.display()))?;
    let stages = &data.dungeon.stages;
    ensure!(
        !stages.is_empty(),
        "{}: stages: no stages",
        dungeon.display()
    );
    let mut names = BTreeSet::new();
    for (i, map) in stages.iter().enumerate() {
        ensure!(
            names.insert(&map.name),
            "{}: stages[{i}].name: duplicate {:?}",
            dungeon.display(),
            map.name
        );
        stage(data, map, false).map_err(|e| format!("{}: stages[{i}].{e}", dungeon.display()))?;
    }
    Ok(())
}

fn rules(r: &Rules) -> Check {
    numbers!(r, >, cell, width, height, hard_hp, hard_damage, radius, velocity, gravity, blast, hp, walk, speed,
        delay, queue, stamina, move_cost, min_item_cost, angle_rate, charge_time,
        plane_interval, options, box_period, box_size, ready_ms, think_ms, batch_ms,
        errors, view_width);
    numbers!(r, >=, origin, drag, wind_factor, wind_limit, wind_change, crater, full_range,
        damage, stairs, climb_cells, double_delay, double_scale, fork_angle, fork_scale,
        power_bonus, heal, plane_limit, landing, preview, ghost_range, bot_pickup, impact_pause,
        bot_lob_range, bot_pause);
    ensure!(
        (0..=90).contains(&r.bot_lob_angle),
        "bot_lob_angle: expected 0..90"
    );
    ensure!(
        (0..=90).contains(&r.bot_angle_error),
        "bot_angle_error: expected 0..90"
    );
    ensure!(
        (0..=100).contains(&r.bot_power_error),
        "bot_power_error: expected 0..100"
    );
    ensure!(r.angle[0] <= r.angle[1], "angle: reversed limits");
    ensure!(
        r.power[0] > 0 && r.power[0] <= r.power[1],
        "power: invalid limits"
    );
    ensure!(
        (r.angle[0]..=r.angle[1]).contains(&r.initial_angle),
        "initial_angle: outside angle limits"
    );
    ensure!(
        r.full_range < r.blast,
        "full_range: must be less than blast"
    );
    ensure!(
        r.turn_seconds.contains(&r.default_seconds),
        "default_seconds: missing from turn_seconds"
    );
    ensure!(
        (0.0..1.0).contains(&r.early),
        "early: expected 0 <= early < 1"
    );
    for (key, value) in [
        ("edge", r.edge),
        ("recovery", r.recovery),
        ("revive", r.revive),
        ("bot_heal_ratio", r.bot_heal_ratio),
    ] {
        ensure!((0.0..=1.0).contains(&value), "{key}: expected 0..1");
    }
    for (i, value) in r.hp_scale.iter().enumerate() {
        ensure!(
            value.is_finite() && *value > 0.,
            "hp_scale[{i}]: expected a positive number"
        );
    }
    const ITEMS: &[&str] = &["double", "fork", "damage", "ice", "heal"];
    const BOXES: &[&str] = &["heal", "plane", "damage", "stamina", "shield"];
    for (table, values, keys) in [("items", &r.items, ITEMS), ("boxes", &r.boxes, BOXES)] {
        for (key, v) in values {
            ensure!(keys.contains(&key.as_str()), "{table}.{key}: unknown key");
            ensure!(
                v.is_finite() && *v >= 0.,
                "{table}.{key}: expected a nonnegative number"
            );
        }
        for &key in keys {
            ensure!(values.contains_key(key), "{table}.{key}: missing key");
        }
    }
    ensure!(r.boosts.len() >= r.options, "options: not enough boosts");
    for (id, params) in &r.boosts {
        ensure!(
            !id.trim().is_empty() && !params.is_empty(),
            "boosts.{id}: empty name or effect"
        );
        for (key, v) in params {
            let cost = key
                .strip_suffix("_cost")
                .is_some_and(|item| ITEMS.contains(&item));
            let bonus = matches!(
                key.as_str(),
                "crater"
                    | "damage"
                    | "stamina"
                    | "speed"
                    | "planes"
                    | "interval"
                    | "healing"
                    | "preview"
                    | "wind"
                    | "start_shield"
                    | "first_damage"
                    | "box_period"
                    | "bounce"
                    | "skip_heal"
                    | "free_walk"
                    | "pit_guard"
                    | "kill_early"
                    | "drill"
                    | "hit_late"
                    | "heal_shield"
                    | "landing_range"
                    | "landing_push"
                    | "landing_damage"
                    | "hold_hp"
                    | "forecast"
            );
            ensure!(cost || bonus, "boosts.{id}.{key}: unknown effect");
            ensure!(v.is_finite(), "boosts.{id}.{key}: expected a finite number");
            match key.as_str() {
                "box_period" | "hold_hp" => {
                    ensure!(
                        *v >= 1. && v.fract() == 0.,
                        "boosts.{id}.{key}: expected a positive integer"
                    );
                }
                "pit_guard" | "kill_early" => {
                    ensure!(
                        (0.0..1.0).contains(v),
                        "boosts.{id}.{key}: expected a fraction below one"
                    );
                }
                "start_shield" | "first_damage" | "bounce" | "skip_heal" | "free_walk"
                | "drill" | "hit_late" | "heal_shield" | "landing_range" | "landing_push"
                | "landing_damage" | "forecast" => {
                    ensure!(*v >= 0., "boosts.{id}.{key}: expected a nonnegative number");
                }
                _ => (),
            }
        }
    }
    Ok(())
}

fn check_monster(data: &Data, monster: &Monster) -> Check {
    numbers!(monster, >, hp, speed, width, height);
    ensure!(
        monster
            .initial_hp
            .is_none_or(|hp| hp > 0 && hp <= monster.hp),
        "initial_hp: expected 1..hp"
    );
    ensure!(!monster.model.trim().is_empty(), "model: missing name");
    for (i, v) in monster.weak.iter().enumerate() {
        ensure!(
            v.is_finite() && *v >= 0.,
            "weak[{i}]: expected a nonnegative number"
        );
    }
    let mut ids = BTreeSet::new();
    let mut unconditional = false;
    ensure!(
        matches!(monster.role.as_str(), "ally" | "monster" | "object"),
        "role: unknown unit role"
    );
    ensure!(
        monster.hover.is_finite() && monster.hover >= 0.,
        "hover: expected nonnegative height"
    );
    for (i, m) in monster.moves.iter().enumerate() {
        ensure!(!m.id.trim().is_empty(), "moves[{i}].id: missing name");
        ensure!(
            ids.insert(m.id.as_str()),
            "moves[{i}].id: duplicate {:?}",
            m.id
        );
        unconditional |= !m.conditional();
    }
    for (key, list) in [("moves", &monster.moves), ("traits", &monster.traits)] {
        for (i, m) in list.iter().enumerate() {
            mechanic(data, m, &ids).map_err(|e| format!("{key}[{i}].{e}"))?;
        }
    }
    ensure!(
        monster.passive || unconditional,
        "moves: at least one unconditional move is required"
    );
    Ok(())
}

fn mechanic(data: &Data, m: &Move, ids: &BTreeSet<&str>) -> Check {
    ensure!(
        MECHANICS.contains(&m.effect.as_str()),
        "effect: unknown mechanic {:?}",
        m.effect
    );
    numbers!(m, >=, near, damage, range, distance, error, radius, hp, scale, speed);
    ensure!((0.0..=1.0).contains(&m.below), "below: expected 0..1");
    ensure!(m.min_players <= 3, "min_players: expected at most 3");
    ensure!(
        m.previous.is_empty() || ids.contains(m.previous.as_str()),
        "previous: unknown move"
    );
    if m.min_players > 0 || !m.fallback.is_empty() {
        ensure!(
            m.fallback != m.id && ids.contains(m.fallback.as_str()),
            "fallback: expected a different move ID, got {:?}",
            m.fallback
        );
    }
    if m.effect == "summon" || !m.kind.is_empty() {
        ensure!(
            data.monsters.contains_key(&m.kind),
            "kind: unknown monster {:?}",
            m.kind
        );
    }
    // Custom effects may use any fields in params. Check required operands of built-ins.
    match m.effect.as_str() {
        "harbor" => match m.id.as_str() {
            "pan" | "downbeat" | "mist_breath" | "tail_wave" => {
                numbers!(m, >, damage);
            }
            "bell" => {
                numbers!(m, >, damage, scale);
            }
            "lamp" => {
                numbers!(m, >, radius);
            }
            "score" | "shell_guard" | "fog" => {
                ensure!(m.scale > 0. && m.scale < 1., "scale: expected a fraction");
                ensure!(
                    m.id != "fog" || (1..=100).contains(&m.count),
                    "count: expected a percent"
                );
            }
            _ => return Err(format!("id: unknown harbor action {:?}", m.id)),
        },
        "kiln" if m.id == "stoke" => {
            let bound = |key: &str| {
                m.params
                    .get(key)
                    .and_then(|v| v.as_i64())
                    .ok_or_else(|| format!("params.{key}: expected integer power"))
            };
            let soft = bound("soft_max")?;
            let hard = bound("hard_min")?;
            let [lo, hi] = data.r.power;
            ensure!(
                i64::from(lo) <= soft && soft < hard && hard <= i64::from(hi),
                "params: expected {lo} <= soft_max < hard_min <= {hi}"
            );
            numbers!(m, >, scale);
        }
        "kiln" if m.id == "glaze" => {
            numbers!(m, >, count,scale);
        }
        "kiln" if m.id == "wick" => {
            numbers!(m, >, scale);
        }
        "kiln" if m.id == "kiln_draft" => {
            numbers!(m, >, damage);
        }
        "kiln" if m.id != "jar" => {
            return Err(format!("id: unknown kiln action {:?}", m.id));
        }
        "crown" if !m.id.is_empty() => {
            numbers!(m, >, count,damage,radius,distance,duration);
        }
        "roller" if m.id == "roll" => {
            numbers!(m, >, distance,damage,speed,range,radius,duration,scale);
        }
        "roller" if m.id == "struggle" => {
            numbers!(m, >, speed);
        }
        "dial" if m.id.is_empty() => {
            numbers!(m, >, count,scale);
        }
        "dial" if m.id == "pendulum" => {
            numbers!(m, >, speed,damage,radius);
        }
        "dial" if m.id == "gears" => {
            numbers!(m, >, count,damage,radius);
        }
        "heart" if m.id == "barrage" => {
            numbers!(m, >, count,damage,radius,speed,duration);
        }
        "heart" if m.id.is_empty() => {
            numbers!(m, >, hp,damage,duration);
        }
        "split" if m.id == "split" => {
            ensure!(
                data.monsters.contains_key(&m.kind),
                "kind: missing child monster"
            );
            ensure!(m.count == 2, "count: split requires two offspring");
        }
        "approach" => {
            numbers!(m, >, distance, damage);
        }
        "throw" | "charge" => {
            numbers!(m, >, damage);
        }
        "quake" => {
            numbers!(m, >, damage, radius);
        }
        "cage" => {
            numbers!(m, >, damage, hp);
        }
        "haste" => {
            numbers!(m, >, below, speed);
        }
        "fatigue" => {
            numbers!(m, >, duration, scale);
        }
        "summon" => {
            numbers!(m, >, count);
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn stage(data: &Data, map: &Stage, duel: bool) -> Check {
    ensure!(
        map.surface.is_empty() || !map.surface.trim().is_empty(),
        "surface: blank material"
    );
    for (n, shape) in map.shapes.iter().enumerate() {
        shape.validate().map_err(|e| format!("shapes[{n}]: {e}"))?
    }
    ensure!(
        map.params.values().all(|v| v.is_finite()),
        "params: non-finite value"
    );
    if let Some(power) = map.params.get("plane_max") {
        ensure!(
            power.fract() == 0.
                && (data.r.power[0] as f64..=data.r.power[1] as f64).contains(power),
            "params.plane_max: expected a legal integer power"
        );
    }
    let [w, h] = map.size;
    for (i, wave) in map.waves.iter().enumerate() {
        ensure!(
            data.monsters.contains_key(&wave.kind),
            "waves[{i}].kind: unknown monster"
        );
        ensure!(
            wave.start >= 2 && wave.every > 0,
            "waves[{i}].start/every: start after round one and repeat at positive intervals"
        );
        ensure!(
            wave.repeats
                .iter()
                .all(|n| *n >= 0 || (*n == -1 && !matches!(map.clear.as_str(), "all" | "empty"))),
            "waves[{i}].repeats: negative counts only support endless waves (-1) on objective stages"
        );
        ensure!(
            !wave.x.is_empty() && wave.x.iter().all(|x| (0.0..=w).contains(x)),
            "waves[{i}].x: expected spawn positions on the map"
        );
    }
    let [cols, rows] = map.size.map(|n| (n / data.r.cell).round());
    ensure!(
        cols >= 1. && rows >= 1. && cols * rows <= 16_777_216.,
        "size: expected a nonempty map of at most 16777216 cells (check rules.toml cell)"
    );
    ensure!(
        (0.0..=h).contains(&map.ground),
        "ground: outside map height"
    );
    for (i, &[x, y, width, height, tile]) in map.blocks.iter().enumerate() {
        ensure!(
            x.is_finite()
                && y.is_finite()
                && width.is_finite()
                && width > 0.
                && height.is_finite()
                && height > 0.,
            "blocks[{i}]: invalid rectangle"
        );
        ensure!(
            [0., 1., 2.].contains(&tile),
            "blocks[{i}][4]: unknown tile {tile}"
        );
    }
    let seats = if duel { 2 } else { 3 };
    ensure!(
        map.players.len() >= seats,
        "players: need {seats} start positions"
    );
    let half = data.r.width / 2.;
    for (i, &x) in map.players.iter().enumerate() {
        ensure!(
            (half..=w - half).contains(&x),
            "players[{i}]: outside map width"
        );
    }
    if duel {
        ensure!(map.spawns.is_empty(), "spawns: not supported in a duel");
        ensure!(
            map.solo_spawns.is_empty(),
            "solo_spawns: not supported in a duel"
        );
        ensure!(
            map.duo_spawns.is_empty(),
            "duo_spawns: not supported in a duel"
        );
        ensure!(map.waves.is_empty(), "waves: not supported in a duel");
        ensure!(map.clear.is_empty(), "clear: not supported in a duel");
        ensure!(map.fail.is_empty(), "fail: not supported in a duel");
        return Ok(());
    }
    ensure!(!map.name.trim().is_empty(), "name: missing stage name");
    ensure!(
        matches!(map.fail.as_str(), "party_down" | "broken" | "lives"),
        "fail: unknown condition {:?}",
        map.fail
    );
    ensure!(
        map.fail == "party_down" || map.limit > 0,
        "limit: positive number required"
    );
    for field in ["solo_limit", "duo_limit"] {
        if let Some(value) = map.params.get(field) {
            ensure!(
                map.fail == "lives" && value.is_finite() && *value >= 1. && value.fract() == 0.,
                "params.{field}: expected a positive life count on a lives stage"
            );
        }
    }
    ensure!(
        !matches!(map.clear.as_str(), "ram" | "reach") || map.required > 0,
        "required: positive number required"
    );
    ensure!(
        !matches!(map.clear.as_str(), "full" | "together") || !map.targets.is_empty(),
        "targets: required"
    );
    ensure!(!map.spawns.is_empty(), "spawns: no monsters");
    for (key, list) in [
        ("spawns", &map.spawns),
        ("solo_spawns", &map.solo_spawns),
        ("duo_spawns", &map.duo_spawns),
    ] {
        if list.is_empty() {
            continue;
        }
        let mut ids = BTreeSet::new();
        for (i, spawn) in list.iter().enumerate() {
            let Some(monster) = data.monsters.get(&spawn.kind) else {
                return Err(format!("{key}[{i}].kind: unknown monster {:?}", spawn.kind));
            };
            ensure!(
                monster.width <= cols * data.r.cell && (0.0..=w).contains(&spawn.x),
                "{key}[{i}].x: monster does not fit on the map"
            );
            let id = if spawn.id.is_empty() {
                format!("m{i}")
            } else {
                spawn.id.clone()
            };
            ensure!(
                !id.trim().is_empty() && !matches!(id.as_str(), "p0" | "p1" | "p2" | "all"),
                "{key}[{i}].id: reserved or empty ID {id:?}"
            );
            ensure!(ids.insert(id.clone()), "{key}[{i}].id: duplicate {id:?}");
        }
        ensure!(
            matches!(
                map.clear.as_str(),
                "all" | "empty" | "together" | "full" | "ram" | "reach"
            ) || ids.contains(&map.clear),
            "clear: unknown target {:?} in {key}",
            map.clear
        );
        ensure!(
            map.targets.iter().all(|id| ids.contains(id)),
            "targets: unknown unit in {key}"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Data {
        let root = folder();
        let mut data = Data::load_from(root, "jungle").unwrap();
        let mut monster = data.monsters["crawler"].clone();
        monster.traits.clear();
        monster.moves = vec![Move {
            id: "stone".into(),
            effect: "throw".into(),
            damage: 100.,
            ..Default::default()
        }];
        data.monsters.insert("probe".into(), monster);
        let s = &mut data.dungeon.stages[0];
        s.spawns = vec![Spawn {
            kind: "probe".into(),
            x: 4.,
            id: "target".into(),
        }];
        s.solo_spawns.clear();
        s.duo_spawns.clear();
        s.waves.clear();
        s.clear = "target".into();
        check(&data, root, Path::new("probe_map.toml")).unwrap();
        data
    }

    fn rejected(data: &Data, file: &str, field: &str) {
        let error = check(data, folder(), Path::new("probe_map.toml")).unwrap_err();
        assert!(error.contains(file) && error.contains(field), "{error}");
    }

    #[test]
    fn unknown_fields_are_not_discarded() {
        let file = Path::new("test.toml");
        for (field, error) in [
            ("damge", parse::<Move>(file, "damge = 10").unwrap_err()),
            (
                "plaeyrs",
                parse::<Stage>(file, "plaeyrs = [1,2,3]").unwrap_err(),
            ),
            ("knd", parse::<Spawn>(file, "knd = 'probe'").unwrap_err()),
            (
                "wind_chang",
                parse::<Rules>(file, "wind_chang = 1").unwrap_err(),
            ),
            ("stgaes", parse::<Dungeon>(file, "stgaes = []").unwrap_err()),
            ("moevs", parse::<Monster>(file, "moevs = []").unwrap_err()),
        ] {
            assert!(
                error.contains("test.toml")
                    && error.contains(field)
                    && error.contains("unknown field"),
                "{error}"
            );
        }
    }

    #[test]
    fn reject_unknown_effects_missing_operands_and_unusable_moves() {
        let mut data = fixture();
        fn edit(d: &mut Data) -> &mut Monster {
            d.monsters.get_mut("probe").unwrap()
        }
        edit(&mut data).moves[0].effect = "thrw".into();
        rejected(&data, "probe.toml", "moves[0].effect");
        edit(&mut data).moves[0].effect = "throw".into();
        edit(&mut data).moves[0].damage = 0.;
        rejected(&data, "probe.toml", "moves[0].damage");
        edit(&mut data).moves[0].damage = 120.;
        edit(&mut data).moves[0].every = 3;
        rejected(&data, "probe.toml", "unconditional");
        edit(&mut data).moves[0].every = 0;
        edit(&mut data).moves[0].min_players = 2;
        rejected(&data, "probe.toml", "moves[0].fallback");
        edit(&mut data).moves[0].fallback = "stne".into();
        rejected(&data, "probe.toml", "moves[0].fallback");
        edit(&mut data).moves[0].min_players = 0;
        edit(&mut data).moves[0].fallback.clear();
        edit(&mut data).traits.push(Move {
            effect: "summon".into(),
            kind: "absent".into(),
            count: 1,
            ..Default::default()
        });
        rejected(&data, "probe.toml", "traits[0].kind");
    }

    #[test]
    fn tower_data_cannot_schedule_an_endless_swing_or_spawn_a_missing_child() {
        let mut d = fixture();
        for (effect, id, field) in [
            ("dial", "pendulum", "speed"),
            ("split", "split", "kind"),
            ("heart", "barrage", "count"),
        ] {
            d.monsters.get_mut("probe").unwrap().moves[0] = Move {
                effect: effect.into(),
                id: id.into(),
                ..Default::default()
            };
            rejected(&d, "probe.toml", &format!("moves[0].{field}"))
        }
    }
    #[test]
    fn invalid_power_bands_and_unknown_kiln_actions_fail_on_load() {
        let mut data = Data::load("kiln").unwrap();
        for value in [
            serde_json::json!(60),
            serde_json::json!(-1),
            serde_json::json!(500),
            serde_json::json!(73.5),
        ] {
            let m = &mut data.monsters.get_mut("kiln_maw").unwrap().traits[0];
            m.params.insert("hard_min".to_string(), value);
            rejected(&data, "kiln_maw.toml", "hard_min");
        }
        let m = &mut data.monsters.get_mut("kiln_maw").unwrap().traits[0];
        m.id = "stkoe".to_owned();
        rejected(&data, "kiln_maw.toml", "unknown kiln action");
    }

    #[test]
    fn reject_unknown_spawns_short_rosters_and_invalid_objectives() {
        let mut data = fixture();
        data.dungeon.stages[0].clear = "targt".into();
        rejected(&data, "probe_map.toml", "stages[0].clear");
        data.dungeon.stages[0].clear = "target".into();
        data.dungeon.stages[0].fail = "part_down".into();
        rejected(&data, "probe_map.toml", "stages[0].fail");
        let s = &mut data.dungeon.stages[0];
        s.fail = "party_down".into();
        s.solo_spawns = s.spawns.clone();
        s.solo_spawns[0].kind = "absent".into();
        rejected(&data, "probe_map.toml", "stages[0].solo_spawns[0].kind");
        let s = &mut data.dungeon.stages[0];
        s.solo_spawns.clear();
        s.spawns[0].kind = "absent".into();
        rejected(&data, "probe_map.toml", "stages[0].spawns[0].kind");
        data.dungeon.stages[0].players.truncate(2);
        rejected(&data, "probe_map.toml", "stages[0].players");
        data.r.duel.players.truncate(1);
        rejected(&data, "rules.toml", "duel.players");
    }

    #[test]
    fn reject_invalid_rules_before_play() {
        let data = fixture();
        let test = |field: &str, change: fn(&mut Rules)| {
            let mut bad = data.clone();
            change(&mut bad.r);
            rejected(&bad, "rules.toml", field);
        };
        test("cell", |r| r.cell = f64::NAN);
        test("min_item_cost", |r| r.min_item_cost = 0.);
        test("climb_cells", |r| r.climb_cells = -1);
        test("bot_angle_error", |r| r.bot_angle_error = -1);
        test("bot_power_error", |r| r.bot_power_error = -1);
        test("items.ice", |r| {
            r.items.remove("ice");
        });
        test("boxes.sheild", |r| {
            r.boxes.insert("sheild".into(), 10.);
        });
        test("boosts.extra.damge", |r| {
            r.boosts
                .insert("extra".into(), Values::from([("damge".into(), 1.)]));
        });
    }
}
