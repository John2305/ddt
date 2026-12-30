//! Timber, loose earth and riveted armor for the trench encounter.
use crate::{
    Collection,
    synth::{SR, Sound, unit},
    timbres::{drop, rasp, wash},
};
use std::f32::consts::TAU;

// The end of a long plank flexes after the first contact. The higher
// bending modes die away quickly as the board settles on the supports.
fn plank(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.wood(t, f, 0.17, g * 0.66);
    s.tone(t, 0.216, f * 0.61, f * 0.52, 0.004, 0.042, g * 0.54);
    s.tone(t, 0.104, f * 2.84, f * 2.73, 0.001, 0.019, g * 0.37);
    s.air(t, 0.08, 330., 3200., 0.001, 0.013, g * 1.24);
}

fn builder(c: &mut Collection) {
    c.effect("trench_builder_call", 0.66, 0.34, |s| {
        s.wood(0., 382., 0.11, 0.52);
        s.wood(0.081, 423., 0.131, 0.64);
        rasp(s, 0.125, 0.124, 164., 222., 0.53);
        rasp(s, 0.281, 0.237, 207., 136., 0.61);
        plank(s, 0.31, 201., 0.28);
    });
    c.effect("trench_builder_hit", 0.31, 0.45, |s| {
        plank(s, 0., 243., 0.83);
        s.tone(0.009, 0.15, 1371., 1324., 0.001, 0.032, 0.22);
        rasp(s, 0.017, 0.15, 293., 131., 0.56);
    });
    c.effect("trench_builder_down", 0.83, 0.47, |s| {
        rasp(s, 0., 0.348, 248., 83., 0.63);
        wash(s, 0.021, 0.302, 233., 1570., 1.81);
        for (t, f, g) in [(0.14, 329., 0.49), (0.317, 161., 0.89), (0.43, 236., 0.51)] {
            plank(s, t, f, g);
        }
        s.grains(0.319, 0.341, 864., 27, 0.26);
        s.wood(0.584, 373., 0.123, 0.24);
    });
    c.effect("bridge_board", 0.34, 0.39, |s| {
        // One board per placement. The near end lands before the far end.
        s.air(0., 0.119, 492., 2250., 0.026, 0.046, 1.43);
        plank(s, 0.018, 186., 0.93);
        plank(s, 0.068, 248., 0.67);
        s.wood(0.124, 518., 0.099, 0.33);
    });
}

// A soft, pinched squeak. Each contraction of the worm lifts the pitch
// and opens a second harmonic, then lets a little air past the seal.
fn squeak(s: &mut Sound, t: f32, len: f32, from: f32, to: f32, g: f32) {
    let (mut p, mut hiss) = (0., 0.);
    s.add(t, len, |u, rng| {
        let x = u / len;
        let squeeze = (0.5 * TAU * x).sin();
        let ripple = (TAU * (13. * u + 5. * u * x)).sin();
        let f = from + x * (to - from) + from * squeeze * (0.33 + 0.061 * ripple);
        hiss += 0.31 * (rng.range(-1., 1.) - hiss);
        p += TAU * f * (1. + 0.047 * hiss) / SR as f32;
        let reed = p.sin() + 0.32 * squeeze * (2. * p).sin() + 0.11 * (3. * p).sin();
        let env = unit(14. * x) * unit(5. * (1. - x));
        g * env * ((0.7 + ripple * 0.2) * reed + (0.15 + 0.23 * x) * hiss)
    });
}

fn worm(c: &mut Collection) {
    c.effect("trench_worm_call", 0.56, 0.28, |s| {
        drop(s, 0., 389., 0.45);
        squeak(s, 0.018, 0.126, 345., 526., 0.37);
        squeak(s, 0.192, 0.183, 441., 292., 0.42);
        drop(s, 0.334, 541., 0.23);
    });
    c.effect("trench_worm_hit", 0.27, 0.4, |s| {
        s.tone(0., 0.14, 341., 102., 0.002, 0.034, 0.74);
        s.air(0., 0.128, 190., 1848., 0.002, 0.022, 1.29);
        squeak(s, 0.012, 0.107, 597., 238., 0.43);
        drop(s, 0.072, 403., 0.25);
    });
    c.effect("trench_worm_down", 0.72, 0.42, |s| {
        squeak(s, 0., 0.269, 497., 126., 0.39);
        s.air(0.013, 0.38, 207., 1714., 0.093, 0.102, 1.44);
        for (t, f, g) in [
            (0.223, 433., 0.59),
            (0.302, 284., 0.44),
            (0.424, 153., 0.35),
        ] {
            drop(s, t, f, g);
        }
        s.grains(0.251, 0.296, 734., 21, 0.18);
    });
    c.effect("worm_mound", 0.44, 0.36, |s| {
        // Three muffled pushes under a widening patch of grit.
        for (t, f, g) in [(0., 89., 0.44), (0.087, 116., 0.61), (0.181, 157., 0.76)] {
            s.tone(t, 0.159, f * 0.67, f, 0.018, 0.047, g);
            s.air(t, 0.148, 73., 706., 0.017, 0.048, 1.9 * g);
            s.grains(t + 0.014, 0.116, f * 5., 14, g * 0.47);
        }
    });
    c.effect("worm_emerge", 0.48, 0.43, |s| {
        s.shell(0., 182., 0.136, 0.67);
        s.air(0., 0.217, 165., 2318., 0.005, 0.048, 1.93);
        drop(s, 0.031, 364., 0.7);
        squeak(s, 0.053, 0.141, 203., 459., 0.33);
        s.grains(0.02, 0.323, 1260., 42, 0.32);
    });
    c.effect("worm_break", 0.49, 0.44, |s| {
        s.air(0., 0.196, 263., 2593., 0.001, 0.041, 1.84);
        s.grains(0., 0.131, 1770., 32, 0.46);
        for (t, f, g) in [(0.004, 327., 0.56), (0.062, 194., 0.73), (0.164, 97., 0.49)] {
            s.shell(t, f, 0.122, g);
            s.grains(t, 0.164, f * 3.1, 15, g * 0.51);
        }
    });
}

// A curved steel plate with two close rim modes. The leather lining
// stops the ring quickly enough to hear each catch in a short series.
fn plate(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.air(t, 0.045, 900., 4711., 0.001, 0.008, 1.56 * g);
    for (r, amp, decay) in [
        (1., 0.58, 0.018),
        (2.13, 0.42, 0.022),
        (2.21, 0.29, 0.023),
        (3.84, 0.18, 0.013),
        (6.35, 0.12, 0.008),
    ] {
        s.tone(t, 0.115, f * r * 1.014, f * r, 0.0008, decay, amp * g);
    }
}

fn hog(c: &mut Collection) {
    c.effect("iron_hog_call", 0.76, 0.35, |s| {
        for (t, len, f) in [(0., 0.156, 113.), (0.218, 0.316, 96.)] {
            rasp(s, t, len, f * 1.31, f * 0.76, 0.76);
            s.air(t, len, 178., 1291., 0.016, len * 0.45, 1.32);
        }
        plate(s, 0.131, 426., 0.47);
        plate(s, 0.468, 357., 0.62);
        plate(s, 0.535, 394., 0.46);
    });
    c.effect("iron_hog_hit", 0.32, 0.46, |s| {
        plate(s, 0., 493., 0.94);
        s.shell(0.003, 129., 0.178, 0.6);
        rasp(s, 0.018, 0.166, 157., 81., 0.54);
    });
    c.effect("iron_hog_down", 0.93, 0.49, |s| {
        rasp(s, 0., 0.41, 163., 54., 0.71);
        s.drum(0.239, 79., 0.79);
        s.grains(0.24, 0.38, 761., 43, 0.31);
        for (t, f, g) in [
            (0.021, 419., 0.44),
            (0.239, 301., 0.93),
            (0.431, 467., 0.57),
            (0.547, 432., 0.37),
            (0.62, 399., 0.26),
        ] {
            plate(s, t, f, g);
        }
    });
    c.effect("hog_plate", 0.17, 0.32, |s| {
        // One hinge and one catch. Playback varies the rate per plate.
        s.air(0., 0.057, 513., 2880., 0.012, 0.021, 1.14);
        s.tone(0., 0.033, 531., 893., 0.004, 0.013, 0.24);
        plate(s, 0.019, 452., 0.76);
        s.wood(0.023, 211., 0.088, 0.41);
    });
    c.effect("iron_hog_hog_roll_prep", 0.49, 0.32, |s| {
        wash(s, 0., 0.421, 131., 1290., 2.17);
        rasp(s, 0.022, 0.31, 72., 161., 0.43);
        s.tone(0.028, 0.342, 86., 186., 0.162, 0.191, 0.39);
        s.grains(0.259, 0.103, 571., 17, 0.19);
    });
    c.effect("iron_hog_hog_roll_cast", 0.73, 0.48, |s| {
        s.shell(0., 133., 0.178, 0.82);
        wash(s, 0., 0.654, 71., 984., 2.52);
        // A heavier seam contacts the ground once per revolution.
        for (i, t) in [0., 0.109, 0.199, 0.278, 0.349, 0.414, 0.475, 0.533]
            .into_iter()
            .enumerate()
        {
            let g = if i % 3 == 0 { 0.72 } else { 0.48 };
            plate(s, t, [304., 372., 347.][i % 3], g);
            s.tone(t, 0.135, 148., 72., 0.002, 0.032, g * 0.77);
            s.grains(t + 0.004, 0.067, 823., 11, g * 0.43);
        }
    });
}

pub(super) fn render(c: &mut Collection) {
    builder(c);
    worm(c);
    hog(c);
    c.effect("trench_stone", 0.37, 0.42, |s| {
        // Release only. The surface at the landing point owns the impact.
        s.shell(0., 294., 0.081, 0.56);
        s.grains(0., 0.064, 1144., 13, 0.24);
        wash(s, 0., 0.308, 223., 2263., 2.18);
        s.tone(0.014, 0.219, 645., 241., 0.044, 0.078, 0.32);
    });
    c.effect("trench_stop", 0.32, 0.4, |s| {
        s.air(0., 0.14, 269., 1921., 0.008, 0.043, 1.64);
        s.tone(0.004, 0.11, 352., 134., 0.006, 0.029, 0.48);
        s.shell(0.063, 114., 0.183, 0.77);
        s.grains(0.067, 0.124, 568., 24, 0.35);
    });
    c.effect("trench_climb", 0.52, 0.36, |s| {
        for (t, f, g) in [(0., 149., 0.64), (0.143, 197., 0.54), (0.261, 259., 0.76)] {
            s.air(t, 0.156, f, f * 7., 0.014, 0.045, g * 2.1);
            s.grains(t, 0.097, f * 4.4, 16, g * 0.44);
            s.wood(t + 0.021, f, 0.136, g * 0.76);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{peak, samples};

    #[test]
    fn trench_cues_are_short_mono_and_repeatable() {
        let mut bank = Collection::default();
        let mut repeat = Collection::default();
        render(&mut bank);
        render(&mut repeat);
        bank.check();
        assert_eq!(bank.0.len(), 19);
        for id in ["trench_builder", "trench_worm", "iron_hog"] {
            for verb in ["call", "hit", "down"] {
                assert!(bank.0.contains_key(&format!("{id}_{verb}")));
            }
        }
        for key in [
            "bridge_board",
            "worm_mound",
            "worm_emerge",
            "worm_break",
            "trench_stone",
            "iron_hog_hog_roll_prep",
            "iron_hog_hog_roll_cast",
            "hog_plate",
            "trench_stop",
            "trench_climb",
        ] {
            assert!(bank.0.contains_key(key), "{key}");
        }
        for (key, (channels, pcm)) in &bank.0 {
            assert_eq!(*channels, 1, "{key}");
            assert_eq!(pcm, &repeat.0[key].1, "{key}");
            assert!(pcm.len() < SR, "{key}");
            assert!((0.27..0.5).contains(&peak(pcm)), "{key}");
            assert!(pcm[0] == 0. && pcm[pcm.len() - 1].abs() <= 0.0001, "{key}");
        }
        let catch = &bank.0["hog_plate"].1;
        assert!(catch.len() <= samples(0.17));
        let mut mix = vec![0.; SR];
        for (i, rate) in [0.86, 0.97, 1.09, 1.22].into_iter().enumerate() {
            for (n, out) in mix[i * SR / 15..].iter_mut().enumerate() {
                let Some(x) = catch.get((n as f32 * rate) as usize) else {
                    break;
                };
                *out += 0.8 * x;
            }
        }
        assert!(peak(&mix) < 0.55);
    }
}
