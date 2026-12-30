//! Two masks on one stage. Both halves of the swap work on a mono bus.
use crate::{
    Collection,
    synth::{SR, Sound, hz, unit},
    timbres::{drop, paper, rasp, wash},
};
use std::f32::consts::TAU;

const FRAME: f32 = 1. / 60.;

#[derive(Clone, Copy)]
enum Mask {
    Color,
    Plain,
}

impl Mask {
    fn other(self) -> Self {
        match self {
            Self::Color => Self::Plain,
            Self::Plain => Self::Color,
        }
    }

    // One hat has two bells. Its partner has a hollow wooden clapper.
    fn cap(self, s: &mut Sound, t: f32, f: f32, g: f32) {
        match self {
            Self::Color => {
                s.bell(t, f * 1.5, 0.236, g * 0.77);
                s.bell(t + 0.024, f * 2., 0.179, g * 0.39);
            }
            Self::Plain => {
                s.wood(t, f, 0.157, g * 0.88);
                s.shell(t + 0.022, f * 0.69, 0.104, g * 0.41);
            }
        }
    }
}

// A yielding rubber bulb. Pressure peaks early, then the reed bends flat
// and loses its upper partials as the last air escapes.
fn squeeze(s: &mut Sound, t: f32, len: f32, f: f32, g: f32) {
    let mut phase = 0.;
    s.add(t, len, |u, _| {
        let x = u / len;
        let pressure = (0.5 * TAU * x.sqrt()).sin();
        phase += TAU * f / SR as f32 * (0.88 + 0.31 * pressure - 0.19 * x);
        let reed = phase.sin() + pressure * (0.44 * (2. * phase).sin() + 0.19 * (3. * phase).sin());
        g * reed * unit(u * 280.) * unit((1. - x) * 4.) * (0.66 + 0.34 * pressure)
    });
    s.air(t, len, 520., 2310., 0.005, len * 0.31, g * 0.73);
}

fn voice(c: &mut Collection, id: &str, mask: Mask, f: f32) {
    c.effect(&format!("{id}_call"), 0.97, 0.36, |s| {
        wash(s, 0., 0.33, 172., 1930., 1.53);
        // The two laughs interlock when the pair spawns together.
        let offset = match mask {
            Mask::Color => 0.,
            Mask::Plain => 6. * FRAME,
        };
        for (frame, ratio) in [(0., 1.), (12., 1.25), (21., 0.75)] {
            let t = offset + frame * FRAME;
            mask.cap(s, t, f * ratio, 0.48);
            rasp(s, t + 0.003, 0.096, f * ratio * 0.82, f * ratio * 0.6, 0.46);
        }
        s.shell(34. * FRAME, f * 0.5, 0.18, 0.51);
        mask.cap(s, 43. * FRAME, f, 0.34);
    });
    c.effect(&format!("{id}_hit"), 0.327, 0.43, |s| {
        s.shell(0., f * 0.66, 0.153, 0.63);
        mask.cap(s, 0., f * 1.36, 0.6);
        // A bright splash drains to one low drop as the pigment leaves.
        for (t, pitch, gain) in [(0.008, 2.3, 0.51), (0.053, 1.4, 0.41), (0.13, 0.8, 0.32)] {
            drop(s, t, f * pitch, gain);
        }
    });
    c.effect(&format!("{id}_down"), 1.08, 0.51, |s| {
        squeeze(s, 0., 0.139, f * 1.16, 0.38);
        s.tone(8. * FRAME, 0.114, f, 2. * f, 0.072, 0.15, 0.32);
        // The isolated nose bursts on frame 15 of the defeat animation.
        let burst = 15. * FRAME;
        s.drum(burst, f * 0.32, 0.86);
        drop(s, burst, f * 1.8, 0.68);
        wash(s, burst, 0.41, 370., 2970., 1.88);
        let notes = match mask {
            Mask::Color => [62, 69, 74, 78, 83],
            Mask::Plain => [57, 66, 71, 76, 81],
        };
        s.chord(burst + 0.025, &notes, 0.064, 0.477, 0.34);
        // The deck fans out in a rush, then each card falls separately.
        for i in 0..54 {
            let x = (i as f32 + s.rng.next()) / 54.;
            let at = burst + 0.015 + 0.593 * x * x;
            let edge = s.rng.range(1280., 3480.);
            s.air(at, 0.075, edge * 0.32, edge, 0.002, 0.013, 0.46 - 0.27 * x);
        }
    });
}

fn rule(c: &mut Collection, id: &str, mask: Mask, f: f32) {
    c.effect(&format!("{id}_joker_rule_prep"), 31. * FRAME, 0.31, |s| {
        paper(s, 0., 0.73);
        mask.cap(s, 12. * FRAME, f, 0.39);
        wash(s, 19. * FRAME, 0.186, 650., 3320., 1.98);
        s.wood(25. * FRAME, f * 1.5, 0.084, 0.43);
    });
    c.effect(&format!("{id}_joker_rule_cast"), 0.49, 0.47, |s| {
        // A card slaps flat, followed by a short two-note ruling.
        s.shell(0., f * 0.6, 0.191, 0.74);
        s.air(0., 0.123, 398., 3790., 0.001, 0.017, 1.58);
        mask.cap(s, 0.012, f * 1.25, 0.63);
        mask.cap(s, 0.127, f * 1.5, 0.47);
        paper(s, 0.253, 0.34);
    });
}

fn juggle(c: &mut Collection, id: &str, mask: Mask, f: f32) {
    let balls = [(0., 1.), (8., 1.5), (16., 1.25)];
    c.effect(&format!("{id}_joker_juggle_prep"), 28. * FRAME, 0.29, |s| {
        for (frame, ratio) in balls {
            let t = (4. + frame) * FRAME;
            let pitch = f * ratio;
            s.tone(t, 0.122, pitch * 0.55, pitch * 1.29, 0.004, 0.037, 0.58);
            mask.cap(s, t, pitch, 0.27);
        }
    });
    // One release event covers catches on frames 28, 36 and 44.
    c.effect(&format!("{id}_joker_juggle_cast"), 0.54, 0.48, |s| {
        for (frame, ratio) in balls {
            let t = frame * FRAME;
            let pitch = f * ratio;
            s.tone(t, 0.14, pitch * 1.4, pitch * 0.43, 0.002, 0.031, 0.78);
            s.shell(t, pitch * 0.65, 0.104, 0.44);
            s.air(t, 0.095, 270., 2230., 0.009, 0.028, 1.07);
            mask.cap(s, t + 0.016, pitch, 0.32);
        }
    });
}

fn wild(c: &mut Collection, id: &str, mask: Mask, f: f32) {
    c.effect(&format!("{id}_joker_wild_prep"), 27. * FRAME, 0.32, |s| {
        mask.cap(s, 0., f, 0.54);
        wash(s, 0.027, 0.39, 236., 2140., 1.83);
        for (frame, ratio) in [(9., 1.), (17., 1.25), (22., 1.5)] {
            s.string(frame * FRAME, f * ratio, 0.112, 0.34);
        }
    });
    c.effect(&format!("{id}_joker_wild_cast"), 0.8, 0.48, |s| {
        // A courtly reed and drum fill the gap while the mask is invisible.
        s.drum(0., f * 0.36, 0.72);
        paper(s, 0., 0.86);
        for (t, pitch) in [(0.023, f * 0.67), (0.151, f)] {
            s.tone(t, 0.309, pitch * 0.91, pitch, 0.012, 0.103, 0.48);
            s.tone(t, 0.201, pitch * 1.86, pitch * 2., 0.011, 0.073, 0.27);
        }
        wash(s, 0.354, 0.27, 238., 1750., 1.36);
        mask.cap(s, 40. * FRAME, f, 0.33);
    });
}

fn swap(c: &mut Collection, id: &str, mask: Mask, f: f32, other: f32) {
    // The pitches meet at the edge-on pose, then leave in opposite registers.
    let middle = hz(62);
    let start = f * f / middle;
    let end = other * other / middle;
    c.effect(&format!("{id}_joker_swap_prep"), 24. * FRAME, 0.29, |s| {
        mask.cap(s, 0., f, 0.61);
        wash(s, 0.041, 0.35, 202., 2180., 1.63);
        s.tone(0.073, 0.32, start, middle, 0.091, 0.18, 0.4);
    });
    c.effect(&format!("{id}_joker_swap_cast"), 0.518, 0.43, |s| {
        s.wood(0., middle, 0.072, 0.47);
        s.tone(0., 0.264, middle, end, 0.008, 0.116, 0.35);
        wash(s, 0., 0.192, 360., 2630., 1.61);
        mask.other().cap(s, 8. * FRAME, other * 1.25, 0.45);
        mask.other().cap(s, 16. * FRAME, other, 0.57);
    });
}

fn last(c: &mut Collection, id: &str, mask: Mask, f: f32) {
    c.effect(&format!("{id}_joker_last_prep"), 26. * FRAME, 0.3, |s| {
        // Strip away the overtones until only one pitch is left.
        mask.cap(s, 0., f, 0.58);
        for (ratio, decay) in [(3., 0.043), (2., 0.081), (1., 0.228)] {
            s.tone(0., 0.397, ratio * f, ratio * f * 0.75, 0.014, decay, 0.25);
        }
    });
    c.effect(&format!("{id}_joker_last_cast"), 0.489, 0.38, |s| {
        // Leave the lone nose intact until the final hit.
        squeeze(s, 0., 0.184, f * 1.34, 0.64);
        s.tone(17. * FRAME, 0.15, f * 1.4, f, 0.003, 0.033, 0.27);
    });
}

pub(super) fn render(c: &mut Collection) {
    for (id, mask, f, other) in [
        ("joker_color", Mask::Color, hz(67), hz(57)),
        ("joker_plain", Mask::Plain, hz(57), hz(67)),
    ] {
        voice(c, id, mask, f);
        rule(c, id, mask, f);
        juggle(c, id, mask, f);
        wild(c, id, mask, f);
        swap(c, id, mask, f, other);
        last(c, id, mask, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::peak;

    const TICK: usize = SR / 60;

    #[test]
    fn both_masks_follow_the_release_markers() {
        let mut c = Collection::default();
        render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 26);
        for id in ["joker_color", "joker_plain"] {
            for verb in ["call", "hit", "down"] {
                assert_eq!(c.0[&format!("{id}_{verb}")].0, 1);
            }
            for (action, frame) in [
                ("rule", 31),
                ("juggle", 28),
                ("wild", 27),
                ("swap", 24),
                ("last", 26),
            ] {
                let key = format!("{id}_joker_{action}");
                let prep = &c.0[&format!("{key}_prep")].1;
                let cast = &c.0[&format!("{key}_cast")].1;
                assert!(prep.len() <= frame * TICK, "{key}");
                assert!(peak(&cast[..TICK]) > 0.1, "{key}");
            }
            let balls = &c.0[&format!("{id}_joker_juggle_cast")].1;
            for frame in [0, 8, 16] {
                let t = frame * TICK;
                assert!(peak(&balls[t..t + TICK]) > 0.15, "{id} ball at {frame}");
                assert!(peak(&balls[t + 6 * TICK..t + 7 * TICK]) < 0.15);
            }
            let down = &c.0[&format!("{id}_down")].1;
            assert!(peak(&down[15 * TICK..16 * TICK]) > 0.25, "{id} burst");
        }
    }
}
