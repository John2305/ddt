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
        monsters: g.units[g.seats..]
            .iter()
            .filter(|a| a.alive() && a.visible())
            .cloned()
            .collect(),
        boxes: g.boxes.clone(),
        // Skip the protocol encoding round trip for in-process trials.
        terrain: g.ground.clone(),
        ghost_left: g.ghost_left,
        error: None,
    }
}
pub(super) fn run(args: &[String]) {
    let _ = trial(args);
}

fn trial(args: &[String]) -> Vec<(usize, usize)> {
    let mut outcomes = Vec::new();
    let name = &args[0];
    let count = args[1].parse::<usize>().unwrap();
    let start = args[2].parse::<usize>().unwrap();
    let hard = args[3..].iter().any(|v| v == "--hard");
    let data = Data::load_difficulty(name, hard).unwrap();
    for spec in args[3..].iter().filter(|s| s.as_str() != "--hard") {
        let mut it = spec.split(':');
        let seats = it.next().unwrap().parse().unwrap();
        let n = it.next().unwrap_or("0").parse().unwrap();
        let ignore = it.next().unwrap_or("");
        let mut d = data.clone();
        d.isolate(n).unwrap();
        let mut won = 0;
        let mut maximum = 0;
        let mut stats = BTreeMap::<String, usize>::new();
        let jobs = count.min(4);
        std::thread::scope(|scope| {
            let mut workers = vec![];
            for job in 0..jobs {
                let d = &d;
                workers.push(scope.spawn(move || {
                    let mut rows = vec![];
                    for seed in (start + job..start + count).step_by(jobs) {
                        let mut g = Game::new(d.clone(), false, seats, seed as u64);
                        g.record_events = false;
                        while g.result.is_none() && g.round <= 60 && g.turn < 1500 && g.step < 50 {
                            if g.selecting() {
                                // The offer is uniformly shuffled before picking slot zero.
                                g.choose(0).unwrap();
                                continue;
                            }
                            if g.automatic() {
                                g.auto();
                                continue;
                            }
                            let t = snapshot(&g, ignore);
                            let a = aim_error(decide(&t, g.r()), &t, g.r());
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
                            g.counts.insert("stalled".into(), 1);
                        }
                        if g.counts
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
                    rows
                }));
            }
            for worker in workers {
                for (win, row) in worker.join().unwrap() {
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
        });
        let mut rates = vec![];
        for i in 1..=d.dungeon.stages.len() {
            if let Some(n) = stats.get(&format!("played_{i}")) {
                rates.push(format!(
                    "{n}@{:.2}",
                    stats[&format!("rounds_{i}")] as f64 / *n as f64
                ))
            }
        }
        stats.retain(|k, _| !k.starts_with("rounds_") && !k.starts_with("played_"));
        outcomes.push((won, maximum));
        println!(
            "{name} {spec} {won}/{count} {rates:?} max={maximum} {}",
            json!(stats)
        );
    }
    outcomes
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
    let records = trial(&args);
    assert!((120..=160).contains(&records[0].0));
    assert!(records[0].1 <= 60);
    assert!(records[1..].iter().all(|(wins, _)| *wins >= 50));
}
