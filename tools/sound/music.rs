//! A small travelling ensemble. The same tune passes between the four
//! instruments, with an answering phrase and different bass and drum parts.
use crate::{Collection, synth::*};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
pub enum Stage {
    Title,
    Select,
    Jungle,
}
use Stage::*;
pub const START: &[(&str, Stage, bool, f32)] = &[
    ("title", Title, false, 88.),
    ("select", Select, false, 96.),
    ("jungle", Jungle, false, 103.),
    ("jungle_boss", Jungle, true, 124.),
];
const WALK: [[i32; 8]; 8] = [
    [69, 0, 71, 74, 0, 69, 66, 0],
    [64, 66, 69, 0, 0, 0, 62, 64],
    [66, 0, 69, 71, 0, 66, 64, 0],
    [62, 0, 0, 0, 0, 64, 66, 0],
    [67, 0, 71, 74, 0, 76, 74, 0],
    [73, 0, 69, 0, 0, 66, 69, 0],
    [71, 69, 66, 64, 0, 62, 64, 0],
    [69, 0, 0, 0, 0, 0, 0, 0],
];
const BRIDGE: [[i32; 8]; 8] = [
    [74, 0, 0, 71, 0, 69, 0, 71],
    [73, 74, 76, 0, 0, 69, 0, 0],
    [71, 0, 69, 66, 0, 62, 0, 66],
    [64, 0, 0, 0, 0, 66, 67, 0],
    [71, 0, 0, 74, 0, 71, 69, 67],
    [66, 0, 69, 0, 0, 0, 0, 0],
    [64, 0, 66, 67, 0, 69, 0, 0],
    [73, 0, 0, 69, 0, 0, 0, 0],
];
const CHORDS: [[i32; 5]; 8] = [
    [38, 50, 54, 57, 62],
    [33, 52, 57, 61, 64],
    [35, 50, 54, 59, 62],
    [38, 50, 54, 59, 62],
    [31, 50, 55, 59, 64],
    [30, 49, 54, 57, 61],
    [40, 52, 55, 59, 62],
    [33, 52, 57, 61, 64],
];

fn pipe(s: &mut Sound, f: f32, len: f32, g: f32) {
    s.air(0., len, 490., 3010., 0.019, len * 0.32, g * 0.11);
    let mut p = 0.;
    s.add(0., len, |t, _| {
        let slide = 1. - 0.021 * (-t * 55.).exp() + 0.0036 * (t * 35.).sin();
        p += f * TAU / SR as f32 * slide;
        let amp = unit(t * 49.) * unit((len - t) * 8.) * (-1.78 * t / len).exp();
        g * amp * (p.sin() + 0.18 * (p * 2.).sin() + 0.059 * (p * 3.).sin())
    })
}
fn melody(bus: &mut Loop, stage: Stage, boss: bool, bar: usize) {
    let middle = bar / 8 == 2;
    let response = bar / 8 == 1;
    let row = if middle { BRIDGE } else { WALK }[bar % 8];
    for (j, key) in row.into_iter().enumerate() {
        if key == 0 {
            continue;
        }
        let t = bar as f32 * 4.
            + j as f32 * 0.5
            + if j % 2 == 1 {
                if boss { 0.018 } else { 0.056 }
            } else {
                0.
            };
        let short = row.get(j + 1).copied().unwrap_or(0) > 0;
        let len = bus.beat
            * if short {
                0.77
            } else if j == 0 && row[1..4] == [0; 3] {
                2.47
            } else {
                1.31
            };
        let mut s = Sound::new(len + 0.22, (bar * 8 + j) as u32);
        let f = hz(key);
        match stage {
            Title => {
                s.string(0.0, f, len + 0.14, 0.72);
                pipe(&mut s, f, len, if response { 0.19 } else { 0.52 });
                s.bell(0.017, f * 2., len, 0.109)
            }
            Select => {
                s.wood(0.0, f, len, 0.61);
                s.string(0.021, f * 2., len, 0.37);
                if middle {
                    pipe(&mut s, f, len, 0.29)
                }
            }
            Jungle if boss => {
                s.string(0.0, f * 0.5, len, 0.75);
                s.shell(0.014, f * 0.49, len * 0.57, 0.31);
                s.wood(0.008, f, len, 0.85);
                if middle || bar >= 24 {
                    pipe(&mut s, f, len, 0.33)
                }
            }
            Jungle => {
                s.wood(0.0, f, len, 0.53);
                pipe(&mut s, f, len, if response { 0.59 } else { 0.33 });
                s.bell(0.042, f * 2., len, 0.074)
            }
        }
        bus.place(
            t,
            if response { -0.21 } else { 0.19 },
            if short { 0.62 } else { 0.76 },
            &s,
        );
        if !short && (response || bar >= 28) && j < 6 {
            let mut echo = Sound::new(0.53, 582 + j as u32);
            echo.string(0.0, f * 0.5, 0.49, 0.47);
            bus.place(t + 0.55, 0.42, 0.52, &echo);
        }
    }
}
fn backing(bus: &mut Loop, stage: Stage, boss: bool, bar: usize) {
    let now = bar as f32 * 4.;
    let chord = CHORDS[bar % 8];
    let mut pad = Sound::new(bus.beat * 4.25, 981 + bar as u32);
    for (i, k) in chord[1..].iter().copied().enumerate() {
        let f = hz(k);
        let t = i as f32 * 0.021;
        let len = bus.beat * 4.;
        pad.tone(t, len, f * 0.999, f * 1.001, 0.19, len * 0.57, 0.129);
        pad.tone(t, len, f * 2.003, f * 1.996, 0.21, len * 0.31, 0.037);
    }
    bus.place(now, -0.09, if stage == Title { 0.62 } else { 0.38 }, &pad);
    for j in 0..8 {
        let t = now + j as f32 * 0.5;
        if j == 0 || j == 4 || boss && (j == 3 || j == 7) {
            let f = hz(chord[0] + if j == 4 { 7 } else { 0 });
            let mut b = Sound::new(1.34, 472 + bar as u32);
            b.string(0.0, f, 1.2, 0.61);
            b.tone(0.0, 1.23, f * 1.007, f, 0.021, 0.32, 0.41);
            bus.place(t, 0.0, if boss { 0.54 } else { 0.43 }, &b);
        }
        if j % 2 == 1 && (stage != Title || j == 3 || bar > 15) {
            let k = chord[1 + (bar + j / 2) % 4];
            let mut a = Sound::new(0.74, (bar * 67 + j) as u32);
            a.string(0.0, hz(k), 0.65, 0.61);
            if boss {
                a.wood(0.016, hz(k), 0.32, 0.37)
            }
            bus.place(t + 0.061, if j % 4 == 1 { -0.48 } else { 0.37 }, 0.36, &a);
        }
    }
}
fn rhythm(bus: &mut Loop, stage: Stage, boss: bool, bar: usize) {
    let now = bar as f32 * 4.;
    let light = stage == Title || stage == Select;
    for j in 0..16 {
        if light && j % 4 != 0 {
            continue;
        }
        let mut s = Sound::new(0.58, 843 + (bar * 16 + j) as u32);
        let mut x = 0.;
        if j == 0 || j == 8 || boss && (j == 6 || j == 11) {
            s.drum(0.0, if boss { 73. } else { 88. }, 0.76);
        } else if j == 4 || j == 12 {
            s.wood(0.0, 219., 0.16, 0.47);
            s.grains(0.0, 0.089, 1670., 18, 0.274);
            x = -0.21;
        } else if j % 2 == 0 || boss && bar % 4 == 3 {
            s.grains(0.0, 0.083, 2340., 10, 0.113);
            x = 0.33;
        }
        if boss && (bar % 4 == 3 && j >= 12 || j == 3) {
            s.shell(0.008, if j % 2 == 0 { 121. } else { 159. }, 0.28, 0.5);
            x = -0.29;
        }
        bus.place(
            now + j as f32 * 0.25 + if j % 4 == 2 { 0.045 } else { 0.0 },
            x,
            if light {
                0.29
            } else if boss {
                0.69
            } else {
                0.52
            },
            &s,
        );
    }
}
pub fn render(c: &mut Collection, scores: &[(&str, Stage, bool, f32)]) {
    for &(key, stage, boss, bpm) in scores {
        let mut bus = Loop::new(bpm, 32);
        for bar in 0..32 {
            backing(&mut bus, stage, boss, bar);
            melody(&mut bus, stage, boss, bar);
            rhythm(&mut bus, stage, boss, bar);
            if stage == Jungle && bar % 4 == 0 {
                let mut leaves = Sound::new(3.3, 801 + bar as u32);
                leaves.air(0., 2.6, 630., 3150., 0.3, 1.3, 0.16);
                leaves.grains(0.08, 1.96, 2330., 91, 0.094);
                if !boss {
                    let f = if bar % 8 == 0 { 1230. } else { 1550. };
                    leaves.tone(0.28, 0.147, f * 0.74, f, 0.032, 0.061, 0.29);
                    leaves.tone(0.452, 0.187, f * 1.063, f * 0.95, 0.013, 0.055, 0.18);
                    leaves.tone(1.49, 0.183, f * 0.82, f * 0.63, 0.015, 0.083, 0.19);
                }
                bus.place(
                    bar as f32 * 4. + 0.28,
                    if bar % 8 == 0 { -0.66 } else { 0.64 },
                    0.47,
                    &leaves,
                );
            }
        }
        bus.room(if stage == Title { 1.1 } else { 0.76 });
        bus.master(0.115);
        assert!(c.0.insert(key.into(), (2, bus.data)).is_none())
    }
}
