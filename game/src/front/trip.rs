//! Departure, risk selection, and local expedition checkpoints.
use super::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Trip {
    pub enabled: bool,
    pub themes: Vec<String>,
    pub index: usize,
    pub digits: String,
    pub curses: Vec<(String, u32)>,
    pub chosen: BTreeSet<String>,
    pub saves: Vec<PathBuf>,
    pub bookmark: usize,
    pub active_save: Option<(PathBuf, Vec<u8>)>,
}
impl Trip {
    pub fn theme(&self) -> &str {
        self.themes
            .get(self.index)
            .map(String::as_str)
            .unwrap_or("letters")
    }
    pub fn seed(&self) -> Option<u64> {
        if self.enabled {
            self.digits.parse().ok()
        } else {
            None
        }
    }
    pub fn points(&self) -> u32 {
        self.curses
            .iter()
            .filter(|(id, _)| self.chosen.contains(id))
            .map(|(_, n)| *n)
            .sum()
    }
    pub fn draw(&self, seed: u64) -> Result<Data, String> {
        Data::expedition(
            seed,
            self.theme(),
            &self.chosen.iter().cloned().collect::<Vec<_>>(),
        )
    }
    pub fn prepare(&mut self) -> Result<(), String> {
        let order = [
            "letters", "suits", "jungle", "temple", "tower", "orchard", "mixed",
        ];
        let mut themes = Data::expedition_themes()?;
        themes.retain(|id| order.contains(&id.as_str()));
        if !themes.iter().any(|id| id == "mixed") {
            themes.push("mixed".into())
        }
        themes.sort_by_key(|id| order.iter().position(|&k| k == id).unwrap_or(order.len()));
        let id = self.theme().to_owned();
        self.index = themes.iter().position(|s| s == &id).unwrap_or_default();
        self.themes = themes;
        self.curses = Data::curses()?
            .into_iter()
            .map(|(key, row)| (key, row.points as u32))
            .collect();
        self.chosen
            .retain(|id| self.curses.iter().any(|(key, _)| key == id));
        self.saves = saves_in(Path::new("saves"));
        self.bookmark = 0;
        self.enabled = true;
        Ok(())
    }
    fn number(&mut self, k: &ButtonInput<KeyCode>, x: i32) {
        let top = [
            Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        ];
        let pad = [
            Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8,
            Numpad9,
        ];
        if k.just_pressed(Backspace) {
            self.digits.pop();
        }
        if k.just_pressed(Delete) {
            self.digits.clear();
        }
        if let Some(i) = (0..10).find(|&i| k.just_pressed(top[i]) || k.just_pressed(pad[i])) {
            if self.digits == "0" {
                self.digits.clear()
            }
            self.digits.push(char::from(b'0' + i as u8));
            if self.seed().is_none() {
                self.digits.pop();
            }
        }
        if x > 0 {
            self.digits = self
                .seed()
                .map_or(0, |seed| seed.saturating_add(1))
                .to_string()
        }
        if x < 0 {
            self.digits = self
                .seed()
                .and_then(|n| n.checked_sub(1))
                .map_or(String::new(), |n| n.to_string())
        }
    }
    // An old file changed outside the game is left alone.
    pub fn retire(&mut self) -> Result<(), String> {
        let Some((path, original)) = self.active_save.as_ref() else {
            return Ok(());
        };
        if fs::read(path).is_ok_and(|data| &data == original) {
            let used = path.with_extension("finished");
            if !used.exists() {
                fs::rename(path, used).map_err(|e| e.to_string())?;
            }
        }
        self.active_save = None;
        Ok(())
    }
}
fn saves_in(folder: &Path) -> Vec<PathBuf> {
    let mut paths = vec![];
    if let Ok(entries) = fs::read_dir(folder) {
        for item in entries.flatten() {
            if !item.file_type().is_ok_and(|f| f.is_file()) {
                continue;
            }
            let name = item.file_name();
            let Some(id) = name
                .to_str()
                .and_then(|s| s.strip_prefix("run-"))
                .and_then(|s| s.strip_suffix(".json"))
            else {
                continue;
            };
            if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
                paths.push(item.path());
            }
        }
    }
    paths.sort_unstable_by(|a, b| b.cmp(a));
    paths
}
fn pack(s: &Session, h: &Hud) -> Result<Vec<u8>, String> {
    let mut data = serde_json::to_value(s.checkpoint()).map_err(|e| e.to_string())?;
    data["display"] = json!({"members":h.members,"controllers":h.controllers,"limit":h.limit,
        "seconds":h.time,"angles":h.angles,"last":h.last,"older":h.older,"card":h.card,"hand":h.hand,"facing":h.facing,"plane":h.plane,"flare":h.flare});
    serde_json::to_vec(&data).map_err(|e| e.to_string())
}
fn store(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let pending = path.with_extension("writing");
    let mut file = fs::File::create_new(&pending).map_err(|e| e.to_string())?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    drop(file);
    fs::rename(&pending, path).map_err(|e| e.to_string())
}
impl Client {
    pub(super) fn plan_trip(&mut self, k: &ButtonInput<KeyCode>) -> Result<(), String> {
        let x = axis(k, ArrowLeft, ArrowRight, true);
        let y = axis(k, ArrowUp, ArrowDown, true);
        let ok = k.just_pressed(Enter);
        let m = &mut self.menu;
        if x != 0 || y != 0 {
            m.cue = Some("menu")
        }
        if m.page == Page::Curses {
            let n = m.trip.curses.len();
            let rows = n.div_ceil(3);
            if m.row < n && x != 0 {
                let col = cycle(m.row / rows, x, 3);
                m.row = (col * rows + m.row % rows).min(n - 1);
            }
            if y != 0 {
                m.row = if m.row >= n {
                    if y < 0 { n.saturating_sub(1) } else { 0 }
                } else if (y < 0 && m.row % rows == 0)
                    || (y > 0 && (m.row % rows == rows - 1 || m.row + 1 == n))
                {
                    n
                } else {
                    cycle(m.row, y, n + 1)
                };
            }
            if k.just_pressed(Backspace) {
                m.trip.chosen.clear();
                m.cue = Some("back");
            }
            if ok {
                if let Some((id, _)) = m.trip.curses.get(m.row) {
                    m.cue = Some(if m.trip.chosen.insert(id.clone()) {
                        "route_curse"
                    } else {
                        m.trip.chosen.remove(id);
                        "back"
                    });
                } else {
                    m.open(Page::Expedition, 3);
                }
            }
            return Ok(());
        }
        if y != 0 {
            m.row = cycle(m.row, y, m.rows())
        }
        match m.row {
            0 if x != 0 || ok => {
                m.trip.index = cycle(
                    m.trip.index,
                    if x == 0 { 1 } else { x },
                    m.trip.themes.len(),
                )
            }
            1 => {
                m.trip.number(k, x);
                if ok {
                    m.row = 2;
                }
            }
            2 if ok => m.open(Page::Curses, 0),
            3 if ok => m.open(Page::Seats, 7),
            4 if !m.trip.saves.is_empty() => {
                if ok {
                    let p = m.trip.saves[m.trip.bookmark].clone();
                    return self.resume_trip(&p);
                }
                m.trip.bookmark = cycle(m.trip.bookmark, x, m.trip.saves.len());
            }
            _ => (),
        }
        Ok(())
    }

    pub(crate) fn save_trip(&mut self) -> Result<(), String> {
        let Some(Mode::Live(s)) = self.mode.as_ref() else {
            return Ok(());
        };
        if !self.menu.local {
            return Err(self.canvas.word("xp_save_unavailable"));
        }
        if s.game.data.expedition.is_none() || s.game.result.is_some() {
            return Ok(());
        }
        let mut snapshot = self.h.clone();
        if let Some(show) = &self.show {
            snapshot.after_animation(show, &s.game);
        }
        let encoded = pack(s, &snapshot)?;
        let folder = Path::new("saves");
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = folder.join(format!("run-{now}-{}.json", s.tape.seed));
        if path.exists() {
            return Err(self.canvas.word("xp_save_busy"));
        }
        store(&path, &encoded)?;
        self.menu.trip.retire()?;
        self.menu.trip.active_save = Some((path, encoded));
        self.h.signal = None;
        self.h.toast = Some(("xp_save_done".into(), 2.0));
        Ok(())
    }
    fn resume_trip(&mut self, path: &Path) -> Result<(), String> {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        self.resume_bytes(path, bytes)
    }
    fn resume_bytes(&mut self, path: &Path, bytes: Vec<u8>) -> Result<(), String> {
        let data: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let saved: Checkpoint = serde_json::from_value(data.clone()).map_err(|e| e.to_string())?;
        let seats = saved.seats();
        if !(1..=3).contains(&seats)
            || !matches!(saved.tape.actions.first(),Some(Input::Start{dungeon,..}) if dungeon=="expedition")
        {
            return Err(self.canvas.word("xp_bad_save"));
        }
        let ui = &data["display"];
        let mut slots = [self.menu.bots.len() + 1; 3];
        let mut cast = [0, 1, 2];
        let mut bots = Vec::with_capacity(seats);
        for i in 0..seats {
            let name = ui["controllers"][i].as_str().unwrap_or("");
            let bot = if name.is_empty() {
                None
            } else {
                Some(
                    self.menu
                        .bots
                        .iter()
                        .position(|b| b.name == name)
                        .ok_or_else(|| format!("{}  {name}", self.canvas.word("xp_missing_bot")))?,
                )
            };
            slots[i] = bot.map_or(0, |i| i + 1);
            bots.push(bot.map(|i| self.menu.bots[i].clone()));
            if let Some(j) = cast.iter().position(|&a| ui["members"][i] == MEMBERS[a])
                && j >= i
            {
                cast.swap(i, j)
            }
        }
        let s = Session::resume(saved, bots, false, "local".into())?;
        let g = &s.game;
        let Some(e) = &g.data.expedition else {
            return Err(self.canvas.word("xp_bad_save"));
        };
        let mut h = Hud::new(g.r(), 0);
        let (_, report) = Report::rebuild(&s.tape, s.tape.actions.len(), None)?;
        let m = &mut self.menu;
        m.limit = m
            .limits
            .iter()
            .position(|&n| ui["limit"] == n)
            .unwrap_or(m.limit);
        h.limit = m.seconds();
        h.seed = s.tape.seed;
        for i in 0..seats {
            h.members[i] = MEMBERS[cast[i]];
            if slots[i] > 0 {
                h.controllers[i] = m.bots[slots[i] - 1].name.clone();
            }
            let angle = ui["angles"][i].as_f64().unwrap_or(h.angles[i]);
            h.angles[i] = angle.clamp(g.r().angle[0] as f64, g.r().angle[1] as f64);
            h.last[i] = ui["last"][i]
                .as_i64()
                .unwrap_or(0)
                .clamp(0, g.r().power[1] as i64) as i32;
            h.older[i] = ui["older"][i]
                .as_i64()
                .unwrap_or(0)
                .clamp(0, g.r().power[1] as i64) as i32;
        }
        h.reset(g);
        h.time = ui["seconds"]
            .as_f64()
            .unwrap_or(h.time)
            .clamp(0., h.limit as f64);
        h.card = ui["card"]
            .as_u64()
            .unwrap_or(0)
            .min(g.options.len().saturating_sub(1) as u64) as usize;
        h.hand = ui["hand"].as_u64().unwrap_or(0).min(53) as usize;
        h.facing = serde_json::from_value(ui["facing"].clone()).unwrap_or(h.facing);
        h.flare = ui["flare"] == true && crate::expedition::can_flare(g);
        h.plane = ui["plane"] == true && !h.flare && !g.selecting();
        h.limit_angle(g);
        m.slots = slots;
        m.seats = slots;
        m.cast = cast;
        m.duel = false;
        m.trip.enabled = true;
        m.trip.index = m
            .trip
            .themes
            .iter()
            .position(|id| id == &e.theme)
            .unwrap_or_default();
        m.trip.chosen = e.curses.iter().cloned().collect();
        m.trip.digits.clear();
        m.trip.active_save = Some((path.to_path_buf(), bytes));
        m.open(Page::Seats, 7);
        m.prefs.apply(&mut h, &mut self.canvas);
        self.h = h;
        self.original = Some(g.clone());
        self.mode = Some(Mode::Live(Box::new(s)));
        self.show = None;
        self.delay = 0.25;
        self.report = report;
        self.canvas.lens.initialized = false;
        crate::expedition::invalidate();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keyboard_trip() -> Client {
        let _ = crate::tests::duel();
        let mut c = Client::load_front();
        c.menu.slots = [0, 0, 0];
        c.menu.cast = [2, 0, 1];
        c.menu.trip.prepare().unwrap();
        c.menu.trip.index = c
            .menu
            .trip
            .themes
            .iter()
            .position(|s| s == "letters")
            .unwrap();
        c.menu.trip.digits = "9173".into();
        c.menu.trip.chosen.insert("storm".into());
        c.begin_game().unwrap();
        c
    }

    #[test]
    fn the_table_opens_with_one_shared_deck_and_restores_the_chosen_lane() {
        let _ = crate::tests::duel();
        let mut c = Client::load_front();
        c.menu.slots = [0, 0, 0];
        let t = &mut c.menu.trip;
        t.prepare().unwrap();
        assert_eq!(t.theme(), "letters");
        t.index = t.themes.iter().position(|id| id == "suits").unwrap();
        t.digits = "740100".into();
        t.prepare().unwrap();
        assert_eq!(t.theme(), "suits");
        c.begin_game().unwrap();
        let Some(Mode::Live(session)) = c.mode.as_mut() else {
            panic!()
        };
        let start = session.game.expedition_view();
        assert_eq!(start["deck"]["remaining"].as_array().unwrap().len(), 54);
        assert_eq!(start["deck"]["open"].as_array().unwrap().len(), 4);
        assert_eq!(start["hand"]["cards"], json!([]));
        for _ in 0..16 {
            if !session.game.selecting() {
                break;
            }
            let index = if session.game.options.len() == 4 {
                3
            } else {
                0
            };
            session.submit(Input::Choose { index }).unwrap();
        }
        assert!(!session.game.selecting());
        c.h.reset(&session.game);
        let view = session.game.expedition_view();
        assert!(view["deck"]["remaining"].as_array().unwrap().len() < 54);
        let bytes = pack(session, &c.h).unwrap();
        c.resume_bytes(Path::new("memory"), bytes).unwrap();
        assert_eq!(c.menu.trip.theme(), "suits");
        assert_eq!(c.mode.as_ref().unwrap().game().expedition_view(), view);
    }

    #[test]
    fn save_restores_real_seats_route_and_controller_state_without_touching_the_disk() {
        let mut c = keyboard_trip();
        let Some(Mode::Live(session)) = c.mode.as_mut() else {
            panic!()
        };
        while session.game.selecting() {
            session.submit(Input::Choose { index: 0 }).unwrap();
        }
        c.h.reset(&session.game);
        c.h.angles[1] = 34.;
        c.h.last = [35, 50, 61];
        c.h.older = [21, 34, 0];
        c.h.facing = Facing::Left;
        let bytes = pack(session, &c.h).unwrap();
        let before = session.game.expedition_view();
        let tape = serde_json::to_value(&session.tape).unwrap();
        let mut other = Client::load_front();
        other.menu.trip.prepare().unwrap();
        let path = Path::new("memory");
        other.resume_bytes(path, bytes.clone()).unwrap();
        assert_eq!(other.menu.cast, [2, 0, 1]);
        assert_eq!(other.h.members, c.h.members);
        assert_eq!(other.h.angles[1], 34.);
        assert_eq!(other.h.last, c.h.last);
        assert_eq!(other.h.older, c.h.older);
        assert_eq!(other.h.facing, Facing::Left);
        assert_eq!(other.h.seed, 9173);
        assert_eq!(other.menu.trip.chosen, c.menu.trip.chosen);
        let Some(Mode::Live(resumed)) = &other.mode else {
            panic!()
        };
        assert_eq!(resumed.game.expedition_view(), before);
        assert_eq!(serde_json::to_value(&resumed.tape).unwrap(), tape);
        assert_eq!(other.menu.trip.active_save.as_ref().unwrap().1, bytes);
        let mut v: Value = serde_json::from_slice(&bytes).unwrap();
        v["display"]["controllers"][1] = json!("missing-test-bot");
        assert!(
            other
                .resume_bytes(path, serde_json::to_vec(&v).unwrap())
                .is_err()
        );
        v["display"]["controllers"][1] = json!("");
        v["position"]["stage"] = json!(999);
        assert!(
            other
                .resume_bytes(path, serde_json::to_vec(&v).unwrap())
                .is_err()
        );
        assert!(other.resume_bytes(path, b"{".to_vec()).is_err());
        assert_eq!(
            other.mode.as_ref().unwrap().game().expedition_view(),
            before
        );
    }

    #[test]
    fn mouse_holds_the_rail_outside_its_bounds_and_fires_once_on_release() {
        let mut c = keyboard_trip();
        let Some(Mode::Live(s)) = c.mode.as_mut() else {
            panic!()
        };
        while s.game.selecting() {
            s.submit(Input::Choose { index: 0 }).unwrap();
        }
        c.h.reset(&s.game);
        c.h.watching = false;
        c.canvas.battle(&s.game, &c.h, None, 1. / 60., 0.);
        assert!(matches!(
            c.canvas.hit(Vec2::new(477., 640.)),
            Some(Hit::Hold(Space))
        ));
        let mouse = |c: &mut Client, x, y, click, held| {
            c.pointer.set(Some(Vec2::new(x, y)), click, held);
            c.drive(&ButtonInput::default(), Vec2::ZERO, 0., 1. / 60.)
                .unwrap();
        };
        let angle = c.h.angle;
        mouse(&mut c, 462., 677., true, true);
        mouse(&mut c, 462., 677., false, false);
        assert_eq!(c.h.angle, angle + 1.);
        mouse(&mut c, 477., 640., true, true);
        for _ in 0..15 {
            mouse(&mut c, 1190., 549., false, true);
        }
        assert!(c.h.charge.unwrap() > 0.2);
        mouse(&mut c, 1190., 549., false, false);
        assert!(c.show.is_some() && c.pointer.grip.is_none());
        let Some(Mode::Live(s)) = c.mode.as_ref() else {
            panic!()
        };
        assert_eq!(
            s.tape
                .actions
                .iter()
                .filter(|a| matches!(
                    a,
                    Input::Do {
                        action: Action::Shoot { .. },
                        ..
                    }
                ))
                .count(),
            1
        );
    }

    #[test]
    fn journal_and_pause_leave_the_turn_untouched_and_new_runs_are_empty() {
        let mut c = keyboard_trip();
        let state = c.mode.as_ref().unwrap().game().expedition_view();
        let mut keys = ButtonInput::default();
        keys.press(KeyI);
        keys.press(ArrowRight);
        for _ in 0..18 {
            c.tick(&keys, false, Vec2::ZERO, 0., 0.1).unwrap();
            keys.clear();
        }
        assert!(c.h.journal);
        assert_eq!(c.mode.as_ref().unwrap().game().expedition_view(), state);
        keys.release(KeyI);
        keys.press(Escape);
        c.tick(&keys, false, Vec2::ZERO, 0., 0.1).unwrap();
        assert!(c.h.paused && !c.h.journal);
        assert_eq!(c.mode.as_ref().unwrap().game().expedition_view(), state);
        c.home();
        assert!(!c.menu.trip.enabled && c.menu.trip.active_save.is_none());
        c.menu.trip.prepare().unwrap();
        c.begin_game().unwrap();
        assert_eq!(c.mode.as_ref().unwrap().game().expedition_view(), state);
    }

    #[test]
    fn enter_clear_and_increment_seed_without_overflow() {
        let mut t = Trip {
            enabled: true,
            ..Trip::default()
        };
        for n in "18446744073709551615".bytes() {
            let mut k = ButtonInput::default();
            k.press(
                [
                    Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
                ][(n - b'0') as usize],
            );
            t.number(&k, 0);
        }
        let mut k = ButtonInput::default();
        k.press(Digit9);
        t.number(&k, 1);
        assert_eq!(t.seed(), Some(u64::MAX));
        let mut k = ButtonInput::default();
        k.press(Delete);
        t.number(&k, 0);
        assert_eq!(t.seed(), None);
        t.number(&ButtonInput::default(), 1);
        assert_eq!(t.seed(), Some(0));
        t.number(&ButtonInput::default(), -1);
        assert_eq!(t.seed(), None);
    }
}
