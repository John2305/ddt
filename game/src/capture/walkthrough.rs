//! Exercise the title and real controls without opening a native window.
use super::*;
use KeyCode::*;

fn tap(script: &mut Script, at: f64, key: KeyCode) {
    script.push((at, key, at + 0.054));
}

pub(super) fn keys() -> Script {
    let mut s = Vec::new();
    for (i, code) in [
        ArrowDown, ArrowDown, ArrowDown, ArrowDown, Enter, ArrowUp, ArrowUp, Enter,
    ]
    .into_iter()
    .enumerate()
    {
        tap(&mut s, 0.94 + 0.23 * i as f64, code);
    }
    let mut t = 2.95;
    for code in [
        KeyA, KeyD, KeyW, KeyS, KeyJ, KeyK, KeyL, KeyH, KeyU, KeyI, KeyO, KeyY, KeyG, KeyQ, KeyE,
        KeyR, KeyT, KeyB, KeyN, KeyM, KeyP, KeyF,
    ] {
        tap(&mut s, t, Enter);
        tap(&mut s, t + 0.36, code);
        tap(&mut s, t + 0.65, ArrowDown);
        t += 0.84;
    }
    for (offset, key) in [
        (0.55, ArrowUp),
        (0.83, Enter),
        (1.19, Enter),
        (1.96, KeyA),
        (2.76, ArrowDown),
        (3.25, Enter),
        (3.95, Escape),
        (4.31, Escape),
        (4.82, ArrowDown),
        (5.08, Enter),
    ] {
        tap(&mut s, t + offset, key);
    }
    s
}

pub(super) fn field(
    c: &mut Client,
    map: &str,
    seed: u64,
    hard: bool,
    clock: bool,
) -> Result<Script, String> {
    let mut s = vec![];
    let m = &mut c.menu;
    m.next_seed = Some(seed);
    let mut t = 1.04;
    if let Some(index) = m.dungeons.iter().position(|id| id == map) {
        tap(&mut s, t, Enter);
        t += 0.64;
        for _ in 0..index {
            tap(&mut s, t, ArrowRight);
            t += 0.26;
        }
        if hard {
            for code in [ArrowUp, ArrowRight, ArrowDown] {
                tap(&mut s, t, code);
                t += 0.3;
            }
        }
        tap(&mut s, t + 0.63, Enter);
        t += 1.48;
        if clock {
            for code in [ArrowUp, ArrowLeft, ArrowLeft, ArrowDown] {
                tap(&mut s, t, code);
                t += 0.2;
            }
        }
        tap(&mut s, t, Enter);
        tap(&mut s, t + 0.94, ArrowRight);
        tap(&mut s, t + 1.42, Enter);
    } else {
        m.load_arenas()?;
        let index = m
            .arenas
            .iter()
            .position(|a| a.id == map)
            .ok_or("Unknown map")?;
        tap(&mut s, t, ArrowDown);
        tap(&mut s, t + 0.39, Enter);
        t += 1.08;
        for code in [ArrowUp, ArrowUp, ArrowUp] {
            tap(&mut s, t, code);
            t += 0.17;
        }
        for _ in 0..index {
            tap(&mut s, t, ArrowRight);
            t += 0.33;
        }
        t += 0.49;
        for code in [ArrowDown, ArrowDown, ArrowDown, Enter] {
            tap(&mut s, t, code);
            t += 0.18;
        }
    }
    Ok(s)
}

// Wait for a keyboard turn. The opponents use their actual processes.
pub(super) fn play(c: &Client, now: f64, plane: bool) -> Option<Script> {
    let mode = c.mode.as_ref()?;
    let g = mode.game();
    if !mode.human() || g.selecting() || c.show.is_some() || c.h.entry.is_some() || c.h.paused {
        return None;
    }
    println!("Keyboard turn at {now:.3}s on {}", g.map().name);
    let mut s = Vec::new();
    let k = &c.menu.prefs.keys.0;
    if c.h.limit == 10 && !g.duel {
        tap(&mut s, now + 0.35, k[10]);
        tap(&mut s, now + 0.71, k[11]);
        tap(&mut s, now + 2.19, k[9]);
        tap(&mut s, now + 2.54, k[8]);
        tap(&mut s, now + 5.31, Escape);
        tap(&mut s, now + 6.46, Escape);
        s.push((now + 6.73, k[4], now + 10.07));
        return Some(s);
    }
    tap(&mut s, now + 0.27, k[0]);
    s.push((now + 0.56, k[1], now + 1.04));
    s.push((now + 1.30, k[7], now + 2.48));
    tap(&mut s, now + 2.67, k[14]);
    tap(&mut s, now + 3.07, k[if plane { 5 } else { 8 }]);
    if !plane {
        tap(&mut s, now + 3.42, k[9]);
    }
    s.push((now + 3.86, k[2], now + 4.37));
    s.push((now + 4.58, k[4], now + if plane { 5.64 } else { 6.12 }));
    tap(&mut s, now + 6.73, k[16]);
    if plane && g.duel {
        return Some(s);
    }
    tap(&mut s, now + 9.37, Escape);
    tap(&mut s, now + 9.88, ArrowDown);
    tap(&mut s, now + 10.31, Enter);
    tap(&mut s, now + 11.38, Escape);
    tap(&mut s, now + 11.71, ArrowUp);
    tap(&mut s, now + 12.04, Enter);
    Some(s)
}
