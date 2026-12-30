//! Reproducible captures of real routes. No rule state is fabricated.
//! In particular, seeking replays earlier choices and automatic waves.
use super::*;
use KeyCode::*;

pub(super) fn departure(
    client: &mut Client,
    theme: &str,
    seed: u64,
    bots: bool,
    save: bool,
) -> Result<Script, String> {
    if save {
        client.restore_settings();
    }
    let m = &mut client.menu;
    let basic = m
        .bots
        .iter()
        .position(|b| b.name == "Basic")
        .ok_or("Missing Basic")?
        + 1;
    m.slots = [if bots { basic } else { 0 }, basic, basic];
    m.trip.prepare()?;
    m.trip.enabled = false;
    m.trip.index = m
        .trip
        .themes
        .iter()
        .position(|s| s == theme)
        .ok_or("Unknown expedition theme")?;
    let saves = !m.trip.saves.is_empty();
    let mut script = Vec::new();
    let mut tap = |at: f64, key| script.push((at, key, at + 0.052));
    tap(0.64, ArrowDown);
    tap(0.82, ArrowDown);
    tap(1.27, Enter);
    if saves {
        tap(1.66, ArrowUp);
    }
    tap(2.26, ArrowUp);
    tap(2.47, ArrowUp);
    let digits = [
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ];
    let mut t = 2.75;
    for n in seed.to_string().bytes() {
        tap(t, digits[(n - b'0') as usize]);
        t += 0.12;
    }
    for (offset, key) in [
        (0.4, ArrowDown),
        (0.7, Enter),
        (1.47, Enter),
        (2.13, ArrowRight),
        (2.66, Enter),
        (3.62, Backspace),
        (4.05, Escape),
        (4.38, ArrowDown),
        (4.77, Enter),
        (5.83, Enter),
    ] {
        tap(t + offset, key);
    }
    if save && !bots {
        // The player pauses, writes a checkpoint, and resumes it from Home.
        for (offset, key) in [
            (6.72, Escape),
            (7.05, ArrowDown),
            (7.95, Enter),
            (8.5, ArrowDown),
            (8.71, ArrowDown),
            (9.12, Enter),
            (10.21, Enter),
        ] {
            tap(t + offset, key);
        }
        t += 4.8;
    }
    if !bots {
        let journal = m.prefs.keys.0[18];
        let turn = m.prefs.keys.0[1];
        tap(t + 7.46, turn);
        tap(t + 8.41, turn);
        script.push((t + 6.6, journal, t + 9.24));
        script.push((t + 9.8, Enter, t + 9.853));
        script.push((t + 11.45, Enter, t + 11.503));
    }
    Ok(script)
}

/// Use the same hit regions and button edges as a physical mouse. Leave
/// the rail while charging to check that releasing outside it still fires.
pub(super) fn mouse_aim(c: &mut Client, t: f64, dt: f64) {
    let Some(&(at, until, x, y)) = [
        (0., 0.08, 388., 679.),
        (0.28, 0.77, 470., 679.),
        (1.04, 1.77, 473., 643.),
    ]
    .iter()
    .rev()
    .find(|v| v.0 <= t) else {
        return;
    };
    let pos = if t > 1.38 {
        Vec2::new(740., 460.)
    } else {
        Vec2::new(x, y)
    };
    c.pointer.set(Some(pos), t - at < dt, t < until);
}

/// Measure the actual 1x presentation, including decision cadence and all
/// automatic turns. Count the release of a shot, not every pellet in a burst.
pub(super) fn cadence(c: &mut Client) -> Result<(), String> {
    if c.h.speed != 1 {
        return Err("Use normal speed".into());
    }
    let keys = ButtonInput::default();
    let dt = Duration::from_secs_f64(1. / 60.).as_secs_f64();
    for _ in 0..WARM {
        c.drive(&keys, Vec2::ZERO, 0., 0.)?;
    }
    let mut shots: [Vec<u32>; 3] = Default::default();
    let mut turns: [Vec<u32>; 3] = Default::default();
    let mut last_turn = None;
    let mut seen = None;
    let mut wave = None;
    let mut waves = Vec::new();
    let mut end = None;
    for f in 1..=600_000u32 {
        c.drive(&keys, Vec2::ZERO, 0., dt)?;
        let g = c.mode.as_ref().ok_or("No game")?.game();
        if let Some(p) = c.show.as_ref() {
            let a = &p.before;
            if p.cues.iter().any(|e| e.kind() == "wave_start") {
                wave.get_or_insert(f);
            }
            if p.time >= 0.
                && a.current < a.seats
                && seen != Some((a.stage, a.action_id))
                && p.cues.iter().any(|e| e.kind() == "fire")
                && !p.motion.plane
                && !p.cues.iter().any(|e| e.kind() == "flare")
            {
                shots[a.current].push(f);
                seen = Some((a.stage, a.action_id));
            }
        } else {
            if let Some(start) = wave.take() {
                waves.push(f - start);
            }
            if !g.selecting()
                && !g.automatic()
                && g.result.is_none()
                && g.current < g.seats
                && last_turn != Some((g.stage, g.turn, g.current))
            {
                turns[g.current].push(f);
                last_turn = Some((g.stage, g.turn, g.current));
            }
        }
        if matches!(c.menu.page, crate::Page::Result) {
            let finish = *end.get_or_insert(f);
            if c.h.tribute > 0. {
                continue;
            }
            let gaps = |a: &Vec<u32>| {
                (
                    a.len(),
                    a.first().copied().unwrap_or_default(),
                    a.last().copied().unwrap_or_default(),
                )
            };
            println!(
                "End frame {finish}, summary frame {f}, waves {} longest {} frames, shots (count, first, last) {:?}, turns {:?}",
                waves.len(),
                waves.iter().max().unwrap_or(&0),
                shots.each_ref().map(gaps),
                turns.each_ref().map(gaps)
            );
            return Ok(());
        }
    }
    Err("Unfinished replay".into())
}

/// Pause immediately before a hand input from a real tape. The public paint
/// choice is also useful on runs whose controller never picks up the pen.
fn hand_slot(c: &Client, which: &str) -> Option<usize> {
    use ddt_core::Action;
    use ddt_protocol::Input;
    let crate::Mode::Replay { game, tape, index } = c.mode.as_ref()? else {
        return None;
    };
    if c.show.is_some()
        || game.automatic()
        || game.selecting()
        || game.result.is_some()
        || game.current >= game.seats
        || !game.actor().alive()
    {
        return None;
    }
    if let Some(Input::Do {
        action: Action::Hand { command, index },
        ..
    }) = tape.actions.get(*index)
        && command == which
    {
        return Some(*index);
    }
    if which != "paint" || game.fallback_discard().is_some() {
        return None;
    }
    let view = crate::expedition::view(game);
    let hand = &view["hand"];
    hand["paint_options"]
        .as_array()?
        .iter()
        .enumerate()
        .filter(|(_, s)| s.is_string())
        .max_by_key(|(i, _)| (hand["play_after_paint"][*i].is_string(), *i))
        .map(|(i, _)| i)
}

/// Resume at a keyboard decision without changing the original replay or
/// feeding the viewer private bot data. Use the normal session input path.
pub(super) fn local_hand(c: &mut Client, which: &str) -> Result<Script, String> {
    let slot = hand_slot(c, which).ok_or("No such hand input")?;
    let Some(crate::Mode::Replay {
        game,
        mut tape,
        index,
    }) = c.mode.take()
    else {
        return Err("Expected a replay".into());
    };
    tape.actions.truncate(index);
    let seats = game.seats;
    let mut s = ddt_protocol::Session::open(
        *game,
        tape.seed,
        "expedition",
        (0..seats).map(|_| None).collect(),
        false,
        "local".into(),
    )?;
    s.tape = tape;
    c.mode = Some(crate::Mode::Live(Box::new(s)));
    c.h.replay = false;
    c.h.watching = false;
    c.h.hand = 0;
    c.h.controllers = Default::default();
    c.report.replay_path = None;
    let bind = &c.menu.prefs.keys.0;
    let mut keys = vec![];
    let mut at = 0.92;
    for _ in 0..slot {
        keys.push((at, bind[1], at + 0.05));
        at += 0.24;
    }
    if which == "paint" {
        keys.push((0.55, bind[7], at + 0.65));
    }
    let key = bind[if which == "paint" { 21 } else { 20 }];
    keys.push((at + 1.37, key, at + 1.43));
    Ok(keys)
}

pub(super) fn seek(
    c: &mut Client,
    cue: Option<&str>,
    prompt: Option<&str>,
    stop: usize,
    occurrence: usize,
) -> Result<(), String> {
    let mut n = 0;
    for _ in 0..100_000 {
        let g = c.mode.as_ref().ok_or("Missing replay")?.game();
        let position = g.data.expedition.as_deref().map_or(g.stage, |e| e.position) + 1;
        let start = if let Some(kind) = cue {
            c.show
                .as_ref()
                .is_some_and(|p| p.cues.iter().any(|a| a.kind() == kind))
        } else if let Some(which) = prompt.and_then(|s| s.strip_prefix("hand_")) {
            hand_slot(c, which).is_some()
        } else if let Some(choice) = prompt {
            c.show.is_none()
                && g.data
                    .expedition
                    .as_deref()
                    .is_some_and(|e| g.selecting() && e.choice == choice)
        } else {
            c.show.is_none() && !g.selecting()
        };
        if start && position >= stop {
            n += 1;
            if n >= occurrence {
                c.canvas.lens.initialized = false;
                c.delay = if g.selecting() { 2.85 } else { 0.64 };
                println!(
                    "At stop {position}, turn {}, action {}",
                    g.turn, g.action_id
                );
                return Ok(());
            }
        }
        if g.result.is_some() && c.show.is_none() {
            break;
        }
        let mut keys = ButtonInput::default();
        if c.show.is_some() {
            keys.press(KeyP);
        }
        c.delay = 0.;
        c.tick(&keys, false, Vec2::ZERO, 0., 1.)?;
    }
    Err(format!(
        "No such replay moment at stop {stop}: {cue:?} {prompt:?}"
    ))
}

/// Measure actual display waits at regular spectator speed. No renderer,
/// speaker, or file writes are needed to inspect a finished replay.
pub(super) fn inspect(c: &mut Client) -> Result<(), String> {
    let mut frames = 0u64;
    let mut counts = std::collections::BTreeMap::<String, u64>::new();
    let mut times = std::collections::BTreeMap::<String, (u64, u64, u64)>::new();
    let mut turns = [None; 3];
    let mut gaps = [(0, 0); 3];
    let mut latest = None;
    let mut high = 0;
    let mut stage = usize::MAX;
    for _ in 0..100_000 {
        let g = c.mode.as_ref().ok_or("Missing game")?.game();
        if g.result.is_some() && c.show.is_none() {
            println!(
                "End result={:?} score={} turn={} frames={frames} waits={gaps:?} timings={times:?} events={counts:?}",
                g.result,
                g.expedition_score(),
                g.turn
            );
            return Ok(());
        }
        if stage != g.stage {
            stage = g.stage;
            let at = g.data.expedition.as_deref().map_or(stage, |e| e.position) + 1;
            println!(
                "S{} N{at} T{} {} F{frames}",
                stage + 1,
                g.turn,
                g.map().name
            );
        }
        if let Some(p) = &mut c.show {
            let mut group = "other";
            for e in &p.cues {
                let k = e.kind();
                *counts.entry(k.into()).or_default() += 1;
                if matches!(
                    k,
                    "wave_start" | "flare" | "takeoff" | "cage_shift" | "escape"
                ) || group == "other" && matches!(k, "fire" | "move" | "walk")
                {
                    group = k;
                }
                if !e.start.is_finite()
                    || !e.end.is_finite()
                    || e.start > e.end + 0.001
                    || e.end > p.duration + 0.001
                {
                    return Err(format!(
                        "Bad {k} cue: {}..{} of {}",
                        e.start, e.end, p.duration
                    ));
                }
            }
            let key = group.to_owned();
            let before = frames;
            while p.time < p.duration {
                p.advance(1. / 60., g);
                frames += 1;
                if frames - before > 3600 || !p.time.is_finite() {
                    return Err("Animation did not finish".into());
                }
            }
            let wait = frames - before;
            let entry = times.entry(key.clone()).or_default();
            entry.0 += 1;
            entry.1 += wait;
            entry.2 = entry.2.max(wait);
            if key == "wave_start" && wait > 180 || key == "flare" && wait > 52 {
                return Err(format!("{key} took {wait} frames"));
            }
            if wait > high {
                high = wait;
                println!("Longest T{} {key} {wait}", g.turn);
            }
            c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 0.)?;
            continue;
        }
        if g.selecting() {
            if let Some(e) = g.data.expedition.as_deref() {
                *counts.entry(format!("choice_{}", e.choice)).or_default() += 1;
            }
        } else if g.current < g.seats
            && !g.automatic()
            && latest != Some((g.stage, g.turn, g.current))
        {
            latest = Some((g.stage, g.turn, g.current));
            let who = g.current;
            if let Some(start) = turns[who] {
                gaps[who].0 += 1;
                gaps[who].1 += frames - start;
            }
            turns[who] = Some(frames);
        }
        frames += (c.delay * 60.).ceil().max(0.) as u64 + 1;
        c.delay = 0.;
        c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)?;
    }
    Err("Unfinished replay".into())
}

/// Export individual stills in one renderer, seeking from the beginning of
/// the actual tape each time. No shortcuts to the board state are used.
pub(super) const STRIDE: u32 = 8;
pub(super) struct Album {
    file: String,
    shots: Vec<(crate::Language, String, usize, Option<KeyCode>)>,
}
impl Album {
    pub(super) fn new(file: Option<String>, list: Option<String>) -> Result<Self, String> {
        let file = file.ok_or("Missing --replay")?;
        let mut shots = Vec::new();
        for spec in list.ok_or("Missing --shots")?.split(',') {
            let mut fields = spec.split(':');
            let lang =
                crate::Language::parse(fields.next().unwrap_or("")).ok_or("Missing language")?;
            let mark = fields
                .next()
                .ok_or("Expected a stop number, a choice, @event, tribute or result")?;
            let nth = fields
                .next()
                .unwrap_or("1")
                .parse::<usize>()
                .map_err(|_| "Expected a positive occurrence")?;
            let key = match fields.next() {
                Some("tab") => Some(Tab),
                Some("journal") => Some(KeyI),
                None => None,
                _ => return Err("Unknown overlay".into()),
            };
            if nth == 0 || fields.next().is_some() || shots.len() >= 60 || mark.is_empty() {
                return Err("Invalid shot list".into());
            }
            shots.push((lang, mark.to_owned(), nth, key));
        }
        Ok(Self { file, shots })
    }
    pub(super) fn len(&self) -> usize {
        self.shots.len()
    }
    pub(super) fn seek(&self, c: &mut Client, index: usize) -> Result<Option<KeyCode>, String> {
        let (lang, mark, nth, key) = &self.shots[index];
        println!("Frame {index} {} {mark} {nth} {key:?}", lang.code());
        c.menu.prefs.language = *lang;
        c.canvas.change_language(*lang);
        c.replay(&self.file, 1)?;
        match mark.as_str() {
            "result" | "tribute" => {
                for _ in 0..100_000 {
                    if c.menu.page == crate::Page::Result {
                        break;
                    }
                    let mut k = ButtonInput::default();
                    if c.show.is_some() {
                        k.press(KeyP);
                    }
                    let dt = if c.mode.as_ref().is_some_and(|m| m.game().result.is_some()) {
                        0.
                    } else {
                        6.
                    };
                    c.tick(&k, false, Vec2::ZERO, 0., dt)?;
                }
                if c.menu.page != crate::Page::Result {
                    return Err("Missing result".into());
                }
                if mark == "result" && c.h.tribute > 0. {
                    c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 5.)?;
                }
            }
            _ if mark.starts_with('@') => seek(c, Some(&mark[1..]), None, 1, *nth)?,
            _ => {
                if let Ok(i) = mark.parse::<usize>() {
                    seek(c, None, None, i, *nth)?
                } else {
                    seek(c, None, Some(mark), 1, *nth)?
                }
            }
        }
        if let Some(which) = mark.strip_prefix("hand_") {
            local_hand(c, which)?;
        }
        Ok(*key)
    }
}
