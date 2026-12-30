//! Short expedition contacts. Each tier keeps the attack of the previous one.
use crate::{synth::*, timbres};

type Strike = fn(&mut Sound, u8);

// School, duration, energy expressed as RMS over 100 ms, instrument.
const SCHOOLS: [(&str, f32, f32, Strike); 7] = [
    ("volley", 0.125, 0.062, volley),
    ("blast", 0.185, 0.091, blast),
    ("guard", 0.180, 0.069, guard),
    ("dig", 0.185, 0.074, dig),
    ("frost", 0.195, 0.055, frost),
    ("flight", 0.175, 0.060, flight),
    ("heal", 0.220, 0.064, heal),
];

fn level(pcm: &[f32]) -> f32 {
    (pcm.iter().map(|x| x * x).sum::<f32>() / (SR / 10) as f32).sqrt()
}

pub(super) fn render(c: &mut crate::Collection) {
    for (id, seconds, target, strike) in SCHOOLS {
        // The same seed preserves individual grains and plucks under added layers.
        let seed = id
            .bytes()
            .fold(1337u32, |a, b| a.wrapping_mul(31) ^ b as u32);
        let takes = [1, 2, 3].map(|tier| {
            let mut s = Sound::new(seconds, seed);
            strike(&mut s, tier);
            s.finish(0.45);
            (tier, level(&s.data), s.data)
        });
        // Match the three hits by attenuation alone. A transient with a high
        // crest factor sets the available headroom for its whole family.
        let matched = takes.iter().fold(target, |a, (_, b, _)| a.min(*b));
        for (tier, measured, mut pcm) in takes {
            let gain = matched / measured;
            for x in &mut pcm {
                *x *= gain;
            }
            c.mono(&format!("hit_{id}_{tier}"), pcm);
        }
    }
}

fn volley(s: &mut Sound, tier: u8) {
    // Two beads touch, then the hollow cup and its wooden backing resonate.
    s.wood(0., 664., 0.051, 0.79);
    s.wood(0.017, 885., 0.041, 0.49);
    s.grains(0.002, 0.016, 1640., 6, 0.18);
    if tier >= 2 {
        s.shell(0.003, 331., 0.075, 0.56);
    }
    if tier >= 3 {
        s.wood(0.009, 221., 0.092, 0.64);
        s.grains(0.011, 0.023, 822., 9, 0.21);
    }
}

fn blast(s: &mut Sound, tier: u8) {
    // The rush of air peaks just before the pressure wave rolls down.
    s.air(0., 0.046, 145., 1470., 0.011, 0.034, 1.44);
    s.tone(0.011, 0.123, 232., 86., 0.002, 0.026, 0.85);
    s.air(0.011, 0.072, 420., 2250., 0.001, 0.012, 0.98);
    if tier >= 2 {
        s.air(0.015, 0.132, 52., 530., 0.004, 0.037, 1.68);
        s.tone(0.016, 0.093, 318., 146., 0.002, 0.019, 0.46);
    }
    if tier >= 3 {
        s.tone(0.019, 0.156, 128., 56., 0.006, 0.043, 0.78);
        s.air(0.029, 0.133, 42., 293., 0.008, 0.036, 1.24);
    }
}

fn guard(s: &mut Sound, tier: u8) {
    // Inharmonic modes of a small metal plate, stopped against a padded grip.
    s.wood(0., 209., 0.078, 0.42);
    s.air(0., 0.059, 960., 3690., 0.001, 0.012, 0.78);
    for (f, gain, decay) in [
        (482., 0.69, 0.032),
        (752., 0.51, 0.024),
        (1251., 0.28, 0.020),
        (2037., 0.11, 0.012),
    ] {
        s.tone(0., 0.142, f * 1.012, f, 0.0013, decay, gain);
    }
    if tier >= 2 {
        s.shell(0.004, 271., 0.118, 0.56);
    }
    if tier >= 3 {
        s.wood(0.008, 135., 0.142, 0.72);
        s.tone(0.016, 0.115, 962., 962., 0.002, 0.029, 0.27);
    }
}

fn dig(s: &mut Sound, tier: u8) {
    // Loose grit falls ahead of progressively heavier clods.
    s.grains(0., 0.042, 1240., 24, 0.47);
    s.air(0., 0.088, 187., 1450., 0.003, 0.022, 1.34);
    s.shell(0.004, 299., 0.055, 0.39);
    if tier >= 2 {
        s.grains(0.009, 0.073, 581., 17, 0.49);
        s.shell(0.021, 196., 0.074, 0.39);
    }
    if tier >= 3 {
        s.air(0.019, 0.134, 62., 446., 0.011, 0.042, 1.67);
        s.shell(0.046, 127., 0.088, 0.52);
        s.grains(0.042, 0.057, 343., 10, 0.42);
    }
}

fn frost(s: &mut Sound, tier: u8) {
    // A fine crack and a glassy fifth above the deeper ice.
    s.grains(0., 0.021, 2230., 13, 0.22);
    s.bell(0.002, 831., 0.158, 0.53);
    s.bell(0.014, 1245., 0.078, 0.21);
    if tier >= 2 {
        s.bell(0.008, 622., 0.167, 0.42);
        s.grains(0.013, 0.025, 1664., 9, 0.17);
    }
    if tier >= 3 {
        s.bell(0.006, 415., 0.179, 0.58);
        s.air(0.004, 0.094, 430., 2050., 0.012, 0.024, 0.74);
    }
}

fn flight(s: &mut Sound, tier: u8) {
    // A paper crease, two fluttering edges and the air caught underneath.
    s.air(0., 0.051, 950., 3480., 0.001, 0.009, 1.48);
    timbres::wash(s, 0.002, 0.104, 382., 2370., 1.87);
    s.grains(0.003, 0.049, 2410., 12, 0.21);
    if tier >= 2 {
        s.air(0.008, 0.089, 215., 1330., 0.004, 0.024, 1.54);
        s.air(0.043, 0.055, 720., 2870., 0.002, 0.011, 0.94);
    }
    if tier >= 3 {
        timbres::wash(s, 0.009, 0.142, 83., 824., 2.42);
        s.air(0.003, 0.063, 144., 679., 0.003, 0.018, 1.12);
    }
}

fn heal(s: &mut Sound, tier: u8) {
    // A rising droplet excites the D major strings of the full healing cue.
    timbres::drop(s, 0., 412., 0.55);
    s.string(0.015, hz(74), 0.168, 0.42);
    if tier >= 2 {
        s.string(0.023, hz(69), 0.166, 0.38);
    }
    if tier >= 3 {
        s.string(0.008, hz(62), 0.189, 0.48);
        s.bell(0.035, hz(78), 0.161, 0.23);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_matched_contacts() {
        let mut bank = crate::Collection::default();
        render(&mut bank);
        bank.check();
        assert_eq!(bank.0.len(), 21);
        for (id, seconds, _, _) in SCHOOLS {
            let first = &bank.0[&format!("hit_{id}_1")].1;
            for tier in 1..=3 {
                let key = format!("hit_{id}_{tier}");
                let (channels, pcm) = &bank.0[&key];
                assert_eq!(*channels, 1);
                assert_eq!(pcm.len(), samples(seconds));
                assert!(pcm.len() < SR / 4);
                assert_eq!((pcm[0], pcm[pcm.len() - 1]), (0., 0.));
                assert!(peak(pcm) <= 0.451, "{key}");
                assert!((level(pcm) - level(first)).abs() < 0.0001, "{key}");
                if tier > 1 {
                    let previous = &bank.0[&format!("hit_{id}_{}", tier - 1)].1;
                    assert!(pcm != previous, "{key}");
                }
            }
        }
    }
}
