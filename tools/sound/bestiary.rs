//! Each creature has an acoustic material, register and call pattern.
//! Moves use simulation IDs. Prep happens before release, cast on release.
use crate::{Collection, common::rumble, synth::*};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub enum Body {
    Chitin,
    Leaf,
    Plate,
    Bark,
    Ember,
}
#[derive(Clone, Copy)]
pub enum Gesture {
    Bite,
    Toss,
    Jump,
    Ram,
    Rock,
    Quake,
    Brood,
    Vine,
    Charge,
    Tired,
    Burst,
}
pub struct Creature(
    pub &'static str,
    pub f32,
    pub Body,
    pub &'static [(&'static str, Gesture)],
);
use Body::*;
use Gesture::*;
pub const JUNGLE: &[Creature] = &[
    Creature("crawler", 494., Chitin, &[("bite", Bite)]),
    Creature("pitcher", 371., Leaf, &[("toss", Toss)]),
    Creature(
        "captain",
        126.,
        Plate,
        &[("jump", Jump), ("ram", Ram), ("stone", Rock)],
    ),
    Creature(
        "old_tree",
        76.,
        Bark,
        &[
            ("quake", Quake),
            ("summon", Brood),
            ("vine", Vine),
            ("charge_light", Charge),
            ("tired", Tired),
        ],
    ),
    Creature("spark", 699., Ember, &[("burst", Burst)]),
];

/// Soft reed with a little turbulence and two inharmonic resonances.
pub(crate) fn reed(s: &mut Sound, t: f32, len: f32, f: f32, to: f32, g: f32) {
    let mut p = 0.;
    let mut h = 0.;
    s.add(t, len, |u, rng| {
        let a = u / len;
        let pitch = f + (to - f) * a.sqrt() + 0.031 * f * (38. * u).sin();
        p += pitch * TAU / SR as f32;
        h = 0.83 * h + 0.17 * rng.range(-1., 1.);
        let voice = p.sin() + 0.31 * (p * 1.997).sin() + 0.19 * (p * 3.049).sin() + h * 0.57;
        g * (TAU * 0.5 * a).sin().max(0.).sqrt() * voice
    });
}
fn strike(s: &mut Sound, body: Body, t: f32, f: f32, g: f32) {
    match body {
        Chitin => {
            s.shell(t, f, 0.103, g * 0.67);
            s.shell(t + 0.026, f * 1.4, 0.09, g * 0.36);
            s.grains(t, 0.057, 1970., 13, g * 0.47)
        }
        Leaf => {
            s.grains(t, 0.22, 2210., 41, g * 0.55);
            s.air(t, 0.246, 420., 2940., 0.012, 0.064, g * 0.79);
            s.wood(t + 0.012, f, 0.196, g * 0.48)
        }
        Plate => {
            s.shell(t, f, 0.29, g * 0.89);
            s.bell(t + 0.018, f * 3.28, 0.39, g * 0.49);
            s.drum(t + 0.008, f * 0.76, g * 0.57)
        }
        Bark => {
            s.wood(t, f * 1.27, 0.63, g * 0.92);
            s.shell(t + 0.037, f * 1.68, 0.39, g * 0.44);
            s.grains(t + 0.025, 0.231, 815., 21, g * 0.47)
        }
        Ember => {
            s.grains(t, 0.11, 2700., 28, g * 0.67);
            s.tone(t, 0.14, f * 1.2, f * 0.72, 0.001, 0.026, g * 0.55)
        }
    }
}

fn call(s: &mut Sound, body: Body, f: f32) {
    let (length, n, join) = match body {
        Chitin => (0.075, 3, 0.117),
        Leaf => (0.19, 2, 0.22),
        Plate => (0.18, 2, 0.146),
        Bark => (0.67, 1, 0.41),
        Ember => (0.048, 5, 0.078),
    };
    for i in 0..n {
        let t = join * i as f32;
        let up = if i == n - 1 { 0.79 } else { 1.36 };
        strike(s, body, t, f, 0.41);
        reed(
            s,
            t + 0.012,
            length,
            f * (1. + i as f32 * 0.08),
            f * up,
            0.58,
        );
    }
    if matches!(body, Bark) {
        reed(s, 0.104, 0.72, f * 1.59, f * 1.19, 0.33)
    }
}

fn gesture(s: &mut Sound, b: Body, f: f32, g: Gesture, prep: bool) {
    if prep {
        let (len, factor, n) = match g {
            Bite => (0.191, 1.34, 2),
            Toss => (0.322, 1.57, 1),
            Jump => (0.35, 0.72, 2),
            Ram => (0.414, 1.41, 5),
            Rock => (0.33, 1.03, 3),
            Quake => (0.696, 0.58, 4),
            Brood => (0.49, 1.26, 3),
            Vine => (0.482, 1.78, 1),
            Charge => (0.91, 2.57, 6),
            Tired => (0.49, 0.62, 1),
            Burst => (0.266, 1.54, 4),
        };
        for i in 0..n {
            let a = i as f32 / n as f32;
            strike(s, b, len * a, f * (1. + a * (factor - 1.)), 0.23 + 0.36 * a);
        }
        if matches!(g, Charge) {
            for i in 0..6 {
                s.bell(i as f32 * 0.12, hz(57 + 5 * i), 0.67, 0.23);
            }
        }
        match g {
            Rock => {
                s.grains(0., 0.28, 879., 25, 0.41);
                s.shell(0.161, 238., 0.25, 0.48)
            }
            Ram => {
                for t in [0., 0.12, 0.21, 0.29] {
                    s.drum(t, 127., 0.57)
                }
            }
            Brood => {
                for t in [0., 0.146, 0.3] {
                    s.shell(t, 384., 0.18, 0.56)
                }
            }
            Tired => s.drum(0.13, 69., 0.72),
            Vine => s.grains(0., 0.35, 1980., 58, 0.38),
            _ => {}
        }
        reed(s, 0.008, len, f, f * factor, 0.26);
        s.air(0.0, len + 0.147, 140., 1680., len * 0.84, len * 1.56, 0.52);
        return;
    }
    match g {
        Bite => {
            strike(s, b, 0., f * 0.65, 0.91);
            s.air(0.011, 0.126, 360., 2700., 0.008, 0.042, 0.96);
            s.shell(0.065, 209., 0.17, 0.77)
        }
        Toss => {
            s.shell(0.004, 288., 0.21, 0.65);
            s.grains(0.0, 0.21, 2460., 23, 0.43);
            s.tone(0.01, 0.35, 384., 646., 0.018, 0.09, 0.61);
            s.air(0.0, 0.42, 419., 2280., 0.043, 0.12, 0.73)
        }
        Jump => {
            s.drum(0.0, 117., 0.92);
            strike(s, b, 0.037, f, 0.56);
            s.air(0.012, 0.61, 173., 1690., 0.129, 0.17, 0.91);
            s.tone(0.037, 0.47, 115., 521., 0.027, 0.14, 0.44)
        }
        Ram => {
            s.air(0., 0.36, 193., 1410., 0.025, 0.117, 0.8);
            strike(s, b, 0.02, f, 1.);
            s.drum(0.091, 77., 1.);
            s.grains(0.076, 0.28, 1210., 31, 0.49)
        }
        Rock => {
            s.shell(0.0, 197., 0.334, 0.71);
            s.grains(0.012, 0.19, 1070., 33, 0.51);
            s.air(0.02, 0.39, 101., 877., 0.047, 0.127, 0.7);
            s.bell(0.076, 439., 0.283, 0.13)
        }
        Quake => {
            rumble(s, 0., 59., 1.);
            rumble(s, 0.19, 83., 0.68);
            for i in 0..9 {
                let t = s.rng.range(0.117, 0.76);
                s.grains(t, 0.138, 674., 13, 0.39);
                s.wood(t, f * (1. + 0.16 * i as f32), 0.311, 0.28)
            }
        }
        Brood => {
            strike(s, b, 0.002, f, 0.61);
            for (i, m) in [1., 1.27, 0.83].into_iter().enumerate() {
                let t = 0.107 + i as f32 * 0.101;
                strike(s, Ember, t, 864. * m, 0.47);
                reed(s, t, 0.117, 662. * m, 870. * m, 0.27)
            }
        }
        Vine => {
            s.grains(0., 0.42, 2270., 63, 0.35);
            s.air(0., 0.63, 262., 1840., 0.127, 0.19, 0.89);
            for i in 0..4 {
                s.string(i as f32 * 0.076, 123. + i as f32 * 41., 0.29, 0.41);
            }
            strike(s, Bark, 0.337, 118., 0.55)
        }
        Charge => {
            rumble(s, 0., 88., 0.67);
            s.air(0., 1.42, 479., 2670., 0.031, 0.37, 0.57);
            s.chord(0., &[45, 52, 57, 64, 69, 76, 81], 0.023, 0.89, 0.43);
            s.bell(0.153, hz(81), 1.19, 0.3)
        }
        Tired => {
            strike(s, b, 0.0, f, 0.69);
            reed(s, 0.056, 0.73, f * 1.84, f * 0.69, 0.57);
            s.grains(0.19, 0.49, 881., 47, 0.46);
            s.drum(0.371, 64., 0.79)
        }
        Burst => {
            rumble(s, 0., 125., 0.82);
            s.grains(0.016, 0.34, 2710., 49, 0.46);
            strike(s, Ember, 0.129, f, 0.35)
        }
    }
}
pub fn render(bank: &mut Collection, monsters: &[Creature]) {
    for &Creature(id, f, b, moves) in monsters {
        bank.effect(&format!("{id}_call"), 1., 0.67, |s| call(s, b, f));
        bank.effect(&format!("{id}_hit"), 0.41, 0.77, |s| {
            strike(s, b, 0., f, 0.97);
            reed(s, 0.023, 0.146, f * 0.93, f * 0.60, 0.24);
        });
        bank.effect(&format!("{id}_down"), 1.27, 0.81, |s| {
            strike(s, b, 0., f, 0.74);
            reed(s, 0.031, 0.37, f * 1.15, f * 0.47, 0.53);
            strike(s, b, 0.338, f * 0.74, 0.56);
            strike(s, b, 0.531, f * 0.68, 0.29);
            s.grains(0.411, 0.44, 910., 31, 0.24)
        });
        for &(name, g) in moves {
            for (stage, prep) in [("prep", true), ("cast", false)] {
                bank.effect(
                    &format!("{id}_{name}_{stage}"),
                    if prep { 1.44 } else { 1.51 },
                    if prep { 0.59 } else { 0.81 },
                    |s| gesture(s, b, f, g, prep),
                );
            }
        }
    }
}
