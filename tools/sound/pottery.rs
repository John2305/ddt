//! The lamp animals, glaze shop and firing chamber.
use crate::{
    Collection,
    synth::{SR, Sound, unit},
    timbres::{crackle, drop, flap, rasp, wash},
};
use std::f32::consts::TAU;

// A pot flexes in two directions. The heavier handle lowers one mode.
// The air inside dies away well before the lip stops vibrating.
fn vessel(s: &mut Sound, t: f32, f: f32, len: f32, g: f32) {
    s.air(t, 0.079, 320., 3280., 0.0016, 0.014, 1.28 * g);
    for (ratio, amp, decay) in [
        (0.43, 0.62, 0.071),
        (0.976, 0.36, 0.153),
        (1., 0.71, 0.214),
        (2.38, 0.26, 0.103),
        (3.73, 0.09, 0.054),
    ] {
        let p = f * ratio;
        s.tone(t, len, p * 1.009, p, 0.0019, len * decay, amp * g);
    }
}

// Follow the animal's breath through a scooped call. The beak has little
// buzz, the trunk opens up into a much richer, brassy vowel.
fn cry(s: &mut Sound, t: f32, len: f32, [a, b, c]: [f32; 3], buzz: f32, g: f32) {
    let (mut p, mut air) = (0., 0.);
    s.add(t, len, |u, rng| {
        let x = u / len;
        let open = (0.5 * TAU * x).sin();
        let pitch = a + (c - a) * x + (b - (a + c) * 0.5) * open;
        air += 0.19 * (rng.range(-1., 1.) - air);
        p += TAU * pitch / SR as f32 * (1. + 0.018 * (u * 49.).sin() + 0.034 * air);
        let edge = 0.51 * (2. * p).sin() + 0.42 * (3. * p).sin() + 0.16 * (5. * p).sin();
        let voice = 0.73 * p.sin() + buzz * open * edge + 0.27 * air;
        g * unit(8. * x) * unit(4. * (1. - x)) * (0.55 + 0.45 * open) * voice
    });
}

// The lamp's hollow foot amplifies the individual pulses of a croak.
fn croak(s: &mut Sound, t: f32, len: f32, f: f32, g: f32) {
    let mut p = 0.;
    s.add(t, len, |u, _| {
        let x = u / len;
        let throat = (TAU * u * (29. - 6. * x)).sin();
        p += TAU * f / SR as f32 * (1.18 - 0.46 * x + 0.079 * throat);
        let reed = p.sin() + 0.42 * (3. * p).sin() + 0.27 * (4. * p).sin();
        g * reed * (0.61 + 0.39 * throat) * unit(12. * x) * unit(4. * (1. - x))
    });
    s.air(t, len, 209., 1490., 0.012, 0.46 * len, g * 0.83);
}

// Inhale through a widening vent, or blow through a closing one. A second,
// lower band keeps the rush audible underneath the little coal ticks.
fn vent(s: &mut Sound, t: f32, len: f32, inhale: bool, g: f32) {
    let (mut low, mut high, mut body) = (0., 0., 0.);
    s.add(t, len, |u, rng| {
        let x = if inhale { u / len } else { 1. - u / len };
        let pressure = unit(11. * (1. - x)) * x.sqrt();
        let w = rng.range(-1., 1.);
        high += (0.065 + 0.32 * x) * (w - high);
        low += 0.047 * (high - low);
        body += 0.017 * (low - body);
        g * pressure * (0.81 * (high - low) + 2.35 * (low - body))
    });
}

fn brick(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.drum(t, f, 0.84 * g);
    s.shell(t + 0.003, 2.45 * f, 0.208, 0.48 * g);
    s.grains(t + 0.013, 0.147, 793., 21, 0.31 * g);
}

fn cat(c: &mut Collection) {
    c.effect("wick_cat_call", 0.63, 0.34, |s| {
        rasp(s, 0., 0.105, 124., 177., 0.33);
        cry(s, 0.069, 0.354, [301., 502., 253.], 0.68, 0.49);
        vessel(s, 0.324, 689., 0.25, 0.24);
    });
    c.effect("wick_cat_hit", 0.35, 0.48, |s| {
        vessel(s, 0., 671., 0.264, 0.74);
        cry(s, 0.032, 0.151, [437., 554., 311.], 0.73, 0.42);
        s.air(0.085, 0.17, 960., 4060., 0.018, 0.053, 0.88);
    });
    c.effect("wick_cat_down", 0.87, 0.47, |s| {
        cry(s, 0., 0.403, [473., 320., 139.], 0.6, 0.61);
        vessel(s, 0.319, 480., 0.31, 0.68);
        vessel(s, 0.462, 676., 0.23, 0.35);
        s.air(0.391, 0.397, 1020., 3560., 0.019, 0.129, 1.19);
    });
    c.effect("wick_cat_oil_drop_prep", 0.36, 0.31, |s| {
        vessel(s, 0., 682., 0.187, 0.33);
        drop(s, 0.062, 376., 0.52);
        wash(s, 0.075, 0.284, 201., 2063., 1.63);
        drop(s, 0.217, 530., 0.39);
    });
    c.effect("wick_cat_oil_drop_cast", 0.46, 0.48, |s| {
        drop(s, 0., 412., 0.92);
        s.air(0., 0.296, 798., 4550., 0.013, 0.068, 1.39);
        s.grains(0.045, 0.232, 2060., 41, 0.37);
    });
}

fn beak(s: &mut Sound, t: f32, g: f32) {
    s.wood(t, 512., 0.088, 0.79 * g);
    vessel(s, t + 0.032, 904., 0.156, 0.51 * g);
}

fn heron(c: &mut Collection) {
    c.effect("wick_heron_call", 0.86, 0.33, |s| {
        flap(s, 0., 1.27);
        beak(s, 0.091, 0.54);
        rasp(s, 0.154, 0.308, 295., 167., 0.51);
        cry(s, 0.16, 0.297, [434., 529., 353.], 0.39, 0.26);
        beak(s, 0.513, 0.41);
    });
    c.effect("wick_heron_hit", 0.37, 0.45, |s| {
        s.shell(0., 363., 0.117, 0.57);
        beak(s, 0.011, 0.68);
        rasp(s, 0.053, 0.139, 347., 209., 0.41);
    });
    c.effect("wick_heron_down", 1.02, 0.48, |s| {
        flap(s, 0., 1.41);
        rasp(s, 0.006, 0.261, 318., 166., 0.39);
        flap(s, 0.194, 1.16);
        beak(s, 0.373, 0.52);
        vessel(s, 0.508, 467., 0.411, 0.55);
    });
    c.effect("wick_heron_tile_beak_prep", 0.36, 0.31, |s| {
        beak(s, 0., 0.66);
        s.grains(0.073, 0.18, 966., 35, 0.35);
        s.shell(0.21, 331., 0.124, 0.4);
    });
    c.effect("wick_heron_tile_beak_cast", 0.55, 0.5, |s| {
        vessel(s, 0., 398., 0.258, 0.64);
        beak(s, 0.008, 0.47);
        // The tile presents its flat face to the wind on each half turn.
        for (t, g) in [(0., 1.61), (0.083, 1.33), (0.18, 1.07), (0.298, 0.72)] {
            wash(s, t, 0.127, 190., 2450., g);
        }
    });
}

fn toad(c: &mut Collection) {
    c.effect("wick_toad_call", 0.76, 0.36, |s| {
        croak(s, 0., 0.194, 147., 0.53);
        croak(s, 0.237, 0.335, 112., 0.61);
        drop(s, 0.524, 277., 0.34);
    });
    c.effect("wick_toad_hit", 0.36, 0.49, |s| {
        s.drum(0., 116., 0.59);
        vessel(s, 0.006, 419., 0.237, 0.48);
        croak(s, 0.038, 0.124, 192., 0.44);
    });
    c.effect("wick_toad_down", 0.91, 0.5, |s| {
        croak(s, 0., 0.409, 133., 0.57);
        s.drum(0.362, 84., 0.73);
        for (t, f, g) in [(0.37, 457., 0.6), (0.503, 397., 0.36), (0.584, 361., 0.23)] {
            vessel(s, t, f, 0.223, g);
        }
    });
    c.effect("wick_toad_wick_pop_prep", 0.38, 0.32, |s| {
        croak(s, 0., 0.115, 102., 0.48);
        s.tone(0.082, 0.294, 112., 245., 0.24, 0.42, 0.58);
        vent(s, 0.058, 0.308, true, 0.86);
    });
    c.effect("wick_toad_wick_pop_cast", 0.46, 0.51, |s| {
        s.tone(0., 0.19, 484., 126., 0.002, 0.042, 0.91);
        drop(s, 0.004, 713., 0.49);
        crackle(s, 0.014, 0.209, 0.72);
    });
}

// The jar is a refill station. Even the exit cue leaves it intact.
fn jar(c: &mut Collection) {
    c.effect("glaze_jar_call", 0.78, 0.32, |s| {
        vessel(s, 0., 337., 0.501, 0.48);
        wash(s, 0.014, 0.54, 142., 1330., 1.06);
        drop(s, 0.148, 313., 0.36);
        drop(s, 0.387, 488., 0.29);
    });
    c.effect("glaze_jar_hit", 0.46, 0.44, |s| {
        vessel(s, 0., 341., 0.362, 0.77);
        s.air(0.021, 0.262, 330., 1950., 0.026, 0.073, 1.29);
        drop(s, 0.067, 281., 0.69);
        drop(s, 0.127, 417., 0.38);
    });
    c.effect("glaze_jar_down", 0.89, 0.41, |s| {
        wash(s, 0., 0.643, 81., 1220., 1.36);
        for (t, f) in [(0., 393.), (0.098, 328.), (0.232, 221.), (0.45, 140.)] {
            drop(s, t, f, 0.46);
        }
        s.shell(0.532, 168., 0.253, 0.34);
    });
}

fn elephant(c: &mut Collection) {
    c.effect("bisque_elephant_call", 1.13, 0.38, |s| {
        brick(s, 0., 68., 0.47);
        vent(s, 0.014, 0.194, true, 0.91);
        cry(s, 0.163, 0.454, [142., 326., 221.], 1.24, 0.49);
        cry(s, 0.618, 0.213, [252., 263., 117.], 1.09, 0.38);
        vent(s, 0.703, 0.323, false, 0.77);
    });
    c.effect("bisque_elephant_hit", 0.47, 0.52, |s| {
        s.drum(0., 79., 0.68);
        vessel(s, 0.002, 296., 0.401, 0.68);
        cry(s, 0.049, 0.194, [186., 239., 149.], 1.08, 0.36);
    });
    c.effect("bisque_elephant_down", 1.32, 0.55, |s| {
        cry(s, 0., 0.548, [284., 227., 94.], 1.17, 0.56);
        vent(s, 0.351, 0.652, false, 1.1);
        brick(s, 0.463, 81., 0.55);
        brick(s, 0.65, 54., 0.94);
        vessel(s, 0.667, 267., 0.559, 0.52);
        s.grains(0.731, 0.418, 601., 48, 0.3);
    });
    c.effect("bisque_elephant_clay_ball_prep", 0.4, 0.33, |s| {
        drop(s, 0., 173., 0.63);
        vent(s, 0.023, 0.343, true, 1.04);
        cry(s, 0.078, 0.247, [99., 183., 198.], 0.86, 0.27);
    });
    c.effect("bisque_elephant_clay_ball_cast", 0.58, 0.53, |s| {
        s.tone(0., 0.241, 283., 84., 0.002, 0.062, 0.77);
        vent(s, 0., 0.35, false, 1.29);
        for (t, f, g) in [
            (0.011, 244., 0.53),
            (0.029, 353., 0.44),
            (0.073, 207., 0.35),
        ] {
            drop(s, t, f, g);
        }
        cry(s, 0.028, 0.26, [205., 246., 119.], 1.13, 0.29);
    });
    c.effect("bisque_elephant_potter_stamp_prep", 0.42, 0.34, |s| {
        s.shell(0., 172., 0.176, 0.43);
        s.grains(0.013, 0.219, 612., 36, 0.37);
        rasp(s, 0.087, 0.259, 71., 126., 0.49);
        vessel(s, 0.234, 302., 0.182, 0.34);
    });
    c.effect("bisque_elephant_potter_stamp_cast", 0.91, 0.59, |s| {
        brick(s, 0., 58., 1.);
        s.air(0., 0.598, 43., 392., 0.004, 0.141, 1.48);
        // A single footfall travels down a row of loose bricks.
        for (i, f) in [208., 183., 216., 154., 179., 136.].into_iter().enumerate() {
            let t = 0.046 + i as f32 * 0.057;
            s.shell(t, f, 0.198, 0.51 - i as f32 * 0.048);
            s.grains(t, 0.118, f * 4., 14, 0.23);
        }
    });
}

fn finch(c: &mut Collection) {
    c.effect("spoon_finch_call", 0.61, 0.29, |s| {
        for (t, p) in [(0., 1.), (0.102, 1.19), (0.236, 0.93)] {
            wash(s, t, 0.145, 480., 3170., 1.14);
            cry(s, t, 0.092, [781. * p, 1042. * p, 906. * p], 0.16, 0.34);
        }
        vessel(s, 0.304, 1016., 0.228, 0.21);
    });
    c.effect("spoon_finch_hit", 0.28, 0.41, |s| {
        s.wood(0., 483., 0.118, 0.54);
        vessel(s, 0.003, 1016., 0.174, 0.34);
        cry(s, 0.027, 0.096, [1123., 918., 610.], 0.24, 0.33);
    });
    c.effect("spoon_finch_down", 0.77, 0.43, |s| {
        cry(s, 0., 0.216, [1056., 672., 398.], 0.21, 0.39);
        for (t, f, g) in [
            (0.177, 823., 0.44),
            (0.339, 919., 0.29),
            (0.426, 975., 0.21),
        ] {
            wash(s, t, 0.142, 429., 2190., 2.5 * g);
            vessel(s, t, f, 0.194, g);
        }
    });
    c.effect("spoon_finch_tea_seed_prep", 0.31, 0.29, |s| {
        // The seed rolls down the bowl as the handle bends back.
        for (t, f) in [(0., 701.), (0.064, 581.), (0.112, 508.), (0.147, 473.)] {
            s.wood(t, f, 0.064, 0.32);
        }
        s.tone(0.091, 0.205, 291., 614., 0.147, 0.21, 0.48);
    });
    c.effect("spoon_finch_tea_seed_cast", 0.38, 0.45, |s| {
        s.string(0., 391., 0.241, 0.63);
        vessel(s, 0.002, 942., 0.21, 0.36);
        s.air(0.004, 0.171, 1140., 4410., 0.004, 0.037, 0.83);
        cry(s, 0.021, 0.132, [914., 739., 455.], 0.13, 0.23);
    });
}

fn maw(c: &mut Collection) {
    c.effect("kiln_maw_call", 1.23, 0.39, |s| {
        brick(s, 0., 71., 0.59);
        brick(s, 0.153, 63., 0.47);
        vent(s, 0.105, 0.319, true, 1.12);
        rasp(s, 0.326, 0.564, 106., 52., 0.86);
        vent(s, 0.395, 0.712, false, 1.16);
        crackle(s, 0.67, 0.328, 0.41);
    });
    c.effect("kiln_maw_hit", 0.49, 0.53, |s| {
        brick(s, 0., 75., 0.87);
        s.shell(0.015, 291., 0.24, 0.43);
        rasp(s, 0.042, 0.182, 133., 67., 0.54);
        crackle(s, 0.039, 0.163, 0.45);
    });
    c.effect("kiln_maw_down", 1.58, 0.57, |s| {
        rasp(s, 0., 0.569, 117., 43., 0.83);
        vent(s, 0.137, 0.834, false, 1.35);
        // The chimney caps come loose before the arch settles.
        vessel(s, 0.274, 347., 0.365, 0.46);
        vessel(s, 0.401, 286., 0.352, 0.51);
        brick(s, 0.508, 69., 0.71);
        brick(s, 0.712, 49., 0.99);
        s.air(0.703, 0.726, 34., 358., 0.009, 0.24, 1.51);
        crackle(s, 0.753, 0.551, 0.61);
        s.grains(0.81, 0.591, 539., 78, 0.28);
    });
    c.effect("kiln_maw_kiln_coal_prep", 0.39, 0.32, |s| {
        s.shell(0., 164., 0.189, 0.46);
        rasp(s, 0.042, 0.261, 69., 112., 0.49);
        crackle(s, 0.068, 0.165, 0.49);
    });
    c.effect("kiln_maw_kiln_coal_cast", 0.66, 0.54, |s| {
        s.drum(0., 77., 0.83);
        vent(s, 0., 0.363, false, 1.64);
        crackle(s, 0.013, 0.388, 0.83);
        s.tone(0.004, 0.312, 341., 101., 0.002, 0.069, 0.57);
    });
    c.effect("kiln_maw_kiln_draft_prep", 0.45, 0.34, |s| {
        vent(s, 0., 0.421, true, 1.4);
        s.wood(0., 130., 0.186, 0.41);
        s.wood(0.189, 158., 0.149, 0.34);
        s.tone(0.142, 0.283, 76., 157., 0.18, 0.39, 0.38);
    });
    c.effect("kiln_maw_kiln_draft_cast", 1.04, 0.53, |s| {
        // A wide gust, with the pitch falling as the furnace empties.
        vent(s, 0., 0.817, false, 1.5);
        s.air(0., 0.816, 65., 583., 0.005, 0.261, 1.63);
        s.tone(0., 0.433, 177., 61., 0.003, 0.105, 0.68);
        wash(s, 0.156, 0.683, 306., 2410., 1.82);
        crackle(s, 0.32, 0.459, 0.53);
    });
}

fn badger(c: &mut Collection) {
    c.effect("bellows_badger_call", 0.82, 0.34, |s| {
        for (t, f) in [(0., 158.), (0.147, 135.)] {
            rasp(s, t, 0.116, f, 0.72 * f, 0.51);
            vent(s, t, 0.137, false, 0.96);
        }
        s.wood(0.316, 208., 0.127, 0.43);
        vent(s, 0.328, 0.293, true, 1.12);
        s.wood(0.589, 279., 0.157, 0.38);
    });
    c.effect("bellows_badger_hit", 0.34, 0.47, |s| {
        s.wood(0., 186., 0.179, 0.67);
        vent(s, 0.003, 0.219, false, 1.03);
        rasp(s, 0.028, 0.127, 239., 139., 0.43);
    });
    c.effect("bellows_badger_down", 0.92, 0.47, |s| {
        rasp(s, 0., 0.221, 183., 86., 0.46);
        s.wood(0.177, 196., 0.167, 0.54);
        vent(s, 0.186, 0.618, false, 1.15);
        s.tone(0.19, 0.502, 319., 106., 0.027, 0.169, 0.32);
        s.wood(0.584, 147., 0.217, 0.43);
    });
    c.effect("bellows_badger_coal_puff_prep", 0.35, 0.32, |s| {
        s.wood(0., 171., 0.121, 0.41);
        vent(s, 0.008, 0.297, true, 1.09);
        s.wood(0.236, 261., 0.09, 0.31);
    });
    c.effect("bellows_badger_coal_puff_cast", 0.41, 0.48, |s| {
        s.wood(0., 173., 0.136, 0.62);
        s.shell(0.007, 324., 0.133, 0.36);
        vent(s, 0., 0.238, false, 1.54);
        s.grains(0.026, 0.177, 1243., 26, 0.38);
    });
}

pub(super) fn render(c: &mut Collection) {
    cat(c);
    heron(c);
    toad(c);
    jar(c);
    elephant(c);
    finch(c);
    maw(c);
    badger(c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::peak;

    #[test]
    fn eight_bodies_and_nine_releases() {
        let mut c = Collection::default();
        render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 8 * 3 + 9 * 2);
        for id in [
            "wick_cat",
            "wick_heron",
            "wick_toad",
            "glaze_jar",
            "bisque_elephant",
            "spoon_finch",
            "kiln_maw",
            "bellows_badger",
        ] {
            for cue in ["call", "hit", "down"] {
                assert!(c.0.contains_key(&format!("{id}_{cue}")));
            }
        }
        for key in [
            "wick_cat_oil_drop",
            "wick_heron_tile_beak",
            "wick_toad_wick_pop",
            "bisque_elephant_clay_ball",
            "bisque_elephant_potter_stamp",
            "spoon_finch_tea_seed",
            "kiln_maw_kiln_coal",
            "kiln_maw_kiln_draft",
            "bellows_badger_coal_puff",
        ] {
            let prep = &c.0[&format!("{key}_prep")].1;
            let cast = &c.0[&format!("{key}_cast")].1;
            assert!(peak(prep) < peak(cast), "{key}");
            assert!(peak(&cast[..SR / 60]) > 0.1, "{key} late release");
        }
        for (name, (channels, pcm)) in &c.0 {
            assert_eq!(*channels, 1, "{name}");
            assert!(peak(pcm) <= 0.6, "{name}");
        }
    }
}
