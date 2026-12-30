mod breakout;
mod expedition;
mod hand;
mod harbor;
mod letters;
mod orchard;
mod sample;
mod table;
mod tactics;
mod temple;
mod tower;

mod kiln;

use ddt_core::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, BufRead};

#[derive(Deserialize)]
struct Turn {
    #[serde(skip)]
    ignore: String,
    #[serde(default)]
    progress: Value,
    you: usize,
    turn_id: u64,
    step: u32,
    wind: f64,
    #[serde(default)]
    order: Vec<String>,
    actors: Vec<Unit>,
    monsters: Vec<Unit>,
    boxes: Vec<Pickup>,
    #[serde(deserialize_with = "read_ground")]
    terrain: Ground,
    ghost_left: f64,
    error: Option<String>,
}
fn read_ground<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Ground, D::Error> {
    Terrain::deserialize(d).map(|t| t.decode())
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|s| s == "--duel-sample") {
        return sample::duels(&args[1..]);
    }
    if args.first().is_some_and(|s| s == "--sample") {
        return sample::run(&args[1..]);
    }
    let ignore = args
        .windows(2)
        .find(|w| w[0] == "--ignore")
        .map(|w| w[1].clone())
        .unwrap_or_default();
    let mut rules = Rules::default();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match msg["type"].as_str() {
            Some("hello") => {
                rules = serde_json::from_value(msg["rules"].clone()).unwrap();
                println!("{}", json!({"type":"ready","name":"Basic","version":"0.1"}))
            }
            Some("stage") if msg["rules"].is_object() => {
                if let Ok(next) = serde_json::from_value(msg["rules"].clone()) {
                    rules = next;
                }
            }
            Some("choose") => {
                let index = expedition::choose_message(&msg);
                println!("{}", json!({"type":"choose","index":index}))
            }
            Some("turn") => {
                let mut turn: Turn = serde_json::from_value(msg.clone()).unwrap();
                turn.ignore = ignore.clone();
                let step = turn.step;
                let action = bot_action(turn, &rules);
                println!(
                    "{}",
                    json!({"type":"do","turn_id":msg["turn_id"],"step":step,"action":action})
                )
            }
            Some("match_end") => break,
            _ => (),
        }
    }
}

// The public turn and wind give reproducible variation without the match seed.
fn aim_error(mut action: Action, t: &Turn, r: &Rules) -> Action {
    let mut v = t.turn_id.wrapping_mul(0x9e3779b97f4a7c15)
        ^ ((t.wind * 10.).round() as i64 as u64).rotate_left(23)
        ^ (t.you as u64);
    let mut jitter = |error: i32| {
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((v ^ (v >> 31)) % (error as u64 * 2 + 1)) as i32 - error
    };
    if let Action::Shoot { angle, power, .. } = &mut action {
        let [lo, hi] = t.actors[t.you].angle_limits(r);
        *angle = (*angle + jitter(r.bot_angle_error)).clamp(lo, hi);
        *power = (*power + jitter(r.bot_power_error)).clamp(r.power[0], r.power[1]);
    }
    action
}

fn bot_action(mut t: Turn, r: &Rules) -> Action {
    // A flare does not use the opening move in the dungeon policies.
    if t.progress["expedition"]["flared"] == true {
        t.step = t.step.saturating_sub(1);
    }
    aim_error(decide(&t, r), &t, r)
}

fn decide(t: &Turn, r: &Rules) -> Action {
    if t.error.is_none() && t.actors[t.you].alive() && t.progress["expedition"].is_object() {
        return expedition::decide(t, r, &t.progress["expedition"]);
    }
    decide_base(t, r)
}

fn decide_base(t: &Turn, r: &Rules) -> Action {
    let me = &t.actors[t.you];
    if t.error.is_some() {
        return Action::Skip;
    }
    let closest = t.boxes.iter().filter(|b| b.rotating).min_by(|a, b| {
        let d = |v: &Pickup| distance(me.feet(), [v.x, v.y]);
        d(a).total_cmp(&d(b))
    });
    if !me.alive() {
        if t.step == 0
            && let Some(b) = closest
        {
            let p = [b.x, b.y];
            let [x, y] = lerp(
                me.feet(),
                p,
                (t.ghost_left / distance(me.feet(), p)).min(1.),
            );
            return Action::Float { x, y };
        }
        return Action::Skip;
    }
    let ground = &t.terrain;
    let units = t
        .actors
        .iter()
        .chain(&t.monsters)
        .cloned()
        .collect::<Vec<_>>();
    let board = tactics::Board {
        t,
        r,
        ground,
        units: &units,
        me,
    };
    if let Some(a) = harbor::decide(&board) {
        return a;
    }
    if let Some(a) = kiln::decide(&board) {
        return a;
    }
    if let Some(a) = orchard::decide(&board) {
        return a;
    }
    if let Some(a) = tower::decide(&board) {
        return a;
    }
    if let Some(a) = letters::decide(&board) {
        return a;
    }
    if let Some(a) = temple::decide(&board) {
        return a;
    }
    let friends = || {
        units
            .iter()
            .filter(|u| u.team == me.team && u.alive() && u.id != me.id)
    };
    let nearest = |a: &&Unit, b: &&Unit| {
        distance(me.feet(), a.feet()).total_cmp(&distance(me.feet(), b.feet()))
    };
    let foe = units
        .iter()
        .filter(|u| u.alive() && u.team != me.team)
        .min_by(nearest);
    let Some(foe) = foe else { return Action::Skip };
    let (target, item) =
        if let Some(boss) = t.monsters.iter().find(|u| u.charging && t.ignore != "ice") {
            (boss, "ice")
        } else if let Some(caged) = friends().find(|a| a.cage > 0 && t.ignore != "rescue") {
            (caged, "damage")
        } else if let Some(ally) = friends().find(|a| {
            (a.hp as f64) < a.hp_max as f64 * r.bot_heal_ratio
                && me.hp > a.hp
                && me.plane_wait == 0
                && t.you == 0
                && foe.kind != "captain"
                && t.progress["round"].as_u64().unwrap_or(1) % 3 == 0
        }) {
            (ally, "heal")
        } else {
            (foe, "damage")
        };

    if t.step == 0 && item == "damage" && target.cage == 0 {
        // Move off an unsupported lip rather than stepping toward a drop.
        for d in [-1., 1.] {
            let footing = |dir: f64| ground.surface(me.x + dir * me.width, me.y, me.width * 0.5);
            if footing(d).is_none_or(|y| me.y - y > r.crater)
                && footing(-d).is_some_and(|y| me.y - y < r.cell)
                && me.walk_cost(r, me.width) <= me.stamina
            {
                return Action::Walk { dx: -d * me.width };
            }
        }
        if let Some(b) = closest {
            let dx = b.x - me.x;
            if dx.abs() > r.cell
                && dx.abs() <= r.bot_pickup
                && (me.y..=me.y + me.height).contains(&b.y)
                && ground
                    .surface(b.x, me.y, me.width)
                    .is_some_and(|y| y >= me.y - r.cell)
            {
                return Action::Walk { dx };
            }
        }
        // The second surviving shooter flanks. Reassign after a casualty.
        let mut live = t.actors.iter().filter(|u| u.alive());
        let on_front = (me.x - foe.x) * foe.facing.sign() > 0.;
        let together = live.clone().all(|u| (foe.x - me.x) * (foe.x - u.x) > 0.);
        let cross = live.nth(1).map_or(on_front, |u| u.id == me.id && together);
        if t.ignore != "flank"
            && cross
            && foe.weak[1] > foe.weak[0]
            && me.plane_wait == 0
            && me.plane_left > 0
        {
            let x = foe.x + (foe.x - me.x).signum() * (foe.width + me.width);
            if let Some(y) = ground.surface(x, ground.top(), me.width)
                && x > me.width
                && x < ground.span() - me.width
            {
                for (facing, angle, power) in candidates(r, me, t.wind, [x, y]) {
                    let (p, hit) = predict_path(t, r, ground, &units, (facing, angle, power), true);
                    if matches!(hit, Hit::Tile) && (p[0] - x).abs() < me.width {
                        return Action::Plane {
                            facing,
                            angle,
                            power,
                        };
                    }
                }
            }
        }
    }
    let crowd = matches!(foe.kind.as_str(), "crawler" | "pitcher");
    let rear = foe.weak[1] > foe.weak[0] && (me.x - foe.x) * foe.facing.sign() < 0.;
    if !t.monsters.is_empty()
        && item == "damage"
        && target.cage == 0
        && ((t.actors.len() == 1 && !(crowd && t.ignore == "swarm"))
            || (crowd && t.ignore != "swarm" && foe.hp > r.damage as i32)
            // Spend early against a tree with twice the party's health.
            || (foe.kind == "old_tree"
                && foe.hp_max > 2 * t.actors.iter().map(|u| u.hp_max).sum::<i32>())
            || (rear && foe.kind == "captain" && foe.hp_max > 4 * r.hp && board.round() > 3)
            || foe.tired > 1.)
    {
        for name in ["double", "damage"] {
            if me.count(name) == 0 && me.stamina >= me.cost(r, name) {
                return Action::Item { id: name.into() };
            }
        }
    }
    if item == "damage"
        && (target.kind == "old_tree"
            || (rear && t.actors.len() < 3)
            || (target.kind == "captain" && t.progress["round"].as_u64().unwrap_or(1) > 6))
        && me.count("damage") == 0
        && me.stamina >= me.cost(r, "damage")
    {
        return Action::Item {
            id: "damage".into(),
        };
    }
    // Open with a double against a fresh opponent. Then conserve stamina
    // so that the player who took the opener can win the next initiative race.
    if t.progress["goal"] == "duel"
        && me.hp == me.hp_max
        && foe.hp == foe.hp_max
        && me.count("double") == 0
        && me.stamina >= me.cost(r, "double")
    {
        return Action::Item {
            id: "double".into(),
        };
    }
    // Save stamina on ordinary shots. Use an extra hit against a cage.
    if (item != "damage" || target.cage > 0)
        && me.count(item) == 0
        && me.stamina >= me.cost(r, item)
    {
        return Action::Item { id: item.into() };
    }
    let aim = [target.x, target.y + target.height / 2.];
    let mut best = None;
    let mut closest_gap = f64::INFINITY;
    let mut arcs = candidates(r, me, t.wind, aim);
    if me.status("lob") > 0 {
        // Score the trajectory we can actually fire, including narrow angle locks.
        let [lo, hi] = me.angle_limits(r);
        for (_, angle, _) in &mut arcs {
            *angle = (*angle).clamp(lo, hi);
        }
    }
    // In a duel, vary the arc when a low shot really can reach the body.
    // Wind and turn are public, and both seats use the same selection rule.
    if t.progress["goal"] == "duel"
        && prefer_low(t)
        && let Some(shot) = low_shot(t, r, &units, target, &arcs)
    {
        return shot;
    }
    // A low muzzle has a poor view across bodies and broken ground.
    // Weakness multipliers are front, rear, top. Keep a side shot for a shielded roof.
    if r.bot_lob_angle > 45
        && (target.x - me.x).abs() >= r.bot_lob_range
        && target.weak[2] >= target.weak[1]
        && target.cage == 0
    {
        arcs.sort_by_key(|(_, angle, _)| (angle - r.bot_lob_angle).abs());
    }
    for (facing, angle, power) in arcs {
        let (p, hit) = predict(t, r, ground, &units, facing, angle, power);
        if matches!(hit, Hit::Out) {
            continue;
        }
        if item == "damage" && target.cage == 0 && friends().next().is_some() {
            let unsafe_crater = |q| {
                friends().any(|u| distance(u.feet(), q) <= r.crater * (1. + me.bonus(r, "crater")))
            };
            if unsafe_crater(p) {
                continue;
            }
            // Aim with the nominal shot. Check the actual hand error only for ally safety.
            if let Action::Shoot {
                angle: a, power: v, ..
            } = aim_error(
                Action::Shoot {
                    facing,
                    angle,
                    power,
                },
                t,
                r,
            ) && (a != angle || v != power)
                && unsafe_crater(predict(t, r, ground, &units, facing, a, v).0)
            {
                continue;
            }
        }
        let gap = target.rect().gap(p);
        let action = Action::Shoot {
            facing,
            angle,
            power,
        };
        if matches!(hit,Hit::Body(j) if units[j].id==target.id) {
            return action;
        }
        if gap < closest_gap {
            best = Some(action);
            closest_gap = gap
        }
    }
    if let Some(action) = best {
        return action;
    }
    // Get out of a pit or separate from a blocking teammate.
    if me.plane_wait == 0 && me.plane_left > 0 {
        let facing = Facing::toward(ground.span() / 2. - me.x);
        return Action::Plane {
            facing,
            angle: 65,
            power: 38,
        };
    }
    Action::Skip
}

fn prefer_low(t: &Turn) -> bool {
    let wind = (t.wind * 100.).round() as i64 as u64;
    let mix = wind
        .wrapping_add(t.turn_id.wrapping_mul(131))
        .wrapping_mul(0x9e3779b97f4a7c15);
    (mix >> 32) % 100 < 36
}

fn low_shot(
    t: &Turn,
    r: &Rules,
    units: &[Unit],
    target: &Unit,
    arcs: &[(Facing, i32, i32)],
) -> Option<Action> {
    let me = &units[t.you];
    let muzzle = [me.x, me.y + r.origin];
    let center = [target.x, target.y + target.height * 0.5];
    if t.terrain.hit(muzzle, center, r.radius).is_some() {
        return None;
    }
    for &(facing, angle, power) in arcs.iter().filter(|(_, a, _)| *a <= 40) {
        let (_, hit) = predict(t, r, &t.terrain, units, facing, angle, power);
        if matches!(hit,Hit::Body(j) if units[j].id==target.id) {
            return Some(Action::Shoot {
                facing,
                angle,
                power,
            });
        }
    }
    None
}

// Invert the analytic trajectory at sample arrival times. The host accepts
// only integer inputs, so trace the rounded shot through the public map.
fn candidates(r: &Rules, me: &Unit, wind: f64, target: Point) -> Vec<(Facing, i32, i32)> {
    let mut shots = vec![];
    let k = r.drag;
    for step in 1..=100 {
        let t = step as f64 * 0.05;
        let a = if k == 0. {
            t
        } else {
            (1. - libm::exp(-k * t)) / k
        };
        let b = if k == 0. { t * t / 2. } else { (t - a) / k };
        let x = (target[0] - me.x - me.wind(r, wind) * r.wind_factor * b) / a;
        let y = (target[1] - me.y - r.origin + r.gravity * b) / a;
        let power = ((x * x + y * y).sqrt() / r.velocity).round() as i32;
        let angle = libm::atan2(y, x.abs()).to_degrees().round() as i32;
        if (r.power[0]..=r.power[1]).contains(&power) && (r.angle[0]..=r.angle[1]).contains(&angle)
        {
            shots.push((Facing::toward(x), angle, power));
        }
    }
    shots
}
fn predict(
    t: &Turn,
    r: &Rules,
    ground: &Ground,
    units: &[Unit],
    facing: Facing,
    angle: i32,
    power: i32,
) -> (Point, Hit) {
    predict_path(t, r, ground, units, (facing, angle, power), false)
}
fn predict_path(
    t: &Turn,
    r: &Rules,
    ground: &Ground,
    units: &[Unit],
    (facing, angle, power): (Facing, i32, i32),
    plane: bool,
) -> (Point, Hit) {
    let me = &units[t.you];
    let (mut bounce, drill) = if plane {
        (false, 0.)
    } else {
        me.shell_effects(r)
    };
    let mut flight = Flight::new(
        r,
        [me.x, me.y + r.origin],
        facing.sign(),
        angle as f64,
        power as f64,
        me.wind(r, t.wind),
    );
    loop {
        let p = flight.p;
        let q = flight.advance();
        if let Some((point, hit)) = trace(
            ground,
            units,
            if plane { &[] } else { &t.boxes },
            t.you,
            p,
            q,
            r,
        ) {
            if matches!(hit, Hit::Tile) {
                match shell_tile(&mut flight, ground, p, point, r, &mut bounce, drill) {
                    TileImpact::Bounce(_) => continue,
                    TileImpact::Explode(dest) => return (dest, hit),
                }
            }
            return (point, hit);
        }
    }
}
#[test]
fn hand_error_is_bounded_and_nonconstant() {
    let r = Rules::default();
    let g = Game::new(Data::load("jungle").unwrap(), true, 2, 1);
    let mut t = Turn {
        you: 0,
        ignore: String::new(),
        progress: Value::Null,
        turn_id: 0,
        step: 0,
        wind: 0.,
        order: vec![],
        actors: g.units,
        monsters: vec![],
        boxes: vec![],
        terrain: g.ground.clone(),
        ghost_left: 0.,
        error: None,
    };
    let mut seen = std::collections::BTreeSet::new();
    for turn in 1..=500 {
        t.turn_id = turn;
        let Action::Shoot { angle, power, .. } = aim_error(
            Action::Shoot {
                angle: 45,
                power: 50,
                facing: Facing::Right,
            },
            &t,
            &r,
        ) else {
            panic!()
        };
        assert!((44..=46).contains(&angle) && (48..=52).contains(&power));
        seen.insert((angle, power));
    }
    assert_eq!(seen.len(), 15);
}
#[test]
fn solo_jungle() {
    let mut won = 0;
    let mut stages = [0; 3];
    for seed in 1..=20 {
        let mut g = Game::new(Data::load("jungle").unwrap(), false, 1, seed);
        while g.result.is_none() && g.turn < 300 {
            if g.selecting() {
                g.choose(0).unwrap();
                continue;
            }
            if g.automatic() {
                g.auto();
                continue;
            }
            let t = sample::snapshot(&g, "");
            let a = aim_error(decide(&t, g.r()), &t, g.r());
            if g.act(&a).is_err() {
                g.act(&Action::Skip).unwrap()
            }
        }
        stages[g.stage] += 1;
        if g.result == Some(0) {
            won += 1
        }
    }
    println!("solo: {won}/20, end stage {stages:?}");
    assert!(won > 0);
}

#[test]
fn a_living_teammate_takes_over_the_flank() {
    let mut data = Data::load("jungle").unwrap();
    data.isolate(2).unwrap();
    let mut game = Game::new(data, false, 3, 10168);
    while game.selecting() {
        game.choose(0).unwrap();
    }
    let mut t = sample::snapshot(&game, "");
    t.you = 2;
    t.actors[2].stamina = t.actors[2].stamina_max;
    t.wind = 0.;
    assert!(matches!(decide(&t, game.r()), Action::Shoot { .. }));
    t.actors[1].hp = 0;
    assert!(matches!(decide(&t, game.r()), Action::Plane { .. }));
    t.ignore = "flank".into();
    assert!(matches!(decide(&t, game.r()), Action::Shoot { .. }));
}

#[test]
fn clear_duel_lanes_mix_aims_but_the_hill_blocks_flat_fire() {
    let mut data = Data::load("jungle").unwrap();
    for (map, clear) in [("bowl", true), ("mound", false)] {
        data.select_duel(map, 9).unwrap();
        let g = Game::new(data.clone(), true, 2, 9);
        let mut t = sample::snapshot(&g, "");
        let mut flat = 0;
        for time in 1..=200 {
            t.turn_id = time;
            t.wind = 0.;
            t.actors[0].hp -= 1;
            let Action::Shoot { angle, .. } = decide(&t, g.r()) else {
                panic!("expected shot")
            };
            flat += usize::from(angle <= 45);
        }
        if clear {
            assert!((60..=80).contains(&flat), "flat={flat}")
        } else {
            assert_eq!(flat, 0)
        }
    }
}

#[test]
fn a_pickup_is_a_shell_target_but_not_a_plane_destination() {
    let mut g = Game::new(Data::load("jungle").unwrap(), true, 2, 67);
    g.wind = 0.;
    let mut t = sample::snapshot(&g, "");
    let shot = (Facing::Right, 55, 45);
    let point = g.preview_path(shot.0, shot.1, shot.2, true)[6];
    let before = predict_path(&t, g.r(), &t.terrain, &t.actors, shot, true).0;
    t.boxes.push(Pickup {
        x: point[0],
        y: point[1],
        kind: "heal".into(),
        rotating: true,
    });
    assert_eq!(
        before,
        predict_path(&t, g.r(), &t.terrain, &t.actors, shot, true).0
    );
    assert!(matches!(
        predict_path(&t, g.r(), &t.terrain, &t.actors, shot, false).1,
        Hit::Box(0)
    ));
}
