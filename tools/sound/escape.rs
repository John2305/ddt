//! Carry the light out of the last room. Hidden creatures share one pair
//! of footsteps: their identity comes from the picture once they are lit.
use crate::{
    Collection,
    pulse::{self, chip},
    synth::*,
    timbres::{self, *},
};

pub(super) const BPM: f32 = 144.;

fn run(c: &mut Collection) {
    let mut bus = Loop::new(BPM, 32);
    for bar in 0..32 {
        let base = bar as f32 * 4.;
        let row = bar % 8;
        let step = bar / 8;
        let chord = pulse::CHORDS[row];
        let notes = if step == 2 {
            pulse::CROSS[row]
        } else {
            pulse::HALL[row]
        };
        // The familiar descent now answers itself in the second octave.
        for (i, n) in notes.into_iter().enumerate() {
            if n == 0 {
                continue;
            }
            let at = base + i as f32 * 0.5;
            let up = if step == 1 || bar >= 28 { 12 } else { 0 };
            let f = hz(n + up);
            let mut call = Sound::new(0.56, 31 + bar as u32 * 71 + i as u32);
            chip(&mut call, 0., bus.beat * 0.39, f, f, 0.28, 0.51);
            chip(&mut call, 0.018, bus.beat * 0.61, f / 2., f / 2., 0., 0.35);
            if step >= 2 && i % 2 == 0 {
                call.bell(0.007, f, 0.45, 0.21)
            }
            bus.place(at, 0.11, if i == 0 { 0.83 } else { 0.65 }, &call);
            if i % 2 == 0 {
                let mut answer = Sound::new(0.28, 901 + bar as u32 * 17 + i as u32);
                let f = hz(chord[1 + (i / 2 + step) % 3]);
                chip(&mut answer, 0., bus.beat * 0.24, f, f, 0.5, 0.44);
                bus.place(at + 0.75, -0.42, 0.39, &answer);
            }
        }
        for j in 0..8 {
            let at = base + j as f32 * 0.5;
            let mut foot = Sound::new(0.56, (bar * 8 + j + 670) as u32);
            if j % 2 == 0 {
                let root = chord[0]
                    + if j == 4 {
                        7
                    } else if j == 6 {
                        12
                    } else {
                        0
                    };
                let f = hz(root);
                chip(&mut foot, 0., bus.beat * 0.74, f, f, 0., 0.63);
                foot.tone(0.001, 0.36, f * 0.499, f * 0.5, 0.008, 0.17, 0.4);
                if j == 0 || j == 4 {
                    foot.drum(0., 79., 0.67)
                } else {
                    foot.air(0., 0.14, 500., 4300., 0.0018, 0.031, 0.47);
                    foot.wood(0.003, 173., 0.17, 0.34);
                }
            } else {
                foot.grains(0., 0.071, 1963., 19, 0.28);
                if step == 2 || j == 7 {
                    let f = hz(chord[j % 3 + 1]);
                    chip(&mut foot, 0.011, bus.beat * 0.22, f, f, 0.25, 0.31)
                }
            }
            bus.place(
                at,
                if j % 2 == 0 { 0. } else { 0.43 },
                if row == 7 && j > 3 { 0.26 } else { 0.46 },
                &foot,
            );
        }
        if bar % 4 == 3 {
            let mut light = Sound::new(1.41, 802 + bar as u32);
            for (j, &n) in chord[1..].iter().enumerate() {
                light.bell(j as f32 * 0.117, hz(n + 12), 0.93, 0.28);
            }
            bus.place(base + 3., -0.28, 0.47, &light);
        }
    }
    bus.room(0.68);
    bus.master(0.104);
    assert!(c.0.insert("escape".into(), (2, bus.data)).is_none())
}

fn omen(s: &mut Sound, at: f32, keys: &[i32], len: f32, level: f32) {
    for (i, &note) in keys.iter().enumerate() {
        let f = hz(note);
        let t = at + len * i as f32;
        chip(s, t, len * 0.94, f * 1.01, f, 0.24, level * 0.57);
        chip(s, t, len * 0.86, f / 2., f / 2., 0., level * 0.41)
    }
}

// Loose links tap one another at irregular intervals. Each note has a
// bright inharmonic edge and a lower ring from the weight of the gate.
fn chain(s: &mut Sound, at: f32, root: f32, gain: f32) {
    for (i, (when, ratio, amp)) in [
        (0., 1.0, 0.95),
        (0.029, 1.48, 0.57),
        (0.095, 1.18, 0.72),
        (0.136, 1.69, 0.38),
        (0.242, 1.08, 0.64),
        (0.307, 1.35, 0.31),
    ]
    .into_iter()
    .enumerate()
    {
        let t = at + when;
        // Most links are identical. A close pair of resonances beats
        // against the next one as the slack is taken up.
        let f = root * (0.985 + 0.048 * (ratio - 1.));
        let v = amp * gain;
        s.air(t, 0.042, 1830., 8620., 0.0005, 0.011, 1.73 * v);
        s.air(t + 0.007, 0.025, 2430., 9010., 0.0007, 0.005, 1.04 * v);
        for (r, tone, tail) in [
            (1., 0.11, 0.021),
            (2.49, 0.15, 0.034),
            (2.52, 0.11, 0.032),
            (4.31, 0.13, 0.042),
            (6.83, 0.091, 0.036),
            (8.62, 0.046, 0.021),
        ] {
            s.tone(t, 0.19, f * r * 1.002, f * r, 0.0006, tail, v * tone);
        }
        if i % 2 == 0 {
            s.shell(t + 0.005, f * 0.46, 0.093, v * 0.16)
        }
    }
}

pub(super) fn render(c: &mut Collection) {
    run(c);
    for (id, f) in [("dark_step_a", 147.), ("dark_step_b", 168.)] {
        c.effect(id, 0.245, 0.53, |s| {
            s.wood(0., f, 0.14, 0.62);
            s.shell(0.041, f * 1.44, 0.17, 0.65);
            s.grains(0.017, 0.14, 1260., 31, 0.22);
            s.air(0., 0.22, 155., 1500., 0.008, 0.047, 0.79)
        });
    }
    c.effect("flare_launch", 0.66, 0.49, |s| {
        s.shell(0., 238., 0.174, 0.81);
        wash(s, 0., 0.49, 572., 2670., 1.45);
        chip(s, 0.018, 0.205, 263., 826., 0., 0.21);
        s.grains(0.071, 0.51, 1740., 38, 0.26)
    });
    c.effect("flare_glow", 1.1, 0.36, |s| {
        crackle(s, 0., 0.58, 0.48);
        for (i, n) in [69, 76, 81].into_iter().enumerate() {
            s.bell(i as f32 * 0.068, hz(n), 0.94, 0.42 - 0.093 * i as f32);
        }
    });
    c.effect("blind_potion", 0.66, 0.43, |s| {
        s.shell(0., 311., 0.159, 0.5);
        for (i, f) in [724., 488., 950., 568.].into_iter().enumerate() {
            timbres::drop(s, 0.071 + i as f32 * 0.094, f, 0.61)
        }
        s.grains(0.23, 0.24, 2020., 19, 0.24);
    });
    c.effect("blind_scroll", 0.61, 0.42, |s| {
        paper(s, 0., 1.15);
        paper(s, 0.083, 0.73);
        s.wood(0.162, 313., 0.29, 0.55);
        s.wood(0.216, 414., 0.29, 0.37);
    });
    c.effect("eclipse_call", 1.46, 0.53, |s| {
        chain(s, 0., 522., 0.94);
        chain(s, 0.46, 441., 0.72);
        rasp(s, 0., 1.16, 116., 74., 0.68);
        omen(s, 0.042, &[57, 52, 48, 47], 0.18, 0.39);
        s.bell(0.582, hz(44), 0.79, 0.48)
    });
    c.effect("eclipse_hit", 0.3, 0.51, |s| {
        flint(s, 0., 148., 0.73);
        s.bell(0.007, 582., 0.27, 0.35);
        chip(s, 0.012, 0.23, 266., 78., 0.5, 0.28)
    });
    c.effect("eclipse_down", 1.79, 0.58, |s| {
        s.drum(0., 66., 0.94);
        chain(s, 0.04, 564., 0.93);
        chain(s, 0.62, 390., 0.85);
        rasp(s, 0., 1.1, 120., 49., 0.64);
        omen(s, 0.04, &[71, 68, 64, 60, 57, 52], 0.11, 0.53);
        s.grains(0.32, 0.89, 1770., 63, 0.27);
        s.bell(0.76, hz(81), 0.97, 0.22)
    });
    c.effect("cage_shift", 0.675, 0.58, |s| {
        chain(s, 0., 686., 1.15);
        s.air(0.013, 0.38, 373., 1510., 0.076, 0.1, 0.42);
        s.shell(0.384, 132., 0.19, 0.48);
        s.air(0.39, 0.092, 1370., 7430., 0.0006, 0.024, 0.88);
        s.tone(0.385, 0.21, 1197., 1193., 0.0018, 0.051, 0.105)
    });
    c.effect("cage_lock", 0.67, 0.52, |s| {
        flint(s, 0., 326., 0.9);
        flint(s, 0.079, 170., 0.73);
        s.bell(0.082, hz(76), 0.49, 0.38);
        s.bell(0.128, hz(81), 0.47, 0.31);
    });
    c.effect("cage_free", 0.83, 0.53, |s| {
        s.shell(0., 185., 0.23, 0.57);
        chain(s, 0.025, 731., 0.64);
        omen(s, 0.205, &[57, 64, 69], 0.104, 0.51);
        s.bell(0.41, hz(76), 0.39, 0.2);
    });
    c.effect("eclipse_cage_drop_prep", 0.72, 0.46, |s| {
        wash(s, 0., 0.71, 215., 1003., 1.);
        chain(s, 0.021, 632., 0.75);
        omen(s, 0., &[76, 72, 69], 0.134, 0.62)
    });
    c.effect("eclipse_cage_drop_cast", 0.94, 0.56, |s| {
        s.tone(0., 0.299, 663., 61., 0.021, 0.23, 0.49);
        s.air(0., 0.39, 243., 2620., 0.18, 0.137, 1.14);
        s.drum(0.281, 72., 1.03);
        s.shell(0.29, 126., 0.39, 0.96);
        chain(s, 0.289, 543., 1.11);
        flint(s, 0.316, 223., 0.83);
    });
    c.effect("eclipse_cage_swing_prep", 0.69, 0.46, |s| {
        chain(s, 0.026, 576., 0.76);
        s.tone(0.104, 0.45, 268., 451., 0.046, 0.15, 0.28);
        omen(s, 0., &[64, 68, 64], 0.149, 0.47)
    });
    c.effect("eclipse_cage_swing_cast", 1.06, 0.53, |s| {
        chain(s, 0., 612., 0.68);
        s.air(0., 0.69, 119., 2370., 0.173, 0.138, 1.21);
        s.tone(0.006, 0.69, 310., 69., 0.19, 0.139, 0.46);
        s.drum(0.392, 93., 0.94);
        chain(s, 0.459, 462., 0.84);
    });
    c.effect("eclipse_cage_open_prep", 0.59, 0.46, |s| {
        omen(s, 0., &[52, 59, 64, 71], 0.108, 0.52);
        s.bell(0.311, hz(76), 0.24, 0.24)
    });
    c.effect("eclipse_cage_open_cast", 1.13, 0.54, |s| {
        chain(s, 0., 483., 0.97);
        flint(s, 0.077, 157., 0.84);
        rasp(s, 0.13, 0.74, 153., 362., 0.52);
        s.drum(0., 105., 0.81);
        for (i, f) in [366., 511., 632.].into_iter().enumerate() {
            chip(s, 0.41 + i as f32 * 0.113, 0.233, f, f * 1.52, 0.14, 0.24);
        }
    });
    c.effect("amulet", 1.67, 0.55, |s| {
        omen(s, 0., &[57, 64, 69, 72, 76], 0.097, 0.57);
        for (i, key) in [69, 72, 76, 81].into_iter().enumerate() {
            s.bell(0.366 + i as f32 * 0.052, hz(key), 1.12, 0.32);
        }
    });
    c.effect("exit_stair", 0.99, 0.52, |s| {
        s.wood(0., 142., 0.16, 0.67);
        s.wood(0.086, 190., 0.14, 0.61);
        omen(s, 0.141, &[64, 68, 71, 76], 0.082, 0.52);
        s.bell(0.424, hz(81), 0.54, 0.41)
    });
}
