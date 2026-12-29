//! Playable instruments and tactile cues shared by all adventures.
use crate::{Collection, synth::*};
use std::f32::consts::TAU;

/// A circular noise bed under a resonating string or rush of air.
/// The ends of the noise overlap. The periodic partials span whole cycles.
fn looped(bank: &mut Collection, key: &str, seconds: f32, level: f32) {
    let seam = 0.18;
    let mut s = Sound::new(seconds + seam, 3151);
    let n = samples(seconds);
    let d = samples(seam);
    let (lo, hi) = match key {
        "charge" => (271., 2240.),
        "fly" => (410., 2440.),
        _ => (76., 725.),
    };
    s.air(0., seconds + seam, lo, hi, 0.006, 200., 1.);
    s.air(0., seconds + seam, lo * 0.43, hi * 0.47, 0.006, 200., 0.61);
    for i in 0..d {
        let x = i as f32 / d as f32;
        s.data[i] = s.data[i + n] * (1. - x) + s.data[i] * x;
    }
    s.data.truncate(n);
    for (i, v) in s.data.iter_mut().enumerate() {
        let t = TAU * i as f32 / n as f32;
        let a = |f: f32| (t * (f * seconds).round()).sin();
        *v = match key {
            "charge" => {
                // Soft pulses from a taut string. The caller changes the rate
                // with the actual power, including when it falls back down.
                let pulse = 0.54 + 0.38 * a(4.) + 0.079 * a(8.);
                *v * 0.13 + pulse * (a(288.) * 0.41 + a(578.) * 0.16 + a(868.) * 0.037)
            }
            "fly" => {
                *v * (0.56 + 0.096 * a(10.))
                    + 0.176 * a(609.) * (1. + 0.13 * a(3.))
                    + 0.049 * a(912.)
            }
            _ => {
                *v * (0.63 + 0.17 * a(0.36) + 0.07 * a(0.8) + 0.09 * a(0.17))
                    + 0.016 * a(213.) * a(0.2)
            }
        };
    }
    let scale = level / peak(&s.data);
    for v in &mut s.data {
        *v *= scale
    }
    bank.mono(key, s.data)
}

pub fn rumble(s: &mut Sound, at: f32, pitch: f32, level: f32) {
    s.air(at, 0.74, 35., 684., 0.002, 0.123, level);
    s.air(at + 0.015, 0.86, 27., 227., 0.016, 0.169, level * 0.89);
    s.tone(at, 0.49, pitch * 2.7, pitch, 0.002, 0.115, level * 0.73);
    s.drum(at + 0.012, pitch, level * 0.66);
    s.air(at, 0.29, 800., 3120., 0.002, 0.033, level * 0.84)
}

pub fn render(bank: &mut Collection) {
    looped(bank, "charge", 1., 0.23);
    looped(bank, "fly", 1.5, 0.31);
    looped(bank, "wind", 6., 0.21);
    bank.effect("full", 0.62, 0.61, |s| {
        s.wood(0., hz(74), 0.32, 0.57);
        s.bell(0.065, hz(81), 0.47, 0.45)
    });
    // Hammer and shell, a hollow sliding overtone, then a brass fastener and paper.
    for (i, name) in ["shoot_tide", "shoot_star", "shoot_post"]
        .into_iter()
        .enumerate()
    {
        bank.effect(name, 0.86, 0.91, |s| {
            rumble(s, 0., [94., 68., 128.][i], 0.59);
            match i {
                0 => {
                    s.shell(0.001, 253., 0.21, 0.79);
                    s.air(0.04, 0.33, 303., 1850., 0.044, 0.071, 0.77);
                    s.grains(0.083, 0.27, 1790., 21, 0.29)
                }
                1 => {
                    s.string(0.018, 191., 0.37, 0.55);
                    s.tone(0.006, 0.28, 310., 925., 0.009, 0.087, 0.42);
                    s.air(0.007, 0.52, 143., 975., 0.096, 0.11, 0.72);
                    s.bell(0.091, 615., 0.36, 0.18)
                }
                _ => {
                    s.shell(0.006, 468., 0.117, 0.61);
                    s.air(0.015, 0.21, 1300., 3450., 0.01, 0.043, 0.93);
                    s.wood(0.092, 436., 0.148, 0.74);
                    s.grains(0.091, 0.12, 2600., 19, 0.42)
                }
            }
        });
    }
    bank.effect("dive", 0.87, 0.64, |s| {
        s.air(0.0, 0.85, 240., 2050., 0.44, 0.59, 0.71);
        s.tone(0., 0.8, 980., 498., 0.29, 0.48, 0.199);
        s.tone(0.026, 0.72, 1417., 716., 0.45, 0.49, 0.077)
    });
    bank.effect("earth", 1.08, 0.96, |s| {
        rumble(s, 0., 78., 1.2);
        s.grains(0.026, 0.46, 1020., 48, 0.53);
        s.air(0.07, 0.68, 47., 1340., 0.05, 0.135, 0.79)
    });
    bank.effect("stone", 1.06, 0.93, |s| {
        rumble(s, 0., 116., 0.91);
        for (i, f) in [327., 631., 1371., 2093.].into_iter().enumerate() {
            s.bell(
                0.003 + i as f32 * 0.009,
                f,
                0.45,
                0.37 / (1. + i as f32 * 0.31),
            );
        }
        s.grains(0.03, 0.47, 2730., 28, 0.39);
        s.shell(0.097, 362., 0.3, 0.48)
    });
    bank.effect("hit", 0.51, 0.84, |s| {
        s.air(0.0, 0.156, 190., 2430., 0.001, 0.023, 0.96);
        s.shell(0., 174., 0.216, 0.81);
        s.drum(0.025, 74., 0.89);
        s.tone(0.043, 0.24, 460., 143., 0.008, 0.064, 0.43)
    });
    bank.effect("debris", 1.03, 0.58, |s| {
        for i in 0..14 {
            let t = s.rng.range(0.0, 0.67);
            let f = s.rng.range(80., 286.);
            s.shell(t, f, 0.106, 0.27 / (1. + i as f32 * 0.06));
            s.grains(t, 0.094, f * 5., 8, 0.22);
        }
    });
    bank.effect("ice", 1.23, 0.82, |s| {
        s.grains(0.0, 0.3, 3210., 28, 0.23);
        s.air(0., 0.92, 980., 3270., 0.026, 0.19, 0.35);
        for (i, f) in [829., 1244., 1571., 2150., 998., 1976.]
            .into_iter()
            .enumerate()
        {
            s.bell(
                0.006 + (i * i) as f32 * 0.012,
                f,
                0.74,
                0.42 / (1. + i as f32 * 0.17),
            )
        }
    });
    bank.effect("heal", 1.48, 0.82, |s| {
        for (i, n) in [62, 66, 69, 74, 76].into_iter().enumerate() {
            let t = i as f32 * 0.087;
            s.bell(t, hz(n) * 2., 0.86, 0.22);
            s.string(t, hz(n), 0.94, 0.48)
        }
        s.air(0.02, 0.79, 510., 2260., 0.27, 0.31, 0.21)
    });
    bank.effect("plane", 1.5, 0.69, |s| {
        for (t, a) in [
            (0., 0.5),
            (0.067, 0.41),
            (0.182, 0.3),
            (0.4, 0.156),
            (0.71, 0.087),
        ] {
            s.air(t, 0.21, 697., 3630., 0.013, 0.066, a);
            s.grains(t, 0.127, 1920., 14, a * 0.41)
        }
        s.air(0.16, 1.31, 173., 2130., 0.28, 0.49, 0.44);
        s.tone(0.051, 0.93, 218., 470., 0.138, 0.22, 0.17)
    });
    bank.effect("step", 0.196, 0.41, |s| {
        s.air(0., 0.15, 268., 990., 0.009, 0.036, 0.83);
        s.grains(0.009, 0.092, 1810., 18, 0.38);
        s.shell(0.008, 145., 0.12, 0.34)
    });
    bank.effect("fall", 0.76, 0.64, |s| {
        s.air(0., 0.71, 300., 2140., 0.32, 0.31, 0.4);
        s.tone(0., 0.57, 636., 119., 0.025, 0.227, 0.33);
        s.tone(0.015, 0.51, 849., 156., 0.036, 0.21, 0.1);
    });
    bank.effect("land", 0.44, 0.71, |s| {
        s.drum(0.001, 112., 0.83);
        s.grains(0.0, 0.223, 1420., 22, 0.52);
        s.shell(0.027, 259., 0.135, 0.42)
    });
    bank.effect("turn", 0.81, 0.69, |s| {
        s.shell(0., 519., 0.123, 0.45);
        s.bell(0.136, hz(66), 0.66, 0.63)
    });
    bank.effect("flip", 0.39, 0.62, |s| {
        s.air(0.0, 0.21, 620., 3170., 0.061, 0.061, 0.72);
        s.grains(0.097, 0.104, 2421., 14, 0.31);
        s.wood(0.15, 357., 0.17, 0.33)
    });
    bank.effect("drop", 0.54, 0.73, |s| {
        s.shell(0.0, 177., 0.29, 0.82);
        s.drum(0.003, 89., 0.68);
        s.wood(0.114, 416., 0.227, 0.34);
        s.grains(0.01, 0.21, 1800., 19, 0.21)
    });
    bank.effect("collect", 0.68, 0.73, |s| {
        s.chord(0., &[66, 69, 76], 0.072, 0.45, 0.52)
    });
    for (n, keys) in [[76, 72, 76], [69, 76, 81], [72, 76, 72], [67, 67, 62]]
        .into_iter()
        .enumerate()
    {
        bank.effect(&format!("signal_{n}"), 0.92, 0.65, |s| {
            for (i, k) in keys.into_iter().enumerate() {
                let t = i as f32 * [0.151, 0.078, 0.117, 0.19][n];
                if i == 0 {
                    s.air(0., 0.11, 1500., 2800., 0.007, 0.032, 0.45);
                }
                if n == 0 || n == 3 {
                    s.tone(t, 0.21, hz(k) * 1.54, hz(k) * 1.37, 0.012, 0.078, 0.28);
                }
                if n == 1 || n == 2 {
                    s.grains(t, 0.083, 1800., 9, 0.29);
                }
                match n {
                    0 => s.bell(t, hz(k), 0.47, 0.47),
                    1 => s.shell(t, hz(k) * 0.71, 0.223, 0.49),
                    2 => s.string(t, hz(k), 0.43, 0.56),
                    _ => s.wood(t, hz(k), 0.31, 0.61),
                }
            }
        });
    }
    bank.effect("menu", 0.167, 0.46, |s| s.wood(0.0, 571., 0.153, 0.57));
    bank.effect("confirm", 0.39, 0.6, |s| {
        s.chord(0., &[69, 76], 0.063, 0.31, 0.57)
    });
    bank.effect("back", 0.39, 0.61, |s| {
        s.chord(0., &[66, 62], 0.076, 0.31, 0.57)
    });
    bank.effect("win", 3.31, 0.88, |s| {
        s.chord(0., &[62, 69, 74], 0.131, 0.87, 0.52);
        s.chord(0.51, &[78, 76, 74, 81], 0.12, 0.86, 0.54);
        s.chord(1.25, &[62, 69, 74, 78, 86], 0.035, 1.84, 0.58);
        for t in [0., 0.5, 0.75, 0.88, 1.25] {
            s.drum(t, 81., 0.61)
        }
        s.grains(1.25, 1., 2660., 73, 0.255)
    });
    bank.effect("lose", 2.57, 0.79, |s| {
        for (i, k) in [69, 66, 64, 59].into_iter().enumerate() {
            s.string(i as f32 * 0.29, hz(k), 1.45, 0.63);
            s.wood(i as f32 * 0.29, hz(k - 12), 0.96, 0.47)
        }
        s.air(0.34, 1.98, 81., 1110., 0.32, 0.63, 0.16)
    });
}
