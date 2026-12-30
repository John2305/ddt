//! Expedition decisions use only the public offer, party and current build.
use super::*;

pub(super) fn choose_message(msg: &Value) -> usize {
    if !msg["expedition"].is_object() {
        return 0;
    }
    let ids = list(&msg["options"])
        .iter()
        .map(|o| o["id"].as_str().unwrap_or_default().to_owned())
        .collect::<Vec<_>>();
    expedition_choice(&ids, &msg["expedition"])
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn number(value: &Value, key: &str) -> i64 {
    value[key].as_i64().unwrap_or(0)
}

fn upgraded(run: &Value, tool: &str) -> bool {
    list(&run["upgrades"]).iter().any(|v| v == tool)
}

fn perk_score(run: &Value, id: &str, hurt: bool) -> i64 {
    let Some(perk) = list(&run["perks"]).iter().find(|p| p["id"] == id) else {
        return 0;
    };
    if perk["identified"] == false && perk["form"].is_string() {
        // Unknown contents compete with a new branch but never outrank a ready major.
        return if list(&run["journal"]).len() < 2 {
            3
        } else {
            1
        };
    }
    let school = perk["school"].as_str().unwrap_or_default();
    // A third card unlocks a major. After that, build a second school.
    let mut score = match number(&run["school_counts"], school) {
        2 => 7,
        1 => 3,
        3.. => 1,
        _ => 0,
    };
    let effects = &perk["effects"];
    if hurt {
        if matches!(school, "heal" | "guard") || number(effects, "hp_pct") > 0 {
            score += 5;
        }
        if number(effects, "hp_pct") < 0 {
            score -= 6;
        }
    }
    let volley = number(&run["school_counts"], "volley") > 0
        || upgraded(run, "double")
        || upgraded(run, "fork");
    if volley && (number(effects, "hit") > 0 || number(effects, "mark") > 0) {
        score += 3;
    }
    if number(effects, "single_pct") > 0 {
        score += if volley { -2 } else { 2 };
    }
    score
}

pub(crate) fn expedition_choice(options: &[String], run: &Value) -> usize {
    let health = run["health"].as_f64().unwrap_or(1.);
    let hurt = health < 0.65;
    let next = run["position"].as_i64().unwrap_or(-1) + 1;
    let nodes = list(&run["route"][next as usize]);
    let counts = &run["school_counts"];
    let score = |id: &str| match run["choice"].as_str() {
        Some("route") => {
            let kind = nodes
                .iter()
                .find(|n| n["id"] == id)
                .and_then(|n| n["kind"].as_str());
            match kind {
                Some("rest") if hurt => 6,
                Some("elite") if !hurt && health >= 0.8 => 5,
                Some("rest") if list(&run["upgrades"]).is_empty() => 5,
                Some("event") if !hurt => 4,
                Some("rest") => 3,
                Some("battle") => 2,
                Some("event") => 1,
                _ => 0,
            }
        }
        Some("rest") => {
            let boss_next = nodes.iter().any(|n| n["kind"] == "boss");
            let recover = hurt || (boss_next && health < 0.85);
            i64::from(id == if recover { "recover" } else { "upgrade" })
        }
        Some("upgrade") => {
            number(&run["usage"], id).min(4)
                + match id {
                    "double" | "fork" => number(counts, "volley"),
                    "damage" => number(counts, "blast") + number(counts, "dig"),
                    "ice" => number(counts, "frost"),
                    "heal" => number(counts, "heal") + number(counts, "guard"),
                    "plane" => number(counts, "flight"),
                    _ => 0,
                }
        }
        Some("elite") => i64::from(
            id == if health > 0.88 && run["elite_curse"] != "volatile" {
                "gamble"
            } else {
                "plain"
            },
        ),
        Some("toll") => -perk_score(run, id, hurt),
        Some("card") if id == "redraw" => -1,
        Some("card" | "relic" | "event") => perk_score(run, id, hurt),
        Some("use") => i64::from(id == if hurt { "throw" } else { "drink" }),
        _ => 0,
    };
    // Break ties by the shuffled offer order, never by a fixed card ID.
    (0..options.len())
        .rev()
        .max_by_key(|&i| score(&options[i]))
        .unwrap_or(0)
}

pub(super) fn decide(t: &Turn, r: &Rules, run: &Value) -> Action {
    let me = &t.actors[t.you];
    let action = plan(t, r, run);
    // All dungeon policies (including their fallback planes) pass this gate.
    let blocked = match &action {
        Action::Walk { dx } => !mobile(me) || *dx == 0. || me.walk_cost(r, *dx) > me.stamina + 1e-7,
        Action::Plane { power, .. } => !mobile(me) || *power > plane_cap(t, r),
        _ => false,
    };
    if !blocked {
        return action;
    }
    let Some(target) = t
        .monsters
        .iter()
        .filter(|u| u.alive())
        .min_by(|a, b| a.rect().gap(me.feet()).total_cmp(&b.rect().gap(me.feet())))
    else {
        return Action::Skip;
    };
    let units = t
        .actors
        .iter()
        .chain(&t.monsters)
        .cloned()
        .collect::<Vec<_>>();
    tactics::Board {
        t,
        r,
        me,
        ground: &t.terrain,
        units: &units,
    }
    .hit(target, &[])
}

fn mobile(me: &Unit) -> bool {
    me.status("trapped") == 0 && me.status("bound") == 0
}

fn plane_cap(t: &Turn, r: &Rules) -> i32 {
    let me = &t.actors[t.you];
    if me.plane_left <= 0 || me.plane_wait != 0 || t.progress["plane_locked"] == true {
        return -1;
    }
    t.progress["plane_power"]
        .as_i64()
        .unwrap_or(i64::from(r.power[1])) as i32
}

fn plan(t: &Turn, r: &Rules, run: &Value) -> Action {
    if run["theme"] == "suits"
        && let Some(action) =
            crate::hand::decide(t, r, run).or_else(|| crate::table::aim(t, r, run))
    {
        return action;
    }
    let me = &t.actors[t.you];
    if run["can_flare"] == true
        && (run["cage"].is_object() && run["cage"]["lit"] != true
            || t.monsters.is_empty()
            || !list(&run["sounds"]).is_empty() && t.monsters.len() < 2
            || run.get("sounds").is_none())
    {
        // Cover opposite sides on adjacent seats and alternate for a solo party.
        let radius = run["light_radius"].as_f64().unwrap_or(0.);
        let width = t.terrain.span();
        if let Some(anchors) = run["cage"]["anchors"].as_array()
            && !anchors.is_empty()
        {
            let side = number(&run["cage"], "side") as f64;
            let points = anchors
                .iter()
                .filter_map(|p| Some([p[0].as_f64()?, p[1].as_f64()? + 1.]))
                .filter(|p| (p[0] - width * 0.5) * side >= 0.)
                .collect::<Vec<_>>();
            if !points.is_empty() {
                let goal = points[(t.you + number(&t.progress, "round") as usize) % points.len()];
                if let Some((facing, angle, power)) = candidates(r, me, t.wind, goal)
                    .into_iter()
                    .min_by_key(|(_, angle, _)| *angle)
                {
                    return Action::Flare {
                        facing,
                        angle,
                        power,
                    };
                }
            }
        }
        if t.you == 2 {
            return Action::Flare {
                facing: Facing::toward(width * 0.5 - me.x),
                angle: 74.clamp(r.angle[0], r.angle[1]),
                power: r.power[1],
            };
        }
        let scan_left = me.x > radius
            && (width - me.x <= radius || (number(&t.progress, "round") + t.you as i64) % 2 == 0);
        let x = if scan_left {
            me.width
        } else {
            width - me.width
        };
        let angle_goal = if number(&t.progress, "round") % 4 < 2 {
            10
        } else {
            30
        };
        let (facing, angle, power) = candidates(r, me, t.wind, [x, me.y + r.origin])
            .into_iter()
            .min_by_key(|(_, angle, _)| (*angle - angle_goal).abs())
            .unwrap_or((
                Facing::toward(x - me.x),
                angle_goal.clamp(r.angle[0], r.angle[1]),
                r.power[1],
            ));
        return Action::Flare {
            facing,
            angle,
            power,
        };
    }
    if let Some(carrier) = run["carrier"].as_str().filter(|id| !id.is_empty())
        && let Some(exit) = run["exit"].as_f64()
        && let Some(a) = escort(t, r, carrier, exit)
    {
        return a;
    }
    if let Some(action) = crate::breakout::escape(t, r, run) {
        return action;
    }
    if t.monsters.is_empty()
        && !run["cage"].is_object()
        && mobile(me)
        && let Some(goal) = search_point(t, run)
    {
        return scout(t, r, goal);
    }
    let action = decide_base(t, r);
    attack(t, r, run, action)
}

// A sound identifies a half of the map, not a direction from this player.
// Sample both lips and the floor of craters. Move towards the biggest gap in
// party coverage, splitting the scouts when both halves are noisy.
fn search_point(t: &Turn, run: &Value) -> Option<Point> {
    let sounds = list(&run["sounds"]);
    let left = sounds.iter().any(|s| s.as_i64() == Some(-1));
    let right = sounds.iter().any(|s| s.as_i64() == Some(1));
    let rank = t.actors[..t.you].iter().filter(|u| u.alive()).count();
    let side = match (left, right) {
        (false, false) => return None,
        (true, false) => -1.,
        (false, true) => 1.,
        (true, true) if (rank + number(&t.progress, "round") as usize / 3).is_multiple_of(2) => -1.,
        _ => 1.,
    };
    let half = t.terrain.span() * 0.5;
    let me = &t.actors[t.you];
    (0..24)
        .filter_map(|k| {
            let x = half + side * (k as f64 + 0.5) * (half - me.width * 0.5) / 24.;
            let y = t.terrain.surface(x, t.terrain.top(), me.width * 0.5)?;
            let p = [x, y];
            let gap = t
                .actors
                .iter()
                .filter(|u| u.alive())
                .map(|u| distance(p, u.feet()))
                .fold(f64::INFINITY, f64::min);
            Some((p, gap))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p)
}

fn scout(t: &Turn, r: &Rules, goal: Point) -> Action {
    let me = &t.actors[t.you];
    let dx = goal[0] - me.x;
    if t.step == 0 {
        let steps = dx
            .abs()
            .min(3.)
            .min(me.free_walk + me.stamina / r.move_cost);
        let mut walked = 0.;
        let mut y = me.y;
        while walked + r.cell <= steps + 1e-8 {
            let x = me.x + (walked + r.cell) * dx.signum();
            let Some(floor) = t.terrain.surface(x, t.terrain.top(), me.width) else {
                break;
            };
            if floor < y - me.height || floor > y + r.stairs as f64 * r.cell + 1e-7 {
                break;
            }
            walked += r.cell;
            y = floor;
        }
        if walked >= me.width.min(steps) && walked >= r.cell {
            return Action::Walk {
                dx: walked * dx.signum(),
            };
        }
        if let Some(flight) = fly_towards(t, r, &t.actors, goal) {
            return flight;
        }
        // Expedition climbers can scale sheer soil even above the stair limit.
        if dx.abs() >= r.cell
            && steps >= r.cell
            && goal[1] > me.y
            && t.terrain
                .surface(me.x + dx.signum() * r.cell, t.terrain.top(), me.width)
                .is_some_and(|h| h > me.y)
        {
            return Action::Walk {
                dx: steps * dx.signum(),
            };
        }
    }
    // A blocked flare may leave a trench in shadow. Probe with a real shot,
    // keeping both the intended and imperfect impact away from allies.
    let safe = |p: Point| {
        t.actors
            .iter()
            .filter(|u| u.alive())
            .all(|u| u.rect().gap(p) > r.crater * (1. + me.bonus(r, "crater")))
    };
    let [lo, hi] = me.angle_limits(r);
    let mut best = Action::Skip;
    let mut gap = f64::INFINITY;
    for (facing, angle, power) in candidates(r, me, t.wind, goal) {
        let angle = angle.clamp(lo, hi);
        let (p, hit) = predict(t, r, &t.terrain, &t.actors, facing, angle, power);
        if !matches!(hit, Hit::Tile) || !safe(p) || distance(p, goal) >= gap {
            continue;
        }
        let shot = Action::Shoot {
            facing,
            angle,
            power,
        };
        if let Action::Shoot {
            angle: a, power: v, ..
        } = aim_error(shot.clone(), t, r)
            && safe(predict(t, r, &t.terrain, &t.actors, facing, a, v).0)
        {
            best = shot;
            gap = distance(p, goal);
        }
    }
    best
}

fn escort(t: &Turn, r: &Rules, carrier: &str, exit: f64) -> Option<Action> {
    let me = &t.actors[t.you];
    let units = t
        .actors
        .iter()
        .chain(&t.monsters)
        .cloned()
        .collect::<Vec<_>>();
    let board = tactics::Board {
        t,
        r,
        me,
        ground: &t.terrain,
        units: &units,
    };
    if carrier != me.id {
        let friend = t.actors.iter().find(|u| u.id == carrier && u.alive())?;
        if me.count("heal") > 0
            || (friend.hp * 2 < friend.hp_max
                && me.items.is_empty()
                && me.stamina >= me.cost(r, "heal"))
        {
            return Some(board.hit(friend, &["heal"]));
        }
        if let Some(foe) = t
            .monsters
            .iter()
            .min_by(|a, b| (a.x - friend.x).abs().total_cmp(&(b.x - friend.x).abs()))
        {
            return Some(board.hit(foe, &["damage"]));
        }
        return Some(
            board
                .walk((friend.x - me.x - me.width).max(0.))
                .unwrap_or(Action::Skip),
        );
    }
    if me.x >= exit - 0.8 {
        return Some(Action::Skip);
    }
    let dx = exit - me.x;
    if t.step == 0 && mobile(me) {
        if dx > me.width * 2.
            && let Some(y) = t.terrain.surface(exit, t.terrain.top(), me.width * 0.5)
            && let Some(flight) = fly_towards(t, r, &units, [exit, y])
        {
            return Some(flight);
        }
        if let Some(action) = crate::breakout::carry(t, r, &units, dx) {
            return Some(action);
        }
    }
    // Moving does not end a turn. Clear an enemy blocking the next step
    // instead of trying the same blocked walk on every subsequent turn.
    Some(
        t.monsters
            .iter()
            .filter(|u| u.alive() && !u.passable && u.x >= me.x && u.x <= exit)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .map_or(Action::Skip, |u| board.hit(u, &[])),
    )
}

fn fly_towards(t: &Turn, r: &Rules, units: &[Unit], goal: Point) -> Option<Action> {
    let me = &t.actors[t.you];
    let cap = plane_cap(t, r);
    if cap < r.power[0] || !mobile(me) {
        return None;
    }
    let mut gap = (goal[0] - me.x).abs() - me.width;
    let mut best = None;
    for shot @ (facing, angle, power) in candidates(r, me, t.wind, goal) {
        if power > cap {
            continue;
        }
        let (p, hit) = predict_path(t, r, &t.terrain, units, shot, true);
        let remaining = (goal[0] - p[0]).abs();
        if matches!(hit, Hit::Tile)
            && remaining < gap
            && let Some(floor) = t.terrain.surface(p[0], p[1] + r.cell, me.width)
            && (floor - p[1]).abs() <= r.landing
            && t.terrain.free(me.at(p[0], floor))
            && !units
                .iter()
                .any(|u| u.id != me.id && u.alive() && me.at(p[0], floor).overlaps(u.rect()))
        {
            gap = remaining;
            best = Some(Action::Plane {
                facing,
                angle,
                power,
            });
            if remaining < me.width * 0.5 {
                break;
            }
        }
    }
    best
}

pub(super) fn attack(t: &Turn, r: &Rules, run: &Value, action: Action) -> Action {
    let me = &t.actors[t.you];
    let offensive = match &action {
        Action::Shoot { .. } => true,
        Action::Item { id } => matches!(id.as_str(), "double" | "fork" | "damage"),
        _ => false,
    };
    if !offensive || me.count("heal") + me.count("ice") > 0 || t.actors.iter().any(|u| u.cage > 0) {
        return action;
    }
    let effects = &run["effects"];
    let volley = number(&run["school_counts"], "volley") > 0
        || number(effects, "mark") > 0
        || number(effects, "hit") > 0
        || upgraded(run, "double")
        || upgraded(run, "fork");
    let single = number(effects, "single_pct") > 0;
    let shell = t
        .monsters
        .iter()
        .any(|u| u.alive() && u.status("plates") > 0);
    if shell || (volley && !single) {
        let tools = if me.count("double") <= me.count("fork") {
            ["double", "fork"]
        } else {
            ["fork", "double"]
        };
        for id in tools {
            if me.count(id) < 2 && me.stamina >= me.cost(r, id) {
                return Action::Item { id: id.into() };
            }
        }
    } else if (single || number(&run["school_counts"], "blast") > 0 || upgraded(run, "damage"))
        && me.count("damage") < r.power_limit
        && me.stamina >= me.cost(r, "damage")
    {
        return Action::Item {
            id: "damage".into(),
        };
    }
    if single && matches!(&action, Action::Item { id } if id == "double" || id == "fork") {
        // Ask the same targeting policy for its shot without a split-shell purchase.
        let mut single_shot = r.clone();
        for id in ["double", "fork"] {
            single_shot.items.insert(id.into(), f64::INFINITY);
        }
        return decide_base(t, &single_shot);
    }
    action
}

#[test]
fn route_uses_public_node_ids_and_current_health() {
    let mut msg = json!({"options":[{"id":"a"},{"id":"b"}]});
    assert_eq!(choose_message(&msg), 0);
    msg["expedition"] = json!({
        "position":0, "choice":"route", "health":1.,
        "route":[[],[{"id":"b","kind":"elite"},{"id":"a","kind":"battle"}]]
    });
    assert_eq!(choose_message(&msg), 1);
    msg["expedition"]["health"] = json!(0.35);
    assert_eq!(choose_message(&msg), 0);
    msg["expedition"]["route"][1] = json!([{"kind":"hidden"}]);
    assert_eq!(choose_message(&msg), 0);
}

#[test]
fn picks_follow_the_party_build_and_recovery_needs() {
    let mut run = json!({"choice":"card","school_counts":{"volley":2},
        "perks":[{"id":"a","school":"blast"},{"id":"b","school":"volley"}]});
    let pick = |run: &Value, ids: [&str; 2]| expedition_choice(&ids.map(String::from), run);
    assert_eq!(pick(&run, ["a", "b"]), 1);
    run["school_counts"] = json!({"blast":2});
    assert_eq!(pick(&run, ["a", "b"]), 0);
    run["choice"] = json!("upgrade");
    assert_eq!(pick(&run, ["double", "damage"]), 1);
    for (health, preferred) in [(1., 1), (0.3, 0)] {
        run["health"] = json!(health);
        run["choice"] = json!("rest");
        assert_eq!(pick(&run, ["recover", "upgrade"]), preferred);
        run["choice"] = json!("use");
        assert_eq!(pick(&run, ["throw", "drink"]), preferred);
    }
}

#[test]
fn flare_preserves_the_first_move_and_allies_cover_the_carrier() {
    let g = Game::new(Data::load("jungle").unwrap(), true, 2, 19);
    let mut t = sample::snapshot(&g, "");
    t.you = 0;
    t.wind = 0.;
    t.actors[0].x = t.terrain.span() * 0.5;
    t.actors[0].plane_left = 0;
    t.progress = json!({"round":1, "expedition":{"can_flare":true,"light_radius":1.}});
    assert!(matches!(
        crate::decide(&t, g.r()),
        Action::Flare {
            facing: Facing::Right,
            ..
        }
    ));
    t.progress["round"] = json!(2);
    assert!(matches!(
        crate::decide(&t, g.r()),
        Action::Flare {
            facing: Facing::Left,
            ..
        }
    ));
    t.progress["expedition"] = json!({"carrier":"p1","exit":t.actors[0].x + 2.});
    t.actors[1].hp = 1;
    assert!(matches!(crate::decide(&t, g.r()), Action::Item {id} if id == "heal"));
    t.progress["expedition"]["carrier"] = json!("p0");
    t.progress["expedition"]["flared"] = json!(true);
    t.step = 1;
    assert!(matches!(bot_action(t, g.r()), Action::Walk {dx} if dx > 0.));
}

#[test]
fn volley_stacks_both_tools_and_leaves_healing_alone() {
    let g = Game::new(Data::load("jungle").unwrap(), true, 2, 19);
    let mut t = sample::snapshot(&g, "");
    t.actors[t.you].stamina = 1000.;
    let run = json!({"effects":{"mark":1}});
    let shot = Action::Shoot {
        facing: Facing::Right,
        angle: 40,
        power: 45,
    };
    for tool in ["double", "fork", "double", "fork"] {
        assert!(matches!(attack(&t,g.r(),&run,shot.clone()),Action::Item{id} if id == tool));
        t.actors[t.you].items.push(tool.into());
    }
    assert!(matches!(
        attack(&t, g.r(), &run, shot.clone()),
        Action::Shoot { .. }
    ));
    t.actors[t.you].items.clear();
    let single = json!({"effects":{"single_pct":35}});
    assert!(matches!(attack(&t,g.r(),&single,shot.clone()),Action::Item{id} if id == "damage"));
    t.actors[t.you].items.push("heal".into());
    assert!(matches!(
        attack(&t, g.r(), &run, shot),
        Action::Shoot { .. }
    ));
}

#[cfg(test)]
fn scouting_turn() -> (Turn, Rules) {
    let g = Game::new(Data::load("jungle").unwrap(), true, 2, 19);
    let mut t = sample::snapshot(&g, "");
    t.you = 0;
    t.step = 0;
    t.wind = 0.;
    t.boxes.clear();
    t.monsters.clear();
    t.actors.truncate(1);
    t.actors[0].x = t.terrain.span() * 0.5;
    t.actors[0].y = 3.;
    t.actors[0].stamina = 100.;
    t.actors[0].plane_left = 1;
    t.actors[0].plane_wait = 0;
    let rows = (3. / t.terrain.cell).round() as usize;
    t.terrain.tiles.fill(0);
    t.terrain.tiles[..rows * t.terrain.width].fill(1);
    t.progress = json!({"round":15, "expedition":{"sounds":[-1]}});
    (t, g.r().clone())
}

#[test]
fn a_scout_searches_the_noisy_half_even_without_a_flare() {
    let (mut t, r) = scouting_turn();
    assert!(matches!(crate::decide(&t, &r), Action::Walk {dx} if dx < 0.));
    // Left of the map centre does not imply left of the listener.
    t.actors[0].x = 1.;
    assert!(matches!(crate::decide(&t, &r), Action::Walk {dx} if dx > 0.));
    t.progress["expedition"]["sounds"] = json!([1]);
    t.actors[0].x = t.terrain.span() * 0.5;
    assert!(matches!(crate::decide(&t, &r), Action::Walk {dx} if dx > 0.));
    t.actors[0].stamina = 0.;
    t.actors[0].free_walk = 0.;
    t.progress["plane_locked"] = json!(true);
    assert!(matches!(crate::decide(&t, &r), Action::Shoot { .. }));
}

#[test]
fn blocked_fallback_planes_turn_into_legal_shots() {
    let (mut t, r) = scouting_turn();
    let mut bat = t.actors[0].clone();
    bat.team += 1;
    bat.kind = "bat".into();
    bat.id = "enemy".into();
    bat.x += 3.;
    t.monsters.push(bat);
    assert!(matches!(crate::decide(&t, &r), Action::Plane { .. }));
    for key in ["bound", "trapped"] {
        t.actors[0].statuses.clear();
        t.actors[0].statuses.insert(key.into(), 1);
        assert!(matches!(crate::decide(&t, &r), Action::Shoot { .. }));
    }
}

#[test]
fn carrier_fires_after_a_walk_stops_at_an_enemy() {
    let (mut t, r) = scouting_turn();
    t.step = 1;
    let me = &t.actors[0];
    let mut foe = me.clone();
    foe.team += 1;
    foe.id = "enemy".into();
    foe.x += me.width + r.cell;
    foe.passable = false;
    t.monsters.push(foe);
    t.progress["expedition"] = json!({"carrier": me.id, "exit": me.x + 4.});
    assert!(matches!(crate::decide(&t, &r), Action::Shoot { .. }));
}
