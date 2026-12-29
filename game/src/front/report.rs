use super::*;
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Arc};

pub struct Highlight {
    pub before: Game,
    pub after: Game,
    pub value: i32,
    pub angle: i32,
    pub power: i32,
    pub facing: Facing,
}
#[derive(Default, Clone)]
pub struct Totals {
    pub best: Option<Arc<Highlight>>,
    pub boosts: [Vec<String>; 3],
}
#[derive(Default)]
pub struct Report {
    pub totals: Totals,
    pub checkpoint: Totals,
    pub prefix: usize,
    pub playing: bool,
    pub replay_path: Option<String>,
    pub new_best: bool,
    pub saved: bool,
    pub intermission: Option<f64>,
}
impl Report {
    pub fn note(
        &mut self,
        before: &Game,
        after: &Game,
        submitted: Option<&Input>,
        tape_len: usize,
    ) {
        let i = before.current;
        if before.selecting() && i < before.seats {
            if let Some(id) = after.chosen.get(i) {
                self.totals.boosts[i].push(id.clone());
            }
        }
        if i < before.seats
            && let Some(Input::Do {
                action:
                    Action::Shoot {
                        angle,
                        power,
                        facing,
                    },
                ..
            }) = submitted
        {
            let value = after.stats[i].damage - before.stats[i].damage;
            if self
                .totals
                .best
                .as_ref()
                .is_none_or(|best| value > best.value)
            {
                self.totals.best = Some(Arc::new(Highlight {
                    before: before.clone(),
                    after: after.clone(),
                    value,
                    angle: *angle,
                    power: *power,
                    facing: *facing,
                }));
            }
        }
        if before.stage != after.stage {
            self.checkpoint = self.totals.clone();
            self.prefix = tape_len;
        }
    }
    pub fn replay_best(&mut self, show: &mut Option<Playback>, h: &mut Hud) {
        let Some(best) = &self.totals.best else {
            return;
        };
        h.paused = false;
        h.ruler = false;
        h.reset(&best.before);
        h.pan = [0.; 2];
        h.free = 0.;
        h.angle = best.angle as f64;
        h.last[best.before.current] = best.power;
        h.facing = best.facing;
        h.speed = 1;
        self.playing = true;
        *show = Some(Playback::from_action(
            best.before.clone(),
            &best.after,
            1.,
            true,
        ));
    }
}
pub struct Recording {
    pub name: String,
    label: std::sync::OnceLock<Option<String>>,
}
impl Recording {
    pub fn label(&self, c: &Canvas, m: &Menu) -> Option<&str> {
        self.label
            .get_or_init(|| {
                // Only read files as their row becomes visible. An old or incomplete
                // recording still has a selectable filename and a detailed open error.
                use std::io::Read;
                let path = Path::new("replays").join(&self.name);
                let file = fs::File::open(path).ok()?;
                if file.metadata().ok()?.len() > 2 * 1024 * 1024 {
                    return None;
                }
                let mut bytes = Vec::new();
                file.take(2 * 1024 * 1024).read_to_end(&mut bytes).ok()?;
                let v: Value = serde_json::from_slice(&bytes).ok()?;
                let first = &v["actions"][0];
                let seats = first["seats"].as_u64()?;
                if first["duel"].as_bool()? {
                    let map = first["duel_map"].as_str().unwrap_or_default();
                    let name = m
                        .arenas
                        .iter()
                        .find(|a| a.id == map)
                        .map(|a| a.title.clone())
                        .unwrap_or_else(|| c.word("duel"));
                    let series = Series::load(&v["display"]["series"]).unwrap_or_default();
                    let round = c
                        .word("duel_round")
                        .replace("{0}", &series.round().to_string());
                    Some(format!(
                        "{name}    ·    {}    ·    {round}    {} : {}",
                        c.word(series.key()),
                        series.wins[0],
                        series.wins[1]
                    ))
                } else {
                    let id = first["dungeon"].as_str()?;
                    let chapter = m
                        .dungeons
                        .iter()
                        .position(|v| v == id)
                        .map(|i| m.chapters[i].title.clone())
                        .unwrap_or_else(|| c.word("campaign"));
                    let difficulty = if first["hard"] == true {
                        "hard"
                    } else {
                        "normal"
                    };
                    Some(format!(
                        "{chapter}    ·    {}    ·    {} {seats}",
                        c.word(difficulty),
                        c.word("seats")
                    ))
                }
            })
            .as_deref()
    }
}
pub fn replay_list() -> Vec<Recording> {
    let mut files = Vec::new();
    if let Ok(dir) = fs::read_dir("replays") {
        for entry in dir.flatten() {
            let path = entry.path();
            if !entry.file_type().is_ok_and(|ft| ft.is_file())
                || !path.extension().is_some_and(|s| s == "json")
            {
                continue;
            }
            let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
                continue;
            };
            let when = entry.metadata().ok().and_then(|m| m.modified().ok());
            files.push((when, name.to_owned()))
        }
    }
    files.sort_by(|a, b| b.cmp(a));
    files
        .into_iter()
        .map(|(_, name)| Recording {
            name,
            label: Default::default(),
        })
        .collect()
}
pub fn decode(file: &str) -> Result<(Tape, Game, [&'static str; 3], Series), String> {
    let bytes = fs::read(file).map_err(|e| format!("{file}  {e}"))?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{file}  {e}"))?;
    let meta = &v["display"];
    let mut seats = MEMBERS;
    for (i, member) in seats.iter_mut().enumerate() {
        if let Some(id) = meta["members"][i].as_str()
            && let Some(&name) = MEMBERS.iter().find(|&&s| s == id)
        {
            *member = name;
        }
    }
    let series = Series::load(&meta["series"]).unwrap_or_default();
    let ice = meta["friendly_ice"].as_bool();
    let tape: Tape = serde_json::from_value(v).map_err(|e| format!("{file}  {e}"))?;
    match tape.actions.first() {
        Some(Input::Start { duel, seats, .. })
            if (if *duel {
                *seats == 2
            } else {
                (1..=3).contains(seats)
            }) =>
        {
            ()
        }
        _ => return Err(format!("{file}  invalid seats")),
    }
    let mut game = tape.start()?;
    if matches!(
        tape.actions.first(),
        Some(Input::Start {
            friendly_ice: None,
            ..
        })
    ) && let Some(enabled) = ice
    {
        game.data.r.friendly_ice = enabled;
    }
    Ok((tape, game, seats, series))
}
fn save_match(s: &Session, h: &Hud) -> Result<(), String> {
    let mut record = serde_json::to_value(&s.tape).map_err(|e| e.to_string())?;
    record["display"] = json!({"members":h.members});
    if s.game.duel {
        record["display"]["series"] = h.series.record();
    }
    fs::create_dir_all("replays").map_err(|e| e.to_string())?;
    let kind = if s.game.duel { "duel" } else { "dungeon" };
    let mut id = s.tape.seed;
    let path = loop {
        let path = format!("replays/{kind}-{id}.json");
        if !Path::new(&path).exists() {
            break path;
        }
        id = id.wrapping_add(1);
    };
    let data = serde_json::to_vec(&record).map_err(|e| e.to_string())?;
    use std::io::Write;
    fs::File::create_new(&path)
        .and_then(|mut f| f.write_all(&data))
        .map_err(|e| format!("{path}  {e}"))
}

impl Client {
    pub fn finish_match(&mut self) -> Result<(), String> {
        if self.menu.page == Page::Result {
            return Ok(());
        }
        self.h.toast = None;
        self.h.signal = None;
        self.h.ruler = false;
        self.menu.open(Page::Result, 1);
        if let Some(Mode::Live(s)) = &self.mode {
            let g = &s.game;
            if g.duel
                && self.menu.seats[..2].iter().all(|&i| i != 0)
                && !self.h.series.scored(g.result.unwrap()).finished()
            {
                self.report.intermission = Some(3.6);
            }
            if !g.duel {
                let cleared = g.stage + usize::from(g.result == Some(0));
                let id = self.menu.record_key();
                self.report.new_best = self.menu.prefs.score(&id, cleared, g.turn);
                self.keep_settings()?;
            }
            if self.menu.local {
                save_match(s, &self.h)?;
                self.report.saved = true;
            }
        }
        Ok(())
    }
    pub fn result_input(&mut self, k: &ButtonInput<KeyCode>, dt: f64) -> Result<(), String> {
        let dir = axis(k, ArrowLeft, ArrowRight, true) + axis(k, ArrowUp, ArrowDown, true);
        if dir != 0 || k.just_pressed(Enter) || self.menu.row != 1 {
            self.report.intermission = None;
        }
        if dir != 0 {
            self.menu.row = cycle(self.menu.row, dir.signum(), 3);
            if self.menu.row == 0 && self.report.totals.best.is_none() {
                self.menu.row = cycle(0, dir.signum(), 3)
            }
        }
        if k.just_pressed(Escape) {
            self.home();
            return Ok(());
        }
        let auto = self.report.intermission.as_mut().is_some_and(|left| {
            *left -= dt;
            *left <= 0.
        });
        if auto || k.just_pressed(Enter) {
            match self.menu.row {
                0 => {
                    self.report.replay_best(&mut self.show, &mut self.h);
                    self.canvas.lens.initialized = false;
                }
                1 => {
                    if let Some(path) = self.report.replay_path.clone() {
                        return self.replay(&path, self.h.speed);
                    }
                    if let Some(Mode::Live(s)) = &self.mode
                        && s.game.duel
                    {
                        let series = self.h.series.scored(s.game.result.unwrap());
                        if !series.finished() {
                            return self.begin_round(series);
                        }
                    }
                    return self.begin_game();
                }
                _ => self.home(),
            }
        }
        Ok(())
    }
}
