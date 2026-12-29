//! Four views of one rising line, each with more space between attacks.
//! The summit keeps the same tune but moves the weight to a bowed bass.
use crate::{Collection, synth::*};
use std::f32::consts::TAU;

const THEME: [[i32; 8]; 8] = [
    [62, 0, 69, 0, 72, 74, 0, 0],
    [0, 0, 69, 70, 0, 0, 65, 0],
    [60, 0, 65, 69, 0, 0, 72, 0],
    [69, 0, 0, 0, 64, 0, 61, 0],
    [62, 0, 69, 72, 0, 74, 0, 76],
    [77, 0, 0, 0, 74, 0, 70, 0],
    [69, 0, 65, 0, 62, 0, 65, 69],
    [64, 0, 0, 0, 0, 0, 61, 0],
];
const RETURN: [[i32; 8]; 8] = [
    [74, 0, 0, 72, 69, 0, 65, 0],
    [70, 0, 65, 0, 0, 0, 62, 0],
    [69, 0, 72, 0, 77, 0, 76, 0],
    [73, 0, 69, 0, 0, 0, 64, 0],
    [65, 0, 69, 0, 72, 0, 76, 0],
    [74, 0, 0, 0, 67, 0, 70, 0],
    [65, 0, 70, 0, 74, 0, 0, 0],
    [73, 0, 0, 0, 0, 0, 61, 64],
];
const CHORDS: [[i32; 5]; 8] = [
    [38, 50, 57, 65, 69],
    [34, 53, 58, 62, 69],
    [41, 53, 57, 60, 67],
    [45, 52, 57, 61, 64],
    [38, 50, 57, 65, 72],
    [43, 50, 55, 58, 65],
    [34, 53, 58, 62, 65],
    [45, 52, 57, 61, 64],
];
fn string_section(s: &mut Sound, f: f32, len: f32, g: f32) {
    let mut p = 0.;
    let mut air = 0.;
    s.add(0., len, |u, rng| {
        let env = unit(u * 16.) * unit((len - u) * 6.2);
        air += 0.49 * (rng.range(-1., 1.) - air);
        p += TAU * f * (1. - 0.021 * (-37. * u).exp() + 0.003 * (u * 31.).sin()) / SR as f32;
        let body = p.sin()
            + 0.44 * (2. * p).sin()
            + 0.34 * (3. * p).sin()
            + 0.11 * (4. * p).sin()
            + 0.109 * (5. * p).sin()
            + 0.073 * (6. * p).sin();
        g * env * (0.71 + 0.19 * (u * 5.).sin()) * (body * (1. + 0.061 * air) + 0.047 * air)
    });
    s.air(0., len * 0.61, 60., 1840., 0.03, 0.073, 0.28 * g)
}
fn glass(s: &mut Sound, f: f32, len: f32, g: f32) {
    for (r, weight) in [(1., 0.93), (1.002, 0.37), (2., 0.16), (3.99, 0.08)] {
        s.tone(0., len, r * f, r * f, 0.053, len * 0.28, weight * g)
    }
    s.bell(0.007, f * 2., len * 0.65, g * 0.17);
    s.air(0.019, 0.331, 526., 2403., 0.061, 0.068, 0.17 * g)
}
fn stairs(bus: &mut Loop, bar: usize, floor: usize) {
    let part = bar / 8;
    let row = if part == 2 { RETURN } else { THEME }[bar % 8];
    let top = floor == 4;
    let base = bar as f32 * 4.;
    let echo = if top {
        0.28
    } else {
        0.13 + floor as f32 * 0.066
    };
    for (j, n) in row.iter().copied().enumerate() {
        if n == 0 {
            continue;
        }
        if floor == 2 && j % 2 == 1 && j != 5
            || floor == 3 && j != 0 && j != 4 && !(j == 2 && bar % 2 == 0) && j != 5
        {
            continue;
        }
        let slot = base + j as f32 * 0.5;
        let k = if part == 1 || (part == 3 && bar % 2 == 1) {
            n - 12
        } else {
            n
        };
        let f = hz(k);
        let mut note = Sound::new(2.69, 1011 + (bar * 8 + j) as u32);
        let long = j == 7 || row[j + 1] == 0;
        let bow = if long { 0.86 } else { 0.459 } * bus.beat;
        match floor {
            0 => {
                note.string(0.004, f, 0.96, 0.67);
                note.wood(0.0, f, 0.47, 0.43);
                note.bell(0.005, f * 2., 1.21, 0.21)
            }
            1 => {
                string_section(&mut note, f, bow * 1.21, 0.56);
                note.string(0.034, f * 2., 0.83, 0.17)
            }
            2 => {
                note.bell(0.003, f, 1.84, 0.77);
                note.tone(0., 0.67, f * 0.5, f * 0.5, 0.01, 0.167, 0.49)
            }
            3 => {
                glass(&mut note, f, 2.26, 0.67);
                if j == 0 {
                    note.bell(0.021, f * 0.5, 2.38, 0.44)
                }
            }
            _ => {
                string_section(&mut note, f, bow * 1.45, 0.56);
                note.bell(0.0, f, 0.89, 0.38);
                if j == 0 {
                    note.string(0.012, 0.5 * f, 0.94, 0.49)
                }
            }
        }
        let side = if part % 2 == 0 { -0.14 } else { 0.19 };
        let level = if j == 0 { 0.71 } else { 0.57 };
        bus.place(slot, side, level, &note);
        if j % 2 == 0 {
            bus.place(slot + 0.749, -3.1 * side, level * echo, &note);
        }
        if (2..=3).contains(&floor) && j == 0 {
            bus.place(slot + 1.49, side * 3.3, level * 0.146, &note)
        }
    }
}
fn columns(bus: &mut Loop, bar: usize, floor: usize) {
    let chord = CHORDS[bar % 8];
    let base = 4. * bar as f32;
    let quiet = bar % 8 == 7;
    let boss = floor == 4;
    let mut pedal = Sound::new(3.1, 218 + bar as u32);
    let f = hz(chord[0]);
    if boss || floor == 1 {
        string_section(&mut pedal, f, if quiet { 1.27 } else { 1.68 }, 0.55)
    } else {
        pedal.tone(
            0.011,
            2.5,
            f,
            f,
            0.029,
            if floor == 0 { 0.52 } else { 0.75 },
            0.71,
        );
        if floor == 0 {
            pedal.string(0.007, f, 1.11, 0.39)
        }
        if floor == 3 {
            pedal.air(0.04, 2.89, 40., 392., 0.42, 0.72, 0.54)
        }
    }
    if floor != 3 || bar % 2 == 0 {
        bus.place(base, 0.019, if floor == 3 { 0.34 } else { 0.52 }, &pedal)
    }
    if floor == 3 {
        return;
    }
    for j in 0..8 {
        if floor == 2 && j != 2 || floor == 1 && j % 2 == 1 || quiet && j > 3 {
            continue;
        }
        let k = if bar % 2 == 0 {
            [1, 2, 3, 4, 3, 2, 4, 2]
        } else {
            [1, 2, 4, 3, 2, 1, 3, 2]
        }[j];
        let mut n = Sound::new(1.3, 271 + (bar * 8 + j) as u32);
        let f = hz(chord[k]);
        if boss {
            string_section(&mut n, f * 0.5, 0.42 * bus.beat, 0.69);
            if j % 2 == 1 {
                n.string(0.0, f, 0.38, 0.28)
            }
        } else if floor != 2 {
            n.string(0.004, f, 0.714, 0.59);
            if j % 4 == 0 {
                n.wood(0.004, f * 2., 0.21, 0.23)
            }
        } else {
            glass(&mut n, f, 1.21, 0.41)
        }
        let pan = if j % 3 == 0 { -0.41 } else { 0.29 };
        bus.place(
            base + 0.5 * j as f32,
            pan,
            if j % 2 == 0 { 0.3 } else { 0.17 },
            &n,
        );
    }
}
fn pulse(bus: &mut Loop, bar: usize, floor: usize) {
    if floor > 1 && floor != 4 {
        return;
    }
    let boss = floor == 4;
    let t = bar as f32 * 4.;
    for j in 0..8 {
        if bar % 8 == 7 && j > 2 {
            continue;
        }
        if floor == 1 && j != 0 && j != 4 {
            continue;
        }
        let mut n = Sound::new(0.81, 501 + (bar * 8 + j) as u32);
        if j % 4 == 0 {
            n.drum(0.007, if boss { 65. } else { 89. }, 0.72);
            if boss {
                n.tone(0.168, 0.34, 134., 74., 0.019, 0.074, 0.64)
            }
        }
        if j % 4 == 2 {
            n.air(0., 0.22, 190., 1791., 0.007, 0.047, 0.74);
            n.shell(0.01, 141., 0.14, 0.41);
        }
        if j % 2 == 1 && floor == 0 {
            n.air(0., 0.097, 2140., 5750., 0.007, 0.031, 0.29)
        }
        if boss && bar % 4 == 3 && j >= 5 {
            n.drum(0.001, 152. - 3. * j as f32, 0.52)
        }
        bus.place(
            t + j as f32 * 0.5,
            if j % 2 == 1 { 0.35 } else { 0. },
            if boss { 0.61 } else { 0.38 },
            &n,
        )
    }
}
pub const SCORES: [(&str, f32); 5] = [
    ("tower", 112.),
    ("tower_2", 112.),
    ("tower_3", 112.),
    ("tower_4", 112.),
    ("tower_boss", 132.),
];
pub fn render(c: &mut Collection) {
    for (floor, (id, bpm)) in SCORES.into_iter().enumerate() {
        let mut bus = Loop::new(bpm, 32);
        for bar in 0..32 {
            stairs(&mut bus, bar, floor);
            columns(&mut bus, bar, floor);
            pulse(&mut bus, bar, floor);
        }
        bus.room([0.5, 0.72, 0.94, 1.21, 0.81][floor]);
        bus.master([0.092, 0.084, 0.077, 0.059, 0.098][floor]);
        assert!(c.0.insert(id.into(), (2, bus.data)).is_none())
    }
}
