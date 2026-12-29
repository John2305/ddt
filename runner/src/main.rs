use ddt_core::*;
use ddt_protocol::*;
use std::{collections::BTreeMap, env, sync::Mutex, thread};

fn pairing(n: usize, paired: bool) -> (u64, bool) {
    if paired {
        ((n / 2) as u64, n % 2 == 1)
    } else {
        (n as u64, false)
    }
}
#[test]
fn sides_share_one_seed() {
    assert_eq!(pairing(0, true), (0, false));
    assert_eq!(pairing(1, true), (0, true));
    assert_eq!(pairing(2, true), (1, false));
    assert_eq!(pairing(1, false), (1, false));
}

#[derive(Default)]
struct Summary {
    stats: Vec<Stats>,
    counts: BTreeMap<String, usize>,
    maps: BTreeMap<String, usize>,
    wins: [usize; 3],
    turns: u64,
    first: usize,
    max_rounds: usize,
    rejected: usize,
    failures: usize,
}

impl Summary {
    fn record(&mut self, session: &Session, reverse: bool) {
        let game = &session.game;
        let winner = game.result.unwrap();
        self.first += usize::from(winner == 0);
        let original_seat = |i| if reverse && i < 2 { 1 - i } else { i };
        self.wins[original_seat(winner)] += 1;
        self.turns += game.turn;
        self.rejected += session.rejected;
        self.failures += session.failures;
        if game.duel {
            *self.maps.entry(game.map().name.clone()).or_default() += 1;
        }
        self.record_counts(&game.counts);
        self.record_counts(&game.boost_outcomes());
        for (i, s) in game.stats.iter().enumerate() {
            let total = &mut self.stats[original_seat(i)];
            total.damage += s.damage;
            total.healing += s.healing;
            total.downs += s.downs;
            total.timeouts += s.timeouts;
        }
    }

    fn record_counts(&mut self, counts: &BTreeMap<String, usize>) {
        let mut rounds = 0;
        for (key, &n) in counts {
            if key.starts_with("rounds_") {
                rounds += n;
            }
            *self.counts.entry(key.clone()).or_default() += n;
        }
        self.max_rounds = self.max_rounds.max(rounds);
    }

    fn stage_rounds(&self, index: usize) -> (usize, Option<f64>) {
        let count = |key| self.counts.get(&key).copied().unwrap_or(0);
        let played = count(format!("played_{index}"));
        let mean = (played > 0).then(|| count(format!("rounds_{index}")) as f64 / played as f64);
        (played, mean)
    }
}

#[test]
fn stage_means_use_entrants_and_maximum_uses_whole_runs() {
    let mut totals = Summary::default();
    totals.record_counts(&BTreeMap::from([
        ("played_1".into(), 1),
        ("rounds_1".into(), 5),
        ("played_2".into(), 1),
        ("rounds_2".into(), 7),
    ]));
    totals.record_counts(&BTreeMap::from([
        ("played_1".into(), 1),
        ("rounds_1".into(), 8),
    ]));
    assert_eq!(totals.stage_rounds(1), (2, Some(6.5)));
    assert_eq!(totals.stage_rounds(2), (1, Some(7.)));
    assert_eq!(totals.stage_rounds(3), (0, None));
    assert_eq!(totals.max_rounds, 12);
}

fn main() -> Result<(), String> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if let [flag, file] = &args[..]
        && flag == "--replay"
    {
        let g = Tape::load(file)?.verify()?;
        println!("winner={:?} turns={} stats={:?}", g.result, g.turn, g.stats);
        return Ok(());
    }
    if args.iter().any(|a| a == "--replay") {
        return Err("usage: --replay FILE (no other arguments)".into());
    }
    let arg = |key: &str, default: &str| {
        args.windows(2)
            .find(|w| w[0] == key)
            .map(|w| w[1].clone())
            .unwrap_or_else(|| default.into())
    };
    let mode = arg("--mode", "dungeon");
    let duel = match mode.as_str() {
        "duel" => true,
        "dungeon" => false,
        _ => return Err("mode: duel or dungeon".into()),
    };
    let dungeons = Data::dungeons()?;
    if args.iter().any(|a| a == "--list") {
        if duel {
            let mut data = Data::load(&dungeons[0])?;
            for id in Data::duel_maps()? {
                data.select_duel(&id, 0)?;
                println!("{id} {}", data.r.duel.title)
            }
            println!("random");
            return Ok(());
        }
        for id in dungeons {
            let d = Data::load(&id)?;
            println!(
                "{id} {} ({} stages)",
                d.dungeon.title,
                d.dungeon.stages.len()
            )
        }
        return Ok(());
    }
    for key in [
        "--stage",
        "--ignore",
        "--summary",
        "--map",
        "--friendly-ice",
        "--difficulty",
    ] {
        if let Some(i) = args.iter().position(|a| a == key)
            && args
                .get(i + 1)
                .is_none_or(|a| a.is_empty() || a.starts_with("--"))
        {
            return Err(format!("missing value for {key}"));
        }
    }
    let stage: usize = arg("--stage", "0").parse().map_err(|_| "invalid stage")?;
    if duel && stage != 0 {
        return Err("--stage requires dungeon mode".into());
    }
    let summary_only = match arg("--summary", "off").as_str() {
        "on" => true,
        "off" => false,
        _ => return Err("summary: on or off".into()),
    };
    let dungeon = arg("--dungeon", &dungeons[0]);
    let difficulty = arg("--difficulty", "normal");
    let hard = match difficulty.as_str() {
        "normal" => false,
        "hard" if !duel => true,
        _ => return Err("difficulty: normal or hard (dungeons only)".into()),
    };
    let mut data = Data::load_difficulty(&dungeon, hard)?;
    data.isolate(stage)?;
    let map = arg("--map", "mound");
    if !duel && args.iter().any(|a| a == "--map") {
        return Err("--map requires duel mode".into());
    }
    if duel && map != "random" {
        data.select_duel(&map, 0)?;
    }
    if args.iter().any(|a| a == "--friendly-ice") {
        data.r.friendly_ice = match arg("--friendly-ice", "off").as_str() {
            "on" => true,
            "off" => false,
            _ => return Err("friendly-ice: on or off".into()),
        }
    }
    let (mut pool, errors) = discover_with_errors();
    for e in errors {
        eprintln!("{e}")
    }
    let ignore = arg("--ignore", "");
    if !ignore.is_empty()
        && let Some(basic) = pool.iter_mut().find(|b| b.name == "Basic")
    {
        basic.args.extend(["--ignore".into(), ignore.clone()]);
    }
    let seats = arg(
        "--seats",
        if duel {
            "Basic,Basic"
        } else {
            "Basic,Basic,Basic"
        },
    )
    .split(',')
    .map(|name| {
        pool.iter()
            .find(|b| b.name == name)
            .cloned()
            .map(Some)
            .ok_or_else(|| format!("unknown bot: {name}"))
    })
    .collect::<Result<Vec<_>, _>>()?;
    if !(1..=3).contains(&seats.len()) || (duel && seats.len() != 2) {
        return Err("wrong seat count".into());
    }
    if !ignore.is_empty() && !seats.iter().flatten().any(|b| b.name == "Basic") {
        return Err("--ignore requires a Basic seat".into());
    }
    let seed: u64 = arg("--seed", "1").parse().map_err(|_| "invalid seed")?;
    let count: usize = arg("--games", "1").parse().map_err(|_| "invalid games")?;
    let jobs: usize = arg("--jobs", "1").parse().map_err(|_| "invalid jobs")?;
    if count == 0 || jobs == 0 {
        return Err("games and jobs must be positive".into());
    }
    let paired = duel && arg("--swap", "on") != "off";
    let totals = Mutex::new(Summary {
        stats: vec![Stats::default(); seats.len()],
        ..Summary::default()
    });
    thread::scope(|scope| {
        let mut workers = vec![];
        let one = |n: usize| -> Result<(), String> {
            let (offset, reverse) = pairing(n, paired);
            let seed = seed.wrapping_add(offset);
            let mut seats = seats.clone();
            if reverse {
                seats.reverse()
            }
            let mut selected = data.clone();
            if duel && map == "random" {
                selected.select_duel(&map, seed)?;
            }
            let game = Game::new(selected, duel, seats.len(), seed);
            let label = format!("{mode}-{seed}{}", if reverse { "-swap" } else { "" });
            let mut s = Session::open(game, seed, &dungeon, seats, true, label.clone())?;
            let Input::Start {
                stage: selected, ..
            } = &mut s.tape.actions[0]
            else {
                return Err("session missing start".into());
            };
            *selected = stage;
            while s.game.result.is_none() {
                if s.game.turn > 10000 {
                    return Err(format!("unfinished match: {label}"));
                }
                s.poll(true, s.game.r().batch_ms)?;
            }
            // Only the final state is compared. Release the last flight before replay.
            s.game.events = Vec::new();
            let file = save_new(&label, &s.tape)?;
            let replay = Tape::load(&file)?.verify()?;
            let g = &s.game;
            if g.result != replay.result
                || g.turn != replay.turn
                || g.stats != replay.stats
                || g.counts != replay.counts
                || g.ground.tiles != replay.ground.tiles
                || serde_json::to_vec(&g.units).unwrap()
                    != serde_json::to_vec(&replay.units).unwrap()
            {
                return Err(format!("replay mismatch: {file}"));
            }
            drop(replay);
            if !summary_only {
                if s.failures > 0 {
                    eprintln!("{label}: {} process failures", s.failures)
                }
                let arena = if duel {
                    format!(" map={}", g.map().name)
                } else {
                    String::new()
                };
                println!(
                    "{file} winner={} turns={}{arena} verified",
                    g.result.unwrap(),
                    g.turn
                );
            }
            totals
                .lock()
                .map_err(|_| "worker stopped")?
                .record(&s, reverse);
            Ok(())
        };
        for job in 0..jobs.min(count) {
            workers.push(scope.spawn(move || (job..count).step_by(jobs).try_for_each(one)))
        }
        for w in workers {
            w.join().map_err(|_| "worker stopped")??;
        }
        Ok::<_, String>(())
    })?;
    let mut totals = totals.into_inner().map_err(|_| "worker stopped")?;
    let wins = totals.wins;
    println!(
        "{mode}: {count} verified, wins={wins:?}, mean turns={:.2}",
        totals.turns as f64 / count as f64
    );
    if duel {
        println!("maps={:?}", totals.maps);
        println!(
            "first={}/{count} swapped={paired} first_win_rate={:.2}% map={map} seeds={}",
            totals.first,
            100. * totals.first as f64 / count as f64,
            if paired { count.div_ceil(2) } else { count }
        );
    } else {
        println!(
            "dungeon={dungeon} win_rate={:.2}% max_rounds={} difficulty={difficulty}",
            100. * wins[0] as f64 / count as f64,
            totals.max_rounds
        );
        for index in 1..=data.dungeon.stages.len() {
            let (played, mean) = totals.stage_rounds(index);
            let number = if stage == 0 { index } else { stage };
            let mean = mean.map_or_else(|| "n/a".into(), |n| format!("{n:.2}"));
            println!("stage={number} played={played} mean_rounds={mean}");
        }
    }
    if !ignore.is_empty() {
        println!("ignore={ignore}");
    }
    for (i, s) in totals.stats.iter().enumerate() {
        println!(
            "p{i} wins={:.2}% {s:?}",
            100. * wins[if duel { i } else { 0 }] as f64 / count as f64
        )
    }
    let timeouts: usize = totals.stats.iter().map(|s| s.timeouts).sum();
    println!(
        "bot_errors={} rejected={} process_failures={} timeouts={timeouts}",
        totals.rejected + totals.failures,
        totals.rejected,
        totals.failures
    );
    for key in ["unwarned", "shots", "high", "invalid"] {
        totals.counts.entry(key.into()).or_default();
    }
    println!("events={:?}", totals.counts);
    Ok(())
}
fn save_new(label: &str, tape: &Tape) -> Result<String, String> {
    use std::io::{ErrorKind, Write};
    std::fs::create_dir_all("replays").map_err(|e| e.to_string())?;
    for n in 0.. {
        let suffix = if n == 0 {
            String::new()
        } else {
            format!("-{n}")
        };
        let path = format!("replays/{label}{suffix}.json");
        match std::fs::File::create_new(&path) {
            Ok(mut file) => {
                file.write_all(&serde_json::to_vec(tape).unwrap())
                    .map_err(|e| e.to_string())?;
                return Ok(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    unreachable!()
}
