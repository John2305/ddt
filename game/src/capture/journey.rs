//! Log the live presentation clock, including AI waits and animation tails.
//! This observer records metadata only when requested by a capture.
use super::*;
use std::io::Write;

#[derive(Default)]
pub(super) struct Journey {
    pub stop: bool,
    pub trace: Option<std::io::BufWriter<std::fs::File>>,
    pub last: Option<(usize, u64, usize, bool)>,
    pub finished: bool,
}

impl Journey {
    pub(super) fn observe(&mut self, client: &Client, frame: u32, seconds: f64) -> bool {
        if self.trace.is_none() && !self.stop {
            return false;
        }
        if let Some(e) = &client.error {
            panic!("Capture failed: {e}");
        }
        let Some(m) = client.mode.as_ref() else {
            return false;
        };
        let play = client.show.as_ref();
        let g = play.map_or_else(|| m.game(), |s| &s.before);
        let key = (g.stage, g.action_id, g.current, play.is_some());
        if self.finished && g.result.is_none() {
            self.finished = false;
        }
        if let Some(f) = &mut self.trace {
            if self.last != Some(key) {
                self.last = Some(key);
                let a = g.actor();
                let kind = if g.selecting() {
                    "choice"
                } else if a.human() {
                    "player"
                } else {
                    &a.kind
                };
                let action = play.map_or_else(
                    || a.next_move.as_str(),
                    |s| {
                        s.attack.as_ref().map_or_else(
                            || {
                                if s.motion.plane {
                                    "plane"
                                } else if !s.motion.paths.is_empty() {
                                    "fire"
                                } else {
                                    "travel"
                                }
                            },
                            |attack| attack.skill.as_str(),
                        )
                    },
                );
                let event = play.map_or_else(
                    || {
                        g.events
                            .iter()
                            .filter_map(|e| e["kind"].as_str())
                            .filter(|kind| kind.starts_with("hand_"))
                            .collect::<Vec<_>>()
                            .join(" ")
                    },
                    |s| {
                        s.cues
                            .iter()
                            .filter(|c| {
                                matches!(
                                    c.kind(),
                                    "damage"
                                        | "heal"
                                        | "down"
                                        | "spawn"
                                        | "cage"
                                        | "release"
                                        | "interrupt"
                                        | "clear"
                                        | "freeze"
                                        | "pickup"
                                        | "thaw"
                                        | "revive"
                                        | "breath"
                                        | "drill"
                                        | "ricochet"
                                        | "survive"
                                        | "shield"
                                        | "teleport"
                                        | "card_collapse"
                                        | "court_flip"
                                        | "joker_swap"
                                        | "joker_last"
                                        | "result"
                                )
                            })
                            .map(|c| {
                                format!(
                                    "{}:{}:{}",
                                    c.kind(),
                                    c.target(),
                                    c.event["value"].as_i64().unwrap_or_default()
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(" ")
                    },
                );
                writeln!(
                    f,
                    "{frame:05} {seconds:07.3} S{} T{} {} {kind} {action} {event}",
                    g.stage + 1,
                    g.turn,
                    if play.is_some() { ">" } else { "." }
                )
                .unwrap();
            }
        }
        let done = client.menu.page == crate::Page::Result && g.result.is_some() && play.is_none();
        if done && !self.finished {
            self.finished = true;
            println!(
                "Result {:?} at {seconds:.3} seconds, frame {frame}, stage {}, turn {}, score {:?}, saved {}",
                g.result,
                g.stage + 1,
                g.turn,
                g.stats
                    .iter()
                    .map(|s| (s.damage, s.healing, s.downs))
                    .collect::<Vec<_>>(),
                client.report.saved
            );
            if let Some(f) = &mut self.trace {
                writeln!(
                    f,
                    "{frame:05} {seconds:07.3} END {:?} turns {}",
                    g.result, g.turn
                )
                .unwrap();
                f.flush().unwrap();
            }
            return self.stop && client.report.intermission.is_none();
        }
        false
    }
}

// Drive the very same buttons as a player. The inspection folder must
// contain the example opponent. An AI may not be replaced silently.
pub(super) fn start(client: &mut Client, seed: u64, speed: u32) -> Result<Script, String> {
    use KeyCode::*;
    let m = &mut client.menu;
    let basic = m
        .bots
        .iter()
        .position(|b| b.name == "Basic")
        .ok_or("Basic is missing")?
        + 1;
    m.slots = [0, basic, basic];
    m.next_seed = Some(seed);
    let mut script = Vec::new();
    let mut key = |at: f64, k| script.push((at, k, at + 0.054));
    key(1.24, Enter);
    key(2.23, Enter);
    key(2.64, ArrowDown);
    for j in 0..basic {
        key(2.88 + j as f64 * 0.15, ArrowRight);
    }
    let t = 3.08 + basic as f64 * 0.15;
    key(t, ArrowUp);
    key(t + 0.33, Enter);
    key(
        t + 0.56,
        match speed {
            4 => Digit4,
            2 => Digit2,
            _ => Digit1,
        },
    );
    Ok(script)
}

pub(super) fn seek(client: &mut Client, stage: usize, turn: u64) -> Result<(), String> {
    for _ in 0..100_000 {
        let g = client.mode.as_ref().ok_or("No replay")?.game();
        if client.show.is_none() && g.stage + 1 >= stage && g.turn >= turn {
            client.canvas.lens.initialized = false;
            return Ok(());
        }
        if g.result.is_some() && client.show.is_none() {
            return Err(format!("Replay ends before stage {stage}, turn {turn}"));
        }
        let mut keys = ButtonInput::default();
        if client.show.is_some() {
            keys.press(KeyCode::KeyP)
        }
        client.tick(&keys, false, Vec2::ZERO, 0., 6.)?;
    }
    Err("Replay seek timed out".into())
}

pub(super) fn versus(
    client: &mut Client,
    seed: u64,
    map: &str,
    best: u8,
    speed: u32,
) -> Result<Script, String> {
    use KeyCode::*;
    let m = &mut client.menu;
    let basic = m
        .bots
        .iter()
        .position(|b| b.name == "Basic")
        .ok_or("Basic is missing")?
        + 1;
    m.slots = [0, basic, basic];
    m.next_seed = Some(seed);
    m.load_arenas()?;
    let count = m
        .arenas
        .iter()
        .position(|a| a.id == map)
        .ok_or("Unknown duel map")?;
    let mut script = vec![];
    let mut key = |t: f64, k| script.push((t, k, t + 0.056));
    key(0.91, ArrowDown);
    key(1.32, Enter);
    key(1.78, ArrowDown);
    for j in 0..basic {
        key(1.96 + j as f64 * 0.15, ArrowRight);
    }
    let mut t = 2.04 + basic as f64 * 0.15;
    for _ in 0..4 {
        key(t, ArrowDown);
        t += 0.12;
    }
    for _ in 0..count {
        key(t, ArrowRight);
        t += 0.35;
    }
    t += 0.37;
    key(t, ArrowDown);
    match best {
        1 => key(t + 0.21, ArrowLeft),
        3 => (),
        5 => key(t + 0.21, ArrowRight),
        _ => return Err("Expected --best-of 1, 3 or 5".into()),
    }
    if best != 3 {
        t += 0.54;
    }
    key(t + 0.65, ArrowDown);
    key(t + 0.82, ArrowDown);
    key(t + 1.22, Enter);
    key(
        t + 3.47,
        match speed {
            4 => Digit4,
            2 => Digit2,
            _ => Digit1,
        },
    );
    Ok(script)
}

pub(super) fn archive(path: &str) -> Result<Script, String> {
    use KeyCode::*;
    let file = std::path::Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid replay name")?;
    let index = crate::front::replay_list()
        .iter()
        .position(|s| s.name == file)
        .ok_or("Replay missing from archive")?;
    let mut script = vec![];
    let mut key = |t: f64, k| script.push((t, k, t + 0.059));
    key(0.64, ArrowDown);
    key(0.84, ArrowDown);
    key(1.0, ArrowDown);
    key(1.12, Enter);
    for i in 0..index {
        key(1.67 + 0.13 * i as f64, ArrowDown);
    }
    let t = 2.06 + 0.13 * index as f64;
    key(t, Enter);
    key(t + 3.6, Digit2);
    key(t + 5.68, Digit4);
    key(t + 7.9, Digit1);
    key(t + 9.16, Digit4);
    Ok(script)
}
