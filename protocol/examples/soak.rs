//! Headless replay soak. Usage: soak [first_seed [games [workers]]].
//! Reproduce a reported game with the same configuration and `soak SEED 1 1`.
use ddt_core::*;
use ddt_protocol::{Input, Tape};
use std::{
    collections::BTreeMap,
    env, panic, process,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

// Separate action and game streams. A seed is independent of worker scheduling.
struct Random(u64);
impl Random {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
    fn range(&mut self, [lo, hi]: [i32; 2]) -> i32 {
        lo + self.pick((hi - lo + 1) as usize) as i32
    }
    fn key<T>(&mut self, map: &BTreeMap<String, T>) -> String {
        map.keys().nth(self.pick(map.len())).unwrap().clone()
    }
}

struct Catalog {
    rooms: BTreeMap<String, [Data; 2]>,
    arenas: BTreeMap<String, Stage>,
    runs: BTreeMap<String, ExpeditionPool>,
}

impl Catalog {
    fn load() -> Result<Self, String> {
        let mut rooms = BTreeMap::new();
        for id in Data::dungeons()? {
            let pair = [Data::load(&id)?, Data::load_difficulty(&id, true)?];
            rooms.insert(id, pair);
        }
        let mut arenas = BTreeMap::new();
        let mut base = rooms.values().next().unwrap()[0].clone();
        for id in Data::duel_maps()? {
            base.select_duel(&id, 0)?;
            arenas.insert(id, base.r.duel.clone());
        }
        let mut runs = BTreeMap::new();
        for theme in Data::expedition_themes()? {
            let pool = ExpeditionPool::load(&theme, &[])?;
            runs.insert(theme, pool);
        }
        Ok(Self {
            rooms,
            arenas,
            runs,
        })
    }

    fn start(&self, rng: &mut Random) -> Input {
        let mode = rng.pick(100);
        let duel = mode < 10;
        let mut dungeon = rng.key(&self.rooms);
        let mut theme = String::new();
        let mut stage = 0;
        let mut duel_map = String::new();
        if duel {
            duel_map = rng.key(&self.arenas);
        } else if mode < 12 {
            dungeon = "expedition".into();
            theme = rng.key(&self.runs);
        } else if rng.pick(3) != 0 {
            stage = 1 + rng.pick(self.rooms[&dungeon][0].dungeon.stages.len());
        }
        Input::Start {
            duel,
            seats: if duel { 2 } else { 1 + rng.pick(3) },
            dungeon,
            stage,
            duel_map,
            friendly_ice: Some(rng.pick(2) == 0),
            hard: mode >= 12 && rng.pick(2) == 0,
            theme,
            curses: vec![],
        }
    }

    // Cache parsed configuration only. Never clone the live game into the replay.
    fn fresh(&self, seed: u64, input: &Input) -> Game {
        let Input::Start {
            duel,
            seats,
            dungeon,
            stage,
            duel_map,
            friendly_ice,
            hard,
            theme,
            ..
        } = input
        else {
            unreachable!()
        };
        let mut data = if theme.is_empty() {
            self.rooms[dungeon][usize::from(*hard)].clone()
        } else {
            self.runs[theme].draw(seed).unwrap()
        };
        if *duel {
            data.r.duel = self.arenas[duel_map].clone();
        }
        data.r.friendly_ice = friendly_ice.unwrap();
        data.isolate(*stage).unwrap();
        Game::new(data, *duel, *seats, seed)
    }
}

// Two reference flights give the wind/gravity offset and displacement per
// unit power at a randomly chosen arrival tick, before obstacles or bounces.
fn shot(g: &Game, rng: &mut Random) -> Action {
    let a = g.actor();
    let r = g.r();
    let limits = a.angle_limits(r);
    let healing = a.count("heal") > 0;
    let mut goals = g.units.iter().enumerate().filter(|(i, u)| {
        u.alive()
            && !u.scenery()
            && g.exposed(*i)
            && if healing {
                u.team == a.team && u.hp < u.hp_max
            } else {
                u.team != a.team
            }
    });
    let target = if rng.pick(4) == 0 {
        let n = goals.clone().count();
        goals.nth(rng.pick(n.max(1)))
    } else {
        goals.min_by(|(_, b), (_, c)| (b.x - a.x).abs().total_cmp(&(c.x - a.x).abs()))
    };
    if let Some((_, u)) = target
        && rng.pick(5) != 0
    {
        let origin = [a.x, a.y + r.origin];
        let end = [u.x, u.y + u.height * 0.5];
        let speed = r.velocity * r.power[1] as f64;
        // Include high arcs that clear tall stone. A distance-only flight
        // time keeps firing into the same wall once the soil is gone.
        let seconds = if g.duel && g.turn > 80 {
            rng.range([235, 398]) as f64 / 100.
        } else if rng.pick(4) == 0 {
            rng.range([145, 365]) as f64 / 100.
        } else {
            0.16 + distance(origin, end) / (0.79 * speed) + rng.pick(45) as f64 / 100.
        };
        let wind = a.wind(r, g.wind);
        let mut zero = Flight::new(r, origin, 1., 0., 0., wind);
        let mut full = Flight::new(r, origin, 1., 0., r.power[1] as f64, wind);
        for _ in 0..(seconds / DT).ceil() as usize {
            zero.advance();
            full.advance();
        }
        let [dx, dy] = [end[0] - zero.p[0], end[1] - zero.p[1]];
        let power = r.power[1] as f64 * dx.hypot(dy) / (full.p[0] - zero.p[0]);
        let angle = dy.atan2(dx.abs()).to_degrees();
        assert!(power.is_finite() && angle.is_finite());
        return Action::Shoot {
            facing: Facing::toward(dx),
            angle: (angle.round() as i32).clamp(limits[0], limits[1]),
            power: (power.round() as i32).clamp(r.power[0], r.power[1]),
        };
    }
    Action::Shoot {
        facing: if rng.pick(2) == 0 {
            Facing::Left
        } else {
            Facing::Right
        },
        angle: rng.range(limits),
        power: rng.range(r.power),
    }
}

fn action(g: &Game, rng: &mut Random) -> Action {
    let a = g.actor();
    let r = g.r();
    if !a.alive() {
        if g.step == 0 && rng.pick(2) == 0 {
            let x = (a.x * 8.).round() / 8. + rng.range([-24, 24]) as f64 / 8.;
            let y = (a.y * 8.).round() / 8. + rng.range([0, 16]) as f64 / 8.;
            if !g.ground.out([x, y])
                && y <= g.ground.top()
                && distance(a.feet(), [x, y]) <= g.ghost_left
            {
                return Action::Float { x, y };
            }
        }
        return Action::Skip;
    }
    if let Some(Action::Hand { command, index }) = g.fallback_discard() {
        return Action::Hand {
            command,
            index: rng.pick(index + 1),
        };
    }
    if g.step >= 3 {
        return shot(g, rng);
    }
    if g.data.expedition.is_some() {
        let view = g.expedition_view();
        let hand = &view["hand"];
        if hand["play"].is_string() && rng.pick(2) == 0 {
            return Action::Hand {
                command: "play".into(),
                index: 0,
            };
        }
        if let Some(options) = hand["paint_options"].as_array()
            && !options.is_empty()
            && rng.pick(3) == 0
        {
            return Action::Hand {
                command: "paint".into(),
                index: rng.pick(options.len()),
            };
        }
        if view["can_flare"] == true && rng.pick(2) == 0 {
            return Action::Flare {
                facing: a.facing,
                angle: rng.range(r.angle),
                power: rng.range(r.power),
            };
        }
    }
    let roll = rng.pick(100);
    let moving = a.status("trapped") == 0 && a.status("bound") == 0;
    if roll < 3 {
        return Action::Skip;
    }
    if roll < 6 {
        return Action::Turn;
    }
    if moving && roll < 13 && a.plane_left > 0 && a.plane_wait == 0 && !g.plane_locked() {
        return Action::Plane {
            facing: if rng.pick(3) == 0 {
                Facing::Left
            } else {
                Facing::Right
            },
            angle: rng.range(r.angle),
            power: rng.range([r.power[0], g.plane_power_limit().min(r.power[1])]),
        };
    }
    let advance = g.map().clear == "reach"
        || g.data
            .expedition
            .as_ref()
            .is_some_and(|e| e.carrier == a.id);
    if moving && (roll < 30 || (advance && g.step == 0)) {
        let dir = if advance || rng.pick(2) == 0 { 1. } else { -1. };
        let dx = dir * rng.range([1, 32]) as f64 / 8.;
        if a.walk_cost(r, dx) <= a.stamina {
            return Action::Walk { dx };
        }
    }
    if roll < 73 {
        let id = if g.map().clear == "full" && rng.pick(2) == 0 {
            "heal".to_owned()
        } else if rng.pick(4) == 0 {
            "damage".to_owned()
        } else {
            rng.key(&r.items)
        };
        let locked = a.count("ice") + a.count("heal") > 0;
        let compatible = match id.as_str() {
            "damage" => !locked && a.count("damage") < r.power_limit,
            "ice" | "heal" => !locked && a.count("damage") == 0,
            _ => true,
        };
        if compatible && a.cost(r, &id) <= a.stamina {
            return Action::Item { id };
        }
    }
    shot(g, rng)
}

macro_rules! same {
    ($a:ident, $b:ident, $($field:ident),+ $(,)?) => {
        $(assert!($a.$field == $b.$field, "replay mismatch: {}", stringify!($field));)+
    };
}
fn finite(points: &[Point]) {
    assert!(
        points.iter().flatten().all(|v| v.is_finite()),
        "nonfinite path"
    );
}

fn compare(a: &Game, b: &Game) {
    same!(
        a, b, duel, seats, stage, round, turn, step, current, tick, action_id, result, options,
        chosen, stats, goals, counts, events, wind, wind_prev, elapsed, ghost_left, signals, notes
    );
    assert_eq!(a.wind_next(), b.wind_next());
    assert!(a.wind_next().is_none_or(f64::is_finite));
    assert!(
        [a.wind, a.wind_prev, a.elapsed, a.ghost_left]
            .into_iter()
            .all(f64::is_finite)
    );
    let (x, y) = (&a.ground, &b.ground);
    same!(x, y, width, height, tiles, cell);
    assert!(x.cell.is_finite() && x.width * x.height == x.tiles.len());
    assert_eq!(a.units.len(), b.units.len());
    for (x, y) in a.units.iter().zip(&b.units) {
        same!(
            x,
            y,
            id,
            kind,
            role,
            team,
            state,
            statuses,
            counters,
            previous,
            passive,
            passable,
            hover,
            x,
            y,
            width,
            height,
            facing,
            hp,
            hp_max,
            speed,
            frozen,
            thaw_guard,
            stamina,
            free_walk,
            stubborn_used,
            stamina_max,
            plane_left,
            plane_wait,
            boosts,
            stolen,
            next_move,
            next_value,
            next_count,
            weak,
            boss,
            shield,
            extra,
            bonus,
            cage,
            charging,
            tired,
            items,
            due,
            shadows,
            times,
            cursor,
            turns_left,
            interrupted,
            captured,
            last
        );
        assert!(
            [
                x.x,
                x.y,
                x.width,
                x.height,
                x.hover,
                x.speed,
                x.stamina,
                x.free_walk,
                x.stamina_max,
                x.extra,
                x.bonus,
                x.tired,
                x.due
            ]
            .into_iter()
            .chain(x.weak)
            .all(f64::is_finite),
            "nonfinite unit {}",
            x.id
        );
        finite(&x.shadows);
        for line in &x.last {
            finite(line);
        }
    }
    assert_eq!(a.boxes.len(), b.boxes.len());
    for (x, y) in a.boxes.iter().zip(&b.boxes) {
        same!(x, y, rotating, x, y, kind);
        assert!(x.x.is_finite() && x.y.is_finite());
    }
    let (x, y) = (&a.motion, &b.motion);
    same!(x, y, walk, plane);
    finite(&x.walk);
    assert_eq!(x.paths.len(), y.paths.len());
    for (x, y) in x.paths.iter().zip(&y.paths) {
        same!(x, y, delay, points, impact);
        finite(&x.points);
    }
    if let Some(e) = a.data.expedition.as_ref() {
        for light in &e.lights {
            assert!(light.radius.is_finite());
            finite(&light.points);
        }
        assert!(
            a.expedition_view() == b.expedition_view(),
            "expedition mismatch"
        );
    }
}

#[derive(Default, Debug)]
struct Status {
    seed: u64,
    start: Option<Input>,
    step: usize,
    turn: u64,
    round: usize,
    map: String,
    input: Option<Input>,
    updated: Option<Instant>,
}

type Counts = BTreeMap<String, u64>;
fn count(t: &mut Counts, key: &str) {
    if let Some(v) = t.get_mut(key) {
        *v += 1;
    } else {
        t.insert(key.into(), 1);
    }
}

fn play(c: &Catalog, seed: u64, status: &Mutex<Status>, t: &mut Counts) {
    let mut rng = Random(seed ^ 0xd1b54a32d192ed03);
    let start = c.start(&mut rng);
    *status.lock().unwrap() = Status {
        seed,
        start: Some(start.clone()),
        updated: Some(Instant::now()),
        ..Status::default()
    };
    let mut game = c.fresh(seed, &start);
    let mut tape = Tape {
        seed,
        actions: vec![start],
    };
    tape = serde_json::from_slice(&serde_json::to_vec(&tape).unwrap()).unwrap();
    // Sample the public loader as well as the cached configuration path.
    // Both paths compare the full event stream on every step.
    let mut replay = if rng.pick(128) == 0 {
        count(t, "disk_starts");
        tape.start().unwrap()
    } else {
        c.fresh(tape.seed, &tape.actions[0])
    };
    assert!(game.record_events && replay.record_events);
    compare(&game, &replay);
    count(t, &format!("seats.{}", game.seats));
    if let Some(e) = &game.data.expedition {
        count(t, &format!("run.{}", e.theme));
    } else if game.duel {
        count(t, &format!("duel.{}", game.map().name));
    } else if let Input::Start {
        dungeon,
        stage,
        hard,
        ..
    } = &tape.actions[0]
    {
        count(t, &format!("dungeon.{dungeon}"));
        count(t, if *hard { "hard" } else { "normal" });
        count(t, if *stage == 0 { "campaign" } else { "isolated" });
    }
    let mut index = 1;
    let mut steps = 0;
    let mut previous_stage = None;
    while game.result.is_none() {
        if !game.duel && game.data.expedition.is_none() && previous_stage != Some(game.stage) {
            count(t, &format!("stage.{}", game.map().name));
            previous_stage = Some(game.stage);
        }
        let input = if game.automatic() {
            None
        } else if game.selecting() {
            Some(Input::Choose {
                index: rng.pick(game.options.len()),
            })
        } else {
            Some(Input::play(action(&game, &mut rng)))
        };
        steps += 1;
        {
            let mut s = status.lock().unwrap();
            s.turn = game.turn;
            s.round = game.round;
            s.map.clone_from(&game.map().name);
            s.step = steps;
            s.input.clone_from(&input);
            s.updated = Some(Instant::now());
        }
        if steps > 10_000 {
            let alive: Vec<_> = game
                .units
                .iter()
                .filter(|u| u.alive())
                .map(|u| {
                    (
                        &u.id,
                        &u.kind,
                        u.feet(),
                        u.hp,
                        u.shield,
                        u.plane_left,
                        &u.statuses,
                    )
                })
                .collect();
            panic!(
                "game failed to terminate: {:?}, alive: {alive:?}",
                game.goals
            );
        }
        assert_eq!(game.automatic(), replay.automatic());
        if let Some(input) = input {
            tape.actions
                .push(serde_json::from_slice(&serde_json::to_vec(&input).unwrap()).unwrap());
            match input {
                Input::Choose { index } => {
                    count(t, "choices");
                    if game.data.expedition.is_none() {
                        count(t, &format!("boost.{}", game.options[index]));
                        if !game.actor().boosts.is_empty() {
                            count(t, "stacked_boosts");
                        }
                    }
                    game.choose(index).unwrap();
                }
                Input::Do { action, .. } => {
                    count(
                        t,
                        match &action {
                            Action::Shoot { .. } => "shoot",
                            Action::Plane { .. } => "plane",
                            Action::Walk { .. } => "walk",
                            Action::Item { .. } => "item",
                            Action::Hand { .. } => "hand",
                            Action::Float { .. } => "float",
                            Action::Turn => "turn",
                            Action::Flare { .. } => "flare",
                            Action::Skip => "skip",
                        },
                    );
                    game.act(&action).unwrap();
                }
                _ => unreachable!(),
            }
        } else {
            count(t, "automatic");
            game.auto();
        }
        tape.next(&mut replay, &mut index).unwrap();
        assert_eq!(index, tape.actions.len());
        compare(&game, &replay);
        *t.entry("events".into()).or_default() += game.events.len() as u64;
        count(t, "steps");
    }
    count(t, "games");
    let peak = t.entry("max_steps".into()).or_default();
    *peak = (*peak).max(steps as u64);
    if let Some(&n) = game.counts.get("unwarned").filter(|&&n| n > 0) {
        let key = format!("unwarned.{}", game.map().name);
        if !t.contains_key(&key) {
            eprintln!("{key} seed={seed}");
        }
        *t.entry(key).or_default() += n as u64;
    }
    if !game.duel && game.result == Some(0) {
        count(t, "cleared");
    }
}

fn main() -> Result<(), String> {
    let usage = "usage: soak [first_seed [positive_games [positive_workers]]]";
    let mut args = env::args().skip(1);
    let first = args
        .next()
        .unwrap_or_else(|| "1".into())
        .parse::<u64>()
        .map_err(|_| usage)?;
    let games = args
        .next()
        .unwrap_or_else(|| "100000".into())
        .parse::<usize>()
        .map_err(|_| usage)?;
    let workers = args
        .next()
        .unwrap_or_else(|| "1".into())
        .parse::<usize>()
        .map_err(|_| usage)?
        .min(thread::available_parallelism().map_or(1, usize::from))
        .min(games);
    if workers == 0 || first.checked_add((games - 1) as u64).is_none() || args.next().is_some() {
        return Err(usage.into());
    }
    let now = Instant::now();
    let catalog = &Catalog::load()?;
    let slots = Arc::new(
        (0..workers)
            .map(|_| Mutex::new(Status::default()))
            .collect::<Vec<_>>(),
    );
    let watch = Arc::clone(&slots);
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |error| {
        previous(error);
        if let Some(worker) = thread::current()
            .name()
            .and_then(|name| name.parse::<usize>().ok())
            && let Some(slot) = watch.get(worker)
            && let Ok(s) = slot.try_lock()
            && s.start.is_some()
        {
            eprintln!("worker {worker}: {s:?}\nreproduce: soak {} 1 1", s.seed);
        }
        process::exit(1);
    }));
    let mut totals = Counts::new();
    thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();
        for (worker, slot) in slots.iter().enumerate() {
            let tx = tx.clone();
            thread::Builder::new()
                .name(worker.to_string())
                .spawn_scoped(scope, move || {
                    let mut counts = Counts::new();
                    for n in (worker..games).step_by(workers) {
                        play(catalog, first + n as u64, slot, &mut counts);
                    }
                    *slot.lock().unwrap() = Status::default();
                    tx.send(counts).unwrap();
                })
                .unwrap();
        }
        drop(tx);
        loop {
            match rx.recv_timeout(Duration::from_secs(15)) {
                Ok(counts) => {
                    for (key, n) in counts {
                        let peak = key == "max_steps";
                        let total = totals.entry(key).or_default();
                        *total = if peak { (*total).max(n) } else { *total + n };
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    for slot in slots.iter() {
                        let s = slot.lock().unwrap();
                        if s.updated
                            .is_some_and(|t| t.elapsed() > Duration::from_secs(90))
                        {
                            eprintln!("no progress for 90s: {s:?}\nreproduce: soak {} 1 1", s.seed);
                            process::exit(1);
                        }
                    }
                }
            }
        }
    });
    assert_eq!(totals["games"], games as u64);
    println!(
        "first={first} workers={workers} elapsed={:.2?} {totals:?}",
        now.elapsed()
    );
    Ok(())
}
