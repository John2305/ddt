//! Fast balance probe. Use the process runner for timing and replay checks.
use super::*;
use std::collections::BTreeMap;

pub(super) fn snapshot(g: &Game, ignore: &str) -> Turn {
    Turn {
        ignore: ignore.into(),
        progress: g.progress(),
        you: g.current,
        turn_id: g.turn,
        step: g.step,
        wind: g.wind,
        order: g.order(),
        actors: g.units[..g.seats].to_vec(),
        monsters: g
            .units
            .iter()
            .enumerate()
            .skip(g.seats)
            .filter(|(i, a)| a.alive() && g.exposed(*i))
            .map(|(_, a)| a.clone())
            .collect(),
        boxes: g.boxes.clone(),
        // Skip the protocol encoding round trip for in-process trials.
        terrain: g.ground.clone(),
        ghost_left: g.ghost_left,
        error: None,
    }
}
pub(super) fn run(args: &[String]) {
    if let Err(e) = trial(args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

struct SampleOptions<'a> {
    hard: bool,
    theme: Option<&'a str>,
    curses: Vec<String>,
    specs: Vec<&'a str>,
    variant: Option<&'a str>,
}

fn sample_options<'a>(name: &str, args: &'a [String]) -> Result<SampleOptions<'a>, String> {
    let mut hard = false;
    let mut theme = None;
    let mut variant = None;
    let mut curses = Vec::new();
    let mut specs = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--hard" if name == "expedition" => return Err("use --curses for expeditions".into()),
            "--hard" => hard = true,
            "--theme" | "--curses" | "--boss-rule" if name != "expedition" => {
                return Err(format!("{arg} requires expedition"));
            }
            "--boss-rule" if variant.is_some() => return Err("duplicate --boss-rule".into()),
            "--boss-rule" => {
                variant = Some(
                    args.next()
                        .filter(|v| !v.starts_with("--"))
                        .ok_or("missing --boss-rule")?
                        .as_str(),
                );
            }
            "--theme" if theme.is_some() => return Err("duplicate --theme".into()),
            "--curses" if !curses.is_empty() => return Err("duplicate --curses".into()),
            "--theme" | "--curses" => {
                let value = args
                    .next()
                    .map(String::as_str)
                    .filter(|s| !s.is_empty() && !s.starts_with("--"))
                    .ok_or_else(|| format!("missing value for {arg}"))?;
                if arg == "--theme" {
                    theme = Some(value);
                } else {
                    for id in value.split(',').map(str::trim) {
                        if id.is_empty() || curses.iter().any(|c| c == id) {
                            return Err(format!("invalid or duplicate curse: {id}"));
                        }
                        curses.push(id.to_owned());
                    }
                }
            }
            key if key.starts_with("--") => return Err(format!("unknown sample option: {key}")),
            spec => specs.push(spec),
        }
    }
    if specs.is_empty() {
        return Err("missing sample seat count".into());
    }
    if name == "expedition" {
        theme.get_or_insert("letters");
    }
    Ok(SampleOptions {
        hard,
        theme,
        curses,
        specs,
        variant,
    })
}

fn trial(args: &[String]) -> Result<Vec<(usize, usize)>, String> {
    let mut outcomes = Vec::new();
    let [name, count, seed, rest @ ..] = args else {
        return Err(
            "usage: --sample NAME COUNT SEED SEATS... [--hard | --theme ID --curses ID,...]".into(),
        );
    };
    let count = count.parse::<usize>().map_err(|_| "invalid sample size")?;
    let start = seed.parse::<u64>().map_err(|_| "invalid seed")?;
    let options = sample_options(name, rest)?;
    let expedition = options
        .theme
        .map(|theme| {
            ExpeditionPool::load(theme, &options.curses)?
                .with_boss_rule(options.variant.unwrap_or("auto"))
        })
        .transpose()?;
    let data = match &expedition {
        Some(pool) => pool.draw(start)?,
        None => Data::load_difficulty(name, options.hard)?,
    };
    for spec in options.specs {
        let mut it = spec.split(':');
        let seats = it
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| (1..=3).contains(n))
            .ok_or_else(|| format!("invalid seat count: {spec}"))?;
        let n = it
            .next()
            .unwrap_or("0")
            .parse()
            .map_err(|_| "invalid stage")?;
        let ignore = it.next().unwrap_or("");
        if expedition.is_some() && n != 0 {
            return Err(format!("expedition requires a full run: {spec}"));
        }
        let mut d = data.clone();
        d.isolate(n)?;
        let mut won = 0;
        let mut maximum = 0;
        let mut stats = BTreeMap::<String, usize>::new();
        let jobs = count.min(4);
        std::thread::scope(|scope| {
            let mut workers = vec![];
            for job in 0..jobs {
                let d = &d;
                let expedition = expedition.as_ref();
                workers.push(scope.spawn(move || {
                    let mut rows = vec![];
                    for offset in (job..count).step_by(jobs) {
                        let seed = start.wrapping_add(offset as u64);
                        let selected = match expedition {
                            Some(pool) if offset != 0 => pool.draw(seed)?,
                            _ => d.clone(),
                        };
                        let mut g = Game::new(selected, false, seats, seed);
                        g.record_events = false;
                        while g.result.is_none() && g.round <= 60 && g.turn < 1500 && g.step < 50 {
                            if g.selecting() {
                                let index = if g.data.expedition.is_some() {
                                    crate::expedition::expedition_choice(
                                        &g.options,
                                        &g.expedition_view(),
                                    )
                                } else {
                                    0
                                };
                                g.choose(index)?;
                                continue;
                            }
                            if g.automatic() {
                                g.auto();
                                continue;
                            }
                            let a = bot_action(snapshot(&g, ignore), g.r());
                            if let Err(e) = g.act(&a) {
                                *g.counts.entry(format!("bad_{e}")).or_default() += 1;
                                g.act(&Action::Skip).unwrap();
                            }
                        }
                        if g.result.is_none() {
                            eprintln!(
                                "stalled: seed={seed} stage={} round={} turn={} step={}",
                                g.map().name,
                                g.round,
                                g.turn,
                                g.step
                            );
                            // A guard trip must identify the actual deadlock: the
                            // room alone cannot distinguish an unreachable target
                            // from a missing card or a locked action.
                            let run = g.expedition_view();
                            let live = g.units.iter().filter(|u| u.alive()).map(|u| {
                                json!({"id":u.id,"kind":u.kind,"hp":u.hp,"at":u.feet(),
                                    "next":u.next_move,"shield":u.shield,"plane":u.plane_left,
                                    "status":u.statuses,"last":u.last.first().and_then(|v|v.last())})
                            }).collect::<Vec<_>>();
                            eprintln!("state: {}", json!({"seed":seed,"current":g.current,
                                "choice":run["choice"],"effects":run["effects"],"jokers":run["jokers"],
                                "units":live}));
                            g.counts.insert("stalled".into(), 1);
                        }
                        if expedition.is_none()
                            && g.counts
                                .iter()
                                .filter(|(k, _)| k.starts_with("rounds_"))
                                .map(|(_, n)| n)
                                .sum::<usize>()
                                > 60
                        {
                            eprintln!(
                                "long game: seed={seed} rounds={:?}",
                                g.counts
                                    .iter()
                                    .filter(|(k, _)| k.starts_with("rounds_"))
                                    .collect::<Vec<_>>()
                            );
                        }
                        let picks = g.boost_outcomes();
                        g.counts.extend(picks);
                        rows.push((g.result == Some(0), g.counts));
                    }
                    Ok::<_, String>(rows)
                }));
            }
            for worker in workers {
                for (win, row) in worker.join().map_err(|_| "sample worker stopped")?? {
                    if win {
                        won += 1
                    }
                    let rounds = row
                        .iter()
                        .filter(|(k, _)| k.starts_with("rounds_"))
                        .map(|(_, n)| n)
                        .sum::<usize>();
                    maximum = maximum.max(rounds);
                    for (key, n) in row {
                        *stats.entry(key).or_default() += n
                    }
                }
            }
            Ok::<_, String>(())
        })?;
        let mut rates = vec![];
        for i in 1..=d.dungeon.stages.len() {
            if let Some(n) = stats.get(&format!("played_{i}")) {
                rates.push(format!(
                    "{n}@{:.2}",
                    stats.get(&format!("rounds_{i}")).copied().unwrap_or(0) as f64 / *n as f64
                ))
            }
        }
        stats.retain(|k, _| !k.starts_with("rounds_") && !k.starts_with("played_"));
        outcomes.push((won, maximum));
        let setting = options
            .theme
            .map(|theme| format!(" theme={theme} curses={}", json!(options.curses)))
            .unwrap_or_default();
        let setting = options
            .variant
            .map_or(setting.clone(), |id| format!("{setting} boss_rule={id}"));
        println!(
            "{name} {spec} {won}/{count} {rates:?} max={maximum}{setting} {}",
            json!(stats)
        );
    }
    Ok(outcomes)
}

#[test]
fn expedition_settings_are_not_seat_specs() {
    let args = ["3", "--theme", "letters", "--curses", "storm,blind", "2"].map(String::from);
    let options = sample_options("expedition", &args).unwrap();
    assert_eq!(options.theme, Some("letters"));
    assert_eq!(options.curses, ["storm", "blind"]);
    assert_eq!(options.specs, ["3", "2"]);
    assert!(sample_options("jungle", &args).is_err());
    let args = ["3", "--hard"].map(String::from);
    assert!(sample_options("jungle", &args).unwrap().hard);
    assert!(sample_options("expedition", &args).is_err());
    let defaults = sample_options("expedition", &args[..1]).unwrap();
    assert_eq!(defaults.theme, Some("letters"));
    assert!(defaults.curses.is_empty());
    let args = ["3", "--curses", "storm,storm"].map(String::from);
    assert!(sample_options("expedition", &args).is_err());
    assert!(sample_options("expedition", &args[..2]).is_err());
}

/// In-process estimate for distinct seeds. The paired runner repeats a seed
/// with the bot identities reversed and verifies the complete saved match.
pub(super) fn duels(args: &[String]) {
    let n = args[0].parse::<usize>().unwrap();
    let seed = args[1].parse::<u64>().unwrap();
    let ids = if args.len() > 2 {
        args[2..].to_vec()
    } else {
        Data::duel_maps().unwrap()
    };
    let mut d = Data::load(&Data::dungeons().unwrap()[0]).unwrap();
    for map in ids {
        let mut maps = BTreeMap::<String, usize>::new();
        let mut totals = [0usize; 6];
        let (mut clear, mut low) = (0, 0);
        for k in 0..n {
            let round_seed = seed.wrapping_add(k as u64);
            if k == 0 || map == "random" {
                d.select_duel(&map, round_seed).unwrap();
            }
            *maps.entry(d.r.duel.name.clone()).or_default() += 1;
            let mut g = Game::new(d.clone(), true, 2, round_seed);
            g.record_events = false;
            while g.result.is_none() && g.turn <= 100 && g.step < 20 {
                if g.automatic() {
                    g.auto();
                    continue;
                }
                let t = snapshot(&g, "");
                let action = aim_error(decide(&t, g.r()), &t, g.r());
                if let Action::Shoot { angle, .. } = action {
                    let target = &t.actors[1 - t.you];
                    let arcs = candidates(
                        g.r(),
                        &t.actors[t.you],
                        t.wind,
                        [target.x, target.y + target.height / 2.],
                    );
                    if low_shot(&t, g.r(), &t.actors, target, &arcs).is_some() {
                        clear += 1;
                        if angle <= 45 {
                            low += 1
                        }
                    }
                }
                g.act(&action).unwrap();
            }
            totals[0] += usize::from(g.result == Some(0));
            totals[1] += g.turn as usize;
            totals[2] += g.counts.get("high").copied().unwrap_or(0);
            totals[3] += g.counts.get("shots").copied().unwrap_or(0);
            totals[4] += usize::from(g.result.is_none());
            totals[5] += g.counts.get("down_fall").copied().unwrap_or(0);
        }
        if map == "random" {
            println!("maps={maps:?}");
        }
        let [first, turns, high, shots, stalled, falls] = totals;
        println!(
            "{map} {first}/{n} mean={:.2} high={high}/{shots} clear_low={low}/{clear} stalls={stalled} falls={falls}",
            turns as f64 / n as f64
        );
    }
}
#[test]
fn duel_opener_is_a_stamina_trade_and_uses_the_selected_ground() {
    let mut d = Data::load("jungle").unwrap();
    for map in Data::duel_maps().unwrap() {
        d.select_duel(&map, 1).unwrap();
        let mut g = Game::new(d.clone(), true, 2, 1);
        let t = snapshot(&g, "");
        assert_eq!(t.terrain.tiles, g.ground.tiles);
        let a = decide(&t, g.r());
        assert!(matches!(&a,Action::Item{id} if id=="double"));
        g.act(&a).unwrap();
        let shot = decide(&snapshot(&g, ""), g.r());
        assert!(matches!(shot, Action::Shoot { .. }));
        g.act(&shot).unwrap();
        assert_eq!(g.motion.paths.len(), 2);
        assert_eq!(g.current, 1);
        g.units[1].hp -= 1;
        assert!(matches!(
            decide(&snapshot(&g, ""), g.r()),
            Action::Shoot { .. }
        ));
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.current, 1);
    }
}

#[test]
#[ignore = "full local balance sample"]
fn jungle_balance() {
    let args = ["jungle", "200", "10001", "3", "1", "2"].map(String::from);
    let records = trial(&args).unwrap();
    assert!((120..=160).contains(&records[0].0));
    assert!(records[0].1 <= 60);
    assert!(records[1..].iter().all(|(wins, _)| *wins >= 50));
}

#[test]
#[ignore = "paired full expeditions with all boss rules"]
fn expedition_rule_balance() {
    let mut scores = vec![];
    for variant in [
        "none",
        "tether",
        "fury",
        "brood",
        "rime",
        "duet",
        "reprisal",
        "plates",
        "fuse",
        "ring_guard",
        "floor_raid",
        "hoist",
        "dazzle",
        "wisps",
    ] {
        let args = [
            "expedition",
            "100",
            "940001",
            "3",
            "--theme",
            "letters",
            "--boss-rule",
            variant,
        ]
        .map(String::from);
        let wins = trial(&args).unwrap()[0].0;
        scores.push((variant, wins));
    }
    println!("paired wins: {scores:?}");
    for (rule, wins) in &scores {
        assert!(wins.abs_diff(scores[0].1) <= 15, "{rule}: {wins}");
    }
}
