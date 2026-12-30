//! The four suits on the felt table. Each material has its own rhythm.
use crate::{
    Collection,
    synth::Sound,
    timbres::{drop, paper, rasp, wash},
};

// A short ring from the edge, then the dull socket and dirt on the blade.
fn shovel(s: &mut Sound, at: f32, f: f32, g: f32) {
    s.tone(at, 0.17, 3.15 * f, 3.03 * f, 0.001, 0.033, g * 0.43);
    s.tone(at, 0.09, 5.71 * f, 5.65 * f, 0.002, 0.017, g * 0.22);
    s.shell(at + 0.004, f, 0.14, g * 0.75);
    s.grains(at + 0.011, 0.07, f * 4.6, 14, g * 0.37);
}

fn spade(c: &mut Collection) {
    c.effect("suit_spade_call", 0.49, 0.35, |s| {
        shovel(s, 0., 185., 0.61);
        rasp(s, 0.024, 0.17, 95., 151., 0.64);
        rasp(s, 0.2, 0.132, 146., 92., 0.73);
        s.wood(0.204, 147., 0.14, 0.54);
    });
    c.effect("suit_spade_hit", 0.23, 0.43, |s| {
        shovel(s, 0., 212., 0.85);
        s.tone(0.007, 0.13, 183., 80., 0.002, 0.03, 0.58);
    });
    c.effect("suit_spade_down", 0.65, 0.51, |s| {
        shovel(s, 0., 167., 0.63);
        rasp(s, 0.019, 0.21, 142., 62., 0.55);
        s.shell(0.194, 99., 0.3, 0.91);
        s.grains(0.208, 0.28, 739., 31, 0.42);
        shovel(s, 0.324, 136., 0.28);
    });
    c.effect("suit_spade_spade_thrust_prep", 0.43, 0.31, |s| {
        s.wood(0., 161., 0.147, 0.59);
        wash(s, 0.005, 0.28, 390., 2510., 1.7);
        s.tone(0.05, 0.243, 315., 509., 0.106, 0.11, 0.43);
        shovel(s, 0.18, 198., 0.42);
    });
    c.effect("suit_spade_spade_thrust_cast", 0.41, 0.53, |s| {
        s.air(0., 0.14, 330., 2910., 0.008, 0.039, 1.57);
        s.tone(0., 0.146, 542., 117., 0.003, 0.039, 0.51);
        shovel(s, 0.018, 159., 0.97);
        s.shell(0.028, 91., 0.26, 0.64);
    });
    c.effect("suit_spade_spade_burrow_prep", 0.47, 0.32, |s| {
        shovel(s, 0., 184., 0.45);
        shovel(s, 0.102, 148., 0.56);
        rasp(s, 0.122, 0.191, 129., 81., 0.46);
        s.grains(0.137, 0.19, 645., 19, 0.32);
    });
    c.effect("suit_spade_spade_burrow_cast", 0.69, 0.48, |s| {
        shovel(s, 0., 137., 0.63);
        // The scrape sinks into the ground. Keep the last rumble muffled.
        for (t, f, g) in [(0., 147., 1.), (0.11, 104., 0.81), (0.264, 76., 0.63)] {
            s.shell(t, f, 0.262, g * 0.63);
            s.air(t, 0.284, 50., f * 6., 0.021, 0.073, g * 1.7);
            s.grains(t, 0.183, f * 5., 19, g * 0.41);
        }
    });
    c.effect("suit_spade_spade_fill_prep", 0.46, 0.3, |s| {
        wash(s, 0., 0.31, 170., 1870., 1.55);
        s.grains(0.039, 0.211, 789., 34, 0.38);
        shovel(s, 0.168, 181., 0.39);
    });
    c.effect("suit_spade_spade_fill_cast", 0.67, 0.47, |s| {
        shovel(s, 0., 191., 0.51);
        wash(s, 0., 0.2, 347., 2080., 1.81);
        s.grains(0.072, 0.388, 963., 61, 0.35);
        for (t, f, g) in [(0.118, 126., 0.49), (0.205, 137., 0.38), (0.304, 93., 0.81)] {
            s.shell(t, f, 0.225, g);
            s.air(t, 0.18, 103., 940., 0.003, 0.042, g * 1.24);
        }
    });
}

// A round first beat followed by the smaller, higher valve closing.
fn pulse(s: &mut Sound, at: f32, f: f32, gap: f32, g: f32) {
    for (t, pitch, gain) in [(at, f, g), (at + gap, f * 1.33, g * 0.74)] {
        s.tone(t, 0.148, pitch * 1.69, pitch, 0.004, 0.036, gain);
        s.tone(t, 0.118, pitch * 3.1, pitch * 2., 0.002, 0.024, gain * 0.37);
        s.air(t, 0.092, 106., 1560., 0.004, 0.022, gain * 0.72);
    }
}

fn heart(c: &mut Collection) {
    c.effect("suit_heart_call", 0.53, 0.32, |s| {
        pulse(s, 0., 147., 0.116, 0.74);
        rasp(s, 0.015, 0.094, 225., 192., 0.35);
        rasp(s, 0.129, 0.206, 201., 308., 0.43);
        drop(s, 0.263, 438., 0.37);
    });
    c.effect("suit_heart_hit", 0.236, 0.4, |s| {
        pulse(s, 0., 119., 0.047, 0.73);
        drop(s, 0.015, 383., 0.54);
    });
    c.effect("suit_heart_down", 0.69, 0.46, |s| {
        pulse(s, 0., 146., 0.089, 0.72);
        rasp(s, 0.047, 0.275, 225., 108., 0.48);
        pulse(s, 0.317, 94., 0.147, 0.42);
        s.air(0.256, 0.31, 210., 1610., 0.037, 0.084, 0.73);
    });
    c.effect("suit_heart_heart_mend_prep", 0.46, 0.28, |s| {
        pulse(s, 0., 131., 0.097, 0.72);
        wash(s, 0., 0.294, 231., 1740., 1.19);
        s.string(0.109, 294., 0.239, 0.31);
        s.string(0.194, 370., 0.191, 0.33);
    });
    c.effect("suit_heart_heart_mend_cast", 0.72, 0.4, |s| {
        pulse(s, 0., 165., 0.088, 0.66);
        for (t, f) in [(0., 330.), (0.088, 440.), (0.179, 554.), (0.228, 660.)] {
            s.string(t, f, 0.315, 0.32);
            s.bell(t + 0.012, f, 0.398, 0.22);
        }
        drop(s, 0.228, 592., 0.35);
    });
    c.effect("suit_heart_heart_toss_prep", 0.41, 0.3, |s| {
        pulse(s, 0., 136., 0.063, 0.68);
        s.tone(0.072, 0.223, 152., 451., 0.076, 0.114, 0.38);
        s.air(0.074, 0.223, 235., 1460., 0.081, 0.099, 1.06);
    });
    c.effect("suit_heart_heart_toss_cast", 0.45, 0.45, |s| {
        drop(s, 0., 445., 0.83);
        s.tone(0.009, 0.232, 271., 121., 0.005, 0.06, 0.59);
        wash(s, 0., 0.278, 225., 1860., 1.77);
        drop(s, 0.113, 334., 0.34);
    });
}

// Striking the second face a few milliseconds later splits the resonance.
// Keep the high partials brief so repeated glances do not build up a whine.
fn facet(s: &mut Sound, t: f32, f: f32, len: f32, g: f32) {
    s.tone(t, len, f, f, 0.002, len * 0.23, g);
    s.tone(
        t + 0.008,
        len,
        f * 1.51,
        f * 1.506,
        0.002,
        len * 0.19,
        g * 0.52,
    );
    s.tone(t, 0.087, f * 2.73, f * 2.71, 0.001, 0.016, g * 0.19);
    s.air(t, 0.065, 797., 4040., 0.002, 0.012, g * 0.64);
}

fn diamond(c: &mut Collection) {
    c.effect("suit_diamond_call", 0.53, 0.29, |s| {
        facet(s, 0., 494., 0.204, 0.59);
        facet(s, 0.061, 740., 0.185, 0.42);
        facet(s, 0.173, 554., 0.264, 0.51);
        wash(s, 0.06, 0.236, 463., 2180., 0.68);
    });
    c.effect("suit_diamond_hit", 0.228, 0.37, |s| {
        s.shell(0., 267., 0.14, 0.66);
        facet(s, 0.002, 622., 0.156, 0.65);
    });
    c.effect("suit_diamond_down", 0.633, 0.44, |s| {
        s.shell(0., 192., 0.178, 0.58);
        s.grains(0.015, 0.277, 1882., 25, 0.29);
        for (t, f, g) in [
            (0., 698., 0.52),
            (0.053, 523., 0.48),
            (0.13, 349., 0.42),
            (0.228, 262., 0.32),
            (0.312, 392., 0.2),
        ] {
            facet(s, t, f, 0.23, g);
        }
    });
    c.effect("suit_diamond_diamond_dash_prep", 0.445, 0.28, |s| {
        wash(s, 0., 0.247, 321., 2130., 1.6);
        for (t, f) in [(0., 370.), (0.105, 494.), (0.184, 554.), (0.232, 740.)] {
            facet(s, t, f, 0.128, 0.42);
        }
    });
    c.effect("suit_diamond_diamond_dash_cast", 0.46, 0.47, |s| {
        facet(s, 0., 663., 0.212, 0.51);
        s.air(0., 0.226, 207., 2830., 0.012, 0.057, 1.62);
        s.tone(0.011, 0.198, 508., 124., 0.01, 0.075, 0.5);
        s.shell(0.134, 173., 0.235, 0.56);
        facet(s, 0.139, 415., 0.213, 0.42);
    });
    c.effect("suit_diamond_diamond_glint_prep", 0.399, 0.26, |s| {
        facet(s, 0., 466., 0.277, 0.41);
        facet(s, 0.024, 932., 0.22, 0.23);
        s.air(0.011, 0.259, 825., 3210., 0.119, 0.089, 0.78);
    });
    c.effect("suit_diamond_diamond_glint_cast", 0.424, 0.42, |s| {
        // Contact, then a rising reflection as the shot leaves the face.
        s.shell(0., 244., 0.173, 0.69);
        facet(s, 0., 587., 0.273, 0.67);
        s.tone(0.012, 0.142, 395., 943., 0.008, 0.051, 0.42);
        facet(s, 0.061, 880., 0.257, 0.33);
        wash(s, 0.029, 0.192, 520., 2610., 1.05);
    });
}

// Each head is a small wooden pod with a thin rustling rim.
fn pod(s: &mut Sound, at: f32, f: f32, g: f32) {
    s.wood(at, f, 0.141, g);
    s.shell(at + 0.003, f * 0.56, 0.117, g * 0.47);
    s.air(at + 0.012, 0.12, 1250., 3560., 0.009, 0.024, g * 0.61);
}

fn club(c: &mut Collection) {
    c.effect("suit_club_call", 0.486, 0.36, |s| {
        for (at, f) in [(0., 330.), (0.089, 392.), (0.196, 262.)] {
            pod(s, at, f, 0.71);
            rasp(s, at + 0.003, 0.095, f * 0.53, f * 0.44, 0.3);
        }
    });
    c.effect("suit_club_hit", 0.238, 0.43, |s| {
        pod(s, 0., 279., 0.77);
        pod(s, 0.014, 346., 0.48);
        pod(s, 0.037, 219., 0.46);
    });
    c.effect("suit_club_down", 0.629, 0.48, |s| {
        s.shell(0., 135., 0.191, 0.74);
        s.grains(0., 0.108, 1100., 17, 0.38);
        // Answer the broken stem with the three free leaves.
        for (at, f) in [(0.051, 392.), (0.149, 494.), (0.274, 587.)] {
            paper(s, at, 0.44);
            pod(s, at + 0.02, f, 0.49);
            s.string(at + 0.024, f, 0.198, 0.21);
        }
    });
    c.effect("suit_club_club_swing_prep", 0.427, 0.31, |s| {
        wash(s, 0., 0.288, 295., 1850., 1.36);
        pod(s, 0., 247., 0.44);
        pod(s, 0.078, 294., 0.52);
        pod(s, 0.137, 370., 0.58);
    });
    // One release per swing. The three attacks are seven frames apart at 60 Hz.
    c.effect("suit_club_club_swing_cast", 0.571, 0.53, |s| {
        for (at, f, g) in [
            (0., 247., 0.81),
            (7. / 60., 294., 0.72),
            (14. / 60., 196., 1.),
        ] {
            pod(s, at, f, g);
            s.tone(at, 0.177, f, f * 0.41, 0.003, 0.042, g * 0.67);
            s.air(at, 0.12, 150., 2200., 0.002, 0.027, g * 1.03);
        }
        s.grains(0.254, 0.166, 848., 21, 0.24);
    });
}

fn leaf(c: &mut Collection) {
    c.effect("club_leaf_call", 0.342, 0.27, |s| {
        paper(s, 0., 0.4);
        pod(s, 0.021, 523., 0.55);
        s.string(0.051, 587., 0.183, 0.23);
    });
    c.effect("club_leaf_hit", 0.198, 0.33, |s| {
        pod(s, 0., 461., 0.64);
        paper(s, 0.006, 0.54);
    });
    c.effect("club_leaf_down", 0.507, 0.36, |s| {
        pod(s, 0., 494., 0.56);
        paper(s, 0., 0.61);
        paper(s, 0.095, 0.47);
        s.string(0.112, 294., 0.162, 0.27);
        pod(s, 0.201, 220., 0.36);
    });
    c.effect("club_leaf_leaf_spin_prep", 0.393, 0.25, |s| {
        paper(s, 0., 0.6);
        pod(s, 0.022, 415., 0.46);
        paper(s, 0.117, 0.78);
        s.string(0.132, 523., 0.135, 0.27);
    });
    c.effect("club_leaf_leaf_spin_cast", 0.478, 0.39, |s| {
        for (at, f, g) in [(0., 720., 0.76), (0.079, 591., 0.92), (0.137, 482., 1.)] {
            wash(s, at, 0.103, f, f * 4.7, g * 1.83);
            s.tone(at, 0.104, f, f * 0.58, 0.013, 0.027, g * 0.24);
        }
        pod(s, 0.181, 349., 0.61);
        paper(s, 0.187, 0.43);
    });
}

pub(super) fn render(c: &mut Collection) {
    spade(c);
    heart(c);
    diamond(c);
    club(c);
    leaf(c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{SR, peak, samples};

    #[test]
    fn suit_event_names_and_lengths() {
        let mut c = Collection::default();
        render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 33);
        let check = |key: &str, min, max| {
            let (channels, pcm) = &c.0[key];
            assert_eq!(*channels, 1, "{key}");
            assert!(
                (samples(min)..=samples(max)).contains(&pcm.len()),
                "{key}: {} samples",
                pcm.len()
            );
        };
        for (kind, moves) in [
            (
                "suit_spade",
                &["spade_thrust", "spade_burrow", "spade_fill"][..],
            ),
            ("suit_heart", &["heart_mend", "heart_toss"][..]),
            ("suit_diamond", &["diamond_dash", "diamond_glint"][..]),
            ("suit_club", &["club_swing"][..]),
            ("club_leaf", &["leaf_spin"][..]),
        ] {
            check(&format!("{kind}_call"), 0.24, 0.54);
            check(&format!("{kind}_hit"), 0.13, 0.24);
            check(&format!("{kind}_down"), 0.35, 0.71);
            for action in moves {
                let stem = format!("{kind}_{action}");
                check(&format!("{stem}_prep"), 0.23, 0.48);
                check(&format!("{stem}_cast"), 0.25, 0.73);
            }
        }
    }

    #[test]
    fn swing_has_three_separate_contacts() {
        let mut c = Collection::default();
        club(&mut c);
        let swing = &c.0["suit_club_club_swing_cast"].1;
        for frame in [0, 7, 14] {
            let start = frame * SR / 60;
            let contact = peak(&swing[start..start + SR / 30]);
            let tail = peak(&swing[start + SR / 12..start + SR / 10]);
            assert!(contact > 0.1 && contact > 1.5 * tail, "{frame}");
        }
    }
}
