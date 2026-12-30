//! Input-only, 60 Hz walkthrough for the windowless renderer. No device
//! polling, driver emulation, direct game edits or system input events.
use super::*;

#[derive(Default)]
pub(crate) struct Demo {
    solo: bool,
    guide: bool,
    switch: bool,
    turn: Option<u64>,
    age: u32,
    turns: usize,
    shot: Option<(f64, u32)>,
}

impl Demo {
    pub fn new(c: &mut Client, args: &[String]) -> Result<Self, String> {
        let solo = args.iter().any(|v| v == "--solo");
        if solo && !c.menu.bots.iter().any(|b| b.name == "Basic") {
            return Err("Install Basic to capture a single-pad match".into());
        }
        if args.iter().any(|v| v == "--save") {
            c.restore_settings();
        }
        c.menu.next_seed = Some(53015);
        Ok(Self {
            solo,
            guide: args.iter().any(|v| v == "--guide"),
            switch: args.iter().any(|v| v == "--switch"),
            ..Self::default()
        })
    }

    pub fn step(&mut self, c: &mut Client, frame: u32) -> Option<KeyCode> {
        let mut input = Sample::default();
        c.pads.ports = [Some(input), (!self.solo).then_some(input), None, None];
        if self.guide {
            input.buttons = match frame {
                20 | 32 | 44 | 96 | 109 => UP,
                68 | 140 | 363 => A,
                282 | 306 | 505 => B,
                334 => DOWN,
                _ => 0,
            } as u16;
            c.pads.ports[0] = Some(input);
            return None;
        }
        let Some(mode) = &c.mode else {
            input.buttons = match frame {
                20 | 133 | 153 | 163 => DOWN,
                49 | 191 => A,
                83 | 94 | 105 => UP,
                120 => RIGHT,
                143 => LEFT,
                _ => 0,
            } as u16;
            if frame == 68 && !self.solo {
                c.pads.ports[1] = Some(Sample {
                    buttons: START as u16,
                    ..input
                });
            }
            c.pads.ports[0] = Some(input);
            return None;
        };
        let g = mode.game();
        if c.show.is_some() || !mode.human() {
            if c.h.speed == 1 && g.result.is_none() {
                input.buttons = LB as u16;
                c.pads.ports[0] = Some(input);
            }
            return None;
        }
        if c.h.entry.is_some() || g.result.is_some() {
            return None;
        }
        let i = g.current;
        if self.turn != Some(g.turn) {
            self.turn = Some(g.turn);
            self.turns += 1;
            self.shot = None;
            self.age = 0;
        }
        let mut age = self.age;
        self.age += 1;
        if self.switch && self.turns == 1 {
            if age < 172 {
                if (8..45).contains(&age) || (80..89).contains(&age) {
                    input.rt = 234;
                }
                if age == 100 {
                    input.buttons = A as u16;
                }
                c.pads.ports[i] = (!(45..80).contains(&age)).then_some(input);
                if (46..100).contains(&age) {
                    assert!(c.h.paused && c.h.charge.is_none());
                }
                if age == 111 {
                    return Some(KeyCode::ArrowUp);
                }
                if (131..=163).contains(&age) {
                    c.pointer
                        .set(Some(Vec2::new(1120., 55.)), age == 131, age < 163);
                }
                if age == 164 {
                    c.pointer.set(None, false, false);
                }
                return None;
            }
            age -= 172;
        }
        input.buttons = match age {
            3 | 8 => RB,
            13 | 19 => X,
            _ => 0,
        } as u16;
        if age >= 24 {
            let (elevation, hold) = *self.shot.get_or_insert_with(|| example_shot(g));
            if age < 36 {
                let a = elevation.to_radians();
                let side = (g.units[1 - i].x - g.actor().x).signum();
                input.rx = (side * a.cos() * 32000.) as i16;
                input.ry = (a.sin() * 32000.) as i16;
            }
            if (36..36 + hold).contains(&age) {
                input.rt = 214;
            }
            if age == 36 + hold {
                println!(
                    "pad {} turn {} angle {:.0} power {} release on frame {}",
                    i + 1,
                    g.turn,
                    c.h.angle,
                    ((hold as f64 / 60.) * g.r().power[1] as f64 / g.r().charge_time).round(),
                    frame
                );
            }
            assert!(age < 36 + hold + 60, "Controller shot did not advance");
        }
        c.pads.ports[i] = Some(input);
        None
    }
}

// Pick a representative arc for the clip on a scratch copy. The actual
// match still receives a stick vector and physical trigger edges only.
fn example_shot(g: &Game) -> (f64, u32) {
    let target = 1 - g.current;
    let facing = Facing::toward(g.units[target].x - g.actor().x);
    let mut copy = g.clone();
    let mut best = (i32::MIN, 45., 81);
    for angle in [38, 52, 61, 70, 26, 77] {
        for hold in 47..=149 {
            let power =
                (hold as f64 / 60. / g.r().charge_time * g.r().power[1] as f64).round() as i32;
            copy.clone_from(g);
            if copy
                .act(&Action::Shoot {
                    facing,
                    angle,
                    power,
                })
                .is_err()
            {
                continue;
            }
            let dealt = g.units[target].hp - copy.units[target].hp;
            if dealt > best.0 {
                best = (dealt, angle as f64, hold);
                if !copy.units[target].alive() || dealt >= 340 {
                    break;
                }
            }
        }
        if best.0 >= 340 || best.0 >= g.units[target].hp {
            break;
        }
    }
    (best.1, best.2)
}
