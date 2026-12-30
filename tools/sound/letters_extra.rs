//! Voices for visible dungeon enemies. Hidden movement uses the shared steps.
use crate::{
    Collection,
    pulse::chip,
    synth::Sound,
    timbres::{crackle, flint, rasp, wash},
};

// The same falling figure marks a defeat throughout the letter dungeon.
fn fall(s: &mut Sound, f: f32, step: f32) {
    for (i, ratio) in [1., 0.84, 0.67, 0.5, 0.33].into_iter().enumerate() {
        let t = 0.047 + i as f32 * step;
        let note = f * ratio;
        chip(s, t, step * 0.94, note, note * 0.968, 0.5, 0.35);
    }
}

// The ends of the crossbar have different lengths and knock in quick pairs.
fn arms(s: &mut Sound, t: f32, f: f32, gap: f32, g: f32) {
    s.wood(t, f, 0.14, g);
    s.wood(t + gap, f * 1.5, 0.119, g * 0.74);
}

fn crossbar(c: &mut Collection) {
    c.effect("letter_t_call", 0.56, 0.36, |s| {
        arms(s, 0., 330., 0.094, 0.63);
        chip(s, 0.007, 0.069, 301., 330., 0.22, 0.52);
        chip(s, 0.101, 0.135, 409., 495., 0.22, 0.51);
        chip(s, 0.249, 0.072, 495., 330., 0.22, 0.37);
    });
    c.effect("letter_t_hit", 0.35, 0.53, |s| {
        arms(s, 0., 277., 0.024, 0.86);
        chip(s, 0.015, 0.097, 527., 185., 0.23, 0.36);
        s.grains(0.008, 0.092, 1430., 13, 0.24);
    });
    c.effect("letter_t_down", 0.72, 0.55, |s| {
        arms(s, 0., 231., 0.038, 0.71);
        fall(s, 330., 0.062);
        arms(s, 0.312, 161., 0.083, 0.58);
        s.grains(0.319, 0.163, 979., 21, 0.3);
    });
    c.effect("letter_t_club_prep", 0.47, 0.32, |s| {
        arms(s, 0., 309., 0.071, 0.63);
        wash(s, 0.055, 0.246, 440., 2110., 1.65);
        chip(s, 0.086, 0.156, 176., 494., 0., 0.27);
    });
    c.effect("letter_t_club_cast", 0.53, 0.55, |s| {
        s.air(0., 0.131, 410., 3500., 0.011, 0.038, 1.48);
        chip(s, 0., 0.103, 473., 112., 0., 0.61);
        arms(s, 0.019, 154., 0.047, 0.92);
        s.shell(0.021, 124., 0.23, 0.47);
        s.grains(0.031, 0.112, 765., 17, 0.26);
    });
}

// The belly is a resonating pouch. Let the low pitch swell before the puff.
fn puff(s: &mut Sound, t: f32, len: f32, from: f32, to: f32, g: f32) {
    chip(s, t, len, from, to, 0., g);
    chip(s, t + 0.008, len * 0.88, from * 2., to * 2., 0.36, g * 0.31);
    s.air(t, len, 186., 1270., len * 0.41, len * 0.39, g * 1.6);
}

fn furnace(c: &mut Collection) {
    c.effect("letter_d_call", 0.65, 0.35, |s| {
        puff(s, 0., 0.152, 143., 247., 0.53);
        puff(s, 0.167, 0.206, 254., 122., 0.62);
        crackle(s, 0.248, 0.135, 0.54);
    });
    c.effect("letter_d_hit", 0.37, 0.51, |s| {
        s.tone(0., 0.168, 372., 115., 0.002, 0.043, 0.85);
        s.shell(0., 273., 0.124, 0.43);
        puff(s, 0.027, 0.115, 116., 287., 0.4);
        s.air(0.07, 0.139, 915., 3700., 0.005, 0.037, 0.72);
    });
    c.effect("letter_d_down", 0.81, 0.54, |s| {
        puff(s, 0., 0.347, 253., 68., 0.49);
        fall(s, 247., 0.073);
        crackle(s, 0.024, 0.311, 0.57);
        s.air(0.12, 0.52, 670., 3450., 0.061, 0.13, 0.91);
    });
    c.effect("letter_d_toss_prep", 0.55, 0.31, |s| {
        wash(s, 0., 0.291, 210., 1720., 1.74);
        puff(s, 0.038, 0.238, 79., 215., 0.46);
        s.grains(0.226, 0.076, 1630., 13, 0.26);
    });
    c.effect("letter_d_toss_cast", 0.67, 0.52, |s| {
        s.tone(0., 0.21, 273., 82., 0.003, 0.056, 0.85);
        s.air(0., 0.36, 97., 1550., 0.007, 0.071, 1.53);
        chip(s, 0.012, 0.178, 315., 109., 0.32, 0.31);
        crackle(s, 0.019, 0.241, 1.03);
    });
}

// A trailing foot catches on three uneven ridges in the floor.
fn scuff(s: &mut Sound, at: f32, g: f32) {
    for (offset, f, gain) in [(0., 613., 0.7), (0.041, 768., 1.), (0.13, 518., 0.63)] {
        let t = at + offset;
        s.air(t, 0.134, f * 0.5, f * 3.1, 0.012, 0.036, gain * g);
        s.grains(t, 0.073, f, 12, gain * g * 0.27);
    }
}

fn straggler(c: &mut Collection) {
    c.effect("letter_z_call", 0.68, 0.36, |s| {
        scuff(s, 0., 0.88);
        rasp(s, 0.041, 0.297, 109., 81., 0.53);
        chip(s, 0.061, 0.182, 148., 114., 0.17, 0.38);
        chip(s, 0.289, 0.11, 153., 87., 0.17, 0.42);
    });
    c.effect("letter_z_hit", 0.4, 0.55, |s| {
        flint(s, 0., 179., 0.71);
        rasp(s, 0.016, 0.146, 183., 92., 0.52);
        chip(s, 0.017, 0.126, 235., 104., 0.17, 0.37);
    });
    c.effect("letter_z_down", 0.87, 0.56, |s| {
        scuff(s, 0., 0.94);
        rasp(s, 0.024, 0.313, 113., 62., 0.46);
        fall(s, 196., 0.081);
        flint(s, 0.339, 148., 0.64);
        s.grains(0.371, 0.284, 815., 35, 0.29);
    });
    c.effect("letter_z_smash_prep", 0.57, 0.33, |s| {
        scuff(s, 0., 1.1);
        s.wood(0.152, 141., 0.175, 0.49);
        chip(s, 0.16, 0.151, 82., 204., 0.18, 0.36);
    });
    c.effect("letter_z_smash_cast", 0.64, 0.58, |s| {
        s.drum(0., 67., 1.);
        flint(s, 0.008, 132., 0.67);
        chip(s, 0.005, 0.139, 179., 73., 0.17, 0.49);
        scuff(s, 0.068, 0.83);
        s.shell(0.173, 163., 0.214, 0.37);
    });
}

pub(super) fn render(c: &mut Collection) {
    crossbar(c);
    furnace(c);
    straggler(c);
}
