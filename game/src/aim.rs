use super::*;
use KeyCode::*;

/// Integrate between key edges. The press frame belongs to the previous
/// state, the release frame to the held state. Never count both.
#[derive(Default, Clone)]
pub(super) struct Keys {
    dir: i32,
    age: f64,
    walking: i32,
    turn_delay: f64,
}

fn repeats(age: f64, rate: f64) -> i32 {
    // Accelerate for one second, from 20 to 64 degrees/s at the default
    // rate. 42 + 48 + the initial step traverses the complete quadrant.
    let t = (age - 0.25).max(0.);
    let ramp = t.min(1.);
    ((ramp * (0.5 + 0.55 * ramp) + (t - ramp) * 1.6) * rate + 1e-8).floor() as i32
}

impl Keys {
    pub fn aim(&mut self, h: &mut Hud, k: &ButtonInput<KeyCode>, r: &Rules, dt: f64) -> bool {
        let tap = k.just_pressed(ArrowUp) as i32 - k.just_pressed(ArrowDown) as i32;
        let down = k.pressed(ArrowUp) as i32 - k.pressed(ArrowDown) as i32;
        let mut change =
            self.dir * (repeats(self.age + dt, r.angle_rate) - repeats(self.age, r.angle_rate));
        self.age += dt;
        if self.dir != down || tap != 0 {
            self.age = 0.;
            self.dir = down;
            change += tap;
        }
        h.angle = (h.angle + change as f64).clamp(r.angle[0] as f64, r.angle[1] as f64);
        if k.just_pressed(KeyF) {
            h.plane = !h.plane;
            h.flare = false;
        }
        if k.just_pressed(Space) {
            h.charge = Some(0.);
        } else if let Some(t) = &mut h.charge {
            *t += dt;
        }
        k.just_released(Space) && h.charge.is_some()
    }

    pub fn stride(
        &mut self,
        h: &mut Hud,
        g: &Game,
        k: &ButtonInput<KeyCode>,
        dt: f64,
    ) -> Option<Action> {
        let tap = k.just_pressed(ArrowRight) as i32 - k.just_pressed(ArrowLeft) as i32;
        let down = k.pressed(ArrowRight) as i32 - k.pressed(ArrowLeft) as i32;
        let dir = if tap != 0 { tap } else { down };
        let reverse = dir != 0 && Facing::toward(dir as f64) != h.facing;
        if reverse {
            h.facing = Facing::toward(dir as f64);
            self.turn_delay = 0.12;
        } else if self.walking != dir {
            self.turn_delay = 0.;
        }
        self.walking = down;
        if reverse && g.actor().facing != h.facing {
            return Some(Action::Turn);
        }
        if down == 0 || reverse || g.actor().status("trapped") > 0 {
            return None;
        }
        let elapsed = (dt - self.turn_delay).max(0.);
        self.turn_delay = (self.turn_delay - dt).max(0.);
        let r = g.r();
        let step = (elapsed * r.walk).min(g.actor().free_walk + g.actor().stamina / r.move_cost);
        (step > 1e-8).then_some(Action::Walk {
            dx: step * down as f64,
        })
    }
}

impl Hud {
    pub fn pan_camera(&mut self, drag: bool, delta: Vec2, scale: f64, scroll: f32, dt: f64) {
        self.zoom = (self.zoom * (scroll as f64 * 0.1).exp()).clamp(0.55, 2.2);
        if drag {
            self.pan[0] -= delta.x as f64 / scale;
            self.pan[1] += delta.y as f64 / scale;
            self.free = 1.;
        } else {
            self.free -= dt;
            if self.free < 0. {
                let decay = (-8. * dt.min(-self.free)).exp();
                self.pan = self
                    .pan
                    .map(|v| if v.abs() < 0.001 { 0. } else { v * decay });
            }
        }
    }

    pub fn power(&self, r: &Rules) -> i32 {
        let Some(t) = self.charge else { return 0 };
        let ratio = 1. - ((t / r.charge_time) % 2. - 1.).abs();
        (ratio * r.power[1] as f64 + 1e-8).round() as i32
    }

    pub fn ceiling(&self, g: &Game) -> i32 {
        if self.plane {
            g.plane_power_limit()
        } else {
            g.r().power[1]
        }
    }
    /// Keep the rate in power units per second when a room shortens the gauge.
    pub fn strength(&self, g: &Game) -> i32 {
        let r = g.r();
        let limit = self.ceiling(g);
        if limit == r.power[1] {
            return self.power(r);
        }
        let raw = self.charge.unwrap_or(0.) * r.power[1] as f64 / r.charge_time;
        let cap = limit.max(1) as f64;
        (cap - (raw % (2. * cap) - cap).abs() + 1e-8).round() as i32
    }
    pub fn returning(&self, g: &Game) -> bool {
        let cap = self.ceiling(g).max(1) as f64;
        let raw = self.charge.unwrap_or(0.) * g.r().power[1] as f64 / g.r().charge_time;
        raw.rem_euclid(2. * cap) >= cap
    }
    pub fn preview_power(&self, g: &Game) -> i32 {
        let r = g.r();
        let seat = g.current;
        let p = if self.charge.is_some() {
            self.strength(g)
        } else {
            if self.last[seat] > 0 {
                self.last[seat]
            } else {
                r.power[1] / 2
            }
        };
        p.clamp(r.power[0], self.ceiling(g))
    }
}
