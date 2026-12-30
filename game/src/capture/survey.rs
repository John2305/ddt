//! Capture actual menu navigation, stage heads, unit lists and results in
//! one bounded graphics run. Skip animation time between sampled positions.
//! All choices, AI processes and tapes use the normal client.
use super::*;
use crate::Page;
use std::io::Write;

const RUNS: [(&str, u64); 8] = [
    ("jungle", 57),
    ("temple", 801),
    ("letters", 901),
    ("tower", 1001),
    ("orchard", 1101),
    ("harbor", 1201),
    ("kiln", 1251),
    ("bowl", 1307),
];

#[derive(Default)]
pub(super) struct Survey {
    run: usize,
    tag: String,
    start: u32,
}

impl Survey {
    pub(super) fn input(
        &mut self,
        client: &mut Client,
        film: &mut Film,
    ) -> Result<Option<KeyCode>, String> {
        use KeyCode::*;
        if let Some(e) = &client.error {
            return Err(e.clone());
        }
        let frame = film.passed;
        let live = client.mode.as_ref();
        let current = live.map(|m| m.game());
        let target = RUNS.get(self.run);
        let id = target.map_or("replay", |v| v.0);
        let tag = if client.menu.page == Page::Result {
            format!("{id} result")
        } else if let Some(g) = current {
            format!(
                "{id} {} {}",
                g.map().name,
                if g.selecting() { "cards" } else { "play" }
            )
        } else {
            format!("{id} {:?}", client.menu.page)
        };
        if tag != self.tag {
            self.tag = tag;
            self.start = frame;
            if let Some(log) = &mut film.journey.trace {
                writeln!(log, "{frame:05} VIEW {}", self.tag).map_err(|e| e.to_string())?;
                log.flush().map_err(|e| e.to_string())?;
            }
        }
        let elapsed = frame - self.start;
        if client.menu.page == Page::Result {
            if elapsed == 20 {
                if self.run == RUNS.len() {
                    film.frames = film.frames.min(film.ordered + 3);
                    println!(
                        "Survey complete in {} at frame {frame}",
                        client.canvas.language.code()
                    );
                } else {
                    self.run += 1;
                    return Ok(Some(Escape));
                }
            }
            return Ok(None);
        }
        if let Some(g) = current {
            if g.result.is_some() || g.selecting() && elapsed < 12 {
                return Ok(None);
            }
            if elapsed == 2 {
                return Ok(Some(Digit4));
            }
            if !g.selecting() && elapsed == 11 {
                return Ok(Some(client.menu.prefs.keys.0[7]));
            }
            if elapsed > 22 {
                let stage = g.stage;
                for _ in 0..16 {
                    let m = client.mode.as_ref().ok_or("Missing match")?;
                    let game = m.game();
                    if m.human() {
                        return Err("Expected a spectator match".into());
                    }
                    if game.stage != stage
                        || game.result.is_some()
                        || client.menu.page == Page::Result
                    {
                        break;
                    }
                    let mut k = ButtonInput::default();
                    if client.show.is_some() {
                        k.press(KeyP);
                    }
                    let previous = game.action_id;
                    let polling = client.show.is_none() && client.delay <= 0.;
                    client.tick(&k, false, Vec2::ZERO, 0., 1.)?;
                    // Let a live bot answer without a spin loop.
                    if polling
                        && client
                            .mode
                            .as_ref()
                            .is_some_and(|m| m.game().action_id == previous)
                    {
                        break;
                    }
                }
            }
            return Ok(None);
        }
        let m = &mut client.menu;
        if let Some(&(map, seed)) = target {
            if m.page == Page::Title {
                let basic = m
                    .bots
                    .iter()
                    .position(|b| b.name == "Basic")
                    .ok_or("Missing Basic")?
                    + 1;
                m.slots = [basic; 3];
                m.next_seed = Some(seed);
                if map == "bowl" {
                    m.load_arenas()?;
                    m.arena = m
                        .arenas
                        .iter()
                        .position(|a| a.id == map)
                        .ok_or("Missing arena")?;
                    m.goal = 1;
                    if elapsed == 5 {
                        return Ok(Some(ArrowDown));
                    }
                } else {
                    m.dungeon = m
                        .dungeons
                        .iter()
                        .position(|v| v == map)
                        .ok_or("Missing dungeon")?;
                }
            }
        } else if m.page == Page::Title && matches!(elapsed, 4 | 8 | 12) {
            return Ok(Some(ArrowDown));
        }
        if elapsed == 16
            && matches!(
                m.page,
                Page::Title | Page::Atlas | Page::Seats | Page::Archive
            )
        {
            return Ok(Some(Enter));
        }
        if elapsed > 60 {
            return Err(format!("No transition at {}", self.tag));
        }
        Ok(None)
    }
}
