//! A tune that trips on the last step of each pair of bars.
use crate::{Collection, synth::*};
use std::f32::consts::TAU;
pub const SCORES: [(&str, f32); 2] = [("orchard", 118.), ("orchard_boss", 136.)];
const THEME: [[i32; 8]; 8] = [
    [76, 0, 79, 76, 0, 72, 0, 71],
    [72, 0, 76, 0, 74, 73, 74, 0],
    [77, 0, 81, 77, 0, 74, 0, 73],
    [74, 0, 71, 0, 67, 0, 0, 69],
    [72, 0, 76, 79, 0, 81, 0, 79],
    [78, 0, 74, 69, 0, 72, 0, 74],
    [71, 0, 74, 77, 0, 76, 74, 0],
    [72, 0, 0, 0, 67, 68, 69, 71],
];
const BRIDGE: [[i32; 8]; 8] = [
    [0, 72, 0, 76, 0, 79, 81, 0],
    [79, 0, 76, 0, 74, 0, 69, 0],
    [0, 74, 0, 77, 0, 81, 83, 0],
    [81, 0, 77, 0, 74, 0, 71, 0],
    [72, 0, 67, 0, 64, 67, 0, 72],
    [74, 0, 69, 0, 66, 69, 0, 74],
    [77, 0, 76, 0, 74, 0, 71, 0],
    [72, 0, 0, 0, 0, 0, 74, 75],
];
const CHANGES: [[i32; 5]; 8] = [
    [36, 55, 60, 64, 67],
    [45, 57, 60, 64, 69],
    [38, 53, 57, 62, 65],
    [43, 55, 59, 62, 65],
    [36, 55, 60, 64, 69],
    [38, 54, 57, 60, 62],
    [43, 55, 59, 62, 65],
    [36, 55, 60, 64, 67],
];
fn whistle(s: &mut Sound, f: f32, len: f32, g: f32) {
    let mut p = 0.;
    let mut breath = 0.;
    s.add(0., len, |t, rng| {
        let a = unit(t * 42.) * unit((len - t) * 21.);
        let bend = 1. - 0.073 * (-t * 109.).exp() + 0.006 * (t * 33.).sin();
        breath += 0.29 * (rng.range(-1., 1.) - breath);
        p += TAU * f * bend / SR as f32;
        let partial = p.sin() + 0.23 * (p * 2.).sin() + 0.13 * (p * 3.).sin();
        g * a * (partial * (1. + breath * 0.031) + 0.13 * breath)
    })
}
fn bassoon(s: &mut Sound, f: f32, len: f32, g: f32) {
    let mut p = 0.;
    s.add(0., len, |t, rng| {
        let a = unit(t * 68.) * unit((len - t) * 13.);
        p += TAU * f * (1. - 0.046 * (-t * 52.).exp() + 0.005 * (t * 29.).sin()) / SR as f32;
        let pipe = p.sin()
            + 0.49 * (2. * p).sin()
            + 0.61 * (3. * p).sin()
            + 0.23 * (4. * p).sin()
            + 0.17 * (5. * p).sin();
        a * g * (0.73 + 0.27 * (-t * 11.).exp()) * (pipe + 0.047 * rng.range(-1., 1.))
    })
}
fn line(bus: &mut Loop, bar: usize, boss: bool) {
    let notes = if bar / 8 == 2 {
        BRIDGE[bar % 8]
    } else {
        THEME[bar % 8]
    };
    for (i, key) in notes.into_iter().enumerate() {
        if key == 0 {
            continue;
        }
        let mut s = Sound::new(0.86, (i + 8 * bar + 3) as u32);
        let at = 4. * bar as f32 + i as f32 * 0.5 + if i % 2 == 1 { 0.09 } else { 0. };
        let len = if i < 7 && notes[i + 1] == 0 {
            0.331
        } else {
            0.163
        };
        let f = hz(key);
        if boss {
            bassoon(&mut s, f * 0.5, len, 0.54);
            s.wood(0.004, f, len + 0.041, 0.47);
            if bar / 8 == 3 && i % 2 == 0 {
                s.string(0.008, f, len + 0.209, 0.39)
            }
        } else if bar / 8 == 1 {
            s.string(0.002, f * 0.5, len + 0.279, 0.67);
            s.wood(0., f, len + 0.05, 0.61);
            s.bell(0.01, f, len + 0.218, 0.23);
        } else {
            whistle(&mut s, f, len, 0.52);
            s.wood(0., f * 0.5, 0.138, 0.37);
            if bar / 8 == 3 {
                s.string(0.012, f * 0.5, len + 0.19, 0.42)
            }
        }
        bus.place(at, if bar / 8 == 2 { 0.2 } else { -0.12 }, 0.63, &s);
        // The lower reed occasionally answers half a beat too late.
        if bar % 2 == 1 && i == 4 {
            let mut answer = Sound::new(0.434, 276);
            if boss {
                whistle(&mut answer, f, 0.181, 0.38)
            } else {
                bassoon(&mut answer, f * 0.5, 0.183, 0.33)
            }
            bus.place(at + 0.611, 0.39, 0.49, &answer)
        }
    }
}
fn strings(bus: &mut Loop, b: usize, boss: bool) {
    let at = 4. * b as f32;
    let c = CHANGES[b % 8];
    for i in 0..4 {
        let mut s = Sound::new(0.72, (311 + 4 * b + i) as u32);
        let skip = b % 4 == 3 && i == 3;
        if i % 2 == 0 {
            let f = hz(c[0] + if i == 0 { 0 } else { 7 });
            s.string(0.012, f, 0.384, 0.58);
            s.tone(0., 0.503, f * 1.017, f, 0.004, 0.164, 0.7);
            if boss || b / 8 != 2 {
                s.drum(0., 94., if boss { 0.56 } else { 0.21 })
            }
            bus.place(at + i as f32, 0., 0.62, &s);
        } else if !skip {
            for j in 0..3 {
                let k = if boss { 3 - j } else { 1 + j };
                s.string(
                    0.011 * j as f32,
                    hz(c[k]),
                    if boss { 0.166 } else { 0.212 },
                    0.24,
                )
            }
            s.air(0.008, 0.131, 1302., 4842., 0.007, 0.034, 0.28);
            bus.place(at + i as f32 + 0.018, 0.29, 0.67, &s)
        }
    }
    // The sliding last beat goes missing every fourth bar.
    if b % 4 == 3 {
        let mut n = Sound::new(0.69, 1037);
        for (i, k) in [537., 399., 281.].into_iter().enumerate() {
            n.shell(0.087 * i as f32, k, 0.123, 0.37)
        }
        bus.place(at + 3.19, -0.42, 0.46, &n)
    }
}
fn rhythm(bus: &mut Loop, b: usize, boss: bool) {
    if b / 8 == 2 && b % 2 == 0 {
        return;
    }
    let pattern = if boss {
        &[0, 3, 4, 6, 9, 11, 12, 14][..]
    } else {
        &[2, 6, 10, 13][..]
    };
    for &i in pattern {
        let mut s = Sound::new(0.381, (1811 + 16 * b + i) as u32);
        if i % 3 == 0 {
            s.shell(0., if i % 2 == 0 { 215. } else { 323. }, 0.158, 0.61);
            s.wood(0.031, 178., 0.192, 0.26)
        } else {
            s.air(0., 0.133, 1140., 5310., 0.014, 0.044, 0.77);
            s.grains(0.013, 0.076, 2381., 21, 0.216)
        }
        let at = 4. * b as f32 + 0.25 * i as f32 + if i % 4 == 2 { 0.09 } else { 0. };
        bus.place(
            at,
            if i < 8 { -0.42 } else { 0.48 },
            if boss { 0.44 } else { 0.31 },
            &s,
        )
    }
}
pub fn render(c: &mut Collection) {
    for (id, bpm) in SCORES {
        let boss = id == "orchard_boss";
        let mut bus = Loop::new(bpm, 32);
        for b in 0..32 {
            line(&mut bus, b, boss);
            strings(&mut bus, b, boss);
            rhythm(&mut bus, b, boss)
        }
        bus.room(0.62);
        bus.master(if boss { 0.094 } else { 0.091 });
        assert!(c.0.insert(id.into(), (2, bus.data)).is_none());
    }
}
