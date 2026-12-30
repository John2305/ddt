//! The road, courtyard, brothers, and the dragon's cistern.
use crate::{Collection, bestiary::reed, common::rumble, synth::*, timbres::*};

struct Part(&'static str, f32, &'static [&'static str]);
const CAST: &[Part] = &[
    Part("cart", 198., &["haul"]),
    Part("gate", 97., &[]),
    Part("mudling", 312., &["cling"]),
    Part("slinger", 246., &["sling"]),
    Part("sprout", 660., &[]),
    Part("beetle", 539., &["gnaw"]),
    Part("elder", 92., &["revive", "totem_heavy", "boulder"]),
    Part("younger", 138., &["revive", "totem_lock", "pebbles"]),
    Part("totem_heavy", 117., &["stamina_tax"]),
    Part("totem_lock", 296., &["angle_lock"]),
    Part("drake", 68., &["gust", "inhale", "breathe", "pant"]),
    Part("spring", 901., &["freeze_spring"]),
    Part("ice_wall", 1210., &[]),
];

fn scrape(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.air(t, 0.55, 54., 607., 0.085, 0.144, g);
    s.grains(t, 0.27, 742., 51, 0.44 * g);
    s.tone(t, 0.35, f * 1.08, f * 0.86, 0.018, 0.109, g * 0.43);
}
fn leaf(s: &mut Sound, t: f32, f: f32, g: f32) {
    paper(s, t, g);
    s.wood(t + 0.015, f, 0.17, 0.68 * g);
    s.grains(t + 0.021, 0.184, 1800., 22, 0.29 * g);
}
fn damp(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.shell(t, f * 0.47, 0.194, g * 0.66);
    s.air(t, 0.186, 183., 1370., 0.007, 0.041, g * 0.62);
    for (a, b) in [(0.009, 1.05), (0.053, 0.82), (0.067, 1.51), (0.12, 0.94)] {
        drop(s, t + a, b * f, 0.43 * g)
    }
}
fn impact(s: &mut Sound, id: &str, t: f32, f: f32, g: f32) {
    match id {
        "cart" => {
            s.wood(t, f, 0.23, g);
            brass(s, t + 0.043, f * 2.32, 0.25 * g)
        }
        "gate" | "elder" | "younger" => {
            flint(s, t, f * 1.38, g);
            s.drum(t + 0.013, f * 0.79, 0.42 * g)
        }
        "mudling" => damp(s, t, f, g),
        "slinger" => {
            s.string(t, f, 0.23, g);
            s.shell(t + 0.02, f * 1.55, 0.12, 0.39 * g)
        }
        "sprout" => leaf(s, t, f, g),
        "beetle" => {
            s.shell(t, f, 0.13, g);
            s.shell(t + 0.028, f * 1.4, 0.091, 0.59 * g);
            paper(s, t + 0.026, g * 0.47)
        }
        "totem_heavy" => {
            brass(s, t, f, g);
            s.drum(t, f * 0.6, g * 0.72)
        }
        "totem_lock" => {
            brass(s, t, f * 1.2, g);
            brass(s, t + 0.041, f * 0.79, 0.58 * g)
        }
        "drake" => {
            s.drum(t, f * 1.23, g);
            brass(s, t + 0.015, f * 2.89, 0.58 * g);
            s.grains(t, 0.175, 1080., 24, 0.31 * g)
        }
        "spring" => {
            drop(s, t, f, 0.79 * g);
            drop(s, t + 0.08, 0.79 * f, 0.49 * g)
        }
        "ice_wall" => {
            porcelain(s, t, f, g);
            s.grains(t, 0.096, 2900., 27, 0.42 * g)
        }
        _ => unreachable!(),
    }
}
fn whirr(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.string(t, f, 0.19, g);
    s.tone(t + 0.01, 0.12, f * 1.12, f * 1.48, 0.023, 0.041, 0.51 * g);
}
fn call(s: &mut Sound, id: &str, f: f32) {
    match id {
        "cart" => {
            impact(s, id, 0., f, 0.58);
            impact(s, id, 0.16, 1.33 * f, 0.48);
            whirr(s, 0.08, f * 1.7, 0.36)
        }
        "gate" => {
            scrape(s, 0., f, 0.9);
            flint(s, 0.27, f, 0.66);
            brass(s, 0.34, 1.46 * f, 0.41)
        }
        "mudling" => {
            damp(s, 0., f, 0.55);
            reed(s, 0.027, 0.195, f, f * 0.75, 0.48);
            drop(s, 0.238, f * 1.52, 0.46)
        }
        "slinger" => {
            whirr(s, 0., f, 0.59);
            reed(s, 0.044, 0.132, f, f * 1.35, 0.45);
            reed(s, 0.17, 0.21, f * 1.4, f * 0.92, 0.49)
        }
        "sprout" => {
            for (j, n) in [74, 81, 83].into_iter().enumerate() {
                let t = j as f32 * 0.101;
                leaf(s, t, hz(n), 0.44);
                s.bell(t, hz(n), 0.54, 0.29)
            }
        }
        "beetle" => {
            for i in 0..4 {
                let t = i as f32 * 0.067;
                impact(s, id, t, f + i as f32 * 41., 0.69);
                reed(s, t, 0.06, f, f * 1.6, 0.32)
            }
        }
        "elder" | "younger" => {
            let d = if id == "elder" { 0.251 } else { 0.17 };
            let melody = if id == "elder" {
                [1.04, 1.24, 0.81]
            } else {
                [1., 0.87, 1.37]
            };
            for (step, pitch) in melody.into_iter().enumerate() {
                let t = step as f32 * d;
                flint(s, t, f * 1.58, if step == 0 { 0.42 } else { 0.13 });
                rasp(s, t + 0.009, d * 0.87, f * pitch, f * pitch * 0.9, 0.63);
            }
        }
        "totem_heavy" | "totem_lock" => {
            impact(s, id, 0., f, 0.8);
            s.bell(0.1, f * 2., 0.87, 0.34);
        }
        "drake" => {
            rasp(s, 0.015, 0.96, f * 0.83, f * 1.69, 0.91);
            rasp(s, 0.22, 0.88, f * 2.4, f, 0.46);
            wash(s, 0., 0.95, 74., 735., 0.86);
            crackle(s, 0.31, 0.74, 0.31)
        }
        "spring" => {
            for i in 0..4 {
                drop(s, i as f32 * 0.096, f * (1. + i as f32 * 0.15), 0.53);
            }
        }
        "ice_wall" => {
            for i in 0..5 {
                porcelain(s, 0.054 * i as f32, f * (0.54 + 0.23 * i as f32), 0.46)
            }
        }
        _ => unreachable!(),
    }
}
fn over(s: &mut Sound, id: &str, f: f32) {
    impact(s, id, 0., f, 0.81);
    match id {
        "cart" => {
            s.wood(0.13, 127., 0.27, 0.57);
            brass(s, 0.27, 347., 0.43);
            s.grains(0.15, 0.4, 1130., 81, 0.32)
        }
        "gate" => {
            scrape(s, 0.04, f, 0.98);
            rumble(s, 0.143, 69., 0.69);
            for i in 1..5 {
                flint(
                    s,
                    i as f32 * 0.151,
                    168. - i as f32 * 21.,
                    0.93 / (i + 1) as f32,
                )
            }
        }
        "mudling" => {
            damp(s, 0.162, f * 0.79, 0.82);
            drop(s, 0.279, f * 0.64, 0.23)
        }
        "slinger" | "beetle" => {
            reed(s, 0.016, 0.35, f * 1.14, f * 0.42, 0.56);
            impact(s, id, 0.339, f * 0.71, 0.47)
        }
        "sprout" => {
            paper(s, 0.093, 0.8);
            for (i, n) in [74, 69, 62].into_iter().enumerate() {
                s.wood(i as f32 * 0.17, hz(n), 0.58, 0.52)
            }
        }
        "elder" | "younger" => {
            rasp(s, 0.035, 0.46, f * 1.46, f * 0.54, 0.68);
            flint(s, 0.365, f * 0.81, 0.78);
            scrape(s, 0.444, f * 0.86, 0.72);
        }
        "totem_heavy" | "totem_lock" => {
            s.grains(0.02, 0.45, 1860., 58, 0.34);
            brass(s, 0.133, 1.38 * f, 0.47);
            flint(s, 0.292, 0.82 * f, 0.69);
        }
        "drake" => {
            rasp(s, 0.021, 0.93, 136., 48., 0.93);
            wash(s, 0.24, 0.68, 68., 1400., 0.97);
            rumble(s, 0.76, 61., 0.91);
            crackle(s, 0.81, 0.63, 0.6)
        }
        "spring" | "ice_wall" => {
            for i in 0..8 {
                porcelain(
                    s,
                    i as f32 * 0.051,
                    f * (2.1 - 0.22 * i as f32),
                    0.41 / (1. + i as f32 * 0.16),
                )
            }
            s.grains(0.018, 0.46, 3180., 65, 0.56);
        }
        _ => unreachable!(),
    }
}

fn ready(s: &mut Sound, id: &str, m: &str, f: f32) {
    match m {
        "haul" => {
            s.wood(0., 154., 0.25, 0.66);
            s.wood(0.089, 216., 0.18, 0.57);
            whirr(s, 0.12, 286., 0.48)
        }
        "cling" => {
            damp(s, 0., f, 0.79);
            wash(s, 0.021, 0.24, 304., 2130., 1.19)
        }
        "sling" | "pebbles" => {
            for i in 0..if m == "sling" { 1 } else { 3 } {
                let a = i as f32 * 0.044;
                flint(s, a, 1.64 * f, 0.35);
                whirr(s, a + 0.027, 2.13 * f, 0.2);
            }
            s.tone(0.032, 0.33, f * 0.87, f * 1.42, 0.12, 0.173, 0.39)
        }
        "gnaw" => {
            impact(s, id, 0., f, 0.66);
            impact(s, id, 0.101, f * 1.12, 0.59)
        }
        "revive" => {
            rasp(s, 0., 0.35, f, f * 1.39, 0.59);
            s.bell(0.07, 1.5 * f, 0.46, 0.41)
        }
        "totem_heavy" | "totem_lock" => {
            scrape(s, 0., f, 0.79);
            impact(s, id, 0.11, f, 0.69);
            s.air(0.12, 0.175, 126., 1758., 0.06, 0.057, 0.72)
        }
        "boulder" => {
            flint(s, 0., 154., 0.73);
            scrape(s, 0.036, f, 0.73);
            rasp(s, 0.083, 0.27, f, f * 1.42, 0.51)
        }
        "stamina_tax" => {
            brass(s, 0., f, 0.59);
            s.tone(0.036, 0.44, f, f * 0.97, 0.041, 0.143, 0.44)
        }
        "angle_lock" => {
            brass(s, 0., f * 1.46, 0.63);
            brass(s, 0.069, f * 1.42, 0.66)
        }
        "gust" => {
            flap(s, 0., 1.1);
            rasp(s, 0.031, 0.343, 90., 114., 0.33)
        }
        "inhale" => {
            s.drum(0., 75., 0.65);
            rasp(s, 0.008, 0.331, 66., 94., 0.51);
            crackle(s, 0.066, 0.24, 0.35)
        }
        "breathe" => {
            crackle(s, 0., 0.31, 0.78);
            rasp(s, 0., 0.29, 133., 93., 0.58);
            s.drum(0.154, 77., 0.71)
        }
        "pant" => {
            s.drum(0., 62., 0.92);
            s.wood(0.078, 101., 0.253, 0.56);
            s.air(0.034, 0.33, 110., 780., 0.006, 0.14, 0.62)
        }
        "freeze_spring" => {
            drop(s, 0., f, 0.55);
            drop(s, 0.071, f * 1.18, 0.47);
            s.air(0.037, 0.31, 1130., 4100., 0.116, 0.122, 0.86)
        }
        _ => unreachable!(),
    }
}
fn action(s: &mut Sound, id: &str, m: &str, f: f32) {
    match m {
        "haul" => {
            for (i, t) in [0., 0.179, 0.321, 0.45, 0.57, 0.691, 0.826, 0.98]
                .into_iter()
                .enumerate()
            {
                s.wood(t, if i % 2 == 0 { 147. } else { 211. }, 0.13, 0.61);
                s.air(t, 0.104, 165., 1110., 0.001, 0.022, 0.55);
                s.grains(t, 0.09, 1280., 14, 0.24);
                if i % 3 == 1 {
                    whirr(s, t + 0.018, 307. + i as f32 * 9., 0.29)
                }
                if i == 3 || i == 7 {
                    brass(s, t + 0.02, 458., 0.28)
                }
            }
        }
        "cling" => {
            damp(s, 0., f, 1.);
            s.air(0.01, 0.18, 76., 2100., 0.003, 0.047, 0.87);
            s.grains(0.008, 0.187, 784., 54, 0.33)
        }
        "sling" => {
            s.string(0., f * 1.34, 0.26, 0.54);
            s.tone(0., 0.156, 880., 255., 0.004, 0.036, 0.59);
            wash(s, 0.017, 0.22, 690., 3050., 1.44)
        }
        "gnaw" => {
            for i in 0..3 {
                let a = i as f32 * 0.077;
                leaf(s, a, f * (1.1 - 0.13 * i as f32), 0.61);
                s.shell(a, 282., 0.084, 0.59)
            }
        }
        "revive" => {
            let chord = if id == "elder" {
                [50, 57, 62, 65, 69]
            } else {
                [57, 62, 65, 69, 74]
            };
            for (i, n) in chord.into_iter().enumerate() {
                let at = 0.065 * i as f32;
                s.string(at, hz(n), 0.42, 0.58);
                s.bell(at, hz(n) * 2., 0.71, 0.31);
            }
            scrape(s, 0.033, 106., 0.58);
            flint(s, 0.256, f, 0.46);
        }
        "totem_heavy" | "totem_lock" => {
            let heavy = m == "totem_heavy";
            scrape(s, 0., f, 0.8);
            flint(s, 0.13, 1.2 * f, 0.88);
            impact(s, m, 0.178, if heavy { 117. } else { 296. }, 0.82);
            if heavy {
                rumble(s, 0.17, 71., 0.49)
            } else {
                brass(s, 0.298, 449., 0.51)
            }
        }
        "boulder" => {
            s.drum(0., 86., 0.96);
            scrape(s, 0.02, f, 0.76);
            wash(s, 0.006, 0.54, 103., 877., 2.03);
            rasp(s, 0.01, 0.14, 155., 88., 0.41)
        }
        // Each projectile is timed by its own release marker.
        "pebbles" => {
            s.shell(0., 263., 0.118, 0.8);
            s.air(0.005, 0.158, 937., 3500., 0.022, 0.034, 1.13);
            s.tone(0.006, 0.13, 512., 290., 0.005, 0.024, 0.28)
        }
        "stamina_tax" => {
            s.drum(0., 71., 0.86);
            s.bell(0., f * 2., 0.79, 0.57);
            s.tone(0.07, 0.41, f, f * 0.67, 0.024, 0.146, 0.67)
        }
        "angle_lock" => {
            for i in 0..4 {
                let a = i as f32 * 0.045;
                flint(s, a, 328., 0.51)
            }
            brass(s, 0.173, 421., 0.83)
        }
        "gust" => {
            for (a, gain) in [(0., 1.), (0.351, 0.61)] {
                flap(s, a, 0.94 * gain);
                s.tone(a + 0.073, 0.294, 210., 61., 0.043, 0.081, 0.81 * gain);
                s.wood(a + 0.112, 123., 0.25, 0.39 * gain);
            }
            wash(s, 0.093, 1.12, 107., 1140., 0.91);
            s.tone(0.198, 0.69, 542., 284., 0.23, 0.285, 0.089);
            s.grains(0.279, 0.671, 896., 48, 0.073)
        }
        "inhale" => {
            for i in 0..10 {
                let x = i as f32 / 10.;
                s.air(
                    x * 0.94,
                    0.21,
                    133. + 470. * x,
                    1300. + x * 1900.,
                    0.05,
                    0.102,
                    0.29 + 0.43 * x,
                );
            }
            s.tone(0.021, 1., 79., 141., 0.58, 0.67, 0.48);
            // Taper the audible breath, not the unused tail of the buffer.
            s.data[..samples(1.056)]
                .iter_mut()
                .rev()
                .take(3600)
                .enumerate()
                .for_each(|(i, x)| *x *= unit(i as f32 / 3600.));
        }
        "breathe" => {
            rumble(s, 0., 66., 0.89);
            rasp(s, 0.019, 0.74, 96., 64., 0.47);
            crackle(s, 0.02, 1.15, 1.46);
            s.air(0.038, 1.3, 87., 1445., 0.129, 0.436, 1.84);
            wash(s, 0.4, 0.82, 220., 1540., 0.91)
        }
        "pant" => {
            for (a, h, rate) in [(0., 1., 1.), (0.603, 0.71, 0.88)] {
                wash(s, a, 0.227, 312., 1550., h);
                s.air(a + 0.13, 0.43, 152., 1110., 0.072, 0.114, h * 0.77);
                rasp(s, a + 0.135, 0.348, 109. * rate, 55. * rate, 0.23 * h);
                s.tone(a + 0.139, 0.43, 123., 66., 0.078, 0.098, 0.19 * h);
            }
        }
        "freeze_spring" => {
            for (i, key) in [79, 86, 90, 91, 98].into_iter().enumerate() {
                porcelain(s, i as f32 * 0.054, hz(key), 0.62)
            }
            s.grains(0., 0.52, 3800., 74, 0.42);
            s.shell(0.245, 201., 0.33, 0.52)
        }
        _ => unreachable!(),
    }
}
pub fn render(c: &mut Collection) {
    for &Part(id, f, moves) in CAST {
        let solid = matches!(id, "gate" | "elder" | "younger" | "drake");
        c.effect(
            &format!("{id}_call"),
            1.42,
            if solid { 0.58 } else { 0.46 },
            |s| call(s, id, f),
        );
        c.effect(&format!("{id}_hit"), 0.55, 0.72, |s| {
            impact(s, id, 0., f, 0.83);
            if matches!(id, "slinger" | "mudling" | "beetle") {
                reed(s, 0.013, 0.13, 0.98 * f, 0.65 * f, 0.31)
            }
            if matches!(id, "elder" | "younger" | "drake") {
                rasp(s, 0.014, 0.17, f * 1.6, f * 0.74, 0.39)
            }
        });
        c.effect(
            &format!("{id}_down"),
            1.76,
            if solid { 0.82 } else { 0.7 },
            |s| over(s, id, f),
        );
        for &m in moves {
            c.effect(&format!("{id}_{m}_prep"), 0.83, 0.5, |s| ready(s, id, m, f));
            c.effect(
                &format!("{id}_{m}_cast"),
                1.71,
                match m {
                    "pebbles" => 0.6,
                    "gust" | "inhale" | "pant" => 0.43,
                    _ => 0.78,
                },
                |s| action(s, id, m, f),
            );
        }
    }
    c.effect("cart_impact", 1.49, 0.88, |s| {
        flint(s, 0., 113., 0.98);
        rumble(s, 0.033, 74., 0.97);
        s.grains(0.106, 0.61, 1150., 79, 0.42);
        for (t, f) in [(0.151, 156.), (0.29, 181.), (0.53, 111.)] {
            s.wood(t, f, 0.26, 0.48);
        }
    });
    c.effect("sprout_grow", 1.26, 0.59, |s| {
        wash(s, 0., 0.7, 763., 3600., 0.5);
        for (i, n) in [62, 66, 69, 74, 78, 81].into_iter().enumerate() {
            let t = i as f32 * 0.068;
            s.string(t, hz(n), 0.62, 0.46);
            s.bell(t, hz(n + 12), 0.69, 0.21)
        }
    });
    c.effect("drake_scale", 0.61, 0.73, |s| {
        brass(s, 0., 566., 0.75);
        flint(s, 0., 154., 0.65);
        s.tone(0.008, 0.24, 1142., 1370., 0.006, 0.059, 0.26)
    });
}
