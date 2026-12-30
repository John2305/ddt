use super::*;
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Arc};

pub struct Highlight {
    pub before: Game,
    pub after: Game,
    pub value: i32,
    pub angle: i32,
    pub power: i32,
    pub previous: i32,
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
    pub(crate) saved_hud: Option<Box<Hud>>,
    pub replay_path: Option<String>,
    pub new_best: bool,
    pub saved: bool,
    pub intermission: Option<f64>,
}
impl Report {
    // Re-read the same seed, then replay the complete prefix. Re-entering
    // the room on a clone would roll the choices and apply healing twice.
    pub(crate) fn rebuild(
        tape: &Tape,
        limit: usize,
        stage: Option<usize>,
    ) -> Result<(Game, Self), String> {
        if limit == 0 || limit > tape.actions.len() {
            return Err("Missing replay prefix".into());
        }
        let mut game = tape.start()?;
        let mut index = 1;
        let mut last = [0; 3];
        let mut report = Self::default();
        for _ in 0..100_000 {
            if index == limit && stage.is_none_or(|n| game.stage == n) && game.result.is_none() {
                return Ok((game, report));
            }
            if game.result.is_some()
                || (index >= limit && !game.automatic())
                || stage.is_some_and(|n| game.stage > n)
            {
                break;
            }
            let before = game.clone();
            let action = (!before.automatic()).then(|| &tape.actions[index]);
            tape.next(&mut game, &mut index)?;
            report.note(&before, &game, action, index, &last);
            if before.stage != game.stage {
                last = [0; 3];
            } else if let Some(Input::Do {
                action: Action::Shoot { power, .. } | Action::Plane { power, .. },
                ..
            }) = action
                && before.current < game.seats
            {
                last[before.current] = *power;
            }
        }
        Err("The new rules do not reproduce this stage".into())
    }

    pub fn note(
        &mut self,
        before: &Game,
        after: &Game,
        submitted: Option<&Input>,
        tape_len: usize,
        last: &[i32; 3],
    ) {
        let i = before.current;
        if before.data.expedition.is_none() && before.selecting() && i < before.seats {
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
                    previous: last[i],
                    facing: *facing,
                }));
            }
        }
        if before.stage != after.stage {
            self.checkpoint = self.totals.clone();
            self.prefix = tape_len;
        }
    }
    pub fn playing(&self) -> bool {
        self.saved_hud.is_some()
    }
    pub fn restore(&mut self, h: &mut Hud) {
        if let Some(saved) = self.saved_hud.take() {
            *h = *saved;
        }
    }
    pub fn replay_best(&mut self, show: &mut Option<Playback>, h: &mut Hud) {
        let Some(best) = &self.totals.best else {
            return;
        };
        if self.playing() {
            return;
        }
        self.saved_hud = Some(Box::new(h.clone()));
        h.paused = false;
        h.ruler = false;
        h.reset(&best.before);
        h.pan = [0.; 2];
        h.free = 0.;
        h.angle = best.angle as f64;
        h.last[best.before.current] = best.power;
        h.older[best.before.current] = best.previous;
        h.facing = best.facing;
        h.speed = 1;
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
    label: [std::sync::OnceLock<Option<Caption>>; Language::ALL.len()],
}
struct Caption {
    description: String,
    summary: Option<(String, u64)>,
}
fn summary(c: &Canvas, v: &Value, duel: bool) -> Option<(String, u64)> {
    let result = v["result"].as_u64()?;
    let outcome = match (duel, result) {
        (false, 0) => c.word("win"),
        (false, 1) => c.word("loss"),
        (true, 2) => c.word("draw"),
        (true, 0..=1) => {
            let key = v["members"][result as usize].as_str()?;
            if !MEMBERS.contains(&key) {
                return None;
            }
            format!("{} {}", c.word(key), c.word("won_round"))
        }
        _ => return None,
    };
    let turn = v["turn"].as_u64()?;
    Some((
        format!(
            "{outcome} · {}",
            c.word("numbered_turn").replace("{0}", &turn.to_string())
        ),
        v["saved_at"].as_u64()?,
    ))
}
fn unix_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn age(c: &Canvas, seconds: u64) -> String {
    let (amount, unit) = match seconds {
        0..=59 => (seconds, "seconds_ago"),
        60..=3599 => (seconds / 60, "minutes_ago"),
        3600..=86399 => (seconds / 3600, "hours_ago"),
        _ => (seconds / 86400, "days_ago"),
    };
    format!("{amount}{}", c.word(unit))
}
impl Recording {
    pub fn label(&self, c: &Canvas, m: &Menu) -> Option<(&str, Option<String>)> {
        let caption = self.label[c.language as usize]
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
                let duel = first["duel"].as_bool()?;
                let description = if duel {
                    let map = first["duel_map"].as_str().unwrap_or_default();
                    let name = m
                        .arenas
                        .iter()
                        .find(|a| a.id == map)
                        .map(|a| c.localized(&format!("map_{map}"), &a.title))
                        .unwrap_or_else(|| c.word("duel"));
                    let series = Series::load(&v["display"]["series"]).unwrap_or_default();
                    let round = c
                        .word("duel_round")
                        .replace("{0}", &series.round().to_string());
                    if series.goal == 1 {
                        format!("{name}   ·   {}", c.word(series.key()))
                    } else {
                        format!(
                            "{name} · {} · {round} · {} {} : {}",
                            c.word(series.key()),
                            c.word("opening_score"),
                            series.wins[0],
                            series.wins[1]
                        )
                    }
                } else if first["dungeon"] == "expedition" {
                    let theme = first["theme"].as_str().unwrap_or("mixed");
                    format!(
                        "{} · {} · {} {seats}",
                        c.word("expedition"),
                        c.word(&format!("xp_theme_{theme}")),
                        c.word("seats")
                    )
                } else {
                    let id = first["dungeon"].as_str()?;
                    let chapter = m
                        .dungeons
                        .iter()
                        .position(|v| v == id)
                        .map(|i| c.localized(&format!("chapter_{id}"), &m.chapters[i].title))
                        .unwrap_or_else(|| c.word("campaign"));
                    let difficulty = if first["hard"] == true {
                        "hard"
                    } else {
                        "normal"
                    };
                    format!(
                        "{chapter}    ·    {}    ·    {} {seats}",
                        c.word(difficulty),
                        c.word("seats")
                    )
                };
                Some(Caption {
                    description,
                    summary: summary(c, &v["display"], duel),
                })
            })
            .as_ref()?;
        let detail = caption.summary.as_ref().map(|(outcome, saved)| {
            format!("{outcome} · {}", age(c, unix_time().saturating_sub(*saved)))
        });
        Some((&caption.description, detail))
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
    record["display"] = json!({
        "members":h.members, "result":s.game.result, "turn":s.game.turn, "saved_at":unix_time()
    });
    if s.game.duel {
        record["display"]["series"] = h.series.record();
    }
    fs::create_dir_all("replays").map_err(|e| e.to_string())?;
    let kind = if s.game.duel {
        "duel"
    } else if s.game.data.expedition.is_some() {
        "expedition"
    } else {
        "dungeon"
    };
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
        if let Some(g) = self.mode.as_ref().map(Mode::game)
            && g.result == Some(0)
            && g.data
                .expedition
                .as_deref()
                .is_some_and(|e| e.theme == "letters")
        {
            self.h.tribute = 3.8;
            self.menu.cue = None;
        }
        if let Some(Mode::Live(s)) = &self.mode {
            let g = &s.game;
            if g.duel
                && self.menu.seats[..2].iter().all(|&i| i != 0)
                && !self.h.series.scored(g.result.unwrap()).finished()
            {
                self.report.intermission = Some(3.6);
            }
            let bookkeeping = if g.data.expedition.is_some() {
                self.menu.trip.retire()
            } else if !g.duel {
                let cleared = g.stage + usize::from(g.result == Some(0));
                let id = self.menu.record_key();
                self.report.new_best = self.menu.prefs.score(&id, cleared, g.turn);
                self.keep_settings()
            } else {
                Ok(())
            };
            // A write error in the settings or checkpoint must not lose the match.
            if self.menu.local {
                save_match(s, &self.h)?;
                self.report.saved = true;
            }
            bookkeeping?;
        }
        Ok(())
    }
    pub fn result_input(&mut self, k: &ButtonInput<KeyCode>, dt: f64) -> Result<(), String> {
        if self.h.tribute > 0. {
            self.h.tribute = if k.just_pressed(Enter) || k.just_pressed(Escape) {
                0.
            } else {
                (self.h.tribute - dt).max(0.)
            };
            return Ok(());
        }
        if let Some(mode) = &self.mode
            && mode.game().data.expedition.is_some()
            && k.pressed(KeyI)
            && !k.just_pressed(Escape)
        {
            if !self.h.journal {
                self.h.journal_page = 0;
            }
            self.h.journal = true;
            self.h.journal_page = cycle(
                self.h.journal_page,
                axis(k, ArrowLeft, ArrowRight, true),
                view::journal_pages(mode.game()),
            );
            return Ok(());
        }
        self.h.journal = false;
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
                    if self.menu.trip.enabled && !self.h.replay {
                        self.home();
                        self.menu.trip.prepare()?;
                        self.menu.trip.digits.clear();
                        self.menu.open(Page::Expedition, 3);
                        return Ok(());
                    }
                    return self.begin_game();
                }
                _ => self.home(),
            }
        }
        Ok(())
    }
}

#[test]
fn replay_captions_keep_old_tapes_usable_and_only_resolve_game_members() {
    let game = crate::tests::duel();
    let c = &Client::new(game.r()).canvas;
    let mut meta = json!({"members":["post","star"],"result":1,"turn":9,"saved_at":328});
    let (label, time) = summary(c, &meta, true).unwrap();
    assert_eq!(time, 328);
    assert!(label.contains(&c.word("star")));
    assert!(
        summary(c, &meta, false)
            .unwrap()
            .0
            .contains(&c.word("loss"))
    );
    meta["members"][1] = json!("unknown");
    assert!(summary(c, &meta, true).is_none());
    assert!(summary(c, &json!({}), false).is_none());
    for (seconds, n, word) in [
        (58, 58, "seconds_ago"),
        (60, 1, "minutes_ago"),
        (3601, 1, "hours_ago"),
        (172801, 2, "days_ago"),
    ] {
        assert_eq!(age(c, seconds), format!("{n}{}", c.word(word)));
    }
}
