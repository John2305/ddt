//! Table actions and the small rising figures played by a winning hand.
use crate::{Collection, synth::*, timbres::*};

const SUITS: [&str; 4] = ["spade", "heart", "diamond", "club"];

fn fan(s: &mut Sound, t: f32, spread: f32, n: usize, g: f32) {
    for k in 0..n {
        let x = k as f32 / n as f32;
        let time = t + spread * x.powf(0.74);
        paper(s, time, g * (0.72 + 0.26 * (k % 2) as f32));
        s.wood(time + 0.008, 213. + k as f32 * 16., 0.113, g * 0.37);
    }
}
fn stroke(s: &mut Sound, t: f32, key: i32, g: f32) {
    let f = hz(key);
    s.wood(t, f, 0.182, g);
    s.bell(t + 0.008, f * 2., 0.482, 0.39 * g);
    s.string(t + 0.012, f, 0.379, g * 0.4);
}
fn table(c: &mut Collection) {
    c.effect("cardhouse", 1.28, 0.51, |s| {
        // A sharp first card slips, then a wider stack folds onto the felt.
        paper(s, 0., 0.8);
        s.wood(0.007, 222., 0.163, 0.66);
        s.air(0.022, 0.44, 359., 2840., 0.096, 0.115, 0.87);
        fan(s, 0.103, 0.201, 7, 0.57);
        s.shell(0.317, 87., 0.37, 0.92);
        fan(s, 0.319, 0.469, 12, 0.39);
        s.air(0.32, 0.67, 62., 730., 0.009, 0.195, 0.84);
        s.wood(0.538, 148., 0.21, 0.43);
        paper(s, 0.868, 0.34);
    });
    c.effect("card_deal", 0.42, 0.36, |s| {
        paper(s, 0., 0.85);
        wash(s, 0.01, 0.167, 480., 2596., 1.);
        s.wood(0.133, 254., 0.116, 0.42);
        s.wood(0.146, 372., 0.093, 0.24);
    });
    c.effect("card_pip", 0.387, 0.29, |s| {
        for (t, f, g) in [
            (0., 692., 0.89),
            (0.103, 586., 0.56),
            (0.173, 550., 0.37),
            (0.212, 522., 0.19),
        ] {
            s.wood(t, f, 0.114, g);
            s.tone(t, 0.083, 1.24 * f, f, 0.002, 0.021, 0.48 * g);
        }
    });
    for (name, keep) in [("card_keep", true), ("card_discard", false)] {
        c.effect(name, 0.72, 0.38, |s| {
            paper(s, 0., 0.54);
            paper(s, 0.064, 0.41);
            for (j, key) in if keep { [62, 69] } else { [65, 57] }
                .into_iter()
                .enumerate()
            {
                let t = j as f32 * 0.106;
                if keep {
                    stroke(s, t, key, 0.72)
                } else {
                    s.wood(t, hz(key), 0.23, 0.83);
                    s.string(t + 0.008, hz(key), 0.21, 0.35)
                }
            }
        });
    }
    c.effect("court_flip", 0.58, 0.48, |s| {
        // A stiff card snaps past the edge, then slaps the felt.
        paper(s, 0., 0.89);
        s.wood(0., 267., 0.076, 0.46);
        s.air(0.008, 0.14, 540., 4100., 0.025, 0.043, 1.38);
        s.grains(0.046, 0.065, 2330., 17, 0.24);
        s.air(0.112, 0.171, 122., 1320., 0.002, 0.027, 1.4);
        s.wood(0.114, 143., 0.107, 0.56);
        paper(s, 0.119, 0.64)
    });
    c.effect("boss_rule", 1.58, 0.56, |s| {
        s.drum(0., 78., 0.83);
        fan(s, 0.024, 0.234, 6, 0.51);
        for (t, key) in [(0., 45), (0.139, 52), (0.28, 55), (0.451, 61)] {
            let f = hz(key);
            s.tone(t, 0.663, f * 0.97, f, 0.033, 0.27, 0.45);
            s.tone(t, 0.49, f * 2.01, f * 2., 0.015, 0.18, 0.26);
            brass(s, t + 0.01, f * 2., 0.34);
        }
        s.shell(0.437, 96., 0.4, 0.74);
    });
}
fn hands(c: &mut Collection) {
    for (key, notes, interval) in [
        ("pair", &[62, 69][..], 0.117),
        ("two_pair", &[62, 69, 0, 65, 72][..], 0.088),
        ("three", &[62, 65, 69][..], 0.099),
        ("straight", &[62, 64, 65, 67, 69][..], 0.083),
        ("full", &[62, 69, 0, 65, 69, 74][..], 0.094),
        ("four", &[62, 65, 69, 72][..], 0.122),
        (
            "straight_flush",
            &[62, 64, 65, 67, 69, 71, 72, 76, 77, 81][..],
            0.067,
        ),
    ] {
        c.effect(
            &format!("hand_{key}"),
            1.65,
            if notes.len() > 4 { 0.51 } else { 0.46 },
            |s| {
                fan(s, 0., 0.129, notes.len().min(5), 0.36);
                for (j, &p) in notes.iter().enumerate() {
                    if p == 0 {
                        continue;
                    }
                    let t = j as f32 * interval;
                    stroke(s, t, p, 0.61 + j as f32 * 0.037);
                    if key == "straight" {
                        s.shell(t, hz(p - 24), 0.226, 0.31 + j as f32 * 0.14)
                    }
                    if key == "four" || key == "straight_flush" {
                        let f = hz(p - 12);
                        s.tone(t, 0.24, f * 0.6, f, 0.01, 0.083, 0.44);
                        s.drum(t, f * 0.54, 0.57);
                    }
                }
                if key == "straight_flush" || key == "four" {
                    let t = (notes.len() - 1) as f32 * interval;
                    s.chord(t, &[50, 57, 65, 74], 0.028, 0.72, 0.59);
                    s.air(t, 0.52, 1730., 4890., 0.006, 0.108, 0.75);
                }
            },
        )
    }
    for (id, suit) in SUITS.into_iter().enumerate() {
        c.effect(&format!("hand_flush_{suit}"), 1.32, 0.49, |s| {
            fan(s, 0., 0.239, 5, 0.42);
            for (i, key) in [62, 69, 74].into_iter().enumerate() {
                stroke(s, i as f32 * 0.128, key, 0.64)
            }
            match id {
                0 => {
                    s.shell(0.28, 82., 0.52, 0.76);
                    s.grains(0.282, 0.49, 517., 46, 0.63)
                }
                1 => {
                    drop(s, 0.302, hz(74), 0.73);
                    drop(s, 0.519, hz(81), 0.65)
                }
                2 => {
                    porcelain(s, 0.28, hz(74), 0.61);
                    s.bell(0.386, hz(81), 0.72, 0.51)
                }
                _ => {
                    for (i, f) in [366., 461., 549.].into_iter().enumerate() {
                        s.wood(0.29 + i as f32 * 0.097, f, 0.18, 0.76);
                        flap(s, 0.29 + i as f32 * 0.097, 0.29)
                    }
                }
            }
        });
    }
}
pub(super) fn render(c: &mut Collection) {
    table(c);
    hands(c);
}
