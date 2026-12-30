//! The window is the only caller of Reader. A film supplies the same port
//! samples in memory, without opening or simulating a system device.
use bevy::prelude::Vec2;

pub(super) const UP: u32 = 1;
pub(super) const DOWN: u32 = 2;
pub(super) const LEFT: u32 = 4;
pub(super) const RIGHT: u32 = 8;
pub(super) const START: u32 = 0x10;
pub(super) const VIEW: u32 = 0x20;
pub(super) const LS: u32 = 0x40;
pub(super) const RS: u32 = 0x80;
pub(super) const LB: u32 = 0x100;
pub(super) const RB: u32 = 0x200;
pub(super) const A: u32 = 0x1000;
pub(super) const B: u32 = 0x2000;
pub(super) const X: u32 = 0x4000;
pub(super) const Y: u32 = 0x8000;
pub(super) const LT: u32 = 1 << 16;
pub(super) const RT: u32 = 1 << 17;
const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(crate) struct Sample {
    pub packet: u32,
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

#[derive(Default)]
pub(crate) struct Reader {
    retry: [f64; 4],
}
impl Reader {
    pub fn read(&mut self, dt: f64) -> [Option<Sample>; 4] {
        std::array::from_fn(|i| {
            self.retry[i] -= dt;
            if self.retry[i] > 0. {
                return None;
            }
            let state = read_port(i as u32);
            // Keep polling occupied ports at frame rate. Disconnected ports
            // can be slow on Windows, so stagger their discovery.
            self.retry[i] = if state.is_some() {
                0.
            } else {
                0.35 + i as f64 * 0.04
            };
            state
        })
    }
}

#[cfg(windows)]
fn read_port(port: u32) -> Option<Sample> {
    #[link(name = "xinput9_1_0")]
    unsafe extern "system" {
        fn XInputGetState(port: u32, state: *mut Sample) -> u32;
    }
    const _: () = assert!(std::mem::size_of::<Sample>() == 16);
    let mut state = Sample::default();
    // SAFETY: Sample has the C layout of XINPUT_STATE, with a writable
    // 12-byte XINPUT_GAMEPAD after the packet number. No pointer escapes.
    (unsafe { XInputGetState(port, &mut state) } == 0).then_some(state)
}

#[cfg(not(windows))]
fn read_port(_: u32) -> Option<Sample> {
    None
}

#[derive(Clone, Copy, Default)]
pub(super) struct Frame {
    pub held: u32,
    pub hit: u32,
    pub released: u32,
    pub nav: u32,
    pub direction: u32,
    pub activity: bool,
    pub left: Vec2,
    pub right: Vec2,
}
impl Frame {
    pub fn down(self, mask: u32) -> bool {
        self.held & mask != 0
    }
    pub fn tap(self, mask: u32) -> bool {
        self.hit & mask != 0
    }
}

#[derive(Default)]
pub(super) struct Device {
    pub port: Option<usize>,
    pub ready: bool,
    previous: u32,
    cursor: u32,
    repeat: f64,
    last_sticks: [Vec2; 2],
}

fn stick(x: i16, y: i16) -> Vec2 {
    let v = Vec2::new(x as f32, y as f32) / 32768.;
    if v.length_squared() < 0.24 * 0.24 {
        Vec2::ZERO
    } else {
        v.clamp_length_max(1.)
    }
}

fn cardinal(v: Vec2, was: u32) -> u32 {
    let limit = if was == 0 { 0.54 } else { 0.38 };
    if v.abs().max_element() < limit {
        0
    } else if v.x.abs() > v.y.abs() {
        if v.x > 0. { RIGHT } else { LEFT }
    } else if v.y > 0. {
        UP
    } else {
        DOWN
    }
}

impl Device {
    pub fn sample(&mut self, s: Sample, dt: f64) -> Frame {
        let left = stick(s.lx, s.ly);
        let right = stick(s.rx, s.ry);
        let mut held = u32::from(s.buttons) & 0xf3ff;
        for (value, bit) in [(s.lt, LT), (s.rt, RT)] {
            if value >= if self.previous & bit != 0 { 28 } else { 56 } {
                held |= bit;
            }
        }
        if !self.ready {
            // A held trigger on connect, reconnect or refocus must never fire.
            self.ready = held == 0 && left == Vec2::ZERO && right == Vec2::ZERO;
            self.previous = 0;
            self.cursor = 0;
            self.last_sticks = [Vec2::ZERO; 2];
            return Frame::default();
        }
        let hit = held & !self.previous;
        let released = self.previous & !held;
        self.previous = held;
        let mut dir = held & DIRECTIONS;
        if dir == 0 {
            dir = cardinal(left, self.cursor);
        }
        let mut nav = 0;
        if dir != self.cursor {
            self.cursor = dir;
            self.repeat = 0.39;
            nav = dir;
        } else if dir != 0 {
            self.repeat -= dt;
            if self.repeat <= 0. {
                self.repeat = 0.12;
                nav = dir;
            }
        }
        let mut activity = hit != 0 || nav != 0;
        for (last, v) in self.last_sticks.iter_mut().zip([left, right]) {
            if v == Vec2::ZERO {
                *last = v;
            } else if v.distance_squared(*last) > 0.06 * 0.06 {
                *last = v;
                activity = true;
            }
        }
        Frame {
            held,
            hit,
            released,
            nav,
            direction: dir,
            activity,
            left,
            right,
        }
    }
}
