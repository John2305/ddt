//! Four landings. Slime, tunable drums, an escapement and a double pulse.
use crate::{Collection, bestiary::reed, common::rumble, synth::*, timbres::*};
use std::f32::consts::TAU;
struct Part(&'static str, f32, &'static [&'static str]);
const CAST: &[Part] = &[
    Part("glob", 151., &["split", "press", "spit"]),
    Part("glob_mid", 242., &["split", "press", "spit"]),
    Part("glob_small", 381., &["press", "spit"]),
    Part("chanter", 172., &["chant"]),
    Part("warden", 86., &["slam"]),
    Part("clock", 246., &["pendulum", "gears"]),
    Part("heart", 104., &["heartbeat", "barrage", "harden"]),
];
fn blob(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.tone(t, 0.207, 1.73 * f, 0.66 * f, 0.004, 0.051, g * 0.87);
    s.air(t, 0.153, 180., 1475., 0.007, 0.032, 0.71 * g);
    for (j, k) in [1.6, 3.6, 2.51, 1.4, 2.1].into_iter().enumerate() {
        drop(
            s,
            t + [0.006, 0.029, 0.043, 0.067, 0.129][j],
            k * f,
            g * (0.66 - 0.072 * j as f32),
        );
    }
}
fn stretch(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.air(t, 0.181, 174., 982., 0.061, 0.103, g * 1.41);
    reed(s, t, 0.168, 0.82 * f, 1.22 * f, g * 0.31);
    for j in 0..8 {
        let x = (j + 1) as f32 / 8.;
        drop(
            s,
            t + 0.141 * x.sqrt(),
            f * (1. + x) * 1.19,
            g * (0.28 + 0.16 * x),
        )
    }
}
fn pin(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.wood(t, f * 0.59, 0.056, g * 0.32);
    s.tone(t, 0.096, f * 2.37, f * 2.33, 0.0007, 0.011, g * 0.61);
    s.air(t + 0.008, 0.081, 1320., 5220., 0.0005, 0.013, g * 1.09);
    s.air(t, 0.041, 1911., 5813., 0.0008, 0.009, g * 0.86);
    s.tone(t, 0.122, f * 1.061, f, 0.001, 0.019, g * 0.88);
    s.tone(
        t + 0.011,
        0.074,
        f * 1.68,
        f * 1.63,
        0.0007,
        0.013,
        g * 0.61,
    )
}
fn tick(s: &mut Sound, t: f32, g: f32) {
    pin(s, t, 1321., g);
    pin(s, t + 0.037, 1047., g * 0.52)
}
fn bell(s: &mut Sound, t: f32, f: f32, g: f32) {
    // The two closely spaced partials sustain a slow beat in the tail.
    for (mul, level, decay) in [
        (0.5, 0.51, 0.399),
        (1., 0.81, 0.48),
        (1.007, 0.51, 0.55),
        (1.19, 0.35, 0.43),
        (1.503, 0.42, 0.26),
        (2., 0.41, 0.34),
        (2.68, 0.19, 0.16),
        (3.15, 0.112, 0.15),
        (4.11, 0.092, 0.076),
    ] {
        s.tone(t, 2.2, f * mul * 1.003, f * mul, 0.006, decay, g * level)
    }
    s.shell(t, f * 0.83, 0.24, g * 0.51);
    s.air(t, 0.246, 440., 3610., 0.003, 0.032, g * 0.67)
}
fn beat(s: &mut Sound, t: f32, f: f32, g: f32) {
    for (at, h, a) in [(t, f, g), (t + 0.194, f * 1.17, g * 0.69)] {
        s.tone(at, 0.32, h * 1.32, h * 0.61, 0.011, 0.075, a);
        s.tone(at + 0.023, 0.175, h * 1.76, h * 1.2, 0.008, 0.041, a * 0.49);
        s.air(at, 0.16, 97., 811., 0.014, 0.042, a * 0.87)
    }
}
fn hum(s: &mut Sound, t: f32, f: f32, len: f32, g: f32) {
    // Open from a closed hum and round off the vowel. Keep the resonances
    // independent of pitch so the chant separates from the bowed melody.
    let mut phase = 0.;
    let mut air = 0.;
    s.air(t, len, 1450., 5100., 0.016, 0.039, g * 0.21);
    s.add(t, len, |u, rng| {
        let x = u / len;
        let open = unit((x - 0.105) * 6.) * unit((0.96 - x) * 4.8);
        let round = unit((x - 0.3) * 2.4);
        let (f1, f2) = if len < 0.5 {
            (
                287. + open * (458. - 163. * round),
                927. + open * (352. - 282. * round),
            )
        } else {
            (
                285. + open * (197. - 154. * round),
                824. + open * (124. - 218. * round),
            )
        };
        let pitch = f
            * (1. + 0.009 * (u * 29.).sin()
                - 0.094 * (-u * 32.).exp()
                - 0.074 * unit((x - 0.63) * 3.));
        phase += TAU * pitch / SR as f32;
        air += 0.25 * (rng.range(-1., 1.) - air);
        let mut sample = 0.26 * phase.sin();
        for i in 1..=21 {
            let h = i as f32;
            let band = |center: f32, width: f32| 1. / (1. + ((pitch * h - center) / width).powi(2));
            let body = (0.72 + 0.2 * open) * band(f1, 88.)
                + open * (0.54 * band(f2, 104.) + 0.19 * band(2490., 211.));
            sample += (h * phase + 0.63 * h).sin() * body / h.sqrt();
        }
        let env = unit(u * 31.) * unit((len - u) * 10.) * (0.77 + 0.23 * open);
        g * env * sample * (1. + 0.12 * air)
    });
}
fn ring(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.wood(t, 0.76 * f, 0.245, g);
    s.wood(t + 0.064, f * 0.67, 0.192, g * 0.43);
    s.bell(t + 0.089, f * 2., 0.61, g * 0.34)
}
fn hit(s: &mut Sound, id: &str, t: f32, f: f32, g: f32) {
    match id {
        "glob" | "glob_mid" | "glob_small" => blob(s, t, f, g),
        "chanter" => {
            ring(s, t, f * 1.64, g);
            rasp(s, t + 0.02, 0.214, f * 1.52, 0.78 * f, g * 0.58)
        }
        "warden" => {
            brass(s, t, f * 3.1, g);
            s.drum(t + 0.016, f, g * 0.73)
        }
        "clock" => {
            pin(s, t, f * 2.3, g);
            brass(s, t + 0.012, f * 1.41, g * 0.67);
            pin(s, t + 0.064, f * 1.5, g * 0.53)
        }
        "heart" => {
            s.shell(t, f * 1.61, 0.141, g);
            s.tone(t + 0.013, 0.316, f * 1.6, f * 0.65, 0.007, 0.082, g * 0.93);
            s.grains(t + 0.014, 0.12, 1100., 24, g * 0.43)
        }
        _ => unreachable!(),
    }
}
fn call(s: &mut Sound, id: &str, f: f32) {
    match id {
        "glob" | "glob_mid" | "glob_small" => {
            drop(s, 0.007, f * 1.2, 0.51);
            reed(s, 0., 0.189, f * 0.91, f * 1.38, 0.53);
            blob(s, 0.168, f, 0.59);
            reed(s, 0.181, 0.225, f * 1.37, f * 0.87, 0.46)
        }
        "chanter" => {
            ring(s, 0., f * 2., 0.43);
            hum(s, 0.055, f, 0.4, 0.73);
            hum(s, 0.459, 0.864 * f, 0.724, 0.79)
        }
        "warden" => {
            brass(s, 0., f * 2.7, 0.63);
            rasp(s, 0.017, 0.607, f * 1.35, f * 0.75, 0.87);
            s.drum(0.39, 81., 0.5)
        }
        "clock" => {
            tick(s, 0.0, 0.61);
            tick(s, 0.18, 0.81);
            bell(s, 0.356, f * 1.5, 0.38)
        }
        "heart" => {
            beat(s, 0., f, 0.87);
            beat(s, 0.649, f, 0.72);
            wash(s, 0.107, 0.822, 37., 474., 0.8)
        }
        _ => unreachable!(),
    }
}
fn down(s: &mut Sound, id: &str, f: f32) {
    hit(s, id, 0., f, 0.82);
    match id {
        "glob" | "glob_mid" | "glob_small" => {
            for j in 0..7 {
                let x = j as f32 / 6.;
                drop(s, 0.14 + 0.36 * x * x, (2.81 - x * 2.) * f, 0.47 - 0.21 * x)
            }
            s.air(0.101, 0.57, 185., 942., 0.09, 0.097, 0.92)
        }
        "chanter" => {
            rasp(s, 0.081, 0.537, f, 0.52 * f, 0.61);
            ring(s, 0.314, 261., 0.44)
        }
        "warden" => {
            rasp(s, 0.031, 0.68, f, f * 0.58, 0.65);
            brass(s, 0.34, 212., 0.49);
            rumble(s, 0.399, 65., 0.71)
        }
        "clock" => {
            for j in 0..11 {
                let x = j as f32 / 10.;
                pin(s, 0.038 + 0.631 * x * x, 1280. - 893. * x, 0.63 - 0.21 * x)
            }
            s.grains(0.19, 0.726, 2290., 63, 0.62);
            bell(s, 0.44, 187., 0.59);
            rumble(s, 0.47, 66., 0.73);
        }
        "heart" => {
            beat(s, 0.085, 94., 0.69);
            beat(s, 0.806, 83., 0.42);
            beat(s, 1.74, 73., 0.215);
            wash(s, 0.147, 1.44, 70., 811., 1.1);
            for j in 0..5 {
                porcelain(
                    s,
                    0.161 + j as f32 * 0.164,
                    731. - 84. * j as f32,
                    0.37 - 0.048 * j as f32,
                )
            }
        }
        _ => unreachable!(),
    }
}
fn windup(s: &mut Sound, m: &str, f: f32) {
    match m {
        "split" => {
            stretch(s, 0., f, 0.82);
            stretch(s, 0.174, f * 1.18, 0.53)
        }
        "press" => {
            blob(s, 0., f, 0.61);
            reed(s, 0.027, 0.117, f * 0.92, f * 1.57, 0.25);
            wash(s, 0.026, 0.204, 201., 1340., 0.92)
        }
        "spit" => {
            stretch(s, 0., f * 1.27, 0.61);
            s.air(0.07, 0.188, 494., 2073., 0.08, 0.094, 1.2)
        }
        "chant" => {
            ring(s, 0.003, 370., 0.63);
            ring(s, 0.179, 371., 0.54)
        }
        "slam" => {
            brass(s, 0., 235., 0.52);
            rasp(s, 0.012, 0.289, 79., 137., 0.73);
            wash(s, 0.059, 0.249, 280., 1480., 1.32)
        }
        "pendulum" => {
            tick(s, 0., 0.71);
            s.string(0.068, 146., 0.4, 0.53);
            wash(s, 0.131, 0.246, 96., 1270., 1.9)
        }
        "gears" => {
            for j in 0..5 {
                pin(
                    s,
                    [0., 0.128, 0.219, 0.288, 0.33][j],
                    621. + 129. * j as f32,
                    0.64 - 0.077 * j as f32,
                )
            }
        }
        "heartbeat" => {
            beat(s, 0.04, f * 1.26, 0.67);
            wash(s, 0., 0.409, 82., 552., 1.8)
        }
        "barrage" => {
            for j in 0..3 {
                let t = 0.123 * j as f32;
                s.shell(t, f * 3., 0.115, 0.69);
                s.bell(t + 0.024, 1210., 0.167, 0.44)
            }
        }
        "harden" => {
            s.shell(0., 193., 0.183, 0.61);
            s.string(0.029, 294., 0.442, 0.51);
            s.string(0.091, 441., 0.321, 0.38)
        }
        _ => unreachable!(),
    }
}
fn release(s: &mut Sound, m: &str, f: f32) {
    match m {
        "split" => {
            s.tone(0., 0.17, f * 2., f * 0.42, 0.003, 0.077, 0.76);
            s.air(0.002, 0.257, 361., 2130., 0.008, 0.069, 0.85);
            blob(s, 0.086, f * 1.37, 0.83);
            blob(s, 0.233, f * 1.77, 0.74)
        }
        "press" => {
            s.drum(0., f * 0.39, 1.14);
            s.wood(0.013, f * 0.76, 0.115, 0.67);
            blob(s, 0.064, f, 0.73);
            s.grains(0.023, 0.231, 731., 36, 0.52);
            s.tone(0.041, 0.19, f * 0.57, f * 0.97, 0.006, 0.061, 0.52)
        }
        "spit" => {
            blob(s, 0., f, 0.89);
            reed(s, 0.014, 0.147, f * 1.57, f * 0.86, 0.81);
            wash(s, 0.037, 0.249, 469., 2147., 1.26)
        }
        "chant" => {
            for (delay, ratio, gain) in [(0., 1., 0.93), (0.039, 0.981, 0.51), (0.078, 0.75, 0.37)]
            {
                hum(s, delay, f * ratio, 0.329, gain);
                hum(s, delay + 0.329, f * ratio * 0.866, 0.691, gain * 1.03);
            }
            s.bell(0.928, 688., 0.21, 0.11)
        }
        "slam" => {
            brass(s, 0.004, 214., 0.82);
            s.drum(0.021, 84., 0.91);
            rumble(s, 0.01, 68., 1.);
            flint(s, 0.131, 201., 0.46);
            s.grains(0.017, 0.394, 786., 53, 0.67)
        }
        "pendulum" => {
            wash(s, 0., 0.274, 131., 1620., 2.18);
            s.tone(0.037, 0.26, 226., 92., 0.066, 0.14, 0.58);
            brass(s, 0.117, 268., 0.76);
            s.drum(0.132, 89., 0.73)
        }
        "gears" => {
            for j in 0..8 {
                let u = j as f32 / 8.;
                pin(s, 0.282 * u * u, 1514. - 522. * u, 0.57 - 0.42 * u)
            }
            wash(s, 0.031, 0.411, 156., 1140., 1.89);
            brass(s, 0.237, 271., 0.6)
        }
        "heartbeat" => {
            beat(s, 0., f, 0.93);
            rumble(s, 0.042, 54., 0.64);
            s.tone(0.119, 0.449, f * 3., f, 0.044, 0.096, 0.47);
            wash(s, 0.04, 0.515, 223., 1550., 1.39)
        }
        "barrage" => {
            wash(s, 0., 0.467, 228., 2313., 1.92);
            s.grains(0.018, 0.271, 1960., 46, 0.47);
            s.tone(0.009, 0.43, 725., 209., 0.029, 0.086, 0.25)
        }
        "harden" => {
            for j in 0..4 {
                let at = 0.061 * j as f32;
                brass(s, at, 251. + j as f32 * 47., 0.41);
                s.bell(at + 0.047, hz([55, 59, 62, 71][j]), 0.683, 0.51);
            }
            s.drum(0.242, 83., 0.63)
        }
        _ => unreachable!(),
    }
}
pub fn render(c: &mut Collection) {
    for &Part(id, f, moves) in CAST {
        let g = match id {
            "glob_small" => 0.72,
            "glob_mid" | "chanter" => 0.86,
            _ => 1.,
        };
        c.effect(&format!("{id}_call"), 1.49, 0.437 * g, |s| call(s, id, f));
        c.effect(&format!("{id}_hit"), 0.689, 0.648 * g, |s| {
            hit(s, id, 0., f, 0.91)
        });
        c.effect(&format!("{id}_down"), 2.73, 0.718 * g, |s| down(s, id, f));
        for &m in moves {
            c.effect(&format!("{id}_{m}_prep"), 0.87, 0.36 * g, |s| {
                windup(s, m, f)
            });
            c.effect(
                &format!("{id}_{m}_cast"),
                1.15,
                if m == "chant" { 0.47 } else { 0.67 * g },
                |s| release(s, m, f),
            );
        }
    }
    c.effect("chanter_release", 0.93, 0.48, |s| {
        for j in 0..3 {
            let t = 0.096 * j as f32;
            ring(s, t, 387. - 62. * j as f32, 0.63)
        }
        wash(s, 0.123, 0.581, 178., 1267., 1.26);
    });
    c.effect("clock_tick", 0.197, 0.46, |s| tick(s, 0., 0.81));
    c.effect("clock_chime", 2.52, 0.79, |s| {
        bell(s, 0.0, 294., 0.75);
        bell(s, 0.43, 294., 0.69);
        rumble(s, 0.018, 63., 0.53)
    });
    c.effect("clock_gear", 0.53, 0.58, |s| {
        flint(s, 0., 162., 0.81);
        brass(s, 0.03, 418., 0.57);
        pin(s, 0.096, 671., 0.63);
        pin(s, 0.172, 514., 0.49);
    });
    c.effect("clock_warning", 0.51, 0.37, |s| {
        for j in 0..3 {
            let a = [0., 0.083, 0.227][j];
            let f = hz([72, 76, 81][j]);
            pin(s, a, f, 0.24);
            s.bell(a, f, 0.22, 0.51 - 0.063 * j as f32)
        }
    });
    c.effect("heart_reflect", 0.351, 0.46, |s| {
        s.tone(0.003, 0.161, 496., 1127., 0.005, 0.066, 0.47);
        s.shell(0.061, 236., 0.117, 0.61);
        s.drum(0.082, 108., 0.58)
    });
    c.effect("heart_limit", 0.42, 0.47, |s| {
        pin(s, 0., 421., 0.77);
        pin(s, 0.09, 283., 0.67);
        s.wood(0.101, 136., 0.17, 0.71)
    });
    // One point per event. A full volley never queues twelve more.
    c.effect("heart_spike", 0.152, 0.36, |s| {
        s.wood(0.0, 168., 0.102, 0.74);
        s.shell(0.004, 409., 0.097, 0.49);
        s.air(0.003, 0.097, 870., 5300., 0.0008, 0.018, 0.76);
    });
    c.effect("heart_shield", 0.821, 0.51, |s| {
        s.shell(0., 186., 0.136, 0.67);
        s.grains(0.021, 0.386, 2820., 72, 0.59);
        for j in 0..5 {
            porcelain(
                s,
                0.057 * j as f32,
                1271. - 149. * j as f32,
                0.36 - 0.032 * j as f32,
            )
        }
    });
}
