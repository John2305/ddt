//! A small pulse-wave ensemble. Offbeat echoes answer the melody in
//! reverse in the mirror room. All oscillators stop below Nyquist.
use crate::{Collection, synth::*};
use std::f32::consts::TAU;
pub(super) const HALL: [[i32; 8]; 8] = [
    [69, 72, 0, 76, 75, 0, 72, 0],
    [0, 71, 0, 67, 0, 0, 64, 67],
    [69, 0, 72, 0, 77, 76, 0, 72],
    [71, 0, 68, 0, 0, 0, 64, 0],
    [64, 69, 72, 0, 76, 79, 0, 76],
    [74, 0, 69, 0, 65, 0, 67, 69],
    [72, 0, 71, 72, 0, 76, 74, 0],
    [71, 0, 68, 0, 0, 64, 68, 71],
];
pub(super) const CROSS: [[i32; 8]; 8] = [
    [65, 69, 0, 72, 0, 76, 77, 0],
    [76, 0, 72, 0, 71, 0, 67, 0],
    [65, 69, 72, 0, 74, 71, 0, 69],
    [68, 0, 0, 64, 71, 0, 68, 0],
    [76, 0, 0, 72, 69, 0, 65, 0],
    [69, 0, 74, 0, 77, 74, 0, 72],
    [71, 74, 0, 72, 0, 69, 0, 65],
    [68, 0, 0, 64, 0, 0, 0, 0],
];
pub(super) const CHORDS: [[i32; 4]; 8] = [
    [45, 57, 60, 64],
    [43, 55, 59, 64],
    [41, 57, 60, 65],
    [40, 56, 59, 64],
    [45, 57, 60, 64],
    [38, 53, 57, 62],
    [43, 55, 59, 62],
    [40, 56, 59, 64],
];
/// A pulse and triangle pair with a soft high end.
pub fn chip(s: &mut Sound, t: f32, len: f32, from: f32, to: f32, duty: f32, gain: f32) {
    let mut phase = 0.;
    let mut partials = [0.; 10];
    for (i, w) in partials.iter_mut().enumerate() {
        let k = (i + 1) as f32;
        if k * from.max(to) > 7800. {
            continue;
        }
        *w = if duty == 0. {
            if i % 2 == 1 {
                0.
            } else if i % 4 == 0 {
                1. / k.powi(2)
            } else {
                -1. / k.powi(2)
            }
        } else {
            (TAU * 0.5 * duty * k).sin() / k
        }
    }
    s.add(t, len, |u, _| {
        let x = u / len;
        phase += TAU * (from + (to - from) * x.sqrt()) / SR as f32;
        let mut pulse = 0.;
        for (i, w) in partials.iter().enumerate() {
            if *w != 0. {
                pulse += w * (phase * (i + 1) as f32).sin();
            }
        }
        let env = unit(u * 260.) * unit((len - u) * 61.) * (1. - 0.38 * x);
        gain * pulse * env
    })
}
fn lead(bus: &mut Loop, bar: usize, boss: bool) {
    let t = bar as f32 * 4.;
    let part = bar / 8;
    let row = if part == 2 { CROSS } else { HALL }[bar % 8];
    let other = part == 1 || (part == 3 && bar % 2 == 1);
    let color = if other {
        0.5
    } else if boss {
        0.205
    } else {
        0.278
    };
    for (i, key) in row.iter().copied().enumerate() {
        if key == 0 {
            continue;
        }
        let span = row[i + 1..]
            .iter()
            .position(|x| *x != 0)
            .map_or(8 - i, |p| p + 1);
        let len = (span as f32 * 0.5 - 0.057) * bus.beat;
        let f = hz(key - if other { 12 } else { 0 });
        let mut s = Sound::new(len + 0.11, 111 + (bar * 8 + i) as u32);
        chip(&mut s, 0.001, len, f, f, color, 0.76);
        chip(&mut s, 0.006, len * 0.89, f * 0.5, f * 0.5, 0., 0.35);
        if i == 0 && span > 1 {
            s.bell(0.017, f * 2., len, 0.123);
        }
        let slot = t + i as f32 * 0.5;
        bus.place(
            slot,
            if other { -0.15 } else { 0.11 },
            if i == 0 { 0.76 } else { 0.61 },
            &s,
        );
        if boss {
            let time = t + 3.5 - i as f32 * 0.5;
            let mut reflection = Sound::new(0.31, 2357);
            chip(
                &mut reflection,
                0.,
                0.28 * bus.beat,
                f * 0.5,
                f * 0.5,
                0.5,
                0.67,
            );
            bus.place(time, -0.55, 0.21, &reflection);
        } else if i % 2 == 0 {
            bus.place(slot + 0.75, 0.48, 0.112, &s)
        }
    }
}
fn floor(bus: &mut Loop, bar: usize, boss: bool) {
    let t = bar as f32 * 4.;
    let chord = CHORDS[bar % 8];
    for j in 0..16 {
        let mut n = Sound::new(0.96, (bar * 16 + j) as u32 + 871);
        if (j % 4 == 0 || j == 10) && (bar % 8 != 7 || j < 12) {
            let pitch = match j {
                4 => chord[0] + 7,
                8 => chord[0] + 12,
                12 => CHORDS[(bar + 1) % 8][0] - 1,
                _ => chord[0],
            };
            let f = hz(pitch);
            chip(
                &mut n,
                0.,
                bus.beat * if j == 8 || j == 10 { 0.47 } else { 0.84 },
                f,
                f,
                0.,
                0.72,
            );
            n.tone(0., 0.41, f * 0.5, f * 0.5, 0.01, 0.15, 0.41);
        } else if (boss || j % 2 == 0) && bar % 8 != 7 {
            let k = [1, 2, 3, 2, 1, 3, 2, 3][j % 8];
            let f = hz(chord[k] + if j % 4 == 3 { 12 } else { 0 });
            chip(
                &mut n,
                0.,
                0.183 * bus.beat,
                f,
                f,
                if boss { 0.28 } else { 0.5 },
                0.208,
            );
        }
        if j == 0 || (boss && j == 10) {
            n.tone(0., 0.219, 228., 60., 0.001, 0.077, 0.91);
            n.air(0.003, 0.098, 121., 1520., 0.001, 0.018, 0.29);
        }
        if matches!(j, 4 | 12) || boss && bar % 4 == 3 && j > 10 {
            n.air(0., 0.15, 670., 4290., 0.002, 0.033, 0.71);
            chip(&mut n, 0., 0.084, 213., 105., 0.5, 0.24)
        } else if j % 4 == 2 || boss && j % 2 == 1 {
            n.air(
                0.003,
                0.063,
                2500.,
                5900.,
                0.002,
                0.012,
                if j % 2 == 1 { 0.16 } else { 0.36 },
            );
        }
        let side = if j % 4 == 0 {
            0.
        } else if j % 3 == 0 {
            0.33
        } else {
            -0.28
        };
        bus.place(t + j as f32 * 0.25, side, 0.64, &n);
    }
}
pub fn render(c: &mut Collection) {
    for (id, bpm, boss) in [("letters", 114., false), ("letters_boss", 143., true)] {
        let mut bus = Loop::new(bpm, 32);
        for b in 0..32 {
            floor(&mut bus, b, boss);
            lead(&mut bus, b, boss)
        }
        bus.room(if boss { 0.58 } else { 0.73 });
        bus.master(if boss { 0.106 } else { 0.093 });
        assert!(c.0.insert(id.into(), (2, bus.data)).is_none());
    }
}
