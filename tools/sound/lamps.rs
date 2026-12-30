//! Read the pan, play the shells by ear and find the warm pool of light.
//! The three targets ring separately from their unpitched contact sound.
use crate::{Collection, synth::*};

pub(super) fn render(c: &mut Collection) {
    for (i, key) in [63, 67, 72].into_iter().enumerate() {
        c.effect(&format!("shell_{}", i + 1), 0.94, 0.55, |s| {
            let f = hz(key);
            s.tone(0., 0.87, f, f, 0.003, 0.208, 0.84);
            s.tone(0., 0.71, 2.008 * f, 2.008 * f, 0.003, 0.142, 0.29);
            s.tone(0., 0.36, 3.22 * f, 3.22 * f, 0.001, 0.092, 0.16);
            s.air(0., 0.087, 610., 3500., 0.001, 0.021, 0.16);
        });
    }
    c.effect("shell_error", 0.46, 0.39, |s| {
        s.wood(0., 186., 0.26, 0.81);
        s.wood(0.093, 165., 0.29, 0.73);
        s.grains(0., 0.245, 850., 7, 0.32);
    });
    c.effect("shell_phrase", 1.27, 0.48, |s| {
        s.string(0., hz(51), 1.1, 0.66);
        for (i, key) in [63, 67, 72, 79].into_iter().enumerate() {
            s.bell(i as f32 * 0.078, hz(key), 0.87, 0.57);
        }
        s.air(0., 0.9, 170., 1410., 0.12, 0.21, 0.26);
    });
    c.effect("ballast_drop", 0.65, 0.54, |s| {
        s.wood(0., 177., 0.28, 0.64);
        s.tone(0.012, 0.51, 149., 103., 0.004, 0.138, 0.72);
        for (i, l) in [0.47, 0.33, 0.21].into_iter().enumerate() {
            s.bell(i as f32 * 0.064, hz(63), 0.31, l);
        }
    });
    c.effect("ballast_even", 1.27, 0.53, |s| {
        for t in [0., 0.118] {
            s.wood(t, hz(58), 0.39, 0.62);
        }
        s.chord(0.176, &[58, 63, 67, 70], 0.023, 0.76, 0.76);
        s.air(0.12, 0.72, 390., 1180., 0.034, 0.21, 0.42);
    });
    c.effect("lamp_lit", 1.13, 0.52, |s| {
        s.air(0., 0.63, 220., 920., 0.057, 0.144, 0.65);
        for (i, key) in [58, 63, 70].into_iter().enumerate() {
            s.string(i as f32 * 0.102, hz(key), 0.56, 0.42);
        }
        s.bell(0.22, hz(75), 0.78, 0.36);
    });
    c.effect("lamp_out", 0.72, 0.42, |s| {
        s.air(0., 0.46, 450., 1490., 0.033, 0.102, 0.47);
        s.tone(0., 0.56, hz(70), hz(58), 0.035, 0.153, 0.42);
    });
    c.effect("lamplight", 0.84, 0.34, |s| {
        s.string(0., hz(70), 0.63, 0.56);
        s.bell(0.086, hz(75), 0.66, 0.33);
    });
}
