//! Listen for a repeated interval, a rising ratchet and two separated
//! pitches. They tell a trapped player which threat is about to resolve.
use crate::{Collection, synth::*};
use std::f32::consts::TAU;

fn lantern(s: &mut Sound, start: f32, duration: f32, key: i32, drop: f32, level: f32) {
    let f = hz(key);
    let mut phase = 0.;
    s.add(start, duration, |t, _| {
        let u = t / duration;
        let rise = u * u * (3. - 2. * u);
        phase += TAU / SR as f32 * f * (1. + 0.02 * (t * 33.).sin() + rise * drop);
        let murmur = phase.sin() + 0.39 * (phase * 2.).sin() + 0.19 * (phase * 3.01).sin();
        level * murmur * unit(t * 54.) * unit((1. - u) * 3.) * (0.8 + 0.2 * (t * 40.).cos())
    });
    s.air(
        start,
        duration,
        230.,
        1200.,
        0.032,
        duration * 0.19,
        0.26 * level,
    );
}

fn rail(s: &mut Sound, at: f32, f: f32, gain: f32) {
    s.air(at, 0.075, 1150., 4500., 0.001, 0.014, 0.47 * gain);
    for (ratio, d, volume) in [(1., 0.118, 0.96), (2.706, 0.089, 0.31), (4.32, 0.032, 0.18)] {
        s.tone(
            at,
            0.49,
            f * ratio * 1.032,
            f * ratio,
            0.001,
            d,
            gain * volume,
        );
    }
}

fn floors(c: &mut Collection) {
    c.effect("ring_guard", 0.79, 0.47, |s| {
        for i in 0..5 {
            let t = i as f32 * 0.044;
            rail(s, t, 310. + (4 - i) as f32 * 68., 0.27 + i as f32 * 0.074);
        }
        s.drum(0.201, 126., 0.39);
        s.air(0.11, 0.42, 380., 1720., 0.048, 0.095, 0.47);
    });
    for (id, note) in [("raid_upper", 76), ("raid_lower", 52)] {
        c.effect(id, 0.77, 0.48, |s| {
            for (at, gain) in [(0., 0.73), (0.119, 0.41), (0.235, 0.81)] {
                s.wood(at, hz(note), 0.33, gain);
                s.air(at, 0.16, 220., 1850., 0.005, 0.042, 0.35);
            }
            lantern(
                s,
                0.24,
                0.43,
                note - 12,
                if note > 60 { 0.31 } else { -0.32 },
                0.34,
            );
        });
    }
}

fn lift(c: &mut Collection) {
    c.effect("hoist_rise", 0.65, 0.41, |s| {
        for i in 0..4 {
            let f = 197. + i as f32 * 67.;
            let at = [0., 0.063, 0.121, 0.184][i];
            rail(s, at, f, 0.51);
            s.air(at, 0.09, 260., 3900., 0.003, 0.015, 0.64);
        }
        s.drum(0.21, 101., 0.32);
    });
    c.effect("hoist_fall", 1.17, 0.57, |s| {
        for i in 0..8 {
            let a = 1. - i as f32 / 8.;
            rail(s, 0.51 * (1. - a * a), 210. + a * 450., 0.43 + a * 0.06);
        }
        s.air(0.02, 0.50, 120., 1300., 0.24, 0.19, 0.49);
        s.drum(0.52, 68., 0.94);
        s.grains(0.534, 0.42, 890., 34, 0.41);
    });
    for (i, id) in [
        "hoist_pin",
        "hoist_pair",
        "hoist_arc",
        "hoist_sweep",
        "hoist_storm",
    ]
    .into_iter()
    .enumerate()
    {
        let root = [60, 62, 64, 67, 69][i];
        c.effect(id, 1.20, 0.45, |s| {
            for j in 0..=i {
                let at = j as f32 * 0.094;
                let pitch = hz(root + (j % 2) as i32 * 5);
                rail(s, at, pitch, 0.58 - 0.034 * j as f32);
                s.string(at, pitch * 0.5, 0.27, 0.52);
            }
            let end = i as f32 * 0.094;
            s.air(end, 0.57, 260., 840. + 390. * i as f32, 0.047, 0.109, 0.58);
            s.tone(
                end + 0.032,
                0.43,
                250.,
                92. + 13. * i as f32,
                0.017,
                0.13,
                0.46,
            );
        });
    }
}

fn wisps(c: &mut Collection) {
    c.effect("dazzle", 0.8, 0.39, |s| {
        s.air(0., 0.66, 840., 3000., 0.025, 0.114, 0.42);
        for i in 0..5 {
            let at = i as f32 * 0.05;
            lantern(s, at, 0.32, 74 - 3 * i, 0.056, 0.22);
        }
        s.wood(0.348, 178., 0.40, 0.53);
    });
    for (id, keys, end) in [
        ("wisp_bolt", [69, 76], 0.29),
        ("wisp_drain", [72, 62], -0.51),
        ("wisp_collapse", [65, 53], -0.36),
        ("wisp_rest", [62, 67], 0.02),
        ("wisp_shield", [74, 81], -0.06),
    ] {
        c.effect(id, 1.1, 0.41, |s| {
            lantern(s, 0., 0.285, keys[0], 0.08, 0.41);
            lantern(s, 0.105, 0.48, keys[1], end, 0.51);
            match id {
                "wisp_bolt" => s.air(0.08, 0.31, 230., 3000., 0.07, 0.078, 0.68),
                "wisp_drain" => s.grains(0.24, 0.43, 1360., 17, 0.28),
                "wisp_collapse" => s.drum(0.27, 89., 0.91),
                "wisp_rest" => s.string(0.22, hz(59), 0.72, 0.37),
                _ => s.bell(0.24, hz(74), 0.72, 0.33),
            }
        });
    }
}
pub(super) fn render(c: &mut Collection) {
    floors(c);
    lift(c);
    wisps(c);
    c.effect("elite_plain", 0.98, 0.51, |s| {
        s.drum(0., 103., 0.58);
        s.string(0.078, hz(57), 0.44, 0.67);
        s.chord(0.19, &[62, 65, 69], 0.038, 0.52, 0.61);
    });
    c.effect("elite_gamble", 1.18, 0.51, |s| {
        for (i, at) in [0., 0.101, 0.171, 0.22, 0.26, 0.295, 0.33]
            .into_iter()
            .enumerate()
        {
            s.wood(at, hz(69 - i as i32), 0.103, 0.58);
        }
        s.drum(0.371, 81., 0.62);
        s.bell(0.392, hz(66), 0.72, 0.48);
    });
    c.effect("route_redraw", 0.44, 0.43, |s| {
        for i in 0..4 {
            let t = 0.043 * i as f32;
            s.air(t, 0.11, 670., 5100., 0.009, 0.029, 0.57);
            s.wood(t + 0.047, 260. + 43. * i as f32, 0.14, 0.38);
        }
    });
    c.effect("route_toll", 0.72, 0.46, |s| {
        s.wood(0., 307., 0.25, 0.54);
        rail(s, 0.075, hz(73), 0.46);
        rail(s, 0.159, hz(66), 0.39);
        s.drum(0.206, 107., 0.43);
    });
    c.effect("buried_cache", 1.26, 0.52, |s| {
        s.grains(0., 0.29, 900., 21, 0.48);
        s.drum(0.077, 97., 0.41);
        for (i, key) in [62, 69, 74, 77].into_iter().enumerate() {
            s.bell(0.14 + i as f32 * 0.087, hz(key), 0.78, 0.52);
        }
    });
    c.effect("route_curse", 1.02, 0.44, |s| {
        lantern(s, 0., 0.61, 52, -0.13, 0.57);
        lantern(s, 0.02, 0.74, 59, -0.21, 0.41);
        s.grains(0.038, 0.43, 2540., 29, 0.34);
        rail(s, 0.39, hz(54), 0.62);
    });
}
