//! Music for the route chart. Three plucked notes draw the night sky and
//! a low horn answers. Room tails wrap into the first bar.
use crate::{Collection, synth::*, timbres::*};
use std::f32::consts::TAU;

pub(super) const BPM: f32 = 96.;
const CHART: [[i32; 5]; 8] = [
    [38, 50, 57, 62, 66],
    [35, 54, 59, 62, 69],
    [31, 55, 59, 62, 66],
    [33, 52, 57, 61, 64],
    [35, 54, 57, 62, 66],
    [30, 54, 57, 61, 64],
    [31, 55, 59, 62, 69],
    [33, 52, 57, 62, 64],
];
// (half beat, pitch, duration in half beats)
const STEP: [&[(u8, i32, u8)]; 8] = [
    &[(0, 62, 2), (2, 69, 2), (4, 71, 3), (7, 69, 1)],
    &[(0, 66, 3), (3, 62, 1), (5, 64, 1), (6, 66, 2)],
    &[(0, 67, 3), (3, 71, 1), (4, 74, 3)],
    &[(0, 73, 1), (1, 71, 1), (2, 69, 4)],
    &[(0, 66, 2), (2, 69, 2), (4, 74, 3), (7, 71, 1)],
    &[(0, 69, 3), (4, 66, 2), (6, 64, 2)],
    &[(0, 62, 2), (2, 59, 1), (3, 62, 2), (5, 67, 2)],
    &[(0, 64, 3), (3, 61, 2), (6, 57, 2)],
];
const FORK: [&[(u8, i32, u8)]; 8] = [
    &[(0, 74, 4), (4, 69, 1), (5, 66, 2)],
    &[(0, 71, 2), (2, 69, 1), (3, 66, 2), (6, 62, 2)],
    &[(0, 59, 2), (2, 62, 2), (4, 67, 3)],
    &[(0, 69, 4), (5, 64, 1), (6, 66, 1), (7, 69, 1)],
    &[(0, 71, 4), (5, 74, 2)],
    &[(0, 73, 2), (3, 69, 2), (6, 66, 1)],
    &[(0, 67, 2), (2, 66, 2), (4, 62, 3)],
    &[(0, 64, 5), (6, 61, 1), (7, 64, 1)],
];

fn horn(s: &mut Sound, f: f32, len: f32, gain: f32) {
    let mut phase = 0.;
    let mut reed = 0.;
    s.add(0., len, |t, rng| {
        let attack = unit(t * 18.);
        let air = attack * unit((len - t) * 7.) * (0.86 + 0.14 * (t * 5.1).sin());
        reed += 0.22 * (rng.range(-1., 1.) - reed);
        phase += TAU * f / SR as f32
            * (1. - 0.021 * (-t * 48.).exp()
                + unit(t * 4.) * 0.004 * (t * 30.).sin()
                + reed * 0.002);
        let body = phase.sin()
            + (phase * 2.).sin() * 0.39
            + (phase * 3.).sin() * 0.23 * air
            + (phase * 4.).sin() * 0.11 * air
            + (phase * 6.).sin() * 0.036;
        gain * air * (body + reed * 0.13)
    })
}

fn bowl(s: &mut Sound, at: f32, root: f32, len: f32, gain: f32) {
    s.air(at, 0.083, 540., 2580., 0.004, 0.022, 0.34 * gain);
    for (pitch, level, tail) in [
        (1., 1., 0.29),
        (2.002, 0.48, 0.19),
        (2.992, 0.18, 0.15),
        (4.76, 0.052, 0.07),
    ] {
        let f = root * pitch;
        s.tone(at, len, f * 1.009, f, 0.005, len * tail, level * gain);
    }
}
fn chart(c: &mut Collection) {
    let mut bus = Loop::new(BPM, 32);
    for bar in 0..32 {
        let chord = CHART[bar % 8];
        let now = (bar * 4) as f32;
        let section = bar / 8;
        let pattern = if section == 2 { FORK } else { STEP };
        for &(at, key, held) in pattern[bar % 8] {
            let t = now + at as f32 / 2.;
            let len = bus.beat * (held as f32 * 0.5 + 0.21);
            let mut lead = Sound::new(len + 0.28, 11 + bar as u32 * 173 + at as u32);
            let f = hz(key);
            if section == 0 || section == 3 {
                bowl(&mut lead, 0., f, len + 0.15, 0.68);
                lead.string(0.014, f * 2., len, 0.22);
            }
            if section == 1 || section == 2 || section == 3 && held >= 2 {
                horn(
                    &mut lead,
                    f * 0.5,
                    len,
                    (if section == 3 { 0.29 } else { 0.53 }) * if held == 1 { 0.74 } else { 1. },
                );
                lead.wood(0.012, f, 0.27, 0.19);
            }
            bus.place(t, if section == 2 { -0.24 } else { 0.12 }, 0.72, &lead);
            if held >= 3 {
                let mut echo = Sound::new(0.99, 81 + bar as u32);
                echo.bell(0., f * 2., 0.94, 0.19);
                bus.place(t + 0.68, -0.54, 0.85, &echo);
            }
        }
        let mut backing = Sound::new(bus.beat * 4.5, 101 + bar as u32);
        for (i, note) in chord[1..].iter().enumerate() {
            let f = hz(*note);
            let t = i as f32 * 0.073;
            backing.tone(t, 2.45, f * 0.996, f * 1.002, 0.34, 2.16, 0.124);
            backing.tone(t, 2.45, f * 2.003, f * 1.996, 0.44, 1.23, 0.034);
        }
        bus.place(now, 0.04, 0.75, &backing);
        for (i, half) in [0, 3, 4, 7].into_iter().enumerate() {
            let mut note = Sound::new(1.85, bar as u32 * 43 + i as u32 + 150);
            if i == 0 || i == 2 {
                let bass = hz(chord[0] + if i == 0 { 0 } else { 7 });
                note.string(0., bass, 1.52, 0.46);
                note.tone(0.003, 1.52, bass * 1.013, bass, 0.043, 0.68, 0.33);
            } else {
                note.string(0., hz(chord[if i == 1 { 1 } else { 3 }]), 1.13, 0.46);
                note.bell(0.009, hz(chord[4]), 0.87, 0.18);
            }
            bus.place(
                now + half as f32 / 2.,
                [0., -0.44, 0.05, 0.54][i],
                if i == 0 { 0.59 } else { 0.39 },
                &note,
            );
        }
        if (4..28).contains(&bar) {
            for (i, beat) in [0., 1.5, 2., 3.5].into_iter().enumerate() {
                let mut beat_note = Sound::new(0.59, 117 + 16 * bar as u32 + i as u32);
                if i == 0 {
                    beat_note.drum(0., 77., 0.64)
                } else if i == 2 {
                    beat_note.wood(0., 173., 0.156, 0.47);
                    beat_note.grains(0., 0.12, 1280., 24, 0.15);
                } else {
                    beat_note.grains(0.014, 0.078, 2120., 16, 0.18);
                }
                bus.place(
                    now + beat,
                    if i % 2 == 0 { 0. } else { 0.39 },
                    0.32,
                    &beat_note,
                )
            }
        }
        if bar % 4 == 3 {
            let mut wind = Sound::new(3.25, 530 + bar as u32);
            wash(&mut wind, 0., 2.6, 376., 2140., 0.21);
            for (index, &key) in chord[1..].iter().rev().enumerate() {
                wind.bell(0.74 + 0.16 * index as f32, hz(key + 12), 1.61, 0.092);
            }
            bus.place(
                now + 1.,
                if bar % 8 == 3 { 0.68 } else { -0.68 },
                0.56,
                &wind,
            )
        }
    }
    bus.room(1.16);
    bus.master(0.107);
    assert!(c.0.insert("expedition".into(), (2, bus.data)).is_none());
}
pub(super) fn render(c: &mut Collection) {
    chart(c);
    c.effect("route_step", 0.52, 0.45, |s| {
        paper(s, 0., 0.44);
        bowl(s, 0.013, hz(62), 0.32, 0.88);
        s.wood(0.089, hz(69), 0.23, 0.63)
    });
    c.effect("route_boss", 1.69, 0.58, |s| {
        horn(s, hz(45), 1.48, 0.64);
        s.drum(0., 73., 0.89);
        s.drum(0.24, 63., 0.76);
        brass(s, 0.224, hz(50), 0.48);
        s.string(0.268, hz(57), 1.07, 0.37)
    });
    c.effect("route_level", 1.09, 0.49, |s| {
        paper(s, 0., 0.49);
        for (n, key) in [62, 69, 71, 74].into_iter().enumerate() {
            bowl(s, n as f32 * 0.083, hz(key), 0.76, 0.6);
            s.string(n as f32 * 0.083 + 0.016, hz(key + 12), 0.43, 0.21)
        }
    });
    c.effect("route_relic", 1.12, 0.49, |s| {
        s.shell(0., 187., 0.18, 0.54);
        for (n, key) in [66, 74, 81].into_iter().enumerate() {
            s.bell(
                0.052 + 0.069 * n as f32,
                hz(key),
                0.93,
                0.48 - 0.108 * n as f32,
            )
        }
    });
    c.effect("route_camp", 1.33, 0.39, |s| {
        crackle(s, 0., 0.93, 0.43);
        s.string(0.06, hz(50), 1.18, 0.78);
        s.string(0.21, hz(57), 1.01, 0.48);
        s.string(0.38, hz(66), 0.79, 0.44);
    });
    c.effect("route_event", 0.76, 0.42, |s| {
        paper(s, 0., 0.52);
        s.wood(0.04, hz(66), 0.27, 0.82);
        s.wood(0.148, hz(62), 0.21, 0.72);
        s.bell(0.27, hz(71), 0.47, 0.53)
    });
    c.effect("route_wave", 0.72, 0.46, |s| {
        wash(s, 0., 0.36, 140., 1310., 0.77);
        s.shell(0.018, 134., 0.26, 0.76);
        s.shell(0.132, 171., 0.26, 0.61);
        s.drum(0.264, 96., 0.96)
    });
    c.effect("route_mark", 0.47, 0.53, |s| {
        s.bell(0., hz(86), 0.14, 0.36);
        flint(s, 0.027, 267., 0.84);
        s.drum(0.052, 91., 0.8);
        s.grains(0.061, 0.216, 1610., 24, 0.38)
    })
}
