//! Ballast, the shell ensemble and the last watch at the harbor.
use crate::{
    Collection,
    synth::{SR, Sound, unit},
    timbres::{brass, drop, flap, rasp, wash},
};
use std::f32::consts::TAU;

// The suspended pan tilts on impact. The rim keeps ringing while the
// lower, water-loaded centre settles, followed by two loose chain links.
fn pan(s: &mut Sound, t: f32, f: f32, len: f32, g: f32) {
    for (r, a, d) in [
        (1., 0.83, 0.14),
        (1.87, 0.58, 0.25),
        (1.906, 0.37, 0.24),
        (3.71, 0.29, 0.1),
        (5.26, 0.13, 0.055),
    ] {
        s.tone(t, len, f * r * 1.05, f * r, 0.002, len * d, g * a);
    }
    s.air(t, 0.085, 136., 1760., 0.002, 0.019, g);
    s.shell(t + 0.032, 713., 0.073, g * 0.24);
    s.shell(t + 0.058, 561., 0.081, g * 0.17);
}

fn tide_pan(c: &mut Collection) {
    c.effect("tide_pan_call", 0.85, 0.32, |s| {
        pan(s, 0., 201., 0.364, 0.63);
        wash(s, 0.053, 0.419, 90., 932., 1.72);
        pan(s, 0.249, 143., 0.51, 0.74);
        s.wood(0.471, 154., 0.13, 0.34);
    });
    c.effect("tide_pan_hit", 0.35, 0.43, |s| {
        s.wood(0., 152., 0.136, 0.46);
        pan(s, 0.003, 181., 0.293, 0.94);
        drop(s, 0.081, 332., 0.3);
    });
    c.effect("tide_pan_down", 0.93, 0.46, |s| {
        pan(s, 0., 172., 0.257, 0.59);
        s.string(0.084, 109., 0.291, 0.35);
        s.grains(0.152, 0.304, 720., 28, 0.29);
        s.drum(0.342, 82., 0.78);
        pan(s, 0.344, 127., 0.442, 0.61);
        wash(s, 0.372, 0.501, 159., 1504., 1.54);
    });
}

// The ray's rubber valve flutters as the bladder loses pressure.
fn valve(s: &mut Sound, t: f32, len: f32, from: f32, to: f32, g: f32) {
    let (mut phase, mut flutter, mut air) = (0., 0., 0.);
    s.add(t, len, |u, rng| {
        let x = u / len;
        let swell = (TAU * 0.5 * x).sin();
        air += 0.18 * (rng.range(-1., 1.) - air);
        flutter += TAU / SR as f32 * (11. + 22. * x);
        let pitch = from + (to - from) * x + 0.31 * from * swell;
        phase += TAU / SR as f32 * pitch * (1. + 0.056 * flutter.sin() + 0.043 * air);
        let reed = phase.sin() + 0.37 * (2. * phase).sin() + 0.24 * (4. * phase).sin();
        let flow = 0.8 + 0.2 * flutter.cos() - 0.21 * x;
        g * unit(10. * x) * unit(4. * (1. - x)) * (flow * reed + 0.43 * air)
    });
}

fn balloon_ray(c: &mut Collection) {
    c.effect("balloon_ray_call", 0.75, 0.31, |s| {
        wash(s, 0., 0.263, 192., 1510., 1.52);
        valve(s, 0.034, 0.143, 232., 354., 0.44);
        valve(s, 0.22, 0.31, 336., 205., 0.49);
        drop(s, 0.501, 365., 0.39);
        drop(s, 0.563, 574., 0.24);
    });
    c.effect("balloon_ray_hit", 0.31, 0.45, |s| {
        s.tone(0., 0.192, 405., 117., 0.002, 0.039, 0.82);
        drop(s, 0.004, 427., 0.56);
        valve(s, 0.029, 0.163, 447., 208., 0.43);
    });
    c.effect("balloon_ray_down", 0.96, 0.46, |s| {
        valve(s, 0., 0.473, 375., 99., 0.51);
        s.air(0.017, 0.515, 527., 2680., 0.078, 0.21, 1.53);
        s.shell(0.464, 128., 0.24, 0.63);
        wash(s, 0.435, 0.463, 82., 1865., 1.98);
        for (t, f) in [(0.498, 201.), (0.602, 317.), (0.754, 501.)] {
            drop(s, t, f, 0.4);
        }
    });
    c.effect("balloon_ray_bubble_arc_prep", 0.4, 0.31, |s| {
        drop(s, 0., 221., 0.53);
        drop(s, 0.095, 324., 0.47);
        wash(s, 0., 0.34, 296., 2650., 1.67);
        valve(s, 0.104, 0.254, 154., 342., 0.42);
    });
    c.effect("balloon_ray_bubble_arc_cast", 0.51, 0.49, |s| {
        drop(s, 0., 387., 0.88);
        s.tone(0., 0.219, 295., 98., 0.003, 0.042, 0.56);
        wash(s, 0.002, 0.352, 183., 2371., 1.92);
        for (t, f, g) in [
            (0.053, 533., 0.61),
            (0.143, 743., 0.44),
            (0.268, 485., 0.23),
        ] {
            drop(s, t, f, g);
        }
    });
}

// Two jaws touch in quick succession. The hinge damps the second tap.
fn claw(s: &mut Sound, t: f32, g: f32) {
    s.shell(t, 411., 0.078, g * 0.7);
    s.wood(t + 0.019, 236., 0.116, g * 0.63);
    s.tone(t, 0.17, 947., 932., 0.001, 0.026, g * 0.49);
    s.tone(t + 0.019, 0.095, 1613., 1595., 0.001, 0.017, g * 0.26);
}

fn brass_crab(c: &mut Collection) {
    c.effect("brass_crab_call", 0.71, 0.35, |s| {
        claw(s, 0., 0.67);
        claw(s, 0.083, 0.61);
        rasp(s, 0.135, 0.234, 172., 98., 0.59);
        brass(s, 0.321, 319., 0.43);
        claw(s, 0.435, 0.42);
    });
    c.effect("brass_crab_hit", 0.38, 0.47, |s| {
        brass(s, 0., 356., 0.85);
        s.shell(0., 183., 0.173, 0.58);
        claw(s, 0.088, 0.46);
    });
    c.effect("brass_crab_down", 0.96, 0.49, |s| {
        rasp(s, 0., 0.274, 193., 77., 0.52);
        for (t, g) in [(0.011, 0.62), (0.153, 0.53), (0.251, 0.34), (0.321, 0.24)] {
            claw(s, t, g);
        }
        s.drum(0.412, 108., 0.69);
        brass(s, 0.422, 245., 0.74);
        s.grains(0.484, 0.305, 1032., 24, 0.22);
    });
    c.effect("brass_crab_clamp_spray_prep", 0.38, 0.32, |s| {
        for (t, f) in [(0., 263.), (0.069, 299.), (0.121, 363.), (0.159, 412.)] {
            s.wood(t, f, 0.072, 0.31);
        }
        s.string(0.066, 152., 0.287, 0.27);
        claw(s, 0.212, 0.54);
    });
    c.effect("brass_crab_clamp_spray_cast", 0.56, 0.5, |s| {
        claw(s, 0., 0.91);
        brass(s, 0.003, 347., 0.58);
        s.air(0.016, 0.34, 649., 4220., 0.009, 0.086, 1.48);
        s.grains(0.037, 0.318, 1460., 46, 0.37);
        for (t, f) in [(0.04, 456.), (0.074, 513.), (0.158, 349.), (0.299, 272.)] {
            drop(s, t, f, 0.37);
        }
    });
}

// Hinge contact only. The score reader supplies the note when a shell is hit.
fn hinge(s: &mut Sound, t: f32, g: f32) {
    s.air(t, 0.045, 438., 3610., 0.001, 0.006, g * 1.47);
    s.tone(t, 0.039, 827., 491., 0.001, 0.006, g * 0.52);
    s.air(t + 0.012, 0.05, 249., 1600., 0.001, 0.009, g);
}

fn bell_shell(c: &mut Collection) {
    c.effect("bell_shell_call", 0.81, 0.28, |s| {
        hinge(s, 0., 0.49);
        wash(s, 0.009, 0.467, 288., 2380., 1.37);
        s.bell(0.037, 659., 0.621, 0.29);
        s.bell(0.15, 988., 0.466, 0.14);
        drop(s, 0.32, 405., 0.19);
    });
    c.effect("bell_shell_hit", 0.12, 0.16, |s| hinge(s, 0., 1.));
    c.effect("bell_shell_down", 0.67, 0.34, |s| {
        wash(s, 0., 0.43, 232., 1901., 1.81);
        s.bell(0., 659., 0.31, 0.29);
        s.tone(0.048, 0.289, 445., 268., 0.041, 0.094, 0.21);
        hinge(s, 0.259, 0.56);
        s.shell(0.267, 244., 0.125, 0.43);
        drop(s, 0.424, 326., 0.24);
    });
}

// The conductor taps the lectern with a thin stick. A low gulp answers
// through its swim bladder, leaving the pitched shell notes unobscured.
fn stick(s: &mut Sound, t: f32, g: f32) {
    s.wood(t, 498., 0.102, g * 0.79);
    s.wood(t + 0.005, 217., 0.117, g * 0.6);
    s.air(t, 0.089, 1040., 3470., 0.001, 0.013, g);
}

fn baton(c: &mut Collection) {
    c.effect("baton_call", 0.68, 0.33, |s| {
        stick(s, 0., 0.57);
        stick(s, 0.109, 0.69);
        drop(s, 0.218, 292., 0.38);
        rasp(s, 0.238, 0.152, 168., 231., 0.43);
        s.wood(0.437, 183., 0.178, 0.53);
    });
    c.effect("baton_hit", 0.29, 0.43, |s| {
        stick(s, 0., 0.67);
        s.string(0.006, 214., 0.198, 0.41);
        rasp(s, 0.024, 0.129, 281., 142., 0.45);
    });
    c.effect("baton_down", 0.86, 0.46, |s| {
        rasp(s, 0., 0.303, 243., 97., 0.47);
        wash(s, 0.109, 0.322, 178., 1596., 1.48);
        s.drum(0.245, 109., 0.53);
        for (t, g) in [(0.277, 0.84), (0.453, 0.49), (0.566, 0.31), (0.625, 0.19)] {
            stick(s, t, g);
        }
    });
    c.effect("baton_downbeat_prep", 0.39, 0.3, |s| {
        stick(s, 0., 0.51);
        stick(s, 0.125, 0.59);
        wash(s, 0.114, 0.266, 471., 2430., 1.69);
        s.tone(0.138, 0.203, 203., 402., 0.133, 0.137, 0.37);
    });
    c.effect("baton_downbeat_cast", 0.54, 0.52, |s| {
        stick(s, 0., 0.86);
        s.drum(0.003, 87., 0.81);
        s.string(0.008, 146.8, 0.302, 0.49);
        s.grains(0.012, 0.149, 1031., 29, 0.29);
        s.wood(0.128, 223., 0.097, 0.24);
    });
}

// Two sides of a gull's syrinx. The second voice joins partway through
// the bend and trails off before the airy end of the note.
fn gull(s: &mut Sound, t: f32, len: f32, [start, top, end]: [f32; 3], g: f32) {
    let (mut p, mut q, mut hiss) = (0., 0., 0.);
    s.add(t, len, |u, rng| {
        let x = u / len;
        let lip = unit(3.6 * x) * unit(1.7 * (1. - x));
        let f = start + (top - start) * unit(3.6 * x) + (end - top) * unit(1.7 * x - 0.7);
        hiss += 0.39 * (rng.range(-1., 1.) - hiss);
        p += TAU / SR as f32 * f * (1. + 0.025 * (u * 54.).sin() + 0.044 * hiss);
        q += TAU / SR as f32 * f * (1.072 - 0.132 * x);
        let voice = 0.78 * p.sin() + lip * (0.32 * q.sin() + 0.19 * (2. * p).sin());
        g * unit(12. * x) * unit(3.9 * (1. - x)) * (voice + 0.52 * hiss)
    });
}

fn whistler(c: &mut Collection) {
    c.effect("whistler_call", 0.87, 0.29, |s| {
        flap(s, 0., 1.32);
        gull(s, 0.052, 0.259, [481., 841., 592.], 0.36);
        gull(s, 0.346, 0.148, [597., 749., 427.], 0.29);
        flap(s, 0.354, 0.81);
    });
    c.effect("whistler_hit", 0.31, 0.42, |s| {
        s.shell(0., 321., 0.125, 0.56);
        s.air(0.006, 0.181, 472., 2240., 0.005, 0.047, 1.31);
        gull(s, 0.025, 0.129, [664., 818., 381.], 0.41);
    });
    c.effect("whistler_down", 0.93, 0.45, |s| {
        gull(s, 0., 0.389, [633., 718., 243.], 0.4);
        flap(s, 0.01, 1.29);
        flap(s, 0.173, 0.92);
        s.air(0.414, 0.396, 164., 1336., 0.005, 0.091, 1.51);
        drop(s, 0.418, 197., 0.65);
        s.grains(0.445, 0.267, 1304., 31, 0.28);
    });
    c.effect("whistler_whistle_prep", 0.37, 0.28, |s| {
        s.wood(0., 524., 0.086, 0.34);
        wash(s, 0.004, 0.313, 410., 2892., 1.94);
        gull(s, 0.119, 0.164, [405., 613., 591.], 0.23);
    });
    c.effect("whistler_whistle_cast", 0.52, 0.41, |s| {
        s.air(0., 0.179, 470., 2594., 0.003, 0.043, 1.57);
        gull(s, 0., 0.107, [604., 945., 817.], 0.39);
        gull(s, 0.135, 0.219, [782., 836., 488.], 0.32);
        wash(s, 0.142, 0.361, 223., 1563., 1.14);
    });
}

// A low rolling call. The upper register blooms later and bends back
// towards the third harmonic while the chest note is already sinking.
fn sound_whale(s: &mut Sound, t: f32, len: f32, from: f32, to: f32, g: f32) {
    let (mut chest, mut head, mut drift) = (0., 0., 0.);
    s.add(t, len, |u, rng| {
        let x = u / len;
        let open = (0.5 * TAU * x).sin();
        let slow = (u * 23. + x * x * 4.).sin();
        drift += 0.006 * (rng.range(-1., 1.) - drift);
        let f = from + 0.37 * open * from + (to - from) * x;
        chest += TAU / SR as f32 * f * (1. + 0.028 * slow + 0.14 * drift);
        head += TAU / SR as f32 * f * (3.08 + 0.97 * open - 0.08 * x);
        let body = 0.68 * chest.sin() + 0.41 * (2. * chest).sin();
        let high = 0.36 * head.sin() + 0.083 * (2. * head).sin();
        let lift = unit((x - 0.12) * 3.7) * unit((1. - x) * 2.3);
        let tremolo = 0.87 + 0.13 * slow;
        g * unit(7. * x) * unit(3. * (1. - x)) * (body * tremolo + high * lift)
    });
}

// Turbulence at the blowhole. A broad band opens above the low rush
// just as the pressure peaks and then closes as the plume disperses.
fn plume(s: &mut Sound, t: f32, len: f32, inhale: bool, g: f32) {
    let (mut wide, mut low, mut floor) = (0., 0., 0.);
    s.add(t, len, |u, rng| {
        let x = if inhale { u / len } else { 1. - u / len };
        let force = x * unit(19. * (1. - x));
        wide += (0.086 + 0.42 * x * x) * (rng.range(-1., 1.) - wide);
        low += 0.064 * (wide - low);
        floor += 0.013 * (low - floor);
        g * force * ((wide - low) * 0.56 * x + 2.76 * (low - floor))
    });
}

fn breaker(s: &mut Sound, t: f32, g: f32) {
    s.drum(t, 62., 0.88 * g);
    s.air(t, 0.499, 61., 796., 0.003, 0.112, g * 1.68);
    s.air(t + 0.025, 0.475, 298., 3516., 0.035, 0.151, g * 1.54);
    s.grains(t + 0.065, 0.37, 1070., 62, g * 0.33);
    wash(s, t + 0.133, 0.587, 108., 1730., g * 2.17);
}

fn fog_whale(c: &mut Collection) {
    c.effect("fog_whale_call", 1.56, 0.39, |s| {
        plume(s, 0., 0.367, false, 0.89);
        sound_whale(s, 0.096, 0.857, 91., 113., 0.65);
        sound_whale(s, 0.918, 0.459, 114., 62., 0.46);
        wash(s, 0.703, 0.778, 69., 912., 1.14);
    });
    c.effect("fog_whale_hit", 0.47, 0.52, |s| {
        s.drum(0., 85., 0.72);
        s.air(0., 0.281, 117., 1240., 0.003, 0.061, 1.37);
        sound_whale(s, 0.021, 0.271, 146., 84., 0.51);
        drop(s, 0.128, 258., 0.31);
    });
    c.effect("fog_whale_down", 1.77, 0.56, |s| {
        sound_whale(s, 0., 0.983, 139., 49., 0.81);
        plume(s, 0.213, 0.614, false, 0.63);
        breaker(s, 0.729, 0.88);
        sound_whale(s, 0.938, 0.654, 87., 53., 0.24);
        drop(s, 1.32, 211., 0.27);
        drop(s, 1.475, 332., 0.17);
    });
    c.effect("fog_whale_mist_breath_prep", 0.46, 0.33, |s| {
        drop(s, 0., 183., 0.46);
        sound_whale(s, 0.009, 0.379, 67., 132., 0.44);
        plume(s, 0., 0.413, true, 0.94);
    });
    c.effect("fog_whale_mist_breath_cast", 1.14, 0.5, |s| {
        s.air(0., 0.237, 144., 1871., 0.002, 0.059, 1.51);
        s.tone(0., 0.315, 247., 71., 0.004, 0.077, 0.6);
        plume(s, 0., 0.944, false, 1.21);
        sound_whale(s, 0.051, 0.521, 106., 66., 0.33);
        wash(s, 0.32, 0.769, 427., 2873., 1.95);
    });
    c.effect("fog_whale_tail_wave_prep", 0.45, 0.34, |s| {
        s.drum(0., 87., 0.46);
        wash(s, 0.034, 0.361, 72., 1467., 2.71);
        s.tone(0.052, 0.31, 86., 197., 0.242, 0.374, 0.52);
        s.grains(0.157, 0.166, 1125., 24, 0.29);
    });
    c.effect("fog_whale_tail_wave_cast", 1.25, 0.58, |s| {
        breaker(s, 0., 1.);
        s.tone(0., 0.454, 182., 46., 0.002, 0.117, 0.58);
        // The wake hits the quay after the tail has sunk.
        breaker(s, 0.341, 0.56);
        for (t, f) in [(0.53, 191.), (0.616, 272.), (0.832, 389.)] {
            drop(s, t, f, 0.25);
        }
    });
}

// A hinged shutter and the soft, almost unison ring of two glass panes.
fn shutter(s: &mut Sound, t: f32, g: f32) {
    s.wood(t, 274., 0.088, g * 0.73);
    s.shell(t + 0.026, 426., 0.091, g * 0.46);
}

fn harbor_lamp(c: &mut Collection) {
    c.effect("harbor_lamp_call", 0.83, 0.3, |s| {
        shutter(s, 0., 0.52);
        s.air(0.032, 0.312, 261., 1790., 0.017, 0.089, 1.13);
        s.tone(0.037, 0.612, 217., 293.7, 0.112, 0.237, 0.37);
        s.bell(0.11, 587.3, 0.66, 0.24);
        s.bell(0.147, 592., 0.552, 0.14);
    });
    c.effect("harbor_lamp_hit", 0.31, 0.37, |s| {
        shutter(s, 0., 0.76);
        s.bell(0.002, 587.3, 0.257, 0.47);
        s.bell(0.009, 592., 0.221, 0.27);
        s.grains(0.034, 0.11, 961., 11, 0.18);
    });
    c.effect("harbor_lamp_down", 0.75, 0.39, |s| {
        s.bell(0., 587.3, 0.255, 0.36);
        s.tone(0.011, 0.426, 294., 113., 0.021, 0.133, 0.32);
        wash(s, 0.069, 0.526, 160., 1800., 1.63);
        shutter(s, 0.32, 0.61);
        s.air(0.345, 0.288, 445., 2410., 0.011, 0.069, 0.83);
    });
}

// Thick ink stretches into a strand. The small cavities collapse faster
// and faster before the last, low blob comes free.
fn squeeze(s: &mut Sound, t: f32, len: f32, g: f32) {
    for (x, f, a) in [
        (0., 196., 0.72),
        (0.31, 251., 0.62),
        (0.52, 324., 0.49),
        (0.66, 413., 0.38),
        (0.75, 521., 0.34),
        (0.86, 164., 0.84),
    ] {
        let start = t + x * len;
        s.tone(start, 0.082, f * 1.73, f * 0.8, 0.002, 0.014, g * a);
        s.air(start, 0.062, 184., f * 5., 0.002, 0.018, 1.36 * g * a);
    }
}

fn ink_puff(c: &mut Collection) {
    c.effect("ink_puff_call", 0.58, 0.31, |s| {
        squeeze(s, 0., 0.171, 0.69);
        rasp(s, 0.151, 0.185, 123., 193., 0.32);
        drop(s, 0.343, 269., 0.44);
    });
    c.effect("ink_puff_hit", 0.28, 0.41, |s| {
        s.tone(0., 0.141, 354., 84., 0.002, 0.029, 0.63);
        squeeze(s, 0., 0.125, 0.78);
        s.grains(0.018, 0.096, 792., 16, 0.28);
    });
    c.effect("ink_puff_down", 0.76, 0.44, |s| {
        squeeze(s, 0., 0.297, 0.63);
        s.air(0.259, 0.331, 98., 1486., 0.007, 0.072, 1.49);
        s.shell(0.258, 105., 0.174, 0.61);
        for (t, f, g) in [(0.27, 383., 0.53), (0.383, 255., 0.37), (0.543, 192., 0.31)] {
            drop(s, t, f, g);
        }
    });
    c.effect("ink_puff_ink_splash_prep", 0.36, 0.29, |s| {
        s.tone(0., 0.261, 121., 219., 0.184, 0.249, 0.49);
        squeeze(s, 0., 0.284, 0.6);
    });
    c.effect("ink_puff_ink_splash_cast", 0.47, 0.46, |s| {
        s.shell(0., 119., 0.146, 0.61);
        s.air(0., 0.244, 220., 1904., 0.003, 0.056, 1.69);
        squeeze(s, 0.011, 0.193, 0.79);
        s.grains(0.047, 0.248, 826., 29, 0.38);
        drop(s, 0.243, 253., 0.32);
    });
}

pub(super) fn render(c: &mut Collection) {
    tide_pan(c);
    balloon_ray(c);
    brass_crab(c);
    bell_shell(c);
    baton(c);
    whistler(c);
    fog_whale(c);
    harbor_lamp(c);
    ink_puff(c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{peak, samples};

    #[test]
    fn harbor_cast_and_shell_clearance() {
        let mut c = Collection::default();
        render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 9 * 3 + 7 * 2);
        for (id, moves) in [
            ("tide_pan", &[][..]),
            ("balloon_ray", &["bubble_arc"][..]),
            ("brass_crab", &["clamp_spray"][..]),
            ("bell_shell", &[][..]),
            ("baton", &["downbeat"][..]),
            ("whistler", &["whistle"][..]),
            ("fog_whale", &["mist_breath", "tail_wave"][..]),
            ("harbor_lamp", &[][..]),
            ("ink_puff", &["ink_splash"][..]),
        ] {
            for moment in ["call", "hit", "down"] {
                assert!(c.0.contains_key(&format!("{id}_{moment}")));
            }
            for action in moves {
                let key = format!("{id}_{action}");
                let prep = &c.0[&format!("{key}_prep")].1;
                let cast = &c.0[&format!("{key}_cast")].1;
                assert!(peak(prep) < peak(cast), "{key}");
                assert!(peak(&cast[..SR / 60]) > 0.1, "{key} late release");
            }
        }
        for (name, (channels, pcm)) in &c.0 {
            assert_eq!(*channels, 1, "{name}");
            assert!(peak(pcm) <= 0.6, "{name}");
        }
        let hit = &c.0["bell_shell_hit"].1;
        assert!(hit.len() <= samples(0.12));
        assert!(peak(hit) < 0.17);
        assert!(peak(&hit[samples(0.05)..]) < 0.04);
    }
}
