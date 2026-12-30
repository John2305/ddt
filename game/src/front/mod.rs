//! Front end shared by the live window, capture and navigation tests.
use super::*;
use crate::control::{axis, cycle};
use KeyCode::*;
use std::time::{SystemTime, UNIX_EPOCH};

mod duel;
mod trip;
pub use duel::{Arena, ENTRANCE, Series};
pub use trip::Trip;
mod options;
mod report;
pub use options::{Bindings, COMMANDS, DEFAULTS, Preferences};
pub use report::{Report, decode, replay_list};
pub const MEMBERS: [&str; 3] = ["post", "tide", "star"];
pub const TITLE: [&str; 7] = [
    "campaign",
    "duel",
    "expedition",
    "replays",
    "settings",
    "manual",
    "quit",
];
pub const OPTIONS: [&str; 11] = [
    "master",
    "music",
    "audio",
    "fullscreen",
    "quality",
    "shake",
    "pace",
    "ice_allies",
    "language",
    "controls",
    "return",
];
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Title,
    Atlas,
    Expedition,
    Curses,
    Seats,
    Settings,
    Keys,
    Help,
    Archive,
    Result,
}
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Chapter(usize),
    Hand(usize),
    Row(usize, i32),
    Key(KeyCode),
    Hold(KeyCode),
    Slider(usize, i32, i32),
}
#[derive(Clone, Copy, Default)]
pub struct Pointer {
    pub at: Option<Vec2>,
    pub changed: bool,
    pub click: bool,
    pub held: bool,
    pub grip: Option<KeyCode>,
}
impl Pointer {
    pub fn set(&mut self, at: Option<Vec2>, click: bool, held: bool) {
        self.changed = at != self.at;
        self.at = at;
        self.click = click;
        self.held = held;
    }
}
pub struct Chapter {
    pub title: String,
    pub names: Vec<(String, String)>,
    pub hint: String,
}
impl Chapter {
    fn read(id: &str) -> Self {
        if let Ok(d) = Data::load(id) {
            let stages = &d.dungeon.stages;
            return Chapter {
                title: if d.dungeon.title.is_empty() {
                    id.into()
                } else {
                    d.dungeon.title
                },
                hint: stages.first().map(|s| s.hint.clone()).unwrap_or_default(),
                names: stages
                    .iter()
                    .map(|s| {
                        (s.name.clone(), {
                            if s.title.is_empty() {
                                s.name.clone()
                            } else {
                                s.title.clone()
                            }
                        })
                    })
                    .collect(),
            };
        }
        Self {
            title: id.into(),
            hint: String::new(),
            names: vec![],
        }
    }
}
pub struct Menu {
    pub trip: Trip,
    pub page: Page,
    pub bots: Vec<Bot>,
    pub errors: Vec<String>,
    pub duel: bool,
    pub arenas: Vec<Arena>,
    pub arena: usize,
    pub goal: u8,
    pub dungeons: Vec<String>,
    pub chapters: Vec<Chapter>,
    pub dungeon: usize,
    pub hard: bool,
    pub row: usize,
    // Slots keep empty seats. Simulation indices have no gaps.
    pub slots: [usize; 3],
    pub seats: [usize; 3],
    pub cast: [usize; 3],
    pub limits: Vec<u32>,
    pub limit: usize,
    pub binding: Option<usize>,
    drag: Option<(usize, i32, i32)>,
    pub bad_key: bool,
    pub files: Vec<report::Recording>,
    pub prefs: Preferences,
    pub local: bool,
    pub quit: bool,
    pub cue: Option<&'static str>,
    pub next_seed: Option<u64>,
}
impl Menu {
    pub fn new(r: &Rules) -> Self {
        let (bots, errors) = discover_with_errors();
        let bot = bots
            .iter()
            .position(|b| b.name == "Basic")
            .map_or(usize::from(!bots.is_empty()), |i| i + 1);
        let dungeons = dungeons();
        let chapters = dungeons.iter().map(|s| Chapter::read(s)).collect();
        Self {
            page: Page::Title,
            trip: Trip::default(),
            bots,
            errors,
            duel: false,
            arenas: vec![],
            arena: 0,
            goal: 2,
            dungeons,
            chapters,
            dungeon: 0,
            hard: false,
            row: 0,
            slots: [0, bot, bot],
            seats: [0, bot, bot],
            cast: [0, 1, 2],
            limits: r.turn_seconds.clone(),
            limit: r
                .turn_seconds
                .iter()
                .position(|v| *v == r.default_seconds)
                .unwrap_or(0),
            binding: None,
            drag: None,
            bad_key: false,
            files: vec![],
            prefs: Preferences::defaults(r),
            local: false,
            quit: false,
            cue: None,
            next_seed: None,
        }
    }
    pub fn load_arenas(&mut self) -> Result<(), String> {
        self.arenas = Arena::load(self.dungeon())?;
        self.arena = self.arena.min(self.arenas.len() - 1);
        Ok(())
    }
    pub fn dungeon(&self) -> &str {
        if self.trip.enabled {
            "expedition"
        } else {
            &self.dungeons[self.dungeon]
        }
    }
    pub fn record_key(&self) -> String {
        format!(
            "{}:{}",
            self.dungeon(),
            if self.hard { "hard" } else { "normal" }
        )
    }
    pub fn seconds(&self) -> u32 {
        self.limits[self.limit]
    }
    pub fn places(&self) -> usize {
        if self.duel { 2 } else { 3 }
    }
    pub fn rows(&self) -> usize {
        match self.page {
            Page::Title => TITLE.len(),
            Page::Atlas => 2,
            Page::Expedition => 4 + usize::from(!self.trip.saves.is_empty()),
            Page::Curses => self.trip.curses.len() + 1,
            Page::Seats => 8,
            Page::Settings => OPTIONS.len(),
            Page::Keys => COMMANDS.len() + 2,
            Page::Help => 1,
            Page::Archive => self.files.len() + 1,
            Page::Result => 3,
        }
    }
    pub fn empty(&self, i: usize) -> bool {
        self.slots[i] > self.bots.len()
    }
    pub fn pack(&mut self) -> Vec<&'static str> {
        let mut cast = vec![];
        for j in 0..self.places() {
            if !self.empty(j) {
                self.seats[cast.len()] = self.slots[j];
                cast.push(MEMBERS[self.cast[j]]);
            }
        }
        cast
    }
    pub fn open(&mut self, page: Page, row: usize) {
        self.page = page;
        self.row = row;
        self.binding = None;
        self.bad_key = false;
        self.cue = Some("confirm");
    }
    pub fn back(&mut self) {
        match self.page {
            Page::Title => return,
            Page::Seats if self.trip.enabled => self.open(Page::Expedition, 3),
            Page::Curses => self.open(Page::Expedition, 2),
            Page::Expedition => {
                self.trip.enabled = false;
                self.open(Page::Title, 2)
            }
            Page::Seats if !self.duel => self.open(Page::Atlas, 1),
            Page::Keys => self.open(Page::Settings, 9),
            page => self.open(
                Page::Title,
                match page {
                    Page::Seats => 1,
                    Page::Archive => 3,
                    Page::Settings => 4,
                    Page::Help => 5,
                    _ => 0,
                },
            ),
        }
        self.cue = Some("back");
    }
    fn seat(&mut self, dir: i32) {
        let seat = self.row / 2;
        if self.duel && self.row == 4 {
            self.arena = cycle(self.arena, dir, self.arenas.len());
        } else if self.duel && self.row == 5 {
            self.goal = 1 + cycle((self.goal - 1) as usize, dir, 3) as u8;
        } else if self.row == 6 {
            self.limit = cycle(self.limit, dir, self.limits.len());
        } else if self.row % 2 == 0 {
            let mut next = cycle(
                self.slots[seat],
                dir,
                self.bots.len() + if self.duel { 1 } else { 2 },
            );
            if next > self.bots.len() && (0..self.places()).all(|j| j == seat || self.empty(j)) {
                next = cycle(next, dir, self.bots.len() + 2);
            }
            self.slots[seat] = next;
        } else if !self.empty(seat) {
            let next = cycle(self.cast[seat], dir, 3);
            if let Some(j) = self.cast.iter().position(|v| *v == next) {
                self.cast.swap(seat, j)
            }
        }
    }
    fn change_setting(&mut self, dir: i32) {
        let p = &mut self.prefs;
        match self.row {
            i @ 0..=2 => p.volume[i] = (p.volume[i] + dir * 5).clamp(0, 100),
            3 => p.full = !p.full,
            4 => p.quality = cycle(p.quality as usize, dir, 3) as u8,
            5 => p.shake = !p.shake,
            6 => p.pace = cycle(p.pace, dir, 3),
            7 => p.friendly_ice = !p.friendly_ice,
            8 => p.language = p.language.step(dir),
            _ => (),
        }
    }
}
impl Client {
    pub fn begin_game(&mut self) -> Result<(), String> {
        self.begin_round(Series::new(self.menu.goal))
    }
    pub fn begin_round(&mut self, series: Series) -> Result<(), String> {
        let speed = self.h.speed;
        let seed = self
            .menu
            .next_seed
            .take()
            .or_else(|| self.menu.trip.seed())
            .unwrap_or_else(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64
            });
        let m = &mut self.menu;
        let members = m.pack();
        if members.is_empty() || m.duel && members.len() != 2 {
            return Err(self.canvas.word("need_seat"));
        }
        let mut data = if m.trip.enabled {
            m.trip.draw(seed)?
        } else {
            Data::load_difficulty(m.dungeon(), m.hard && !m.duel)?
        };
        if m.duel {
            if m.arenas.is_empty() {
                m.load_arenas()?;
            }
            data.select_duel(&m.arenas[m.arena].id, seed)?;
        }
        data.r.friendly_ice = m.prefs.friendly_ice;
        let game = Game::new(data, m.duel, members.len(), seed);
        self.h = Hud::new(game.r(), m.seconds());
        self.h.members[..members.len()].copy_from_slice(&members);
        if game.duel {
            self.h.series = series;
            if series.round() > 1 {
                self.h.speed = speed;
            }
            self.h.enter_duel(&game);
        }
        self.report = Report::default();
        self.menu.trip.active_save = None;
        self.start(game, seed)?;
        self.menu.page = Page::Seats;
        Ok(())
    }
    pub fn menu_input(&mut self, k: &ButtonInput<KeyCode>) -> Result<(), String> {
        let m = &mut self.menu;
        if let Some(i) = m.binding {
            if k.just_pressed(Escape) {
                m.binding = None;
                m.bad_key = false;
                m.cue = Some("back");
            } else if let Some(&v) = k.get_just_pressed().next() {
                if m.prefs.keys.set(i, v) {
                    m.cue = Some("confirm");
                    m.binding = None;
                    m.bad_key = false;
                    return self.keep_settings();
                } else {
                    m.bad_key = true;
                }
            }
            return Ok(());
        }
        if k.just_pressed(Escape) {
            m.back();
            return Ok(());
        }
        if matches!(m.page, Page::Expedition | Page::Curses) {
            return self.plan_trip(k);
        }
        let y = axis(k, ArrowUp, ArrowDown, true);
        let x = axis(k, ArrowLeft, ArrowRight, true);
        let ok = k.just_pressed(Enter);
        if y != 0 {
            for _ in 0..m.rows() {
                m.row = cycle(m.row, y, m.rows());
                if m.page == Page::Seats
                    && m.row % 2 == 1
                    && m.row / 2 < m.places()
                    && m.empty(m.row / 2)
                {
                    continue;
                }
                break;
            }
        }
        if x != 0 || y != 0 {
            m.cue = Some("menu")
        }
        let dir = if x == 0 { 1 } else { x };
        match m.page {
            Page::Title if ok => match m.row {
                0 => {
                    m.trip.enabled = false;
                    m.duel = false;
                    m.open(Page::Atlas, 1)
                }
                1 => {
                    m.trip.enabled = false;
                    m.load_arenas()?;
                    m.duel = true;
                    for i in 0..2 {
                        if m.empty(i) {
                            m.slots[i] = 0;
                        }
                    }
                    m.open(Page::Seats, 7)
                }
                2 => {
                    m.trip.prepare()?;
                    m.duel = false;
                    m.open(
                        Page::Expedition,
                        if m.trip.saves.is_empty() { 3 } else { 4 },
                    );
                }
                3 => {
                    m.trip.enabled = false;
                    let _ = m.load_arenas();
                    m.files = report::replay_list();
                    m.open(Page::Archive, 0)
                }
                4 => m.open(Page::Settings, 0),
                5 => m.open(Page::Help, 0),
                _ => m.quit = true,
            },
            Page::Atlas => {
                if x != 0 && m.row == 1 {
                    m.dungeon = cycle(m.dungeon, x, m.dungeons.len())
                } else if m.row == 0 && (x != 0 || ok) {
                    m.hard = !m.hard
                } else if ok {
                    m.open(Page::Seats, 7)
                }
            }
            Page::Seats if x != 0 || ok => {
                if m.row + 1 == m.rows() {
                    if ok {
                        return self.begin_game();
                    }
                } else {
                    m.seat(dir);
                    m.cue = Some("menu");
                }
            }
            Page::Settings if x != 0 || ok => match m.row {
                9 if ok => m.open(Page::Keys, 0),
                10 if ok => m.back(),
                i if i <= 8 => {
                    m.change_setting(dir);
                    self.canvas.change_language(m.prefs.language);
                    m.cue = Some("menu");
                    return self.keep_settings();
                }
                _ => (),
            },
            Page::Keys => {
                if x != 0 && m.row < COMMANDS.len() {
                    m.row = (m.row + COMMANDS.len().div_ceil(2)) % COMMANDS.len();
                }
                if ok {
                    if m.row == COMMANDS.len() {
                        m.prefs.keys = Bindings::default();
                        m.cue = Some("confirm");
                        return self.keep_settings();
                    } else if m.row > COMMANDS.len() {
                        m.back();
                    } else {
                        m.binding = Some(m.row);
                        m.cue = Some("confirm");
                    }
                }
            }
            Page::Archive if ok => {
                if let Some(file) = m.files.get(m.row) {
                    let path = format!("replays/{}", file.name);
                    return self.replay(&path, 1);
                } else {
                    m.back();
                }
            }
            Page::Help if ok => m.back(),
            _ => (),
        }
        Ok(())
    }
    pub fn drive(
        &mut self,
        raw: &ButtonInput<KeyCode>,
        delta: Vec2,
        scroll: f32,
        dt: f64,
    ) -> Result<(), String> {
        self.menu.cue = None;
        let over = self
            .mode
            .as_ref()
            .is_some_and(|m| m.game().result.is_some())
            && self.show.is_none();
        if over {
            self.finish_match()?;
        }
        let front = self.mode.is_none() || over || self.h.paused || self.error.is_some();
        let watching = self.mode.as_ref().is_some_and(|m| !m.human()) || self.show.is_some();
        let run_over = over
            && self
                .mode
                .as_ref()
                .is_some_and(|mode| mode.game().data.expedition.is_some());
        let mut keys = if front
            && !(run_over && (raw.pressed(self.menu.prefs.keys.0[18]) || self.h.journal))
        {
            raw.clone()
        } else {
            self.menu.prefs.keys.map(raw, watching)
        };
        let pointer = self.pointer;
        let mut hit = pointer.at.and_then(|v| self.canvas.hit(v));
        // A press owns its control until mouse-up, even when the pointer leaves
        // the rail. Opening a modal or changing turns cancels a pending shot.
        if let Some(code) = pointer.grip {
            hit = Some(Hit::Hold(code));
            if front
                || watching
                || self.h.journal
                || self.h.ruler
                || keys.just_pressed(Escape)
                || keys.just_pressed(F5)
            {
                self.pointer.grip = None;
                if code == Space {
                    self.h.charge = None;
                }
            } else if !keys.pressed(code) {
                keys.press(code);
                keys.clear_just_pressed(code);
                if !pointer.held {
                    keys.release(code);
                }
            }
            if !pointer.held {
                self.pointer.grip = None;
            }
        } else if self.h.journal && pointer.held && !pointer.click {
            hit = Some(Hit::Key(KeyCode::KeyI));
        } else if self.h.ruler && pointer.held && !pointer.click {
            hit = Some(Hit::Key(KeyCode::Tab));
        }
        if let Some((i, x, w)) = self.menu.drag {
            if !pointer.held || self.menu.page != Page::Settings {
                self.menu.drag = None;
                self.menu.cue = Some("confirm");
                self.keep_settings()?;
            } else {
                // A slider keeps the pointer until release, even outside its rail.
                hit = pointer.at.map(|_| Hit::Slider(i, x, w));
            }
        }
        if let Some(action) = hit
            && (pointer.changed || pointer.click || pointer.held)
        {
            match action {
                Hit::Hand(i) if !self.h.paused && !front => {
                    self.h.hand = i;
                    if pointer.click {
                        keys.press(Enter);
                    }
                }
                Hit::Chapter(i) if pointer.click => {
                    self.menu.dungeon = i;
                    self.menu.row = 1;
                    self.menu.cue = Some("menu");
                }
                Hit::Row(n, d) if pointer.changed || pointer.click => {
                    if self.h.paused {
                        self.h.pause_row = n;
                    } else if !front {
                        self.h.card = n;
                    } else if self.menu.binding.is_none() {
                        self.menu.row = n;
                    }
                    if pointer.click {
                        keys.press(match d {
                            -1 => ArrowLeft,
                            1 => ArrowRight,
                            _ => Enter,
                        });
                    }
                }
                Hit::Key(code @ (KeyCode::Tab | KeyCode::KeyI | KeyCode::ShiftLeft))
                    if pointer.held =>
                {
                    keys.press(code)
                }
                Hit::Hold(code)
                    if pointer.click && !front && !watching && pointer.grip.is_none() =>
                {
                    keys.press(code);
                    if pointer.held {
                        self.pointer.grip = Some(code);
                    } else {
                        keys.release(code);
                    }
                }
                Hit::Key(code) if pointer.click => keys.press(code),
                Hit::Slider(i, x, w) if self.menu.page == Page::Settings => {
                    if pointer.changed || pointer.click {
                        self.menu.row = i;
                    }
                    if pointer.click || self.menu.drag.is_some() {
                        if pointer.held {
                            self.menu.drag = Some((i, x, w));
                        }
                        let v = ((pointer.at.unwrap().x - x as f32) * 100. / w as f32)
                            .round()
                            .clamp(0., 100.) as i32;
                        if v != self.menu.prefs.volume[i] {
                            self.menu.prefs.volume[i] = v;
                            if pointer.click {
                                self.menu.cue = Some("menu");
                            }
                            if !pointer.held {
                                self.keep_settings()?;
                            }
                        }
                    }
                }
                _ => (),
            }
        }
        if keys.pressed(KeyI) && scroll.abs() > 0.1 {
            keys.press(if scroll > 0. { ArrowLeft } else { ArrowRight });
        } else if front && scroll.abs() > 0.1 {
            keys.press(if scroll > 0. { ArrowUp } else { ArrowDown });
        }
        let desktop = raw.get_just_pressed().next().is_some()
            || pointer.click
            || scroll.abs() > 0.1
            || delta.length_squared() > 2.;
        self.pad_input(&mut keys, desktop, dt);
        let result = self.tick(&keys, pointer.held && hit.is_none(), delta, scroll, dt);
        // Input can finish a turn or hand the cards to a different seat.
        self.h.watching = self.mode.as_ref().is_some_and(|m| !m.human());
        self.menu.prefs.apply(&mut self.h, &mut self.canvas);
        self.sync_pad_hints();
        result
    }
}
