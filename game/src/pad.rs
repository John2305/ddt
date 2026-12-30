//! Two local XInput players share the existing menu, turn and replay actions.
//! Human seats are numbered separately from bots and empty lobby slots.
use super::*;
use KeyCode::*;
pub(crate) mod demo;
mod source;
use source::*;
pub(crate) use source::{Reader, Sample};
#[cfg(test)]
mod tests;

#[derive(Default, Copy, Clone)]
pub(crate) struct Hints {
    pub active: bool,
    pub connected: [bool; 2],
    pub lost: Option<usize>,
    pub ready: [bool; 2],
}

#[derive(Default)]
pub(crate) struct Pads {
    devices: [Device; 2],
    pub ports: [Option<Sample>; 4],
    pub hints: Hints,
    charging: Option<usize>,
    previous_walk: i32,
    fine: f64,
    seat: Option<usize>,
}

impl Pads {
    pub fn blur(&mut self) {
        self.charging = None;
        self.seat = None;
        for d in &mut self.devices {
            d.ready = false;
        }
    }

    fn sample(&mut self, dt: f64) -> ([Frame; 2], [bool; 2]) {
        let mut lost = [false; 2];
        for (i, device) in self.devices.iter_mut().enumerate() {
            if device.port.is_some_and(|p| self.ports[p].is_none()) {
                *device = Device::default();
                lost[i] = true;
            }
        }
        // A missing first pad leaves a hole. Never renumber the second
        // player or pass held buttons to another player on a disconnect.
        for p in 0..self.ports.len() {
            if self.ports[p].is_some()
                && !self.devices.iter().any(|d| d.port == Some(p))
                && let Some(d) = self.devices.iter_mut().find(|d| d.port.is_none())
            {
                d.port = Some(p);
            }
        }
        let frames = std::array::from_fn(|i| {
            let d = &mut self.devices[i];
            self.hints.connected[i] = d.port.is_some();
            d.port
                .and_then(|p| self.ports[p])
                .map(|s| d.sample(s, dt))
                .unwrap_or_default()
        });
        if !self.hints.connected.contains(&true) {
            self.hints.active = false;
        }
        (frames, lost)
    }

    fn aim(&mut self, f: Frame, h: &mut Hud, k: &mut ButtonInput<KeyCode>, dt: f64) {
        let x = f.left.x;
        let y = f.left.y;
        let walk = if x.abs() > 0.54 && x.abs() > y.abs() * 1.25 {
            x.signum() as i32
        } else {
            0
        };
        for (dir, bit, code) in [(-1, LEFT, ArrowLeft), (1, RIGHT, ArrowRight)] {
            if f.down(bit) || walk == dir {
                held(
                    k,
                    code,
                    f.tap(bit) || (walk == dir && walk != self.previous_walk),
                );
            }
        }
        self.previous_walk = walk;
        for (bit, code) in [(UP, ArrowUp), (DOWN, ArrowDown)] {
            if f.down(bit) {
                held(k, code, f.tap(bit));
            }
        }
        // Aim in the upper semicircle. Below the rim is horizontal. Ignore
        // the return through the middle so letting go retains the angle.
        if f.right.length_squared() >= 0.54 * 0.54 && !f.down(UP | DOWN) {
            let v = f.right;
            if v.x.abs() > 0.025 {
                h.facing = Facing::toward(v.x as f64);
            }
            h.angle = v.y.max(0.).atan2(v.x.abs()).to_degrees().round() as f64;
            self.fine = 0.;
        } else if y.abs() > 0.25 && y.abs() >= x.abs() && !f.down(UP | DOWN) {
            // Integrate fractional degrees, then step the integer display
            // and actual shot together regardless of the frame rate.
            let amount = ((y.abs() as f64 - 0.25) / 0.75).clamp(0., 1.);
            let dir = y.signum() as f64;
            if self.fine * dir < 0. {
                self.fine = 0.;
            }
            self.fine += dir * (4. + 48. * amount * amount) * dt;
            let n = (self.fine.abs() + 1e-8).floor() * dir;
            h.angle += n;
            self.fine -= n;
        } else {
            self.fine = 0.;
        }
    }

    fn trigger(&mut self, i: usize, f: Frame, h: &mut Hud, k: &mut ButtonInput<KeyCode>) {
        if f.tap(RT) && h.charge.is_none() && !k.pressed(Space) && !k.just_released(Space) {
            self.charging = Some(i);
        }
        if self.charging != Some(i) {
            return;
        }
        // Only the trigger that began this charge can end it. In particular
        // a disconnect isn't a release, and a second input cannot restart it.
        k.reset(Space);
        held(k, Space, f.tap(RT));
        if f.released & RT != 0 {
            k.release(Space);
            self.charging = None;
        }
    }
}

impl Hud {
    pub(super) fn key(&self, index: usize) -> String {
        if !self.pad {
            return self.bindings.key(index);
        }
        match index {
            0 => "←",
            1 => "→",
            2 => "↑",
            3 => "↓",
            4 => "RT",
            5 | 8..=12 => "LB/RB + X",
            6 => "B",
            7 => "LT",
            13 => "R3 + A",
            14 => "R3 + X",
            15 => "R3 + Y",
            16 => "R3 + B",
            17 => "Y",
            18 => "View",
            19 => "L3",
            20 => "A",
            21 => "LT + X",
            _ => unreachable!("unassigned control"),
        }
        .to_string()
    }
}

impl Client {
    pub(super) fn sync_pad_hints(&mut self) {
        let mut hints = self.pads.hints;
        hints.ready = self.pads.devices.each_ref().map(|d| d.ready);
        // A third local player or an unoccupied pad slot uses keys.
        if let Some(Mode::Live(s)) = &self.mode
            && s.keyboard()
            && !self.h.paused
            && self.show.is_none()
            && s.game.result.is_none()
            && self.h.entry.is_none()
        {
            let rank = self.menu.seats[..s.game.current]
                .iter()
                .filter(|&&seat| seat == 0)
                .count();
            hints.active &= hints.connected.get(rank) == Some(&true);
        }
        self.h.pad = hints.active;
        self.canvas.pads = hints;
    }
}

fn held(k: &mut ButtonInput<KeyCode>, key: KeyCode, edge: bool) {
    if !k.pressed(key) {
        k.press(key);
        if !edge {
            k.clear_just_pressed(key);
        }
    }
}

fn arrows(k: &mut ButtonInput<KeyCode>, dir: u32) {
    for (bit, key) in [
        (UP, ArrowUp),
        (DOWN, ArrowDown),
        (LEFT, ArrowLeft),
        (RIGHT, ArrowRight),
    ] {
        if dir & bit != 0 {
            k.press(key);
        }
    }
}

impl Client {
    fn pad_front(&mut self, i: usize, f: Frame, k: &mut ButtonInput<KeyCode>) {
        if f.tap(B) || (self.h.paused && f.tap(START)) {
            k.press(Escape);
            return;
        }
        if self.menu.binding.is_some() {
            return;
        }
        if self.error.is_some() && f.tap(Y) {
            k.press(F5);
        }
        if self.mode.is_none() && self.error.is_none() {
            match self.menu.page {
                Page::Seats if f.tap(START) => {
                    // Start on pad 2 sets up both human seats in one press.
                    self.menu.slots[..=i].fill(0);
                    self.menu.row = 7;
                    self.menu.cue = Some("confirm");
                    return;
                }
                Page::Curses if f.tap(X) => k.press(Backspace),
                Page::Expedition if self.menu.row == 1 => {
                    if f.tap(X) {
                        k.press(Backspace);
                    }
                    if f.tap(Y) {
                        k.press(Delete);
                    }
                }
                Page::Keys if f.tap(A) => {
                    // The pad diagram is read-only. Never bind a synthetic
                    // button as a real key or reset the user's layout.
                    k.press(Escape);
                    return;
                }
                _ => {}
            }
        }
        arrows(k, f.nav);
        if f.tap(A) {
            k.press(Enter);
        }
    }

    pub(super) fn pad_input(&mut self, k: &mut ButtonInput<KeyCode>, desktop: bool, dt: f64) {
        let (frames, lost) = self.pads.sample(dt);
        let over = self
            .mode
            .as_ref()
            .is_some_and(|m| m.game().result.is_some())
            && self.show.is_none();
        let battle = !over && self.mode.is_some() && self.error.is_none() && !self.h.paused;
        let mut seat = None;
        if let Some(Mode::Live(s)) = &self.mode {
            let g = &s.game;
            let human_count = self.menu.seats[..g.seats]
                .iter()
                .filter(|v| **v == 0)
                .count();
            if g.result.is_none()
                && let Some(index) = lost.iter().take(human_count).position(|v| *v)
            {
                self.h.paused = true;
                self.h.pause_row = 0;
                self.h.charge = None;
                self.h.keys = Default::default();
                self.pointer.grip = None;
                self.pads.charging = None;
                self.pads.seat = None;
                self.pads.hints.lost = Some(index);
                self.pads.hints.active = false;
                *k = ButtonInput::default();
                return;
            }
            if battle && s.keyboard() && self.show.is_none() && self.h.entry.is_none() {
                seat = Some(
                    self.menu.seats[..g.current]
                        .iter()
                        .filter(|v| **v == 0)
                        .count(),
                );
            }
        }
        if !self.h.paused {
            self.pads.hints.lost = None;
        }
        if self.pads.seat != seat {
            self.pads.seat = seat;
            self.pads.charging = None;
            self.pads.previous_walk = 0;
            self.pads.fine = 0.;
        }
        let allowed = |i: usize| seat.is_none_or(|owner| i == owner);
        if desktop || self.menu.binding.is_some() {
            self.pads.hints.active = false;
        } else if frames.iter().enumerate().any(|(i, f)| {
            // Connecting a pad or nudging an unused stick in a menu isn't input.
            allowed(i)
                && (f.hit != 0
                    || f.nav != 0
                    || (seat.is_some() && f.activity)
                    || (self.pads.charging == Some(i) && f.released & RT != 0))
        }) {
            self.pads.hints.active = true;
        }
        if !self.pads.hints.connected.contains(&true) {
            return;
        }
        for (i, f) in frames.into_iter().enumerate() {
            if !allowed(i) || !self.pads.hints.connected[i] {
                continue;
            }
            if self.pads.charging == Some(i)
                && (f.down(VIEW | RS | LT)
                    || k.pressed(KeyI)
                    || k.pressed(Tab)
                    || k.just_pressed(Escape)
                    || !f.down(RT) && f.released & RT == 0)
            {
                self.pads.charging = None;
                self.h.charge = None;
            }
            let journey = self
                .mode
                .as_ref()
                .is_some_and(|m| m.game().data.expedition.is_some());
            if journey && (battle || over) && f.down(VIEW) {
                held(k, KeyI, f.tap(VIEW));
                arrows(k, f.nav & (LEFT | RIGHT));
                continue;
            }
            if !battle {
                self.pad_front(i, f, k);
                continue;
            }
            if f.tap(START) {
                k.press(Escape);
                self.pads.charging = None;
                return;
            }
            if journey && f.down(LS) {
                held(k, ShiftLeft, f.tap(LS));
            }
            if f.down(LT) {
                held(k, Tab, f.tap(LT));
            }
            if f.down(RS) {
                for (mask, code) in [(A, KeyZ), (X, KeyX), (Y, KeyC), (B, KeyV)] {
                    if f.tap(mask) {
                        k.press(code);
                    }
                }
                continue;
            }
            if seat.is_none() {
                if f.tap(B) {
                    k.press(KeyP);
                }
                if f.tap(LB | RB) {
                    let faster = f.tap(RB);
                    k.press(match (self.h.speed, faster) {
                        (1, true) | (4, false) => Digit2,
                        (2, true) | (1, false) => Digit4,
                        _ => Digit1,
                    });
                }
                continue;
            }
            let g = self.mode.as_ref().unwrap().game();
            if g.selecting() || g.fallback_discard().is_some() {
                arrows(k, f.nav & (LEFT | RIGHT));
                if f.tap(A) {
                    k.press(Enter);
                }
                continue;
            }
            if f.tap(B) {
                if self.h.charge.take().is_some() {
                    self.pads.charging = None;
                    self.pointer.grip = None;
                } else {
                    k.press(KeyP);
                }
                continue;
            }
            if !g.actor().alive() {
                arrows(k, f.held | f.direction);
                continue;
            }
            if journey && f.tap(A) {
                k.press(KeyH);
            }
            if k.pressed(Tab) {
                arrows(k, f.nav & (LEFT | RIGHT));
                if f.tap(X) {
                    k.press(KeyG);
                }
                continue;
            }
            if f.tap(Y) {
                k.press(KeyL);
            }
            let step = i32::from(f.tap(RB)) - i32::from(f.tap(LB));
            self.h.tool = control::cycle(self.h.tool, step, ITEMS.len() + 1);
            if f.tap(X) {
                k.press([Digit1, Digit2, Digit3, Digit4, Digit5, KeyF][self.h.tool]);
            }
            self.pads.aim(f, &mut self.h, k, dt);
            self.pads.trigger(i, f, &mut self.h, k);
        }
    }
}
