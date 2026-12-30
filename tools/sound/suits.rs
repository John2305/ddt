//! A theme passed from the card table to the three members of the court,
//! then traded between two performers at opposite ends of the stage.
use crate::{Collection, synth::*, timbres::paper};
use std::f32::consts::TAU;

// Bass and upper voices. The second strain opens in the relative major.
const HARMONY: [[i32; 5]; 16] = [
    [38, 53, 57, 59, 64],
    [38, 53, 57, 60, 64],
    [43, 53, 58, 62, 67],
    [33, 52, 55, 58, 61],
    [38, 53, 57, 59, 64],
    [34, 53, 57, 62, 65],
    [40, 55, 58, 62, 67],
    [33, 55, 58, 61, 64],
    [41, 53, 57, 60, 64],
    [36, 55, 58, 60, 64],
    [38, 53, 57, 60, 65],
    [31, 53, 57, 59, 62],
    [34, 53, 57, 62, 65],
    [35, 53, 56, 62, 65],
    [40, 55, 58, 62, 67],
    [33, 52, 55, 58, 61],
];

// Written eighths, pitches and durations. A long beat on the third note
// is the part that stays put as the rhythm underneath it changes.
const MELODY: [&[(u8, i32, u8)]; 16] = [
    &[
        (0, 62, 1),
        (1, 65, 1),
        (2, 69, 3),
        (5, 68, 1),
        (6, 69, 1),
        (7, 71, 1),
    ],
    &[(0, 72, 2), (3, 69, 1), (4, 65, 2), (7, 62, 1)],
    &[(0, 67, 1), (1, 70, 1), (2, 74, 3), (6, 70, 1), (7, 67, 1)],
    &[(0, 69, 2), (2, 64, 1), (3, 61, 1), (4, 57, 3)],
    &[(1, 62, 1), (2, 65, 1), (3, 69, 1), (4, 71, 3)],
    &[(0, 70, 1), (1, 69, 1), (2, 65, 2), (5, 62, 1), (7, 65, 1)],
    &[(0, 67, 2), (2, 70, 1), (3, 74, 1), (4, 76, 2), (6, 74, 2)],
    &[(0, 73, 2), (3, 70, 1), (4, 69, 3), (7, 64, 1)],
    &[(0, 65, 2), (2, 69, 2), (4, 72, 3), (7, 76, 1)],
    &[
        (0, 79, 1),
        (1, 76, 1),
        (2, 72, 1),
        (3, 70, 1),
        (5, 67, 1),
        (6, 64, 2),
    ],
    &[(0, 65, 2), (3, 69, 1), (4, 72, 2), (7, 69, 1)],
    &[(0, 71, 3), (3, 69, 1), (4, 67, 3)],
    &[
        (0, 65, 1),
        (1, 69, 1),
        (2, 74, 3),
        (5, 72, 1),
        (6, 70, 1),
        (7, 69, 1),
    ],
    &[(0, 68, 2), (2, 65, 1), (3, 62, 1), (4, 59, 3)],
    &[(0, 64, 3), (3, 67, 1), (4, 70, 2), (6, 74, 1), (7, 76, 1)],
    &[(0, 73, 3), (4, 69, 1), (5, 64, 1), (6, 61, 2)],
];

fn reed(s: &mut Sound, f: f32, len: f32, g: f32, bend: f32) {
    let mut phi = 0.;
    let mut breath = 0.;
    s.add(0., len, |t, rng| {
        let strength =
            unit(t * 49.) * unit((len - t) * 12.) * (0.62 + 0.38 * (-1.83 * t / len).exp());
        breath += 0.31 * (rng.range(-1., 1.) - breath);
        phi += TAU * f / SR as f32
            * (1.
                + bend * (-t * 29.).exp()
                + 0.004 * unit(t * 4.1) * (t * 32.7).sin()
                + breath * 0.003);
        let throat = phi.sin()
            + 0.19 * (phi * 2.).sin()
            + 0.38 * (phi * 3.).sin()
            + 0.09 * (phi * 5.).sin() * strength;
        g * strength * (throat + 0.042 * breath)
    });
    s.air(0., len.min(0.19), 460., 2380., 0.013, 0.039, 0.27 * g);
}
fn keys(s: &mut Sound, t: f32, f: f32, len: f32, g: f32) {
    s.wood(t, f * 2., 0.107, g * 0.18);
    for (ratio, weight, decay) in [
        (1., 1., 0.33),
        (2.003, 0.56, 0.25),
        (3.001, 0.24, 0.19),
        (4.008, 0.115, 0.12),
        (5.06, 0.06, 0.09),
    ] {
        let base = f * ratio;
        s.tone(t, len, base * 1.005, base, 0.003, len * decay, g * weight);
    }
}
fn bass(bus: &mut Loop, t: f32, key: i32, g: f32) {
    let mut s = Sound::new(1.04, 215 + key as u32);
    let f = hz(key);
    s.string(0., f, 0.81, 0.38);
    s.tone(0., 0.93, f * 1.023, f, 0.011, 0.229, 0.86);
    s.tone(0.017, 0.49, f * 2.002, f * 2., 0.012, 0.132, 0.48);
    s.air(0., 0.089, 604., 1740., 0.003, 0.026, 0.29);
    bus.place(t, -0.03, g, &s);
}
fn finish(c: &mut Collection, name: &str, mut bus: Loop, room: f32) {
    bus.room(room);
    bus.master(0.111);
    assert!(c.0.insert(name.into(), (2, bus.data)).is_none());
}
fn swing(step: u8) -> f32 {
    (step / 2) as f32 + if step % 2 == 0 { 0. } else { 0.633 }
}
fn table(c: &mut Collection) {
    let mut bus = Loop::new(120., 32);
    for i in 0..32 {
        let part = i / 8;
        let bar = i % 8 + if part == 2 { 8 } else { 0 };
        let chord = HARMONY[bar];
        let now = i as f32 * 4.;
        for &(k, key, held) in MELODY[bar] {
            let len = ((swing(k + held) - swing(k)) * bus.beat + 0.019).max(0.129);
            let mut n = Sound::new(len + 0.39, 1109 + 19 * i as u32 + k as u32);
            let f = hz(key);
            if part == 1 {
                keys(&mut n, 0., f, len + 0.35, 0.65);
                n.bell(0.006, f, 0.48, 0.31);
            } else {
                let g = if held >= 2 { 0.69 } else { 0.56 };
                reed(&mut n, f, len, g, if k == 0 { -0.071 } else { -0.019 });
                if part == 3 || held > 2 {
                    keys(&mut n, 0.01, f * 0.5, len + 0.18, 0.35);
                }
            }
            bus.place(
                now + swing(k),
                if part == 1 { -0.27 } else { 0.19 },
                0.67,
                &n,
            );
        }
        let next = HARMONY[(bar + 1) % 16][0];
        let steps = if i % 8 == 7 {
            [chord[0], 0, 0, 37]
        } else if i % 2 == 0 {
            [chord[0], chord[0] + 7, chord[1] - 12, next - 1]
        } else {
            [chord[0], chord[2] - 12, chord[0] + 7, next + 1]
        };
        for (j, key) in steps.into_iter().enumerate() {
            if key != 0 {
                bass(
                    &mut bus,
                    now + j as f32,
                    key,
                    if j == 0 { 0.76 } else { 0.56 },
                )
            }
        }
        for (j, step) in [1, 3, 6].into_iter().enumerate() {
            if i % 4 == 3 && j == 2 {
                continue;
            }
            let mut comp = Sound::new(0.82, 7 + 61 * i as u32 + step as u32);
            for (voice, &p) in chord[1..].iter().enumerate() {
                keys(
                    &mut comp,
                    voice as f32 * 0.009,
                    hz(p),
                    if j == 1 { 0.66 } else { 0.439 },
                    0.29,
                );
            }
            bus.place(
                now + swing(step),
                -0.43,
                if part == 1 { 0.34 } else { 0.48 },
                &comp,
            );
        }
        for j in 0..4 {
            let mut brush = Sound::new(0.51, 71 + (i * 13 + j) as u32);
            if j % 2 == 0 {
                brush.drum(0., 83., 0.59);
                brush.air(0., 0.42, 714., 4910., 0.056, 0.15, 0.42);
            } else {
                brush.wood(0., 212., 0.106, 0.26);
                brush.grains(0.003, 0.109, 1630., 22, 0.38);
                brush.air(0.01, 0.167, 1043., 5330., 0.007, 0.049, 0.92);
            }
            bus.place(
                now + j as f32,
                if j % 2 == 0 { 0.07 } else { 0.43 },
                0.36,
                &brush,
            );
        }
        if i % 4 == 3 {
            let mut shuffle = Sound::new(0.65, 147 + i as u32);
            for j in 0..7 {
                paper(&mut shuffle, j as f32 * 0.047, 0.23 + j as f32 * 0.015)
            }
            bus.place(now + 3.15, 0.59, 0.38, &shuffle)
        }
    }
    finish(c, "suits", bus, 0.83)
}

// Three beats to each bow. On the middle strain the low reed leads
// while the upper strings answer in pairs.
fn court(c: &mut Collection) {
    let mut bus = Loop::new(135., 36);
    for i in 0..48 {
        let bar = i % 16;
        let part = i / 16;
        let now = i as f32 * 3.;
        let chord = HARMONY[bar];
        bass(&mut bus, now, chord[0], 0.73);
        if i % 8 != 7 {
            for j in 1..3 {
                let mut back = Sound::new(1.281, (i * 7 + j) as u32 + 4431);
                for (v, &p) in chord[1..].iter().enumerate() {
                    let f = hz(p);
                    let t = (v as f32) * 0.016;
                    back.string(t, f, 0.734, 0.34);
                    keys(&mut back, t, f, 0.7, 0.31);
                }
                bus.place(
                    now + j as f32,
                    if j == 1 { -0.47 } else { 0.52 },
                    if j == 1 { 0.49 } else { 0.39 },
                    &back,
                );
            }
        }
        let broken = [1, 2, 3, 4, 3, 2];
        for (k, v) in broken.into_iter().enumerate() {
            if (part != 1 && i % 2 == 0) || (i % 8 == 7 && k > 1) {
                continue;
            }
            let mut echo = Sound::new(0.96, (i * 17 + k) as u32 + 341);
            let f = hz(chord[v] + if part == 1 { 12 } else { 0 });
            echo.string(0., f, 0.83, 0.41);
            echo.bell(0.004, f, 0.65, 0.23);
            bus.place(now + k as f32 * 0.5, -0.5, 0.52, &echo);
        }
        for &(step, key, duration) in MELODY[bar] {
            let t = step as f32 * 0.375;
            let len = duration as f32 * 0.375 * bus.beat + 0.065;
            let mut lead = Sound::new(len + 0.78, 187 + (i as u32) * 8 + step as u32);
            let f = hz(key);
            if part != 1 {
                keys(&mut lead, 0., f, len + 0.45, 0.57);
                lead.string(0.002, f, len + 0.27, 0.39);
                if step == 0 {
                    lead.bell(0.012, f * 2., 0.93, 0.24);
                }
            }
            if part > 0 {
                reed(
                    &mut lead,
                    f * 0.5,
                    len,
                    if part == 1 { 0.67 } else { 0.39 },
                    0.013,
                );
            }
            bus.place(now + t, 0.16, 0.65, &lead);
        }
        let mut hit = Sound::new(1.42, 2023 + i as u32);
        if i % 4 == 0 {
            hit.drum(0., 77., 0.76);
            hit.air(0.004, 1.34, 1400., 5940., 0.008, 0.23, 0.38);
        } else if i % 4 == 3 {
            for k in 0..5 {
                let t = (k as f32 + 3.) * 0.146;
                hit.grains(t, 0.103, 1358., 23, 0.17 + k as f32 * 0.052);
                hit.wood(t, 153. + k as f32 * 11., 0.116, 0.21);
            }
        }
        bus.place(now, 0.03, 0.42, &hit);
    }
    finish(c, "suits_court", bus, 1.12)
}

fn jokers(c: &mut Collection) {
    let mut bus = Loop::new(144., 32);
    for i in 0..32 {
        let bar = i % 16;
        let now = i as f32 * 4.;
        let chord = HARMONY[bar];
        let flipped = (i / 2 + i / 16) % 2 == 1;
        let side = if flipped { -0.42 } else { 0.42 };
        for &(step, key, held) in MELODY[bar] {
            let sharp = if flipped { step >= 4 } else { step < 4 };
            let len = held as f32 * bus.beat * 0.49 + 0.029;
            let mut tune = Sound::new(len + 0.37, (i as u32) * 26 + step as u32 + 1291);
            let f = hz(key);
            if sharp {
                reed(
                    &mut tune,
                    f,
                    len,
                    0.59,
                    if held == 1 { -0.02 } else { 0.083 },
                );
                tune.wood(0., f * 1.5, 0.14, 0.36);
                if i >= 16 {
                    tune.bell(0., f * 2., 0.46, 0.21)
                }
            } else {
                reed(&mut tune, f * 0.5, len, 0.63, -0.108);
                tune.shell(0., f * 0.5, 0.18, 0.39);
                keys(&mut tune, 0.024, f, len + 0.12, 0.28)
            }
            let at = now + step as f32 * 0.5;
            bus.place(at, if step >= 4 { -side } else { side }, 0.76, &tune);
        }
        for j in 0..4 {
            if i % 8 == 7 && j == 2 {
                continue;
            }
            let t = now + j as f32;
            let mut slap = Sound::new(0.74, 951 + (i * 11 + j) as u32);
            if j % 2 == 0 {
                bass(&mut bus, t, chord[0] + if j == 2 { 7 } else { 0 }, 0.86);
                slap.drum(0., 91., 0.94);
            } else {
                slap.shell(0., 201., 0.18, 0.47);
                slap.air(0., 0.22, 502., 3855., 0.005, 0.033, 1.3);
            }
            slap.grains(0.21, 0.086, 1850., 15, 0.36);
            bus.place(t, 0., 0.39, &slap);
            let mut chord_hit = Sound::new(0.57, 1614 + (i * 7 + j) as u32);
            for &p in &chord[1..] {
                keys(&mut chord_hit, 0., hz(p), 0.36, 0.31);
            }
            if i >= 16 {
                chord_hit.wood(0.002, hz(chord[4] + 12), 0.128, 0.21);
            }
            bus.place(
                t + 0.5,
                if j % 2 == 0 { 0.21 } else { -0.21 },
                0.49,
                &chord_hit,
            );
        }
        if i % 4 == 3 {
            for (k, &key) in [57, 61, 64, 67, 70, 73].iter().enumerate() {
                let mut toss = Sound::new(0.42, 30 + k as u32);
                toss.wood(0., hz(key), 0.18, 0.48);
                toss.bell(0., hz(key), 0.37, 0.34);
                bus.place(
                    now + 3. + k as f32 / 6.,
                    side * (1. - k as f32 * 0.4),
                    0.43,
                    &toss,
                )
            }
        }
    }
    finish(c, "suits_boss", bus, 0.79)
}

pub(super) fn render(c: &mut Collection) {
    table(c);
    court(c);
    jokers(c)
}
