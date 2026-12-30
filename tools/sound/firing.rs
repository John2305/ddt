//! Three signatures for three puzzles: a traveling gold seam, three
//! drops filling a vessel, then a bellows opening into a perfect fifth.
use crate::{Collection, synth::*};

fn cup(s: &mut Sound, at: f32, key: i32, level: f32) {
    let f = hz(key);
    for (k, weight, d) in [
        (1., 0.93, 0.163),
        (1.016, 0.31, 0.187),
        (2.43, 0.19, 0.113),
        (4.11, 0.06, 0.071),
    ] {
        s.tone(at, 0.74, f * k, f * k, 0.001, d, level * weight);
    }
    s.air(at, 0.067, 490., 2900., 0.001, 0.016, level * 0.37);
}
fn flame(s: &mut Sound, at: f32, gain: f32) {
    s.air(at, 0.62, 98., 620., 0.083, 0.117, gain);
    s.air(at + 0.065, 0.41, 1000., 1910., 0.037, 0.065, gain * 0.38);
    s.grains(at + 0.019, 0.48, 1170., 11, gain * 0.32);
}

pub(super) fn render(c: &mut Collection) {
    c.effect("kiln_wick", 0.99, 0.54, |s| {
        flame(s, 0., 0.37);
        s.string(0.007, hz(64), 0.3, 0.64);
        cup(s, 0.079, 71, 0.47);
        cup(s, 0.187, 76, 0.57);
    });
    c.effect("kiln_glaze", 1.15, 0.50, |s| {
        s.air(0., 0.45, 180., 800., 0.031, 0.103, 0.54);
        for (i, key) in [58, 62, 65].into_iter().enumerate() {
            let at = i as f32 * 0.157;
            s.tone(
                at,
                0.183,
                hz(key) * 0.63,
                hz(key) * 1.42,
                0.008,
                0.076,
                0.83,
            );
            cup(s, at + 0.024, key + 12, 0.28 + i as f32 * 0.04);
        }
    });
    c.effect("kiln_spend", 0.42, 0.36, |s| {
        s.tone(0., 0.31, 723., 319., 0.005, 0.053, 0.71);
        s.wood(0.027, hz(60), 0.32, 0.29);
    });
    c.effect("kiln_empty", 0.67, 0.48, |s| {
        s.wood(0., hz(59), 0.37, 0.71);
        s.wood(0.148, hz(52), 0.39, 0.89);
        s.air(0.14, 0.37, 150., 700., 0.004, 0.053, 0.43);
    });
    c.effect("kiln_stoke", 1.17, 0.54, |s| {
        s.drum(0., 83., 0.84);
        flame(s, 0., 0.76);
        s.string(0.051, hz(52), 0.61, 0.53);
        cup(s, 0.158, 64, 0.49);
        cup(s, 0.284, 71, 0.68);
    });
    c.effect("kiln_miss", 0.51, 0.39, |s| {
        s.air(0., 0.32, 740., 2400., 0.006, 0.073, 0.54);
        s.wood(0.01, 280., 0.24, 0.67);
        s.tone(0.053, 0.35, 262., 146., 0.008, 0.099, 0.59);
    });
    c.effect("kiln_brick", 0.44, 0.44, |s| {
        s.grains(0.005, 0.32, 1130., 22, 0.47);
        s.wood(0., 183., 0.29, 0.56);
        s.drum(0.014, 94., 0.33);
    });
}
