use super::*;
use KeyCode::*;
use serde_json::json;
use std::time::Duration;

pub(crate) fn cycle(n: usize, dir: i32, len: usize) -> usize {
    (n as i32 + dir).rem_euclid(len as i32) as usize
}
pub(crate) fn axis(k: &ButtonInput<KeyCode>, neg: KeyCode, pos: KeyCode, tap: bool) -> i32 {
    let check = |v| if tap { k.just_pressed(v) } else { k.pressed(v) };
    check(pos) as i32 - check(neg) as i32
}
impl Hud {
    pub(crate) fn after_animation(&mut self, show: &Playback, game: &Game) {
        if show.before.stage != game.stage {
            self.last = [0; 3];
            self.older = [0; 3];
        }
        if show.before.turn == game.turn && show.before.stage == game.stage {
            self.facing = game.actor().facing;
            if show.motion.plane
                && show.cues.iter().any(|e| e.kind() == "touchdown")
                && game.actor().alive()
            {
                self.landed = 2.2;
            }
        } else {
            self.reset(game);
        }
        self.charge = None;
        self.plane = false;
        self.flare = false;
    }
}

impl Client {
    pub fn home(&mut self) {
        self.pointer.grip = None;
        self.menu.open(Page::Title, 0);
        self.menu.trip.enabled = false;
        self.menu.trip.active_save = None;
        self.h.journal = false;
        self.h.fast = false;
        self.h.tribute = 0.;
        expedition::invalidate();
        self.report = Report::default();
        self.canvas.lens.initialized = false;
        self.mode = None;
        self.original = None;
        self.show = None;
        self.h.paused = false;
        self.h.toast = None;
    }
    pub(super) fn start(&mut self, game: Game, seed: u64) -> Result<(), String> {
        self.h.seed = seed;
        expedition::invalidate();
        let m = &self.menu;
        for (i, &slot) in m.seats[..game.seats].iter().enumerate() {
            self.h.controllers[i] = if slot == 0 {
                String::new()
            } else {
                m.bots[slot - 1].name.clone()
            };
        }
        let seats = m.seats[..game.seats]
            .iter()
            .map(|i| {
                if *i == 0 {
                    None
                } else {
                    Some(m.bots[*i - 1].clone())
                }
            })
            .collect();
        self.menu.prefs.apply(&mut self.h, &mut self.canvas);
        self.canvas.lens.initialized = false;
        self.original = Some(game.clone());
        self.h.reset(&game);
        self.h.paused = false;
        self.delay = if game.selecting() {
            game.r().bot_pause * 2.
        } else {
            0.
        };
        self.show = None;
        self.mode = None;
        self.mode = Some(Mode::Live(Box::new(Session::open(
            game,
            seed,
            m.dungeon(),
            seats,
            false,
            "local".into(),
        )?)));
        Ok(())
    }
    pub(super) fn tick(
        &mut self,
        k: &ButtonInput<KeyCode>,
        drag: bool,
        delta: Vec2,
        scroll: f32,
        dt: f64,
    ) -> Result<(), String> {
        if !self.h.paused {
            self.h.invalid = (self.h.invalid - dt).max(0.);
            self.h.landed = (self.h.landed - dt).max(0.);
        }
        if let Some((_, t)) = &mut self.h.toast {
            *t -= dt;
            if *t <= 0. {
                self.h.toast = None;
            }
        }
        if self.error.is_some() {
            if k.just_pressed(Escape) || k.just_pressed(Enter) || k.just_pressed(F5) {
                self.error = None;
                if !k.just_pressed(F5) {
                    return Ok(());
                }
            } else {
                if let Some(Mode::Live(s)) = &mut self.mode {
                    s.pause(Duration::from_secs_f64(dt));
                }
                return Ok(());
            }
        }
        if self.report.playing()
            && (k.just_pressed(Escape) || k.just_pressed(Enter) || k.just_pressed(F5))
        {
            self.report.restore(&mut self.h);
            self.show = None;
            return Ok(());
        }
        // The simulation can finish while its last shot is still visible.
        // Skipping that shot must always pass through the normal recording path.
        if self.show.is_some()
            && (k.just_pressed(Escape) || k.just_pressed(F5))
            && self
                .mode
                .as_ref()
                .is_some_and(|m| m.game().result.is_some())
        {
            self.show = None;
            self.h.paused = false;
            self.finish_match()?;
            return Ok(());
        }
        if self.show.is_none()
            && self
                .mode
                .as_ref()
                .is_some_and(|m| m.game().result.is_some())
        {
            self.finish_match()?;
            return self.result_input(k, dt);
        }
        let Some(mode) = self.mode.as_mut() else {
            if k.just_pressed(F5) {
                let fresh = Self::load_front();
                self.error = fresh.error;
                let mut updated = fresh.menu;
                updated.prefs = self.menu.prefs.clone();
                updated.local = self.menu.local;
                self.menu = updated;
                return Ok(());
            }
            return self.menu_input(k);
        };
        let journey = mode.game().data.expedition.is_some();
        self.h.fast = journey && k.pressed(ShiftLeft);
        let journal = journey && k.pressed(KeyI) && !self.h.paused && !k.just_pressed(Escape);
        if journal {
            if !self.h.journal {
                self.h.journal_page = 0;
                self.h.charge = None;
            }
            self.h.journal = true;
            self.h.journal_page = cycle(
                self.h.journal_page,
                axis(k, ArrowLeft, ArrowRight, true),
                view::journal_pages(
                    self.show
                        .as_ref()
                        .map_or_else(|| mode.game(), |s| &s.before),
                ),
            );
            if let Mode::Live(s) = mode {
                s.pause(Duration::from_secs_f64(dt))
            }
            return Ok(());
        }
        self.h.journal = false;
        if let Mode::Live(s) = mode
            && s.game.result.is_none()
            && !self.h.paused
            && !k.just_pressed(Escape)
            && !k.just_pressed(F5)
            && !s.game.selecting()
        {
            let g = &s.game;
            let seat = if s.keyboard() {
                Some(g.current)
            } else {
                (0..g.seats).find(|&i| self.menu.seats[i] == 0)
            };
            if let Some(i) = seat {
                for (key, kind) in [
                    (KeyZ, "help"),
                    (KeyX, "attack"),
                    (KeyC, "box"),
                    (KeyV, "wait"),
                ] {
                    if !k.just_pressed(key) {
                        continue;
                    }
                    let a = &s.game.units[i];
                    let mut signal = json!({"kind":kind});
                    if key == KeyX {
                        let face = if s.keyboard() {
                            self.h.facing
                        } else {
                            a.facing
                        };
                        let Some(b) = s
                            .game
                            .units
                            .iter()
                            .enumerate()
                            .filter(|(j, u)| {
                                u.alive() && u.team != a.team && expedition::visible(&s.game, *j)
                            })
                            .map(|(_, u)| u)
                            .min_by_key(|u| {
                                (
                                    (u.x - a.x) * face.sign() < 0.,
                                    ((a.x - u.x).abs() * 1000.) as u64,
                                )
                            })
                        else {
                            continue;
                        };
                        signal["target"] = json!(b.id);
                    }
                    s.signal(i, signal)?;
                    self.h.toast = Some((kind.into(), 2.5));
                    self.h.signal = Some(i);
                    if let Some(play) = &mut self.show {
                        play.before.signals.clone_from(&s.game.signals);
                    }
                }
            }
        }
        self.h.watching = !mode.human();
        if k.just_pressed(Escape) {
            self.h.paused = !self.h.paused;
            self.h.pause_row = 0;
            self.h.keys = Default::default();
            if self.h.paused {
                self.h.charge = None;
            }
            return Ok(());
        }
        if journey && k.just_pressed(F5) && matches!(mode, Mode::Live(_)) {
            if self.menu.local {
                self.save_trip()?;
            }
            return Ok(());
        }
        let mut restart = false;
        if self.h.paused && !k.just_pressed(F5) {
            if let Mode::Live(s) = mode {
                s.pause(Duration::from_secs_f64(dt))
            }
            self.h.pause_row = cycle(self.h.pause_row, axis(k, ArrowUp, ArrowDown, true), 3);
            if k.just_pressed(Enter) {
                match self.h.pause_row {
                    0 => self.h.paused = false,
                    1 if journey && !self.h.replay => {
                        self.save_trip()?;
                        self.home();
                        return Ok(());
                    }
                    1 => restart = true,
                    _ => {
                        self.home();
                        return Ok(());
                    }
                }
            }
            if !restart {
                return Ok(());
            }
        }
        if restart || k.just_pressed(F5) {
            match mode {
                Mode::Live(s) => {
                    let seed = s.tape.seed;
                    let prefix = self.report.prefix.max(1).min(s.tape.actions.len());
                    let prior = s.tape.actions[..prefix].to_vec();
                    let original = self.original.as_ref().ok_or("Missing stage snapshot")?;
                    let game = if restart {
                        original.clone()
                    } else {
                        let (game, report) =
                            Report::rebuild(&s.tape, prefix, Some(original.stage))?;
                        self.report = report;
                        game
                    };
                    let members = self.h.members;
                    let (series, speed) = (self.h.series, self.h.speed);
                    self.h = Hud::new(game.r(), self.menu.seconds());
                    self.h.members = members;
                    self.h.series = series;
                    self.h.speed = speed;
                    self.h.enter_duel(&game);
                    self.report.totals = self.report.checkpoint.clone();
                    self.start(game, seed)?;
                    if let Some(Mode::Live(live)) = &mut self.mode {
                        live.tape.actions = prior;
                    }
                    return Ok(());
                }
                Mode::Replay { game, tape, index } => {
                    let ice = game.r().friendly_ice;
                    **game = tape.start()?;
                    game.data.r.friendly_ice = ice;
                    self.report.totals = Default::default();
                    *index = 1;
                    let members = self.h.members;
                    let (series, speed) = (self.h.series, self.h.speed);
                    self.h = Hud::new(game.r(), 0);
                    self.h.members = members;
                    self.h.series = series;
                    self.h.speed = speed;
                    self.h.enter_duel(&game);
                    self.h.replay = true;
                    self.h.seed = tape.seed;
                    expedition::invalidate();
                    self.h.reset(game);
                    self.show = None;
                    return Ok(());
                }
            }
        }
        self.h.ruler = k.pressed(Tab);
        self.h
            .pan_camera(drag, delta, self.canvas.scale, scroll, dt);
        if !mode.human() || self.show.is_some() {
            for (key, n) in [(Digit1, 1), (Digit2, 2), (Digit4, 4)] {
                if k.just_pressed(key) {
                    self.h.speed = n
                }
            }
        }
        if let Some(t) = &mut self.h.entry {
            *t += dt * (self.h.speed as f64).sqrt();
            if *t >= front::ENTRANCE || k.just_pressed(KeyP) {
                self.h.entry = None;
            }
            return Ok(());
        }
        if let Some(show) = &mut self.show {
            if !self.h.flare
                && (k.just_pressed(Digit1) || k.just_pressed(Digit2) || k.just_pressed(Digit4))
            {
                show.rate = self.h.speed as f64;
            }
            let target = if self.report.playing() {
                &self.report.totals.best.as_ref().unwrap().after
            } else {
                mode.game()
            };
            show.advance(if self.h.fast { dt * 3. } else { dt }, target);
            if show.auto_draw > 0. {
                let ratio = (1. + show.time / show.auto_draw).clamp(0., 1.);
                self.h.charge = (show.time < 0.).then(|| {
                    ratio * self.h.last[show.before.current] as f64 * show.before.r().charge_time
                        / show.before.r().power[1] as f64
                });
            }
            if show.time >= show.duration || k.just_pressed(KeyP) {
                if self.report.playing() {
                    self.report.restore(&mut self.h);
                    self.show = None;
                    return Ok(());
                }
                self.h.after_animation(show, mode.game());
                self.show = None;
            }
            return Ok(());
        }
        let human = mode.human();
        let speed = if human { 1. } else { self.h.speed as f64 };
        if !human && self.delay > 0. {
            self.delay -= dt * speed * if self.h.fast { 3. } else { 1. };
            return Ok(());
        }
        let input = if human {
            Self::input(&mut self.h, mode.game(), k, dt)
        } else {
            None
        };
        if human && input.is_none() {
            return Ok(());
        }
        let before = mode.game().clone();
        let mut submitted = input.clone();
        match mode {
            Mode::Live(s) => {
                if let Some(action) = input {
                    self.h.invalid = 0.;
                    if s.submit(action).is_err() {
                        self.h.attempt = match &submitted {
                            Some(Input::Do {
                                action: Action::Item { id },
                                ..
                            }) => ITEMS.iter().position(|x| *x == id.as_str()),
                            Some(Input::Do {
                                action: Action::Plane { .. },
                                ..
                            }) => Some(5),
                            _ => None,
                        };
                        self.h.invalid = 1.25;
                        return Ok(());
                    }
                } else {
                    let left = s.remaining_ms();
                    self.h.time = left as f64 / 1000.;
                    if !s.poll(false, left)? {
                        return Ok(());
                    }
                    if !before.automatic() {
                        submitted = s.tape.actions.last().cloned()
                    }
                }
            }
            Mode::Replay { game, tape, index } => {
                if !before.automatic() {
                    submitted = tape.actions.get(*index).cloned()
                }
                tape.next(game, index)?
            }
        }
        if journey {
            expedition::invalidate()
        }
        let tape_len = match &*mode {
            Mode::Live(s) => s.tape.actions.len(),
            Mode::Replay { index, .. } => *index,
        };
        let g = mode.game();
        self.report
            .note(&before, g, submitted.as_ref(), tape_len, &self.h.last);
        if let Some(Input::Do {
            action:
                Action::Shoot {
                    angle,
                    power,
                    facing,
                }
                | Action::Plane {
                    angle,
                    power,
                    facing,
                },
            ..
        }) = submitted
        {
            self.h.angle = angle as f64;
            self.h.angles[before.current] = angle as f64;
            self.h.older[before.current] = self.h.last[before.current];
            self.h.last[before.current] = power;
            self.h.facing = facing;
        }
        if let Some(Input::Do {
            action: Action::Flare { angle, facing, .. },
            ..
        }) = submitted
        {
            self.h.angle = angle as f64;
            self.h.facing = facing;
            self.h.flare = true;
        }
        if g.stage != before.stage {
            self.original = Some(g.clone());
        }
        let present = before.actor().status("stone") > 0
            || g.events
                .iter()
                .any(|e| e["kind"] == "status" && e["status"] == "trapped")
            || !g.motion.paths.is_empty()
            || (!human && g.tick > 0)
            || g.events.iter().any(|e| {
                // A step can also emit a fall when the body is placed on the
                // next stair. Keep walking until there is an actual drop.
                if timeline::tag(e, "kind") == "fall" {
                    return (timeline::point(&e["from"])[1] - timeline::point(&e["at"])[1]).abs()
                        > g.r().cell * g.r().stairs as f64 + 1e-6;
                }
                if g.retries()
                    && matches!(timeline::tag(e, "kind"), "walk" | "push")
                    && before
                        .units
                        .iter()
                        .any(|u| u.passive && u.id == e["target"])
                {
                    return true;
                }
                matches!(
                    timeline::tag(e, "kind"),
                    "damage"
                        | "life"
                        | "trap"
                        | "checkpoint"
                        | "reach"
                        | "revive"
                        | "clock_tick"
                        | "pickup"
                        | "explosion"
                        | "dig"
                        | "move"
                        | "heal"
                        | "cage"
                        | "down"
                        | "thaw"
                        | "release"
                        | "clear"
                        | "wave_start"
                        | "escape"
                        | "cage_shift"
                        | "cage_lock"
                        | "loss"
                )
            });
        if !before.selecting() && present {
            self.h.plane = g.motion.plane;
            self.h.flare = g.events.iter().any(|e| e["kind"] == "flare");
            self.show = Some(Playback::from_action(before, g, speed, !human));
        } else if g.turn != before.turn || before.selecting() || before.stage != g.stage {
            if g.stage != before.stage {
                self.h.last = [0; 3];
                self.h.older = [0; 3];
            }
            self.h.reset(g)
        }
        self.delay = if journey {
            if g.selecting() {
                0.7
            } else if g.automatic() {
                0.
            } else {
                0.06
            }
        } else {
            g.r().bot_pause * if g.selecting() { 2. } else { 1. }
        };
        Ok(())
    }
    pub(super) fn input(h: &mut Hud, g: &Game, k: &ButtonInput<KeyCode>, dt: f64) -> Option<Input> {
        let keys = [Digit1, Digit2, Digit3, Digit4, Digit5];
        let digit = keys.iter().position(|v| k.just_pressed(*v));
        if g.selecting() {
            h.card = cycle(
                h.card,
                axis(k, ArrowLeft, ArrowRight, true),
                g.options.len(),
            );
            return digit
                .filter(|i| *i < g.options.len())
                .or_else(|| k.just_pressed(Enter).then_some(h.card))
                .map(|index| Input::Choose { index });
        }
        if h.limit > 0 {
            h.time = (h.time - dt).max(0.);
            if h.time == 0. {
                // Oversized hands must be resolved before a turn can end.
                h.charge = None;
                return Some(Input::play(g.fallback_discard().unwrap_or(Action::Skip)));
            }
        }
        let r = g.r();
        let a = g.actor();
        if a.alive() && g.data.expedition.is_some() {
            let snapshot = expedition::view(g);
            let cards = &snapshot["hand"];
            let n = cards["cards"].as_array().map_or(0, Vec::len);
            if n > 0 {
                let discard = cards["discard"].as_u64().is_some_and(|x| x > 0);
                h.hand = h.hand.min(n - 1);
                if discard || h.ruler {
                    h.hand = cycle(h.hand, axis(k, ArrowLeft, ArrowRight, true), n);
                }
                let play = k.just_pressed(KeyH);
                let cmd = if discard && (play || k.just_pressed(Enter)) {
                    Some(("discard", h.hand))
                } else if !discard && play && cards["play"].is_string() {
                    Some(("play", 0))
                } else if !discard
                    && k.just_pressed(KeyG)
                    && cards["paint_options"][h.hand].is_string()
                {
                    Some(("paint", h.hand))
                } else {
                    None
                };
                if let Some((command, index)) = cmd {
                    h.charge = None;
                    return Some(Input::play(Action::Hand {
                        command: command.into(),
                        index,
                    }));
                }
                if discard || h.ruler {
                    h.charge = None;
                    return None;
                }
            }
        }
        let horizontal = axis(k, ArrowLeft, ArrowRight, false);
        let vertical = axis(k, ArrowDown, ArrowUp, false);
        if k.just_pressed(KeyL) && expedition::can_flare(g) {
            h.flare = !h.flare;
            h.plane = false;
        }
        let mut keys = std::mem::take(&mut h.keys);
        let fire = a.alive() && keys.aim(h, k, r, dt);
        if h.plane
            && (a.plane_left <= 0
                || a.plane_wait > 0
                || g.plane_locked()
                || a.status("trapped") > 0)
        {
            h.invalid = 1.25;
            h.attempt = Some(5);
            h.plane = false;
        }
        if h.plane || h.charge.is_some() {
            h.landed = 0.;
        }
        h.limit_angle(g);
        h.angles[g.current] = h.angle;
        h.keys = keys;
        let action = if k.just_pressed(KeyP) {
            Action::Skip
        } else if !a.alive() {
            let len = ((horizontal * horizontal + vertical * vertical) as f64).sqrt();
            if len == 0. || g.ghost_left <= 0. {
                return None;
            }
            let d = (r.walk * dt).min(g.ghost_left) / len;
            Action::Float {
                x: (a.x + d * horizontal as f64).clamp(0., g.ground.span()),
                y: (a.y + d * vertical as f64).clamp(0., g.ground.top()),
            }
        } else if fire {
            let angle = h.angle as i32;
            let power = h.preview_power(g);
            let facing = h.facing;
            h.charge = None;
            if std::mem::take(&mut h.flare) {
                Action::Flare {
                    facing,
                    angle,
                    power,
                }
            } else if std::mem::take(&mut h.plane) {
                Action::Plane {
                    facing,
                    angle,
                    power,
                }
            } else {
                Action::Shoot {
                    facing,
                    angle,
                    power,
                }
            }
        } else if let Some(i) = digit {
            Action::Item {
                id: ITEMS[i].into(),
            }
        } else {
            let mut keys = std::mem::take(&mut h.keys);
            let step = keys.stride(h, g, k, dt);
            h.keys = keys;
            step?
        };
        Some(Input::play(action))
    }
}
