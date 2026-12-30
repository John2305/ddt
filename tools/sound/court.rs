//! Each court has a material shared with its soldiers and a voice for each rank.
use crate::{
    Collection,
    synth::{Sound, hz},
    timbres::{drop, paper, rasp, wash},
};

const FRAME: f32 = 1. / 60.;

#[derive(Clone, Copy)]
enum Suit {
    Spade,
    Heart,
    Diamond,
    Club,
}

impl Suit {
    fn name(self) -> &'static str {
        match self {
            Self::Spade => "spade",
            Self::Heart => "heart",
            Self::Diamond => "diamond",
            Self::Club => "club",
        }
    }

    fn root(self) -> f32 {
        hz(match self {
            Self::Spade => 50,
            Self::Heart => 52,
            Self::Diamond => 57,
            Self::Club => 55,
        })
    }

    // The suit is audible even when an attack interrupts the rank's call.
    fn emblem(self, s: &mut Sound, t: f32, pitch: f32, g: f32) {
        let f = self.root() * pitch;
        match self {
            Self::Spade => {
                s.tone(t, 0.22, f * 3.16, f * 3.03, 0.001, 0.046, g * 0.7);
                s.tone(t, 0.13, f * 5.71, f * 5.65, 0.002, 0.023, g * 0.28);
                s.shell(t + 0.006, f, 0.18, g * 0.73);
                s.grains(t, 0.099, f * 5.4, 17, g * 0.41);
            }
            Self::Heart => {
                for (dt, note, gain) in [(0., f, g), (0.069, f * 1.33, g * 0.76)] {
                    s.tone(t + dt, 0.17, note * 1.7, note, 0.003, 0.041, gain);
                    s.wood(t + dt, note * 2., 0.133, gain * 0.39);
                }
                drop(s, t + 0.074, f * 2.2, g * 0.32);
            }
            Self::Diamond => {
                s.bell(t, f * 2., 0.261, g * 0.8);
                s.bell(t + 0.008, f * 3.01, 0.219, g * 0.4);
                s.air(t, 0.08, 871., 3760., 0.001, 0.015, g * 0.59);
            }
            Self::Club => {
                for (dt, ratio, gain) in [(0., 1.5, 1.), (0.041, 2., 0.7), (0.093, 1.25, 0.84)] {
                    s.wood(t + dt, f * ratio, 0.121, g * gain);
                    s.shell(t + dt, f * ratio * 0.55, 0.1, g * gain * 0.36);
                }
                s.air(t, 0.191, 930., 2710., 0.035, 0.05, g * 0.46);
            }
        }
    }
}

// A bugle with a breath before the lip settles and a short, bright attack.
fn bugle(s: &mut Sound, t: f32, f: f32, len: f32, g: f32) {
    s.air(t, len, 261., 1820., 0.004, 0.028, g * 0.62);
    for (h, gain, decay) in [
        (1., 0.83, 0.62),
        (2., 0.58, 0.53),
        (3., 0.33, 0.4),
        (4., 0.11, 0.27),
    ] {
        let pitch = f * h;
        s.tone(t, len, pitch * 0.93, pitch, 0.012, len * decay, g * gain);
    }
}

fn jack(c: &mut Collection, suit: Suit) {
    let id = format!("jack_{}", suit.name());
    let f = suit.root();
    c.effect(&format!("{id}_call"), 0.658, 0.34, |s| {
        suit.emblem(s, 0., 1., 0.65);
        bugle(s, 0.016, f, 0.111, 0.39);
        bugle(s, 0.146, f * 1.5, 0.119, 0.42);
        bugle(s, 0.275, f * 2., 0.24, 0.39);
    });
    c.effect(&format!("{id}_hit"), 0.284, 0.43, |s| {
        s.shell(0., 183., 0.177, 0.62);
        suit.emblem(s, 0.004, 1.19, 0.81);
        bugle(s, 0.019, f * 0.84, 0.109, 0.34);
    });
    c.effect(&format!("{id}_down"), 0.72, 0.5, |s| {
        bugle(s, 0., f * 1.5, 0.127, 0.47);
        bugle(s, 0.124, f, 0.172, 0.41);
        bugle(s, 0.302, f * 0.75, 0.241, 0.34);
        suit.emblem(s, 0.178, 0.83, 0.66);
        s.shell(0.344, 103., 0.274, 0.71);
        paper(s, 0.377, 0.42);
    });
    c.effect(&format!("{id}_jack_guard_prep"), 23. * FRAME, 0.31, |s| {
        bugle(s, 0., f, 0.131, 0.37);
        suit.emblem(s, 0.069, 1., 0.57);
        wash(s, 0.131, 0.222, 202., 1690., 1.58);
        s.wood(17. * FRAME, 206., 0.094, 0.38);
    });
    c.effect(&format!("{id}_jack_guard_cast"), 0.539, 0.52, |s| {
        s.shell(0., 136., 0.287, 0.81);
        suit.emblem(s, 0.004, 1.07, 0.81);
        s.bell(0.007, f * 2., 0.396, 0.26);
        // The rim springs back eight frames after the shield opens.
        s.shell(8. * FRAME, 218., 0.211, 0.38);
    });
    c.effect(&format!("{id}_jack_lunge_prep"), 22. * FRAME, 0.3, |s| {
        s.wood(0., f, 0.132, 0.51);
        suit.emblem(s, 0.05, 0.91, 0.47);
        bugle(s, 0.134, f * 1.5, 0.178, 0.33);
        wash(s, 0.21, 0.152, 465., 2190., 1.6);
    });
    c.effect(&format!("{id}_jack_lunge_cast"), 0.407, 0.54, |s| {
        s.air(0., 0.149, 298., 3290., 0.003, 0.04, 1.28);
        s.tone(0., 0.193, f * 2.1, f * 0.6, 0.002, 0.049, 0.72);
        suit.emblem(s, 0.003, 1.29, 0.68);
        s.wood(4. * FRAME, f * 0.83, 0.183, 0.54);
        s.grains(0.073, 0.166, 983., 13, 0.28);
    });
}

// Drag the thumb across successive ribs. The spacing closes as the fan opens.
fn spread(s: &mut Sound, t: f32, f: f32, g: f32) {
    wash(s, t, 0.218, 770., 3410., g * 1.62);
    for (i, dt) in [0., 0.039, 0.072, 0.099, 0.12, 0.136]
        .into_iter()
        .enumerate()
    {
        let rib = f * (1. + 0.082 * i as f32);
        s.wood(t + dt, rib, 0.062, g * 0.39);
        s.air(t + dt, 0.056, 1240., 3980., 0.002, 0.01, g * 0.79);
    }
    paper(s, t + 0.128, g * 0.54);
}

fn flick(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.tone(t, 0.047, f * 1.85, f, 0.001, 0.009, g);
    s.air(t, 0.051, 618., 3400., 0.001, 0.01, g * 1.31);
    s.wood(t, f, 0.052, g * 0.47);
}

fn queen(c: &mut Collection, suit: Suit) {
    let id = format!("queen_{}", suit.name());
    let f = suit.root();
    c.effect(&format!("{id}_call"), 0.638, 0.33, |s| {
        spread(s, 0., f * 1.5, 0.74);
        suit.emblem(s, 0.143, 1.29, 0.52);
        s.string(0.168, f * 2., 0.224, 0.31);
        s.string(0.247, f * 3., 0.285, 0.26);
    });
    c.effect(&format!("{id}_hit"), 0.28, 0.41, |s| {
        flick(s, 0., f * 1.52, 0.62);
        paper(s, 0.002, 0.52);
        suit.emblem(s, 0.014, 1.26, 0.69);
    });
    c.effect(&format!("{id}_down"), 0.75, 0.48, |s| {
        suit.emblem(s, 0., 1.21, 0.65);
        spread(s, 0.04, f * 1.47, 0.67);
        s.string(0.093, f * 2., 0.23, 0.38);
        s.string(0.19, f * 1.5, 0.25, 0.37);
        s.string(0.323, f, 0.291, 0.28);
        flick(s, 0.345, 215., 0.49);
        paper(s, 0.378, 0.64);
        paper(s, 0.488, 0.35);
    });
    c.effect(&format!("{id}_queen_deal_prep"), 32. * FRAME, 0.29, |s| {
        paper(s, 0., 0.48);
        suit.emblem(s, 0.063, 1., 0.46);
        spread(s, 11. * FRAME, f * 1.67, 0.69);
        s.string(22. * FRAME, f * 2., 0.156, 0.32);
    });
    c.effect(&format!("{id}_queen_deal_cast"), 0.49, 0.44, |s| {
        flick(s, 0., 314., 0.72);
        wash(s, 0., 0.253, 310., 2080., 1.61);
        s.string(0.042, f * 2., 0.216, 0.31);
        suit.emblem(s, 11. * FRAME, 1.34, 0.63);
        paper(s, 0.217, 0.43);
    });
    c.effect(&format!("{id}_queen_fan_prep"), 26. * FRAME, 0.3, |s| {
        spread(s, 0., f * 1.19, 0.68);
        suit.emblem(s, 0.107, 1.11, 0.5);
        wash(s, 0.218, 0.212, 519., 2330., 1.69);
    });
    // One event for the three throws at animation frames 26, 29 and 32.
    c.effect(&format!("{id}_queen_fan_cast"), 0.452, 0.48, |s| {
        for (frame, ratio) in [(0., 1.27), (3., 1.59), (6., 1.93)] {
            flick(s, frame * FRAME, f * ratio, 0.78);
        }
        wash(s, 0.026, 0.22, 417., 2350., 0.82);
        suit.emblem(s, 0.132, 1.24, 0.48);
    });
}

fn king(c: &mut Collection, suit: Suit) {
    let id = format!("king_{}", suit.name());
    let bass = suit.root() * 0.24 + 33.;
    c.effect(&format!("{id}_call"), 0.758, 0.38, |s| {
        s.drum(0., bass, 0.72);
        rasp(s, 0.031, 0.177, 105., 144., 0.48);
        s.drum(0.193, bass * 0.89, 0.59);
        suit.emblem(s, 0.194, 0.92, 0.68);
        rasp(s, 0.238, 0.283, 157., 86., 0.53);
    });
    c.effect(&format!("{id}_hit"), 0.3, 0.48, |s| {
        s.drum(0., bass * 1.35, 0.76);
        suit.emblem(s, 0.009, 0.91, 0.94);
        s.wood(0.032, 147., 0.158, 0.47);
    });
    c.effect(&format!("{id}_down"), 0.879, 0.53, |s| {
        s.drum(0., bass * 1.15, 0.68);
        rasp(s, 0.013, 0.38, 149., 65., 0.57);
        suit.emblem(s, 0.067, 0.81, 0.81);
        s.drum(0.329, bass * 0.82, 0.94);
        paper(s, 0.352, 0.58);
        s.shell(0.457, 184., 0.214, 0.41);
        s.shell(0.567, 158., 0.158, 0.29);
    });
    c.effect(&format!("{id}_king_order_prep"), 33. * FRAME, 0.34, |s| {
        suit.emblem(s, 0., 0.97, 0.67);
        for (frame, g) in [(0., 0.41), (12., 0.52), (22., 0.63)] {
            s.drum(frame * FRAME, bass * 1.21, g);
        }
        wash(s, 0.301, 0.24, 165., 1410., 1.42);
    });
    c.effect(&format!("{id}_king_order_cast"), 0.698, 0.51, |s| {
        s.drum(0., bass, 0.91);
        suit.emblem(s, 0.002, 1.04, 0.79);
        if matches!(suit, Suit::Heart) {
            // The sword snaps back through the crown as both eyes shut.
            s.tone(0., 0.086, 1220., 794., 0.001, 0.022, 0.44);
            s.shell(0.005, 351., 0.13, 0.48);
            s.air(0.038, 0.103, 450., 2150., 0.011, 0.039, 1.09);
        }
        rasp(s, 0.021, 0.148, 122., 169., 0.55);
        // The command expands again at frame 47 after the flash on 33.
        s.drum(14. * FRAME, bass * 1.26, 0.89);
        s.wood(14. * FRAME, 201., 0.201, 0.46);
    });
    c.effect(&format!("{id}_king_strike_prep"), 29. * FRAME, 0.33, |s| {
        s.drum(0., bass * 1.28, 0.57);
        suit.emblem(s, 0.068, 0.83, 0.61);
        rasp(s, 0.146, 0.251, 78., 133., 0.4);
        wash(s, 0.31, 0.168, 137., 1970., 1.74);
    });
    c.effect(&format!("{id}_king_strike_cast"), 0.46, 0.56, |s| {
        s.drum(0., bass * 0.87, 1.);
        s.shell(0.003, 128., 0.251, 0.66);
        suit.emblem(s, 0.009, 0.97, 0.91);
        s.wood(5. * FRAME, 154., 0.194, 0.51);
        s.grains(0.095, 0.198, 831., 26, 0.25);
    });
}

pub(super) fn render(c: &mut Collection) {
    for suit in [Suit::Spade, Suit::Heart, Suit::Diamond, Suit::Club] {
        jack(c, suit);
        queen(c, suit);
        king(c, suit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{SR, peak};

    const SUITS: [&str; 4] = ["spade", "heart", "diamond", "club"];
    const TICK: usize = SR / 60;

    #[test]
    fn twelve_courtiers_release_on_their_animation_markers() {
        let mut c = Collection::default();
        render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 84);
        assert!(c.0.values().all(|(channels, _)| *channels == 1));
        for suit in SUITS {
            for (rank, moves) in [
                ("jack", [("jack_guard", 23), ("jack_lunge", 22)]),
                ("queen", [("queen_deal", 32), ("queen_fan", 26)]),
                ("king", [("king_order", 33), ("king_strike", 29)]),
            ] {
                let id = format!("{rank}_{suit}");
                for verb in ["call", "hit", "down"] {
                    let key = format!("{id}_{verb}");
                    assert!(c.0.contains_key(&key), "{key}");
                }
                for (action, release) in moves {
                    let key = format!("{id}_{action}");
                    let prep = &c.0[&format!("{key}_prep")].1;
                    let cast = &c.0[&format!("{key}_cast")].1;
                    assert!(prep.len() <= release * TICK, "{key}");
                    assert!(peak(&cast[..TICK]) > 0.12, "{key}");
                }
            }
        }
    }

    #[test]
    fn fan_throws_and_second_command() {
        let mut c = Collection::default();
        render(&mut c);
        for suit in SUITS {
            let fan = &c.0[&format!("queen_{suit}_queen_fan_cast")].1;
            let order = &c.0[&format!("king_{suit}_king_order_cast")].1;
            for (clip, frame) in [(fan, 3), (fan, 6), (order, 14)] {
                let start = frame * TICK;
                let attack = peak(&clip[start..start + TICK]);
                let prior = peak(&clip[start - TICK..start]);
                assert!(attack > 0.1 && attack > prior, "{suit} +{frame}");
            }
        }
    }

    #[test]
    fn calls_differ_across_ranks_and_suits() {
        let mut c = Collection::default();
        render(&mut c);
        let calls: Vec<_> =
            c.0.iter()
                .filter(|(k, _)| k.ends_with("_call"))
                .map(|(name, (_, pcm))| (name, &pcm[..SR / 4]))
                .collect();
        assert_eq!(calls.len(), 12);
        for (i, &(a, left)) in calls.iter().enumerate() {
            for &(b, right) in &calls[..i] {
                // Compare the same opening quarter second, ignoring file lengths.
                let mut difference = 0.;
                let mut energy = 0.;
                for (&x, &y) in left.iter().zip(right) {
                    difference += (x - y).powi(2);
                    energy += x.powi(2) + y.powi(2);
                }
                assert!(difference > 0.08 * energy, "{a} and {b}");
            }
        }
    }
}
