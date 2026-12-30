//! Short, centered calls for the rule shown at the start of an encounter.
//! The sounds for later consequences are separate from the opening call.
use crate::{Collection, synth::*};

pub(super) fn render(c: &mut Collection) {
    // A second string takes up the first one's vibration.
    c.effect("rule_tether", 0.82, 0.44, |s| {
        s.string(0., hz(55), 0.43, 0.92);
        s.tone(0.06, 0.2, hz(55), hz(62), 0.042, 0.085, 0.62);
        s.string(0.203, hz(62), 0.54, 0.81);
        s.bell(0.213, hz(74), 0.33, 0.24);
    });
    c.effect("rule_fury", 0.85, 0.45, |s| {
        for (at, f, gain) in [(0., 91., 0.62), (0.18, 104., 0.79), (0.32, 120., 1.)] {
            s.drum(at, f, gain);
            s.air(at, 0.24, 160., 860., 0.013, 0.067, 0.26 * gain);
        }
    });
    c.effect("rule_brood", 0.71, 0.43, |s| {
        s.shell(0., 253., 0.2, 0.85);
        s.grains(0.07, 0.12, 1250., 8, 0.25);
        for (at, f) in [(0.16, 428.), (0.258, 527.), (0.395, 651.)] {
            s.tone(at, 0.224, f * 0.61, f, 0.006, 0.059, 0.78);
        }
    });
    c.effect("rule_rime", 0.83, 0.4, |s| {
        for (at, note) in [(0., 74), (0.247, 79)] {
            s.wood(at, 163., 0.14, 0.55);
            s.grains(at, 0.18, 2150., 17, 0.19);
            s.bell(at + 0.026, hz(note), 0.50, 0.58);
        }
    });
    c.effect("rule_duet", 0.73, 0.43, |s| {
        for (at, note) in [(0., 74), (0.198, 55), (0.399, 74)] {
            let f = hz(note);
            s.wood(at, f, 0.19, 0.55);
            s.tone(at, 0.285, f * 0.97, f, 0.018, 0.11, 0.84);
        }
    });
    c.effect("rule_reprisal", 0.77, 0.43, |s| {
        s.tone(0., 0.213, 485., 132., 0.021, 0.164, 0.83);
        s.shell(0.177, 159., 0.28, 0.7);
        s.tone(0.227, 0.24, 132., 485., 0.012, 0.146, 0.73);
        s.wood(0.448, 483., 0.19, 0.47);
    });
    c.effect("rule_plates", 0.65, 0.44, |s| {
        for (at, f) in [(0., 355.), (0.133, 296.), (0.266, 234.)] {
            s.shell(at, f, 0.315, 0.74);
            s.wood(at, f * 0.61, 0.17, 0.49);
        }
    });
    // The hiss dies before the expected detonation.
    c.effect("rule_fuse", 0.72, 0.39, |s| {
        s.air(0., 0.36, 900., 3510., 0.009, 0.209, 0.59);
        s.grains(0.02, 0.29, 1425., 21, 0.26);
        s.wood(0.407, 174., 0.184, 0.84);
    });
    c.effect("shell_drop", 0.55, 0.46, |s| {
        s.tone(0., 0.126, 560., 180., 0.009, 0.082, 0.65);
        for (at, gain) in [(0.108, 1.), (0.255, 0.49), (0.346, 0.23)] {
            s.shell(at, 178., 0.16, gain);
        }
    });
    c.effect("plates_break", 0.64, 0.49, |s| {
        s.shell(0., 214., 0.23, 0.8);
        s.grains(0.012, 0.27, 1490., 22, 0.36);
        for (at, f) in [(0.065, 509.), (0.133, 691.), (0.221, 412.)] {
            s.bell(at, f, 0.39, 0.41);
        }
    });
    for (key, notes) in [
        ("boss_volley_gain", [64, 71]),
        ("boss_volley_loss", [64, 55]),
    ] {
        c.effect(key, 0.45, 0.37, |s| {
            s.wood(0., hz(notes[0]), 0.132, 0.7);
            s.wood(0.089, hz(notes[1]), 0.226, 0.72);
            s.tone(0.09, 0.29, hz(notes[1]), hz(notes[1]), 0.008, 0.08, 0.5);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_opening_has_a_short_distinct_mono_call() {
        let mut c = Collection::default();
        render(&mut c);
        c.check();
        let mut seen = Vec::new();
        for rule in [
            "tether", "fury", "brood", "rime", "duet", "reprisal", "plates", "fuse",
        ] {
            let (channels, v) = &c.0[&format!("rule_{rule}")];
            assert_eq!(*channels, 1);
            assert!(v.len() < SR);
            assert!(!seen.contains(&v));
            seen.push(v);
        }
        assert_ne!(c.0["boss_volley_gain"], c.0["boss_volley_loss"]);
    }
}
