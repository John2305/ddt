//! The tune on the quay and its reflection in the fog. Two dotted-quarter
//! beats per 6/8 bar, 64 bars per loop. Reflections cross the loop seam.
use crate::{
    Collection,
    synth::*,
    timbres::{drop as bubble, wash},
};
use std::f32::consts::TAU;

pub(super) const SCORES: [(&str, f32); 2] = [("harbor", 96.), ("harbor_boss", 120.)];

// Bass, three inner parts, then a melody in eighths. Zero ties a note,
// -1 lifts the bellows. The first two notes rock between the two pans.
type Bar = ([i32; 4], [i32; 6]);

#[rustfmt::skip]
const QUAY: [Bar; 16] = [
    ([39, 55, 60, 65], [70,  0, 67, 72,  0, 70]), // Eb6/9
    ([38, 53, 58, 62], [65,  0,  0, -1, 62, 65]),
    ([36, 55, 58, 63], [67,  0, 63, 70,  0, 67]),
    ([41, 56, 60, 63], [68,  0,  0, 67, 65, -1]),
    ([32, 51, 60, 67], [70,  0, 67, 72,  0, 75]), // Abmaj9
    ([32, 51, 59, 65], [74, 75, 74, 71,  0, 68]), // Abm6
    ([34, 51, 55, 63], [67,  0, 63, 65,  0, 67]),
    ([34, 53, 56, 62], [65,  0,  0, -1, 65, 68]),
    ([43, 51, 58, 63], [67, 70, 72, 75,  0,  0]),
    ([36, 51, 58, 62], [74,  0, 70, 67,  0, 63]),
    ([41, 56, 60, 63], [65, 68, 70, 72,  0,  0]),
    ([34, 53, 56, 62], [70,  0, 68, 65,  0, -1]),
    ([32, 51, 60, 67], [63,  0, 67, 70,  0, 72]),
    ([43, 50, 58, 65], [74,  0, 70, 67, 65, 62]),
    ([41, 51, 56, 60], [60,  0, 63, 65,  0, 68]),
    ([34, 53, 56, 62], [65,  0, 62, -1, -1, 65]),
];

// The other boat answers off the downbeat. The last C natural folds down
// to C-flat as the lamps go out.
#[rustfmt::skip]
const FOG: [Bar; 16] = [
    ([39, 51, 58, 66], [-1, 70, 66, 71,  0, 70]),
    ([37, 53, 56, 61], [68,  0, 65, 61,  0, -1]),
    ([35, 51, 58, 66], [-1, 66, 63, 70,  0, 66]),
    ([34, 53, 56, 62], [65,  0, 62, 65, 68, -1]),
    ([39, 49, 54, 58], [-1, 70, 66, 73,  0, 70]),
    ([36, 51, 56, 63], [75,  0, 72, 68,  0, 63]),
    ([35, 51, 54, 61], [66,  0, 63, 61,  0, 59]),
    ([34, 50, 56, 65], [62,  0,  0, -1, 65, 68]),
    ([32, 51, 59, 66], [71,  0, 70, 68, 63, 66]),
    ([37, 53, 56, 59], [65,  0,  0, -1, 68, 71]),
    ([42, 49, 58, 65], [73,  0, 70, 66, 61, 65]),
    ([35, 51, 54, 58], [63,  0,  0, -1, 66, 70]),
    ([41, 51, 56, 59], [68,  0, 65, 71,  0, 68]),
    ([34, 50, 56, 65], [70,  0, 65, 62,  0, 65]),
    ([39, 51, 58, 60], [66,  0, 70, 72,  0, 71]),
    ([34, 53, 56, 62], [70,  0, 65, 62, -1, -1]),
];

// In the second strain the shells take the tune. The reed player fills
// in the missing strokes, then the whole figure slips under the water.
#[rustfmt::skip]
const SHELLS: [Bar; 8] = [
    ([36, 51, 55, 62], [63, -1, 67, -1, 74,  0]),
    ([43, 53, 58, 62], [70,  0, 65, 67, -1, -1]),
    ([32, 51, 60, 67], [63, -1, 67, -1, 72,  0]),
    ([39, 55, 58, 65], [70,  0, 67, 65, -1, -1]),
    ([41, 51, 56, 60], [68,  0, 72, -1, 75,  0]),
    ([36, 51, 55, 62], [74,  0, 70, 67,  0, 63]),
    ([38, 53, 56, 60], [65, -1, 68, -1, 72,  0]),
    ([34, 53, 56, 62], [70,  0, 68, 65,  0, 62]),
];

#[rustfmt::skip]
const CURRENT: [Bar; 8] = [
    ([39, 49, 54, 58], [63, -1, 66, -1, 70, -1]),
    ([39, 51, 56, 60], [72,  0, 68, 63, -1, 60]),
    ([39, 49, 54, 58], [63, -1, 66, -1, 73, -1]),
    ([39, 51, 56, 59], [71,  0, 68, 63, -1, -1]),
    ([35, 51, 54, 58], [59, -1, 63, -1, 66, -1]),
    ([37, 53, 56, 59], [68,  0, 65, 61,  0, 65]),
    ([41, 51, 56, 59], [68, -1, 71, -1, 75, -1]),
    ([34, 50, 56, 65], [74,  0, 70, 65,  0, -1]),
];

#[rustfmt::skip]
const DEEP: [Bar; 8] = [
    ([35, 51, 54, 61], [63,  0,  0,  0, 66, 70]),
    ([37, 53, 56, 61], [68,  0,  0, 65,  0, -1]),
    ([42, 49, 58, 65], [61,  0,  0,  0, 65, 68]),
    ([41, 49, 56, 61], [66,  0, 65, 61,  0,  0]),
    ([39, 51, 58, 66], [63,  0,  0, 70,  0, 66]),
    ([36, 51, 56, 63], [68,  0, 72, 75,  0,  0]),
    ([35, 51, 54, 61], [73,  0, 71, 70,  0, 66]),
    ([34, 53, 56, 62], [65,  0, 62, -1, -1, -1]),
];

#[rustfmt::skip]
const LAMPS: [Bar; 8] = [
    ([39, 55, 58, 62], [63,  0,  0, -1, -1, -1]),
    ([43, 51, 58, 63], [-1, -1, -1, 62, 63, 67]),
    ([32, 51, 60, 67], [70,  0,  0,  0, -1, -1]),
    ([36, 51, 55, 62], [67,  0, 63, 62,  0, -1]),
    ([32, 51, 60, 67], [60,  0, 63, 67,  0, 68]),
    ([43, 53, 58, 62], [70,  0, 65, 62,  0, 58]),
    ([41, 51, 56, 60], [60,  0, 63, 65,  0, 68]),
    ([34, 53, 56, 62], [70,  0,  0, 68, 65, 62]),
];

fn score(bar: usize, boss: bool) -> Bar {
    let theme = if boss { &FOG } else { &QUAY };
    match bar {
        0..16 => theme[bar],
        16..24 if boss => CURRENT[bar - 16],
        16..24 => SHELLS[bar - 16],
        24..32 => theme[bar - 24],
        32..40 => DEEP[bar - 32],
        40..48 if boss => CURRENT[bar - 40],
        40..48 => LAMPS[bar - 40],
        48..62 => theme[bar - 48],
        62 if boss => ([35, 51, 54, 58], [66, 0, 63, 59, 0, 63]),
        62 => ([32, 51, 59, 65], [63, 0, 65, 68, 0, 71]),
        63 => ([34, 53, 56, 62], [70, 0, 65, -1, 62, 65]),
        _ => unreachable!(),
    }
}

// A small concertina. The second reed catches late and beats against
// the first. On the draw the slightly flat rank speaks more strongly.
fn concertina(s: &mut Sound, f: f32, len: f32, draw: bool) {
    let (mut a, mut b) = (0., 0.);
    let offset = if draw { -1.26 } else { 1.73 };
    let follower = if draw { 0.36 } else { 0.29 };
    let lag = s.rng.range(0.009, 0.019);
    s.air(0., 0.074, 380., 2800., 0.003, 0.017, 0.14);
    s.add(0., len, |t, _| {
        let lift = unit(t * 34.) * unit((len - t) * 14.);
        let wind = lift * (0.81 + 0.19 * (t / len * TAU * 0.5).sin());
        let moving = f * (1. - 0.008 * (-43. * t).exp() + 0.0014 * (t * 21.).sin());
        a += TAU / SR as f32 * moving;
        b += TAU / SR as f32 * (moving + offset);
        let near = a.sin()
            + wind * (0.38 * (2. * a).sin() + 0.24 * (3. * a).sin())
            + wind * wind * (0.097 * (4. * a).sin() + 0.057 * (6. * a).sin());
        let far = b.sin() + 0.32 * (2. * b).sin() + 0.17 * (3. * b).sin();
        wind * (0.78 * near + unit((t - lag) * 24.) * follower * far)
    });
}

// Dark, predominantly odd harmonics. This player also takes the melody
// an octave below the keyboard in the middle eight.
fn reed(s: &mut Sound, f: f32, len: f32) {
    let (mut phase, mut breath) = (0., 0.);
    let rate = s.rng.range(25., 32.);
    s.air(0., len, 560., 2700., 0.041, len * 0.5, 0.08);
    s.add(0., len, |t, rng| {
        breath += 0.077 * (rng.range(-1., 1.) - breath);
        let air = unit(t * 23.) * unit((len - t) * 9.);
        let pitch = 1. + 0.003 * unit(t * 4.) * (rate * t).sin() + breath * 0.002;
        phase += TAU / SR as f32 * f * pitch;
        let top = 0.24 * (3. * phase).sin() + 0.068 * (5. * phase).sin();
        air * (0.88 + 0.12 * (t * 6.).sin() + 0.087 * breath)
            * (phase.sin() + 0.069 * (2. * phase).sin() + air * top)
    });
}

fn shell(s: &mut Sound, f: f32, len: f32) {
    s.air(0., 0.044, 810., 3500., 0.002, 0.011, 0.22);
    s.tone(0., 0.097, f * 0.6, f * 0.49, 0.002, 0.024, 0.22);
    for (ratio, gain, decay) in [
        (1., 0.86, 0.3),
        (1.008, 0.19, 0.21),
        (1.985, 0.29, 0.116),
        (2.84, 0.11, 0.058),
        (4.62, 0.046, 0.042),
    ] {
        let pitch = f * ratio;
        s.tone(0., len, pitch * 1.011, pitch, 0.0031, len * decay, gain);
    }
}

fn bow(s: &mut Sound, f: f32, len: f32) {
    let (mut phase, mut rosin) = (0., 0.);
    let rate = s.rng.range(22., 26.);
    s.add(0., len, |t, rng| {
        rosin += 0.15 * (rng.range(-1., 1.) - rosin);
        let grip = unit(t * 21.) * unit((len - t) * 8.);
        let bend = 0.015 * (-38. * t).exp() + 0.0035 * (t * rate).sin();
        phase += TAU / SR as f32 * f * (1. + bend + 0.004 * rosin);
        let core = phase.sin() + 0.51 * (2. * phase).sin() + 0.24 * (3. * phase).sin();
        let edge = 0.11 * (4. * phase).sin() + 0.06 * (6. * phase).sin() + 0.093 * rosin;
        grip * (core + edge * (1. - t / len)) * (1. - 0.26 * t / len)
    });
}

// The whale settles on the middle pitch before turning back. The shape
// of the mouth opens ahead of the pitch. A faint reply crosses the bay.
fn whale(bus: &mut Loop, at: f32, beats: f32, notes: [i32; 3], side: f32, gain: f32) {
    fn glide(x: f32) -> f32 {
        let x = unit(x);
        x * x * (3. - 2. * x)
    }
    let [low, high, rest] = notes.map(hz);
    let len = beats * bus.beat;
    let mut s = Sound::new(len, 1819 + at as u32);
    let mut phase = 0.;
    s.air(0., len, 92., 710., len * 0.35, len * 0.29, 0.27);
    s.add(0., len, |t, _| {
        let x = t / len;
        let mouth = (TAU * 0.5 * x.sqrt()).sin();
        let arc = low + (high - low) * glide(x / 0.44) + (rest - high) * glide((x - 0.56) / 0.44);
        let flutter = 0.006 * (t * 13.).sin() + 0.002 * (t * 29.).sin();
        phase += TAU / SR as f32 * arc * (1. + flutter);
        let tone = phase.sin()
            + 0.34 * mouth * (2. * phase).sin()
            + 0.18 * mouth * mouth * (3. * phase).sin();
        tone * glide(x * 3.7) * glide((1. - x) * 2.45)
    });
    bus.place(at, side, gain, &s);
    bus.place(at + 0.81, -side, gain * 0.21, &s);
    bus.place(at + 1.37, 0.08, gain * 0.087, &s);
}

fn melody(bus: &mut Loop, bar: usize, notes: [i32; 6], boss: bool) {
    let now = (bar * 2) as f32;
    let eighth = bus.beat / 3.;
    for (i, &key) in notes.iter().enumerate() {
        if key <= 0 {
            continue;
        }
        let count = 1 + notes[i + 1..].iter().take_while(|&&k| k == 0).count();
        let at = now + i as f32 / 3.;
        let len = eighth * count as f32 + 0.043;
        let seed = (407 + bar * 29 + i) as u32;
        let mut note = Sound::new(len + 0.71, seed);
        let f = hz(key);
        let (side, gain) = match bar {
            16..24 | 44..48 => {
                shell(&mut note, f, len + 0.69);
                note.string(0.011, f * 2., len + 0.23, 0.16);
                (if i < 3 { -0.29 } else { 0.32 }, 0.42)
            }
            24..32 | 40..44 => {
                reed(&mut note, f * 0.5, len + 0.026);
                note.wood(0.005, f, 0.22, 0.31);
                (-0.16, 0.31)
            }
            32..40 if !boss => {
                reed(&mut note, f, len);
                (0.14, 0.28)
            }
            _ => {
                concertina(&mut note, f, len, (bar / 2 + i / 3) % 2 == 1);
                if bar >= 48 && count > 1 {
                    note.string(0.012, f * 0.5, len + 0.15, 0.41);
                }
                (0.11, 0.32)
            }
        };
        let accent = if i % 3 == 0 || count > 1 { 1. } else { 0.82 };
        bus.place(at, side, gain * accent, &note);
        if count > 1 && matches!(bar, 4 | 12 | 27 | 29 | 48..56 | 62) {
            let mut glint = Sound::new(0.86, seed + 94);
            shell(&mut glint, f * 2., 0.86);
            bus.place(at + 0.035, -0.43, 0.11, &glint);
        }
    }
}

fn backing(bus: &mut Loop, bar: usize, chord: [i32; 4], boss: bool) {
    let now = (bar * 2) as f32;
    let quiet = if boss {
        bar == 39 || bar == 44
    } else {
        (32..44).contains(&bar)
    };
    let cross = boss && matches!(bar, 16..24 | 32..39 | 52..60);
    let seed = (2881 + bar * 17) as u32;

    // For one strain the bass counts three pairs while the right hand
    // keeps counting two threes. A short return stroke leads to the root.
    let strokes: &[(f32, usize, f32)] = if quiet || bar == 63 {
        &[(0., 0, 1.63)]
    } else if cross {
        &[(0., 0, 0.64), (0.667, 1, 0.54), (1.333, 0, 0.54)]
    } else if bar % 4 == 2 {
        &[(0., 0, 1.21), (1.333, 1, 0.61)]
    } else {
        &[(0., 0, 0.97), (1., 1, 0.77)]
    };
    for &(at, n, beats) in strokes {
        let len = beats * bus.beat + 0.052;
        let mut s = Sound::new(len, seed + n as u32);
        let f = hz(chord[n]);
        bow(&mut s, f, len);
        if !quiet && (boss || n == 1) {
            s.string(0., f, len, 0.41);
        }
        let level = if quiet {
            0.18
        } else if at == 0. {
            0.27
        } else {
            0.19
        };
        bus.place(now + at, -0.02, level, &s);
    }

    // The upper reed answers the shell player in the gaps. Elsewhere
    // a pair of long notes moves in contrary motion to the rocking bass.
    let pairs: &[(f32, usize, f32)] = if matches!(bar, 16..24 | 44..48) {
        if bar % 2 == 0 {
            &[(0.333, 2, 0.55), (1., 3, 0.76)]
        } else {
            &[(0., 2, 0.89), (1.333, 3, 0.29), (1.667, 2, 0.32)]
        }
    } else if bar == 39 || bar == 63 {
        &[(0., 2, 0.93), (0.062, 3, 0.85)]
    } else if (24..32).contains(&bar) {
        &[(0.34, 2, 0.52), (1.32, 3, 0.53)]
    } else {
        &[(0.023, 2, 1.85), (0.097, 3, 1.72)]
    };
    for &(at, n, beats) in pairs {
        let len = beats * bus.beat + 0.084;
        let mut s = Sound::new(len, seed + 5 + n as u32);
        if (24..32).contains(&bar) {
            concertina(&mut s, hz(chord[n]), len, n == 2);
        } else {
            reed(&mut s, hz(chord[n]), len);
        }
        let level = if beats < 0.9 { 0.145 } else { 0.086 };
        let pan = if n == 2 { -0.45 } else { 0.41 };
        bus.place(now + at, pan, level, &s);
    }

    // Thumb and finger lift the last eighth of each half-bar. The bass
    // player leaves the upper strings alone in the exposed passages.
    if quiet || bar == 63 || (16..24).contains(&bar) {
        return;
    }
    let picks: &[(usize, usize)] = if cross {
        &[(1, 2), (3, 3), (5, 2)]
    } else if bar % 4 == 3 {
        &[(2, 1), (4, 2), (5, 3)]
    } else if bar % 2 == 1 {
        &[(1, 3), (4, 2)]
    } else {
        &[(2, 2), (5, 3)]
    };
    for &(i, n) in picks {
        let mut s = Sound::new(0.65, seed + i as u32);
        let f = hz(chord[n]);
        s.string(0., f, 0.63, 0.82);
        s.string(0.009, f * 2., 0.41, 0.31);
        let pan = if i < 3 { 0.45 } else { -0.41 };
        bus.place(now + i as f32 / 3. + 0.017, pan, 0.18, &s);
    }
}

fn landing(bus: &mut Loop, bar: usize, boss: bool) {
    let now = (bar * 2) as f32;
    // Pulse, plank, paddle, droplets. Indices count sixteenths.
    let taps: &[(u8, u8)] = match (boss, bar) {
        (_, 63) | (false, 0..2 | 32..44) => &[],
        (true, 39 | 44) => &[(0, 0)],
        // Bar 60 returns to the main pulse before the fill in bar 61.
        (true, 16..24 | 32..39 | 52..=59) => {
            &[(0, 0), (2, 3), (4, 1), (6, 2), (8, 0), (11, 1)]
        }
        (true, 7 | 15 | 31 | 47 | 61) => {
            &[(0, 0), (3, 1), (5, 1), (6, 0), (8, 2), (10, 1), (11, 3)]
        }
        (true, _) => &[(0, 0), (4, 2), (6, 1), (9, 0), (10, 3)],
        (false, 16..24 | 44..48) => &[(0, 1), (4, 3), (6, 2)],
        (false, 8..16 | 48..=61) => &[(0, 0), (5, 3), (6, 1), (10, 2)],
        (false, _) => &[(0, 2), (6, 1)],
    };
    for &(tick, kind) in taps {
        let mut s = Sound::new(0.58, 6401 + bar as u32 * 41 + tick as u32);
        let at = now + tick as f32 / 6.;
        let tilt = if bar % 2 == 0 { -1. } else { 1. };
        let pan = match kind {
            0 => {
                let f = if boss { 73. } else { 93. };
                s.tone(0., 0.43, f * 2.1, f, 0.004, 0.084, 0.93);
                s.tone(0., 0.29, f * 2.6, f * 1.7, 0.003, 0.053, 0.4);
                s.air(0., 0.086, 150., 940., 0.003, 0.018, 0.46);
                0.
            }
            1 => {
                let f = s.rng.range(173., 201.);
                s.wood(0., f, 0.21, 0.56);
                s.wood(0.012, f * 1.47, 0.17, 0.24);
                s.air(0.021, 0.14, 310., 1700., 0.004, 0.032, 0.27);
                tilt * 0.32
            }
            2 => {
                s.tone(0., 0.17, 92., 151., 0.003, 0.041, 0.44);
                s.air(0., 0.27, 235., 1460., 0.01, 0.055, 0.87);
                s.grains(0.014, 0.19, 820., 21, 0.128);
                bubble(&mut s, 0.049, 439., 0.17);
                -tilt * 0.48
            }
            _ => {
                s.grains(0., 0.071, 1520., 12, 0.145);
                bubble(&mut s, 0.019, 735., 0.12);
                tilt * 0.57
            }
        };
        let level = if boss { 0.42 } else { 0.32 };
        bus.place(at, pan, level, &s);
    }
    if matches!(bar, 3 | 7 | 15 | 23 | 31 | 35 | 45 | 47 | 55 | 61) {
        let mut swell = Sound::new(2.3, 6767 + bar as u32);
        wash(&mut swell, 0., 2.26, 121., 1160., 0.51);
        swell.grains(0.72, 0.51, 1480., 26, 0.074);
        let pan = if bar % 8 < 4 { 0.59 } else { -0.59 };
        bus.place(now + 0.6, pan, 0.53, &swell);
    }
}

pub(super) fn render(c: &mut Collection) {
    for (name, bpm) in SCORES {
        let boss = name == "harbor_boss";
        // Loop allocates in groups of four beats. Each group holds two
        // complete bars of the score.
        let mut bus = Loop::new(bpm, 32);
        for bar in 0..64 {
            if boss && (40..44).contains(&bar) {
                continue;
            }
            let (chord, tune) = score(bar, boss);
            backing(&mut bus, bar, chord, boss);
            melody(&mut bus, bar, tune, boss);
            landing(&mut bus, bar, boss);
        }
        if boss {
            whale(&mut bus, 13., 3.6, [47, 51, 46], -0.39, 0.117);
            // Four bars without oars or wind. The high call outlines
            // the hook, the lower answer lands on the new C-flat bass.
            whale(&mut bus, 80.19, 4.33, [58, 63, 58], -0.34, 0.204);
            whale(&mut bus, 84.12, 4.68, [46, 51, 47], 0.36, 0.238);
            whale(&mut bus, 116.4, 3.71, [49, 54, 51], 0.31, 0.121);
        } else {
            whale(&mut bus, 28., 3.7, [48, 53, 46], 0.46, 0.099);
            whale(&mut bus, 65., 4.7, [47, 53, 49], -0.38, 0.13);
            whale(&mut bus, 79.96, 5.2, [46, 55, 51], 0.29, 0.17);
        }
        bus.room(if boss { 0.93 } else { 1.11 });
        bus.master(if boss { 0.107 } else { 0.102 });
        assert!(c.0.insert(name.into(), (2, bus.data)).is_none());
    }
}
