//! Nine inhabitants. Keep the disguise intact until the false flag bites.
use crate::{Collection, bestiary::reed, common::rumble, synth::*, timbres::*};

struct Part(&'static str, f32, &'static [&'static str]);
const CAST: &[Part] = &[
    Part("thorn_wall", 109., &["advance"]),
    Part("fruit_down", 267., &["drop"]),
    Part("fruit_up", 392., &["rise"]),
    Part("spike", 585., &["pierce"]),
    Part("flag", 440., &["save_point"]),
    Part("flag_false", 232., &["snap"]),
    Part("door", 324., &["run_away"]),
    Part("crown", 144., &["fruit_up", "fruit_down"]),
    Part("roller", 79., &["struggle", "roll"]),
];
fn leaves(s: &mut Sound, t: f32, g: f32) {
    wash(s, t, 0.252, 1370., 5290., g * 0.82);
    s.grains(t + 0.03, 0.22, 1760., 43, 0.27 * g);
    s.grains(t + 0.071, 0.16, 2920., 26, 0.19 * g)
}
fn rag(s: &mut Sound) {
    // Identical flutter and seed for both flags.
    s.rng = Dice(2819);
    for (t, v) in [(0., 0.84), (0.133, 0.64), (0.211, 0.49)] {
        s.air(t, 0.173, 165., 2014., 0.016, 0.059, v);
        s.grains(t, 0.109, 739., 14, 0.28 * v)
    }
}
fn squash(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.tone(t, 0.243, 2.31 * f, 0.81 * f, 0.003, 0.052, 0.88 * g);
    s.air(t, 0.163, 192., 2650., 0.001, 0.037, 0.93 * g);
    for (i, k) in [1.43, 2.5, 4.22, 1.87, 3.33, 2.4].into_iter().enumerate() {
        let a = t + [0.008, 0.027, 0.042, 0.066, 0.097, 0.118][i];
        drop(s, a, f * k, g * (0.73 - 0.076 * i as f32))
    }
    s.grains(t + 0.039, 0.124, 1131., 17, 0.18 * g);
}
fn gate(s: &mut Sound, t: f32, g: f32) {
    s.wood(t, 246., 0.212, g);
    s.wood(t + 0.039, 373., 0.123, 0.62 * g);
    s.air(t, 0.118, 307., 1781., 0.006, 0.038, 0.69 * g);
}
fn pin(s: &mut Sound, t: f32, g: f32) {
    s.air(t, 0.108, 934., 5148., 0.005, 0.037, 0.83 * g);
    s.shell(t + 0.008, 841., 0.174, 0.61 * g);
    s.tone(t + 0.009, 0.171, 1753., 1424., 0.002, 0.029, 0.39 * g)
}
fn roll(s: &mut Sound, t: f32, d: f32, g: f32) {
    wash(s, t, d, 37., 512., g * 1.4);
    for j in 0..9 {
        let x = j as f32 / 9.;
        let at = t + d * (1.27 * x - 0.29 * x * x);
        s.wood(
            at,
            119. + 8. * (j % 3) as f32,
            0.161,
            g * (0.43 + 0.16 * (j % 3) as f32),
        );
        s.grains(at, 0.068, 545., 9, 0.21 * g)
    }
}
fn voice(c: &mut Collection, id: &str, f: f32) {
    c.effect(&format!("{id}_call"), 1.28, 0.44, |s| match id {
        "flag" | "flag_false" => rag(s),
        "thorn_wall" => {
            leaves(s, 0., 0.86);
            rasp(s, 0.077, 0.38, 129., 77., 0.85);
            s.wood(0.324, 155., 0.211, 0.51)
        }
        "door" => {
            gate(s, 0., 0.48);
            reed(s, 0.078, 0.193, f, 1.49 * f, 0.78);
            reed(s, 0.285, 0.133, 1.46 * f, 1.24 * f, 0.66)
        }
        "spike" => {
            pin(s, 0., 0.51);
            reed(s, 0.069, 0.138, f, f * 1.46, 0.67)
        }
        "crown" => {
            leaves(s, 0., 0.91);
            for (t, p) in [(0.086, 1.), (0.229, 1.25), (0.417, 1.5)] {
                rasp(s, t, 0.163, f * p * 1.14, f * p, 0.78)
            }
        }
        "roller" => {
            s.wood(0., 141., 0.26, 0.63);
            rasp(s, 0.071, 0.284, 79., 126., 0.82);
            rasp(s, 0.407, 0.173, 116., 78., 0.63)
        }
        _ => {
            squash(s, 0., f * 0.72, 0.49);
            reed(s, 0.061, 0.14, 1.1 * f, 1.38 * f, 0.55);
            reed(s, 0.224, 0.1, 1.4 * f, f, 0.58)
        }
    });
    c.effect(&format!("{id}_hit"), 0.51, 0.58, |s| {
        match id {
            "flag" | "flag_false" => rag(s),
            "thorn_wall" | "crown" => {
                s.wood(0., f * 1.52, 0.217, 0.88);
                leaves(s, 0.012, 0.82)
            }
            "roller" => s.shell(0., 173., 0.221, 0.95),
            "door" => gate(s, 0., 0.89),
            "spike" => pin(s, 0., 0.86),
            _ => squash(s, 0., f * 0.68, 0.96),
        }
        rasp(s, 0.048, 0.138, f * 1.6, f * 0.91, 0.47)
    });
    c.effect(&format!("{id}_down"), 1.76, 0.61, |s| match id {
        "roller" => {
            rasp(s, 0., 0.492, 142., 53., 0.93);
            rumble(s, 0.36, 59., 0.81);
            squash(s, 0.445, 121., 0.97);
            squash(s, 0.71, 238., 0.5)
        }
        "crown" | "thorn_wall" => {
            rasp(s, 0., 0.48, f * 1.77, f * 0.71, 0.69);
            crackle(s, 0.139, 0.43, 0.81);
            for (i, p) in [216., 167., 81.].into_iter().enumerate() {
                s.wood(0.137 + 0.2 * i as f32, p, 0.298, 0.76)
            }
            leaves(s, 0.519, 1.07);
            rumble(s, 0.561, 74., 0.5)
        }
        "door" => {
            reed(s, 0., 0.31, 411., 153., 0.75);
            gate(s, 0.156, 0.93);
            gate(s, 0.367, 0.52)
        }
        "flag" | "flag_false" => {
            rag(s);
            reed(s, 0.104, 0.29, f, f * 0.53, 0.61);
            s.wood(0.361, 199., 0.24, 0.73)
        }
        "spike" => {
            pin(s, 0., 0.81);
            pin(s, 0.083, 0.61);
            s.grains(0.099, 0.231, 743., 24, 0.49)
        }
        _ => {
            reed(s, 0., 0.201, f * 1.51, f * 0.76, 0.61);
            squash(s, 0.121, f * 0.54, 1.);
            leaves(s, 0.176, 0.55)
        }
    })
}
fn flight(s: &mut Sound, t: f32, up: bool, g: f32) {
    let (f, to) = if up { (206., 831.) } else { (835., 177.) };
    wash(s, t, 0.38, 440., 2960., 0.92 * g);
    reed(s, t + 0.008, 0.323, f, to, 0.48 * g);
    if up {
        squash(s, t, 181., 0.81 * g)
    } else {
        leaves(s, t, 0.49 * g)
    }
}
fn motion(c: &mut Collection, id: &str, action: &str) {
    let up = action.ends_with("up") || action == "rise";
    c.effect(
        &format!("{id}_{action}_prep"),
        1.15,
        0.42,
        |s| match action {
            "advance" => {
                leaves(s, 0., 0.93);
                s.wood(0.114, 201., 0.177, 0.65);
                s.wood(0.246, 154., 0.23, 0.69)
            }
            "pierce" => {
                s.grains(0., 0.171, 762., 19, 0.39);
                s.air(0.062, 0.14, 500., 3120., 0.049, 0.055, 0.81)
            }
            "save_point" | "snap" => rag(s),
            "run_away" => {
                s.wood(0., 324., 0.117, 0.66);
                reed(s, 0.014, 0.206, 285., 682., 0.72);
                gate(s, 0.207, 0.54)
            }
            "roll" => {
                s.grains(0., 0.187, 916., 29, 0.43);
                s.shell(0.027, 197., 0.179, 0.76);
                rasp(s, 0.088, 0.159, 121., 193., 0.57)
            }
            "struggle" => {
                s.grains(0., 0.192, 789., 39, 0.45);
                s.grains(0.037, 0.094, 1763., 23, 0.39);
                s.wood(0.062, 318., 0.113, 0.62)
            }
            "rise" | "drop" | "fruit_down" | "fruit_up" => {
                leaves(s, 0., 0.9);
                let notes = if up { [60, 64, 72] } else { [72, 67, 60] };
                for (i, n) in notes.into_iter().enumerate() {
                    if i == 2 && id != "crown" {
                        break;
                    }
                    s.wood(0.02 + 0.087 * i as f32, hz(n), 0.196, 0.52);
                }
                if id == "crown" {
                    rasp(s, 0.22, 0.19, 164., if up { 232. } else { 114. }, 0.57)
                }
            }
            _ => unreachable!(),
        },
    );
    c.effect(
        &format!("{id}_{action}_cast"),
        1.73,
        if id == "roller" {
            0.51
        } else if id == "crown" {
            0.55
        } else {
            0.63
        },
        |s| match action {
            "advance" => {
                for i in 0..3 {
                    let t = 0.172 * i as f32;
                    leaves(s, t, 0.86);
                    s.wood(t + 0.04, 112. + 29. * i as f32, 0.31, 0.68)
                }
                rumble(s, 0.339, 80., 0.69)
            }
            "pierce" => {
                pin(s, 0., 0.88);
                pin(s, 0.024, 0.51);
                flint(s, 0.045, 535., 0.63);
                s.grains(0.008, 0.14, 871., 25, 0.39)
            }
            "save_point" => {
                rag(s);
                s.chord(0.019, &[64, 67, 72, 79], 0.067, 0.65, 0.85)
            }
            "snap" => {
                rasp(s, 0., 0.155, 322., 136., 0.82);
                s.wood(0.075, 334., 0.14, 0.89);
                s.shell(0.085, 487., 0.113, 0.83);
                squash(s, 0.104, 317., 0.73)
            }
            "run_away" => {
                reed(s, 0.016, 0.226, 567., 394., 0.39);
                for (j, t) in [0., 0.125, 0.22, 0.303, 0.379, 0.451, 0.518, 0.571]
                    .into_iter()
                    .enumerate()
                {
                    s.wood(
                        t,
                        if j % 2 == 0 { 247. } else { 382. },
                        0.121,
                        0.91 - 0.047 * j as f32,
                    );
                    s.air(t, 0.079, 383., 2127., 0.003, 0.021, 0.58)
                }
                gate(s, 0.699, 0.61)
            }
            "roll" => {
                s.shell(0., 158., 0.266, 0.77);
                roll(s, 0.024, 0.796, 0.94)
            }
            "struggle" => {
                rasp(s, 0.022, 0.137, 172., 102., 0.53);
                s.wood(0.008, 147., 0.22, 0.91);
                s.grains(0.04, 0.18, 1173., 49, 0.51);
                s.wood(0.15, 214., 0.184, 0.62)
            }
            "drop" | "rise" => flight(s, 0., up, 1.),
            "fruit_up" | "fruit_down" => {
                // One whistle gives direction. Three dry flicks follow it.
                // Keep the wet sound for actual contact with the ground.
                let (f, to) = if up { (263., 781.) } else { (832., 192.) };
                wash(s, 0., 0.238, 417., 2913., 0.78);
                reed(s, 0.006, 0.19, f, to, 0.41);
                for (i, t) in [0.074, 0.153, 0.234].into_iter().enumerate() {
                    let n = if up { i } else { 2 - i };
                    s.air(t, 0.096, 1417., 4691., 0.009, 0.029, 0.74);
                    s.wood(
                        t + 0.004,
                        233. + 108. * n as f32,
                        0.087,
                        0.47 - 0.067 * i as f32,
                    );
                    s.grains(t, 0.072, 2170., 12, 0.28)
                }
            }
            _ => unreachable!(),
        },
    )
}
pub fn render(c: &mut Collection) {
    for &Part(id, f, moves) in CAST {
        voice(c, id, f);
        for action in moves {
            motion(c, id, action)
        }
    }
    c.effect("orchard_life", 0.88, 0.48, |s| {
        for (t, k) in [(0., 67), (0.143, 60), (0.262, 55)] {
            s.string(t, hz(k), 0.38, 0.73);
            s.wood(t, hz(k) * 0.5, 0.168, 0.55)
        }
    });
    c.effect("orchard_revive", 1.12, 0.51, |s| {
        leaves(s, 0., 0.59);
        s.chord(0.031, &[55, 60, 67, 76], 0.073, 0.73, 0.76);
        drop(s, 0.29, 1051., 0.39)
    });
    c.effect("door_reach", 1.16, 0.57, |s| {
        gate(s, 0., 0.58);
        s.chord(0.077, &[60, 65, 69, 72, 77], 0.061, 0.76, 0.67)
    });
    c.effect("fruit_splat", 0.32, 0.59, |s| {
        s.shell(0., 178., 0.132, 0.88);
        s.air(0.012, 0.163, 670., 4929., 0.003, 0.034, 1.06);
        s.grains(0.008, 0.126, 863., 29, 0.34);
        drop(s, 0.046, 781., 0.53);
        drop(s, 0.093, 442., 0.29)
    });
    c.effect("roller_rebound", 0.79, 0.68, |s| {
        // Brick face, a second knock from the wall and a few loose chips.
        // Keep the sliding pitch of a player hit out of this impact.
        s.tone(0.001, 0.24, 121., 109., 0.002, 0.064, 0.86);
        flint(s, 0.002, 358., 0.77);
        s.air(0.001, 0.15, 370., 5900., 0.002, 0.026, 1.04);
        s.tone(0.007, 0.22, 1216., 1216., 0.002, 0.043, 0.37);
        flint(s, 0.066, 683., 0.56);
        s.air(0.065, 0.18, 830., 6145., 0.002, 0.034, 0.56);
        s.grains(0.097, 0.348, 1521., 46, 0.31);
        for (t, pitch, g) in [
            (0.122, 964., 0.31),
            (0.204, 772., 0.18),
            (0.256, 1123., 0.135),
        ] {
            s.shell(t, pitch, 0.12, g)
        }
    });
    c.effect("roller_stuck", 1.25, 0.72, |s| {
        rumble(s, 0.048, 56., 0.85);
        squash(s, 0.021, 104., 0.9);
        s.grains(0.076, 0.47, 644., 71, 0.32);
        s.shell(0.187, 161., 0.17, 0.41)
    });
    c.effect("roller_shell", 0.58, 0.56, |s| {
        s.shell(0.002, 191., 0.264, 0.94);
        flint(s, 0.019, 421., 0.75);
        brass(s, 0.02, 671., 0.43)
    });
    c.effect("roller_soft", 0.59, 0.63, |s| {
        squash(s, 0., 124., 0.99);
        squash(s, 0.094, 182., 0.64);
        s.grains(0.010, 0.113, 1557., 23, 0.36)
    });
    c.effect("roller_climb", 1.24, 0.6, |s| {
        s.wood(0., 142., 0.206, 0.69);
        s.wood(0.117, 197., 0.173, 0.51);
        s.air(0., 0.249, 617., 2911., 0.044, 0.103, 0.76);
        s.grains(0.218, 0.553, 613., 63, 0.34);
        s.wood(0.461, 153., 0.23, 0.58)
    });
    c.effect("orchard_lock", 0.61, 0.44, |s| {
        paper(s, 0., 0.81);
        s.wood(0.092, 328., 0.137, 0.67);
        s.shell(0.137, 213., 0.29, 0.84)
    })
}
