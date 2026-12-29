//! A pair of variations in D minor. The melody is played on a breathy
//! flute in the courtyard and on doubled bowed strings on the dragon's turn.
use crate::{Collection, synth::*};
use std::f32::consts::TAU;

const GATE: [[i32; 8]; 8] = [
    [62, 0, 69, 0, 72, 69, 65, 0],
    [67, 0, 0, 64, 0, 0, 60, 0],
    [62, 65, 69, 70, 0, 69, 0, 65],
    [64, 0, 0, 0, 0, 61, 64, 0],
    [74, 0, 72, 69, 0, 0, 65, 0],
    [69, 0, 0, 72, 69, 0, 67, 0],
    [65, 67, 69, 0, 62, 0, 60, 0],
    [61, 0, 0, 0, 0, 0, 57, 60],
];
const WELL: [[i32; 8]; 8] = [
    [74, 0, 0, 76, 77, 0, 76, 72],
    [79, 0, 0, 0, 76, 0, 72, 0],
    [77, 76, 74, 0, 69, 0, 0, 70],
    [73, 0, 69, 0, 0, 0, 64, 0],
    [65, 0, 69, 0, 74, 0, 0, 69],
    [72, 0, 0, 0, 69, 67, 65, 0],
    [67, 0, 65, 64, 62, 0, 0, 64],
    [69, 0, 0, 0, 0, 0, 0, 0],
];
const STONES: [[i32; 5]; 8] = [
    [38, 50, 57, 62, 65],
    [36, 48, 55, 60, 64],
    [34, 50, 53, 58, 65],
    [33, 49, 52, 57, 64],
    [38, 50, 57, 62, 65],
    [41, 53, 57, 60, 65],
    [31, 50, 55, 58, 62],
    [33, 49, 52, 57, 61],
];
fn flute(s: &mut Sound, f: f32, len: f32, level: f32) {
    let (mut phase, mut air) = (0., 0.);
    s.air(0., len, 611., 3400., 0.036, len * 0.31, 0.16 * level);
    s.add(0., len, |t, r| {
        let bow = 1. - 0.034 * (-t * 46.).exp() + 0.005 * (t * 32.).sin() * unit(t * 4.);
        phase += TAU * f * bow / SR as f32;
        air = 0.64 * air + 0.36 * r.range(-1., 1.);
        let p = phase + 0.016 * air;
        let wave =
            p.sin() + 0.14 * (2. * p + 0.2).sin() + 0.24 * (3. * p - 0.3).sin() + air * 0.056;
        wave * unit(t * 33.) * unit((len - t) * 9.) * (-1.8 * t / len).exp() * level
    })
}
fn bow(s: &mut Sound, f: f32, len: f32, level: f32) {
    let mut p = 0.;
    s.add(0., len, |u, rng| {
        p += TAU * f * (0.996 + 0.006 * (u * 34.).sin() + rng.range(-0.002, 0.002)) / SR as f32;
        let mut wave = 0.;
        for (i, g) in [1., 0.53, 0.29, 0.15, 0.112, 0.09, 0.041, 0.033]
            .into_iter()
            .enumerate()
        {
            wave += g * (p * (i + 1) as f32).sin();
        }
        let amp = unit(16. * u) * unit((len - u) * 8.) * (-1.36 * u / len).exp();
        (wave * 0.67 + 0.14 * (p * 2.011).sin()) * amp * level
    });
    s.air(0., len, 1120., 4740., 0.03, len * 0.45, 0.093 * level)
}
fn melody(bus: &mut Loop, bar: usize, boss: bool) {
    let section = bar / 8;
    let row = if section == 2 { WELL } else { GATE }[bar % 8];
    for (j, n) in row.iter().copied().enumerate() {
        if n == 0 {
            continue;
        }
        let delay = if section == 1 && bar % 2 == 0 {
            0.24
        } else {
            0.
        };
        let start = (bar * 4) as f32 + j as f32 * 0.5 + delay;
        let span = row[j + 1..]
            .iter()
            .position(|&p| p > 0)
            .map(|d| d + 1)
            .unwrap_or(8 - j);
        let len = bus.beat * (0.25 + 0.52 * span.min(5) as f32);
        let mut note = Sound::new(len + 0.18, 791 + (bar * 13 + j * 7) as u32);
        let f = hz(n);
        if boss {
            bow(&mut note, f, len, 0.81);
            note.string(0.013, f * 0.5, len + 0.09, 0.53);
            if j == 0 || section == 3 {
                note.bell(0.024, f, len + 0.04, 0.162)
            }
        } else if section == 1 || section == 3 && bar % 2 == 1 {
            note.string(0., f, len + 0.1, 0.83);
            note.wood(0.009, f * 2., 0.28, 0.21);
            if j % 2 == 0 {
                flute(&mut note, f * 0.5, len, 0.39)
            }
        } else {
            flute(&mut note, f, len, 0.82);
            note.string(0.007, f * 0.5, len, 0.29)
        }
        bus.place(
            start,
            if section == 1 { 0.23 } else { -0.13 },
            if j == 0 { 0.62 } else { 0.51 },
            &note,
        );
        if !boss && j == 0 && bar % 2 == 1 {
            bus.place(start + 0.74, 0.56, 0.112, &note)
        }
    }
}
fn strings(bus: &mut Loop, bar: usize, boss: bool) {
    let t = bar as f32 * 4.;
    let chord = STONES[bar % 8];
    let warm = bar / 8 == 2;
    let mut pad = Sound::new(bus.beat * 5., 191 + bar as u32);
    for (j, key) in chord[1..].iter().copied().enumerate() {
        let f = hz(key);
        let start = j as f32 * 0.026;
        pad.tone(
            start,
            4.64 * bus.beat,
            0.997 * f,
            1.002 * f,
            0.19,
            bus.beat * 2.7,
            0.13,
        );
        pad.tone(
            start,
            4.09 * bus.beat,
            2.003 * f,
            1.996 * f,
            0.17,
            bus.beat * 1.82,
            0.046,
        );
    }
    bus.place(t, 0.21, if warm { 0.76 } else { 0.51 }, &pad);
    let mut bass = Sound::new(2.28, bar as u32 + 900);
    let root = hz(chord[0]);
    bass.string(0., root, 1.85, 0.69);
    bass.tone(0., 2.08, root * 1.01, root, 0.009, 0.48, 0.58);
    if boss {
        bow(&mut bass, root * 2., bus.beat * 1.04, 0.42);
    }
    bus.place(t, 0., 0.52, &bass);
    if boss || bar % 2 == 1 {
        bus.place(t + 2.5, 0.09, 0.34, &bass)
    }
    for j in 0..8 {
        let pattern = if boss {
            [0, 1, 2, 0, 4, 3, 0, 2]
        } else if bar % 2 == 0 {
            [0, 0, 1, 2, 0, 3, 0, 4]
        } else {
            [0, 3, 0, 2, 0, 1, 0, 0]
        };
        let index = pattern[j];
        if index == 0 {
            continue;
        }
        let at = t + j as f32 * 0.5 + 0.032;
        let mut s = Sound::new(1.2, 7007 + (bar * 8 + j) as u32);
        s.string(0., hz(chord[index]), 0.93, 0.75);
        if j == 7 || j == 3 {
            s.bell(0.013, hz(chord[index] + 12), 0.87, 0.159)
        }
        bus.place(
            at,
            if j % 2 == 0 { -0.47 } else { 0.46 },
            if boss { 0.38 } else { 0.314 },
            &s,
        )
    }
}
fn drums(bus: &mut Loop, bar: usize, boss: bool) {
    let a = bar as f32 * 4.;
    for j in 0..16 {
        let at = a + j as f32 * 0.25;
        let mut sound = Sound::new(0.79, 431 + (bar * 16 + j) as u32);
        let mut side = 0.;
        if j == 0 || boss && matches!(j, 6 | 10) {
            sound.drum(0., if j == 0 { 68. } else { 91. }, 0.82);
            sound.shell(0.008, 119., 0.37, 0.36);
        } else if j == 8 || boss && j == 13 {
            sound.wood(0., 186., 0.29, 0.79);
            sound.air(0., 0.205, 314., 1810., 0.006, 0.044, 0.76);
            side = -0.24;
        } else if boss && bar % 4 == 3 && j > 10 {
            sound.drum(0., 143. - 3. * j as f32, 0.63);
            sound.shell(0.009, 196., 0.25, 0.5);
            side = (j as f32 - 12.) * 0.15;
        } else if matches!(j, 4 | 12) || boss && j % 2 == 0 {
            sound.grains(0., 0.095, 2460., 19, 0.173);
            sound.wood(0.009, 372., 0.149, 0.23);
            side = 0.31;
        } else if bar % 4 == 1 && j == 15 {
            sound.bell(0., 440., 0.74, 0.36);
            side = 0.43;
        } else {
            continue;
        }
        let amount = if boss {
            0.61
        } else if bar / 8 == 2 {
            0.237
        } else {
            0.35
        };
        bus.place(at, side, amount, &sound);
    }
    if bar % 8 == 0 {
        let mut gong = Sound::new(5.9, 300 + bar as u32);
        for (h, g, d) in [
            (1., 0.47, 1.49),
            (1.49, 0.31, 1.06),
            (2.41, 0.19, 0.97),
            (3.47, 0.14, 0.62),
        ] {
            gong.tone(0.0, 5.6, 151. * h, 146.83 * h, 0.056, d, g)
        }
        gong.air(0.0, 2., 470., 2600., 0.011, 0.29, 0.24);
        bus.place(a, 0.41, if boss { 0.48 } else { 0.29 }, &gong);
    }
}
pub fn render(c: &mut Collection) {
    for (key, boss, bpm) in [("temple", false, 94.), ("temple_boss", true, 129.)] {
        let mut bus = Loop::new(bpm, 32);
        for bar in 0..32 {
            melody(&mut bus, bar, boss);
            strings(&mut bus, bar, boss);
            drums(&mut bus, bar, boss);
        }
        bus.room(if boss { 0.98 } else { 1.24 });
        bus.master(if boss { 0.119 } else { 0.109 });
        assert!(c.0.insert(key.into(), (2, bus.data)).is_none());
    }
}
