//! Night firing. The clay flute's rising fifth comes back upside down
//! in the strings. The furnace alternates two broad strokes with a 3+3+2.
use crate::{Collection, synth::*, timbres::wash};
use std::f32::consts::TAU;

pub(super) const SCORES: [(&str, f32); 2] = [("kiln", 100.), ("kiln_boss", 128.)];

// Bass and four inner voices. The tune uses (triplet position, MIDI note,
// length) with twelve positions to a bar. Four bars return before the coda.
type Line = &'static [(u8, i32, u8)];
struct Bar([i32; 5], Line);
static SONG: [Bar; 28] = [
    Bar(
        [40, 47, 55, 62, 66],
        &[(0, 64, 2), (2, 71, 4), (7, 69, 1), (8, 67, 2), (11, 64, 1)],
    ),
    Bar(
        [36, 43, 52, 59, 64],
        &[(0, 67, 4), (5, 64, 2), (7, 62, 1), (8, 59, 3)],
    ),
    Bar(
        [35, 43, 50, 59, 66],
        &[(1, 62, 2), (3, 67, 3), (6, 71, 3), (9, 74, 1), (10, 71, 2)],
    ),
    Bar([33, 45, 54, 59, 62], &[(0, 69, 5), (6, 66, 2), (8, 64, 2)]),
    Bar(
        [33, 40, 48, 55, 59],
        &[(0, 64, 2), (2, 72, 4), (7, 71, 1), (8, 69, 2), (11, 67, 1)],
    ),
    Bar([43, 47, 52, 59, 64], &[(0, 71, 3), (3, 67, 2), (6, 64, 5)]),
    Bar(
        [42, 48, 52, 57, 60],
        &[(0, 69, 2), (2, 67, 1), (3, 66, 3), (7, 64, 1), (8, 60, 3)],
    ),
    Bar([35, 42, 51, 57, 63], &[(0, 66, 4), (4, 63, 3), (9, 59, 2)]),
    // The high arch over the kiln mouths.
    Bar(
        [31, 43, 50, 59, 66],
        &[(0, 67, 2), (2, 74, 4), (6, 71, 2), (9, 69, 2)],
    ),
    Bar([42, 45, 50, 57, 62], &[(0, 66, 5), (6, 62, 2), (8, 64, 3)]),
    Bar(
        [40, 47, 55, 59, 64],
        &[(0, 67, 1), (1, 69, 1), (2, 71, 3), (5, 74, 1), (6, 76, 4)],
    ),
    Bar(
        [35, 42, 50, 57, 62],
        &[(0, 74, 4), (4, 71, 3), (7, 69, 2), (9, 66, 3)],
    ),
    Bar(
        [36, 43, 52, 59, 62],
        &[(0, 64, 2), (2, 67, 3), (6, 71, 2), (8, 74, 3)],
    ),
    Bar([35, 43, 50, 59, 62], &[(0, 71, 4), (5, 69, 1), (6, 67, 4)]),
    Bar(
        [33, 40, 49, 54, 59],
        &[(0, 64, 2), (2, 69, 3), (6, 73, 3), (9, 71, 1), (10, 69, 2)],
    ),
    Bar([35, 42, 51, 57, 63], &[(0, 66, 4), (4, 63, 3)]),
    // Hold E against a new F bass, then climb out of the half-time passage.
    Bar([41, 48, 53, 57, 64], &[(0, 64, 7), (8, 65, 2)]),
    Bar([40, 43, 52, 60, 62], &[(0, 67, 4), (5, 64, 2), (7, 62, 3)]),
    Bar([38, 45, 53, 60, 64], &[(0, 65, 2), (2, 69, 4), (8, 64, 3)]),
    Bar([36, 45, 52, 57, 64], &[(0, 60, 6), (7, 59, 2), (10, 57, 2)]),
    Bar(
        [41, 48, 53, 57, 64],
        &[(0, 60, 2), (2, 64, 3), (6, 69, 4), (11, 67, 1)],
    ),
    Bar(
        [43, 47, 52, 59, 62],
        &[(0, 71, 4), (5, 69, 2), (7, 67, 2), (9, 64, 3)],
    ),
    Bar([42, 48, 52, 57, 60], &[(0, 66, 4), (5, 64, 1), (6, 60, 4)]),
    Bar(
        [35, 42, 51, 57, 60],
        &[(0, 59, 4), (6, 63, 2), (8, 66, 2), (10, 69, 2)],
    ),
    // Coda after the four-bar return.
    Bar(
        [33, 40, 48, 55, 59],
        &[(0, 64, 2), (2, 72, 4), (6, 71, 2), (8, 69, 3)],
    ),
    Bar(
        [43, 48, 52, 59, 64],
        &[(0, 67, 3), (3, 64, 2), (6, 62, 1), (7, 60, 4)],
    ),
    Bar(
        [42, 48, 52, 57, 60],
        &[(0, 57, 2), (2, 60, 2), (5, 64, 2), (7, 66, 3)],
    ),
    Bar([35, 42, 51, 57, 63], &[(0, 63, 5), (6, 59, 3)]),
];

fn score(bar: usize) -> &'static Bar {
    &SONG[match bar {
        0..24 => bar,
        24..28 => bar - 24,
        _ => bar - 4,
    }]
}

// On alternate strains the boss straightens the lilt into sixteenths.
fn beat(tick: u8, straight: bool) -> f32 {
    if straight {
        (tick / 3) as f32 + [0., 0.25, 0.5][(tick % 3) as usize]
    } else {
        tick as f32 / 3.
    }
}

// A rounded ceramic vessel flute. The lower register grows a rough reed
// edge under pressure. Delay the vibrato until the breath has settled.
fn flute(s: &mut Sound, f: f32, len: f32, reed: f32) {
    let mut phase = 0.;
    let mut breath = 0.;
    let rate = s.rng.range(28., 33.);
    s.air(0., len, 580., 3200., 0.024, len * 0.41, 0.096);
    s.add(0., len, |t, rng| {
        breath += 0.085 * (rng.range(-1., 1.) - breath);
        let air = unit(t * 33.) * unit((len - t) * 9.) * (1. - 0.33 * t / len);
        let bend = 0.0039 * unit((t - 0.072) * 5.) * (rate * t).sin();
        phase += TAU * f / SR as f32 * (1. + bend - 0.023 * (-47. * t).exp() + 0.003 * breath);
        let body = phase.sin()
            + (2. * phase).sin() * (0.092 + 0.32 * reed)
            + (3. * phase).sin() * (0.053 + 0.21 * reed) * air
            + (5. * phase).sin() * 0.059 * reed;
        air * body * (1. + 0.098 * breath)
    });
}

// A padded strike leaves only the two close body modes after the attack.
fn bowl(s: &mut Sound, f: f32, len: f32) {
    s.air(0., 0.081, 390., 2450., 0.003, 0.021, 0.22);
    for (ratio, level, decay) in [
        (1., 0.73, 0.33),
        (1.006, 0.24, 0.31),
        (2.19, 0.13, 0.14),
        (3.41, 0.051, 0.08),
    ] {
        let pitch = f * ratio;
        s.tone(0., len, pitch * 1.003, pitch, 0.006, decay * len, level);
    }
}

fn voices(bus: &mut Loop, bar: usize, boss: bool) {
    let section = bar / 8;
    let now = (bar * 4) as f32;
    let straight = boss && section % 2 == 1;
    for &(at, key, hold) in score(bar).1 {
        let t = beat(at, straight);
        let len = (beat(at + hold, straight) - t) * bus.beat + 0.082;
        let f = hz(key);
        let mut s = Sound::new(len + 0.38, (951 + bar * 19 + at as usize) as u32);
        let gain = if section == 1 {
            bowl(&mut s, f, len + 0.35);
            s.string(0.013, f * 0.5, len + 0.17, 0.49);
            0.49
        } else if boss && section != 2 {
            flute(&mut s, f * 0.5, len, 0.92);
            s.wood(0.006, f, len + 0.13, 0.78);
            0.32
        } else {
            flute(&mut s, f, len, if section == 2 { 0.37 } else { 0.04 });
            if section == 3 || at == 0 && bar % 2 == 0 {
                s.string(0.003, f * 0.5, len + 0.12, 0.57);
            }
            0.305
        };
        let accent = if hold == 1 { 0.78 } else { 1. };
        let pan = if section == 1 { -0.17 } else { 0.12 };
        bus.place(now + t, pan, gain * accent, &s);
    }

    // The second player enters as the lead takes a breath.
    let answer: Line = match bar {
        1 | 25 => &[(4, 59, 2), (6, 52, 2), (9, 55, 2)],
        3 | 27 => &[(5, 57, 2), (7, 50, 2), (10, 54, 2)],
        5 => &[(5, 59, 2), (7, 52, 3), (10, 55, 2)],
        7 | 15 => &[(7, 66, 1), (8, 63, 2), (10, 59, 2)],
        9 => &[(4, 57, 2), (6, 50, 2), (9, 54, 3)],
        13 => &[(3, 62, 2), (5, 55, 3), (9, 59, 2)],
        16 => &[(5, 60, 2), (7, 53, 2), (10, 57, 2)],
        18 => &[(6, 57, 2), (8, 50, 2), (10, 53, 2)],
        22 => &[(5, 60, 1), (6, 57, 2), (8, 54, 3)],
        29 => &[(4, 64, 2), (6, 55, 2), (9, 52, 2)],
        31 => &[(8, 54, 1), (9, 57, 1), (10, 59, 1), (11, 63, 1)],
        _ => &[],
    };
    for &(at, key, hold) in answer {
        let t = beat(at, straight);
        let len = bus.beat * (beat(at + hold, straight) - t + 0.52);
        let mut s = Sound::new(len + 0.14, (281 + bar * 13 + at as usize) as u32);
        if section == 1 {
            flute(&mut s, hz(key), len * 0.78, 0.57);
        } else {
            s.string(0., hz(key), len, 0.78);
            s.wood(0.007, hz(key), len, 0.41);
        }
        bus.place(now + t + 0.018, -0.33, 0.22, &s);
    }
}

fn strings(bus: &mut Loop, bar: usize, boss: bool) {
    let now = (bar * 4) as f32;
    let chord = score(bar).0;
    let quiet = (16..20).contains(&bar);
    let straight = boss && bar / 8 % 2 == 1;
    let len = bus.beat * 4.16;
    let mut pad = Sound::new(len + 0.24, 73 + bar as u32);
    for (n, &note) in chord[1..].iter().enumerate() {
        let t = n as f32 * 0.041;
        let f = hz(note);
        pad.tone(t, len, f * 0.997, f * 1.002, 0.32, len * 0.81, 0.095);
        pad.tone(t, len, f * 2.005, f * 1.997, 0.44, len * 0.61, 0.022);
    }
    bus.place(now, 0.04, if quiet { 1.03 } else { 0.8 }, &pad);

    let bass: &[(f32, usize, i32)] = if bar == 31 || quiet || !boss && bar < 2 {
        &[(0., 0, 0)]
    } else if straight {
        &[(0., 0, 0), (1.5, 1, 0), (3., 0, 12)]
    } else {
        &[(0., 0, 0), (2., 1, 0)]
    };
    for &(at, n, transpose) in bass {
        let beats = match (quiet, straight) {
            (true, _) => 3.7,
            (_, true) => 1.42,
            _ => 2.07,
        };
        let len = bus.beat * beats;
        let mut s = Sound::new(len + 0.06, 431 + bar as u32);
        let f = hz(chord[n] + transpose);
        s.string(0., f, len, 0.62);
        s.tone(0., len, f * 1.011, f, 0.033, len * 0.47, 0.53);
        bus.place(now + at, 0., if at == 0. { 0.45 } else { 0.31 }, &s);
    }

    let arp: &[(u8, usize)] = if bar == 31 || quiet {
        &[(3, 2), (5, 4)]
    } else if straight {
        &[(2, 2), (4, 3), (6, 1), (8, 4), (10, 3)]
    } else if bar % 2 == 0 {
        &[(2, 2), (5, 3), (7, 4), (10, 2)]
    } else {
        &[(1, 1), (3, 3), (7, 2)]
    };
    for &(at, n) in arp {
        let mut s = Sound::new(0.82, 925 + bar as u32 * 71 + at as u32);
        s.string(0., hz(chord[n]), 0.77, 0.79);
        if boss && !quiet {
            s.wood(0.009, hz(chord[n]), 0.34, 0.42);
        }
        let pan = if n % 2 == 1 { -0.49 } else { 0.47 };
        bus.place(now + beat(at, straight) + 0.024, pan, 0.22, &s);
    }
}

fn fire(bus: &mut Loop, bar: usize, boss: bool) {
    let now = (bar * 4) as f32;
    // Events in beats. The two skins of the drum change places on the
    // return, and a small roll leads out of the quieter middle.
    let taps: &[(f32, u8)] = match (boss, bar) {
        (false, 0 | 1 | 16 | 17 | 31) => &[],
        // Bar 30 has two drum strokes before a full bar of rest.
        (false, 8..16 | 24..=29) => &[(0., 0), (1.67, 2), (2., 1), (3.67, 2)],
        (false, _) | (true, 16..20) => &[(0., 0), (2., 1)],
        (true, 31) => &[(0., 0), (0.5, 1)],
        (true, 8..16) => &[(0., 0), (0.75, 2), (1.5, 1), (2.5, 2), (3., 0)],
        (true, 20..24) => &[(0., 0), (1., 1), (1.67, 0), (2., 2), (3., 1)],
        (true, 24..31) => &[
            (0., 1),
            (0.5, 2),
            (1.5, 0),
            (2., 1),
            (2.75, 2),
            (3., 0),
            (3.5, 2),
        ],
        (true, _) => &[(0., 0), (0.67, 2), (1.67, 0), (2., 1), (3.67, 2)],
    };
    for (i, &(at, kind)) in taps.iter().enumerate() {
        let mut s = Sound::new(0.62, (bar * 37 + i + 917) as u32);
        match kind {
            0 => {
                let pitch = (if boss { 69. } else { 83. }) + s.rng.range(-2., 2.);
                s.drum(0., pitch, if at == 0. { 0.84 } else { 0.69 });
            }
            1 => {
                s.shell(0., 142., 0.34, 0.39);
                s.wood(0.006, 208., 0.23, 0.19);
            }
            _ => s.grains(0., 0.069, 1350., 13, 0.139),
        }
        let pan = [0., -0.28, 0.37][kind as usize];
        bus.place(now + at, pan, if boss { 0.52 } else { 0.33 }, &s);
    }
    if boss && matches!(bar, 7 | 15 | 23 | 29) {
        for (i, f) in [191., 163., 130., 88.].into_iter().enumerate() {
            let mut s = Sound::new(0.52, 710 + bar as u32 + i as u32);
            s.drum(0., f, 0.49 + i as f32 * 0.077);
            bus.place(now + 3. + i as f32 * 0.25, 0.24 - i as f32 * 0.16, 0.36, &s);
        }
    }
    if bar % 4 == 3 {
        let mut draft = Sound::new(2.51, 518 + bar as u32);
        wash(
            &mut draft,
            0.,
            1.97,
            94.,
            1060.,
            if boss { 0.47 } else { 0.29 },
        );
        draft.grains(0.52, 0.67, 1380., 21, 0.068);
        let pan = if bar % 8 == 3 { -0.62 } else { 0.62 };
        bus.place(now + 1.32, pan, 0.42, &draft);
    }
}

pub(super) fn render(c: &mut Collection) {
    for (name, bpm) in SCORES {
        let boss = name == "kiln_boss";
        let mut bus = Loop::new(bpm, 32);
        for bar in 0..32 {
            strings(&mut bus, bar, boss);
            voices(&mut bus, bar, boss);
            fire(&mut bus, bar, boss);
        }
        bus.room(if boss { 0.78 } else { 1.08 });
        bus.master(if boss { 0.107 } else { 0.102 });
        assert!(c.0.insert(name.into(), (2, bus.data)).is_none());
    }
}
