//! Small pulse-wave calls and physical contacts for the dungeon cast.
use crate::{Collection, pulse::chip, synth::*, timbres::*};

struct Part(&'static str, f32, &'static [&'static str]);
const CAST: &[Part] = &[
    Part("bat", 803., &["flutter"]),
    Part("snake", 367., &["fang"]),
    Part("hob", 184., &["club"]),
    Part("mimic", 446., &["ambush", "chomp"]),
    Part("nymph", 612., &["recover", "flee", "pilfer"]),
    Part("leprechaun", 467., &["recover", "flee", "sap"]),
    Part("orc", 125., &["smash"]),
    Part("medusa", 286., &["call_snake", "spit_stone", "gaze"]),
    Part("flytrap", 219., &["grip", "snap"]),
    Part("mirror", 523., &["collapse", "copy_two", "copy"]),
];

fn ticks(s: &mut Sound, t: f32, f: f32, path: &[f32], step: f32, duty: f32, g: f32) {
    for (i, p) in path.iter().enumerate() {
        let a = t + step * i as f32;
        let span = step * 0.94;
        chip(s, a, span, p * f, p * f * 0.968, duty, g);
    }
}
fn jaw(s: &mut Sound, a: f32, f: f32, g: f32) {
    s.shell(a, f, 0.089, 0.74 * g);
    s.shell(a + 0.034, f * 1.61, 0.127, 0.95 * g);
    s.air(a, 0.111, 870., 4510., 0.001, 0.021, 0.85 * g);
    chip(s, a + 0.017, 0.088, f * 1.24, f * 0.49, 0.28, 0.51 * g)
}
fn fizz(s: &mut Sound, t: f32, len: f32, g: f32) {
    wash(s, t, len, 1740., 4460., g * 1.19);
    for i in 0..5 {
        let a = t + i as f32 * len * 0.162;
        s.air(
            a,
            len * 0.325,
            1630. + 246. * i as f32,
            5380.,
            0.025,
            0.036,
            0.56 * g,
        )
    }
}
fn coin(s: &mut Sound, a: f32, f: f32, g: f32) {
    s.shell(a, f * 1.75, 0.073, g * 0.84);
    s.bell(a, f * 1.5, 0.268, g * 0.86);
    s.bell(a + 0.059, f * 1.93, 0.221, g * 0.59);
    chip(s, a, 0.074, f * 0.5, f * 0.5, 0.188, 0.24 * g);
    chip(s, a + 0.062, 0.124, f * 0.75, f * 0.75, 0.25, 0.26 * g)
}
fn wings(s: &mut Sound, a: f32, speed: f32, g: f32) {
    for j in 0..4 {
        let t = a + j as f32 * speed;
        wash(s, t, speed * 1.21, 953., 3350., 1.58 * g);
        chip(
            s,
            t,
            speed * 0.68,
            473. + j as f32 * 117.,
            266.,
            0.,
            0.44 * g,
        );
    }
}
fn ring(s: &mut Sound, a: f32, f: f32, g: f32) {
    porcelain(s, a, f, g * 0.68);
    for (i, k) in [1., 2., 1.5, 1.].into_iter().enumerate() {
        let freq = k * f;
        chip(s, a + i as f32 * 0.066, 0.078, freq, freq, 0.25, 0.36 * g);
        chip(
            s,
            a + 0.19 + i as f32 * 0.066,
            0.078,
            freq * 0.5,
            freq * 0.5,
            0.5,
            0.186 * g,
        );
    }
}
fn contact(s: &mut Sound, id: &str, t: f32, f: f32, g: f32) {
    match id {
        "bat" => {
            wings(s, t, 0.037, 0.47 * g);
            chip(s, t, 0.158, f * 1.35, f * 0.53, 0.25, g * 0.65)
        }
        "snake" => {
            fizz(s, t, 0.21, 0.74 * g);
            chip(s, t, 0.11, f * 1.39, f * 0.58, 0.155, 0.54 * g)
        }
        "mimic" => {
            // A hit knocks dust out of the wood. Save the hinge for the bite.
            s.shell(t, f * 0.41, 0.264, 0.86 * g);
            s.wood(t + 0.009, f * 0.71, 0.21, 0.74 * g);
            s.grains(t + 0.038, 0.26, 1187., 18, 0.51 * g);
            s.wood(t + 0.108, f * 0.48, 0.13, 0.35 * g)
        }
        "hob" => {
            s.wood(t, f, 0.209, g);
            s.drum(t + 0.016, f * 0.67, g * 0.62)
        }
        "orc" => {
            s.drum(t, f * 0.85, g);
            brass(s, t + 0.031, f * 2.6, g * 0.54)
        }
        "medusa" => {
            flint(s, t, f, g);
            chip(s, t + 0.022, 0.181, 2. * f, f * 0.72, 0.31, 0.39 * g)
        }
        "flytrap" => {
            s.shell(t, f, 0.183, g);
            paper(s, t + 0.021, g * 0.78);
            s.grains(t, 0.089, 870., 21, 0.41 * g)
        }
        "nymph" | "leprechaun" => {
            s.shell(t, f * 0.62, 0.17, 0.69 * g);
            ticks(s, t, f, &[1.2, 0.88, 0.64], 0.035, 0.32, 0.45 * g)
        }
        "mirror" => ring(s, t, f, g),
        _ => unreachable!(),
    }
}
fn hello(s: &mut Sound, id: &str, f: f32) {
    match id {
        "bat" => {
            wings(s, 0., 0.084, 0.51);
            ticks(s, 0., f, &[0.65, 1., 1.49, 1.12], 0.049, 0.171, 0.54)
        }
        "snake" => {
            fizz(s, 0., 0.192, 0.62);
            jaw(s, 0.226, f * 1.27, 0.48);
            ticks(s, 0.091, f, &[0.96, 1., 0.96, 1., 1.31], 0.048, 0.118, 0.34)
        }
        "hob" => {
            s.wood(0., f, 0.28, 0.63);
            ticks(s, 0.025, f, &[1., 1.25, 0.88], 0.112, 0.283, 0.59)
        }
        "mimic" => {
            s.wood(0.0, f * 0.5, 0.217, 0.61);
            ticks(s, 0.03, f, &[1., 1.5, 0.86, 0.45], 0.061, 0.325, 0.51);
            jaw(s, 0.26, f, 0.56)
        }
        "nymph" => {
            ticks(s, 0., f, &[1., 1.5, 1.25, 1., 1.5], 0.056, 0.161, 0.54);
            coin(s, 0.204, f * 2., 0.31)
        }
        "leprechaun" => {
            ticks(s, 0., f, &[1., 0.75, 1., 0.75, 1.25], 0.061, 0.353, 0.58);
            s.wood(0.145, f * 0.71, 0.27, 0.43)
        }
        "orc" => {
            brass(s, 0., f * 2., 0.42);
            ticks(s, 0.027, f, &[0.75, 1., 0.69], 0.16, 0.22, 0.69);
            rasp(s, 0.02, 0.446, f, f * 0.63, 0.61)
        }
        "medusa" => {
            fizz(s, 0.0, 0.51, 0.57);
            for (i, r) in [1., 1.26, 1.45, 1.06].into_iter().enumerate() {
                let a = i as f32 * 0.133;
                chip(s, a, 0.142, f * r, 1.15 * f * r, 0.37, 0.36);
                chip(s, a, 0.145, f * r * 1.03, 1.14 * f * r, 0.17, 0.41);
            }
        }
        "flytrap" => {
            jaw(s, 0., f, 0.68);
            paper(s, 0.101, 0.65);
            jaw(s, 0.16, f * 1.2, 0.63)
        }
        "mirror" => {
            ring(s, 0., f, 0.61);
            ring(s, 0.357, f * 0.75, 0.48);
        }
        _ => unreachable!(),
    }
}
fn down(s: &mut Sound, id: &str, f: f32) {
    contact(s, id, 0., f, 0.88);
    ticks(
        s,
        0.047,
        f,
        &[1., 0.84, 0.67, 0.5, 0.33],
        if matches!(id, "medusa" | "mirror") {
            0.111
        } else {
            0.071
        },
        0.5,
        0.36,
    );
    match id {
        "mirror" => {
            for j in 0..7 {
                porcelain(s, 0.29 + 0.079 * j as f32, 1360. - 112. * j as f32, 0.46)
            }
            s.grains(0.27, 0.63, 3300., 68, 0.41)
        }
        "medusa" => {
            flint(s, 0.18, 258., 0.71);
            flint(s, 0.39, 182., 0.66);
            s.grains(0.24, 0.67, 1120., 91, 0.42);
            s.drum(0.61, 68., 0.64)
        }
        "hob" | "orc" => s.drum(0.32, 80., 0.64),
        "nymph" | "leprechaun" => s.grains(0.22, 0.17, 1300., 23, 0.33),
        "mimic" => {
            s.wood(0.22, 217., 0.17, 0.55);
            s.grains(0.28, 0.31, 670., 26, 0.38)
        }
        _ => paper(s, 0.16, 0.63),
    }
}
fn windup(s: &mut Sound, m: &str, f: f32) {
    match m {
        "flutter" => {
            wings(s, 0., 0.046, 0.68);
            chip(s, 0.138, 0.061, 620., 1048., 0.32, 0.21)
        }
        "fang" | "call_snake" => {
            fizz(s, 0., 0.157, 0.68);
            chip(s, 0.037, 0.154, f, f * 1.68, 0.16, 0.17);
            s.shell(0.166, f * 1.89, 0.091, 0.77)
        }
        "club" | "smash" => {
            s.wood(0.0, f, 0.22, 0.87);
            wash(s, 0.037, 0.27, 320., 1900., 1.39);
            chip(s, 0.045, 0.16, f * 0.63, f * 1.55, 0., 0.42)
        }
        "ambush" | "chomp" => {
            s.wood(0.0, 226., 0.152, 0.72);
            s.wood(0.088, 362., 0.149, 0.62);
            chip(s, 0.104, 0.19, f * 0.47, f * 1.14, 0.25, 0.43)
        }
        "flee" => ticks(s, 0., f, &[0.5, 0.75, 1.], 0.061, 0., 0.66),
        "recover" => {
            s.shell(0., f, 0.135, 0.49);
            coin(s, 0.091, f, 0.41)
        }
        "pilfer" | "sap" => {
            ticks(s, 0.0, f, &[1., 0.5, 1.], 0.057, 0.24, 0.48);
            paper(s, 0.027, 0.82)
        }
        "spit_stone" => {
            flint(s, 0.0, f, 0.61);
            chip(s, 0.057, 0.166, f * 0.5, f, 0.34, 0.34)
        }
        "gaze" => {
            for (h, g) in [(1., 0.49), (1.033, 0.29)] {
                chip(s, 0., 0.483, f * h, 2.04 * f * h, 0.28, g)
            }
            s.bell(0.302, f * 1.5, 0.42, 0.51);
        }
        "grip" | "snap" => {
            paper(s, 0., 0.95);
            s.wood(0.079, f, 0.135, 0.54);
            s.wood(0.14, f * 1.5, 0.185, 0.55)
        }
        "copy" | "copy_two" => {
            ring(s, 0., f, 0.62);
            if m == "copy_two" {
                ring(s, 0.152, f * 1.5, 0.54)
            }
        }
        "collapse" => {
            for j in 0..4 {
                let a = j as f32 * 0.096;
                flint(s, a, 247. - j as f32 * 30., 0.56);
                chip(s, a, 0.086, 698., 698., 0.5, 0.29)
            }
        }
        _ => unreachable!(),
    }
}
fn release(s: &mut Sound, id: &str, m: &str, f: f32) {
    match m {
        "flutter" => {
            wings(s, 0.0, 0.053, 0.84);
            chip(s, 0., 0.21, 1031., 311., 0.15, 0.24);
            jaw(s, 0.197, 459., 0.92)
        }
        "fang" => {
            fizz(s, 0.003, 0.136, 0.67);
            jaw(s, 0.018, f, 0.79);
            chip(s, 0.038, 0.153, 632., 341., 0.14, 0.51)
        }
        "club" => {
            s.wood(0.0, 114., 0.31, 0.99);
            s.drum(0.013, 85., 0.92);
            s.grains(0.017, 0.16, 516., 37, 0.41);
            chip(s, 0.0, 0.129, 224., 68., 0.31, 0.65)
        }
        "smash" => {
            brass(s, 0., 172., 0.82);
            s.drum(0.0, 78., 1.14);
            s.drum(0.089, 55., 0.59);
            s.grains(0.018, 0.28, 816., 68, 0.46)
        }
        "ambush" => {
            // The little catch lifts. Then both sides of the lid snap shut.
            s.wood(0., f * 1.55, 0.095, 0.67);
            s.shell(0.011, 1271., 0.075, 0.42);
            chip(s, 0.012, 0.046, 576., 984., 0.188, 0.17);
            s.shell(0.067, 683., 0.143, 0.97);
            s.wood(0.071, 354., 0.206, 0.87);
            s.air(0.067, 0.096, 1480., 6420., 0.001, 0.014, 0.86);
            s.wood(0.143, 415., 0.103, 0.41)
        }
        "chomp" => {
            jaw(s, 0., f, 0.93);
            jaw(s, 0.141, f * 0.76, 0.67)
        }
        "recover" => {
            s.chord(0.0, &[69, 72, 76, 81], 0.064, 0.42, 0.41);
            coin(s, 0.195, f * 1.92, 0.93)
        }
        "flee" => {
            for j in 0..4 {
                let t = j as f32 * 0.079;
                s.wood(t, 244. + j as f32 * 24., 0.091, 0.47);
                chip(
                    s,
                    t,
                    0.066,
                    f * 0.61,
                    f * 0.79,
                    if id == "nymph" { 0.25 } else { 0. },
                    0.3,
                );
            }
        }
        "pilfer" => {
            coin(s, 0., 1037., 0.71);
            coin(s, 0.124, 1436., 0.45);
            chip(s, 0.134, 0.197, 765., 178., 0.24, 0.34)
        }
        "sap" => {
            ticks(s, 0.0, f, &[1.5, 1.25, 1., 0.75, 0.5], 0.061, 0.25, 0.69);
            s.drum(0.22, 104., 0.44)
        }
        "call_snake" => {
            ticks(s, 0.0, f, &[0.75, 1., 1.25, 1.5, 2.], 0.059, 0.17, 0.59);
            fizz(s, 0.126, 0.188, 0.87);
            jaw(s, 0.287, f * 1.48, 0.71);
            jaw(s, 0.381, f * 1.17, 0.49)
        }
        "spit_stone" => {
            s.shell(0.0, 235., 0.154, 0.82);
            flint(s, 0.023, 246., 0.67);
            chip(s, 0.009, 0.256, 538., 183., 0.25, 0.47);
            wash(s, 0.018, 0.231, 513., 2263., 1.83)
        }
        "gaze" => {
            for j in 0..7 {
                let t = j as f32 * 0.07;
                chip(s, t, 0.056, 1031., 441., 0.19, 0.51 - 0.044 * j as f32);
                chip(s, t, 0.056, 547., 215., 0.5, 0.33 - 0.029 * j as f32);
            }
            s.bell(0.045, hz(80), 0.86, 0.34);
        }
        "grip" => {
            paper(s, 0., 0.96);
            jaw(s, 0.071, f, 0.77);
            ticks(s, 0.153, f, &[1., 1.5, 1.], 0.068, 0.285, 0.42)
        }
        "snap" => {
            s.grains(0.03, 0.17, 1446., 46, 0.43);
            jaw(s, 0.009, f * 1.23, 0.84)
        }
        "copy" | "copy_two" => {
            // One release per live projectile, even for a double copy.
            let root = if m == "copy" { f } else { f * 1.25 };
            chip(s, 0., 0.153, root * 0.5, root * 2.1, 0.294, 0.63);
            chip(s, 0.031, 0.226, root * 2., root * 0.5, 0.211, 0.49);
            s.shell(0., 199., 0.146, 0.72);
            s.bell(0.082, root, 0.41, 0.41);
        }
        "collapse" => {
            wash(s, 0., 0.66, 165., 1150., 1.49);
            s.grains(0.021, 0.39, 744., 81, 0.39);
            chip(s, 0.017, 0.498, f * 0.66, f * 0.168, 0.29, 0.37);
            chip(s, 0.032, 0.52, f * 0.53, f * 0.13, 0., 0.42);
        }
        _ => unreachable!(),
    }
}
pub fn render(c: &mut Collection) {
    for &Part(id, f, moves) in CAST {
        let k = if matches!(id, "bat" | "snake") {
            0.76
        } else {
            1.
        };
        c.effect(&format!("{id}_call"), 1.15, 0.42 * k, |s| hello(s, id, f));
        c.effect(&format!("{id}_hit"), 0.813, 0.66 * k, |s| {
            contact(s, id, 0., f, 0.71)
        });
        c.effect(&format!("{id}_down"), 1.43, 0.69 * k, |s| down(s, id, f));
        for &m in moves {
            c.effect(&format!("{id}_{m}_prep"), 0.98, 0.36 * k, |s| {
                windup(s, m, f)
            });
            let amount = match m {
                "gaze" => 0.42,
                "copy_two" | "copy" => 0.51,
                "collapse" => 0.52,
                _ => 0.63,
            };
            c.effect(&format!("{id}_{m}_cast"), 1.29, amount * k, |s| {
                release(s, id, m, f)
            });
        }
    }
    c.effect("mirror_brick", 0.83, 0.64, |s| {
        flint(s, 0., 143., 0.93);
        s.drum(0.012, 76., 0.87);
        s.grains(0.019, 0.27, 1256., 51, 0.47);
        flint(s, 0.081, 244., 0.31);
    });
    c.effect("medusa_petrify", 0.92, 0.71, |s| {
        s.air(0., 0.23, 780., 3120., 0.045, 0.065, 1.37);
        for i in 0..4 {
            flint(s, 0.038 + i as f32 * 0.042, 380. - 49. * i as f32, 0.63)
        }
        s.drum(0.185, 87., 0.68);
        chip(s, 0.153, 0.229, 234., 83., 0., 0.51)
    });
    c.effect("thief_escape", 0.87, 0.53, |s| {
        s.wood(0., 151., 0.26, 0.77);
        ticks(
            s,
            0.025,
            602.,
            &[1.5, 1., 0.87, 0.65, 0.49],
            0.062,
            0.17,
            0.41,
        );
        s.shell(0.354, 133., 0.17, 0.55)
    });
}
