//! Reusable acoustic gestures. Each call adds to a local PCM buffer.
use crate::synth::*;
use std::f32::consts::TAU;

// Small bubbles or drops. Moving the resonant cavity up in pitch makes
// the short transient separate from the low part of a wet impact.
pub fn drop(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.tone(t, 0.12, f * 0.53, f * 1.18, 0.0013, 0.024, g);
    s.tone(t + 0.006, 0.088, f * 1.13, f * 2.51, 0.002, 0.019, 0.22 * g);
    s.air(t, 0.09, 1050., 5100., 0.002, 0.014, 0.65 * g);
}
pub fn flint(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.shell(t, f, 0.185, g * 0.97);
    s.wood(t + 0.008, f * 1.65, 0.142, g * 0.52);
    s.air(t, 0.129, 470., 3400., 0.001, 0.021, g * 0.73);
    s.grains(t + 0.013, 0.098, 1850., 14, 0.25 * g);
}
pub fn brass(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.wood(t, f * 0.71, 0.112, 0.52 * g);
    s.air(t, 0.122, 1700., 5300., 0.001, 0.026, g * 0.67);
    for (h, a, d) in [
        (1., 0.59, 0.15),
        (1.434, 0.35, 0.091),
        (2.337, 0.36, 0.073),
        (4.119, 0.12, 0.052),
        (6.914, 0.06, 0.046),
    ] {
        s.tone(t, 0.76, f * h * 1.04, f * h, 0.0018, d, g * a);
    }
}
pub fn porcelain(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.bell(t, f, 0.73, g * 0.69);
    s.tone(
        t + 0.008,
        0.61,
        f * 1.686,
        f * 1.674,
        0.002,
        0.087,
        0.51 * g,
    );
    s.tone(t, 0.17, f * 3.26, f * 3.28, 0.002, 0.024, 0.28 * g);
    s.air(t, 0.085, 1800., 6400., 0.001, 0.013, g * 0.87)
}
pub fn wash(s: &mut Sound, t: f32, len: f32, lo: f32, hi: f32, g: f32) {
    s.air(t, len, lo, hi, len * 0.37, len * 0.245, g);
    s.air(
        t + len * 0.23,
        len * 0.74,
        lo * 1.6,
        hi * 1.42,
        len * 0.18,
        len * 0.175,
        g * 0.62,
    );
}
// Breath drives a pair of broad, changing resonances. Keeping the
// harmonics in phase avoids a static buzz in repeated short syllables.
pub fn rasp(s: &mut Sound, t: f32, len: f32, f: f32, to: f32, g: f32) {
    let (mut p, mut jitter, mut breath) = (0., 0., 0.);
    let broad = f.min(to) < 80.;
    let (mut a, mut b, mut c, mut d) = (0., 0., 0., 0.);
    let sr = TAU / SR as f32;
    s.add(t, len, |u, rng| {
        let x = u / len;
        let opening = (x.sqrt() * TAU * 0.5).sin();
        let tone = f + (to - f) * x + f * 0.075 * opening;
        jitter += 0.013 * (rng.range(-1., 1.) - jitter);
        p += tone * (1. + jitter * 0.24 + 0.026 * (u * 38.).sin()) * sr;
        breath += 0.15 * (rng.range(-1., 1.) - breath);
        let pulse =
            0.28 * p.sin() + 0.5 * (2. * p).sin() + 0.32 * (3. * p).sin() + 0.1 * (5. * p).sin();
        let source = pulse * (1. + 0.21 * breath) + if broad { 0.22 * (0.5 * p).sin() } else { 0. };
        let w = (if broad { 244. } else { 330. } + 248. * opening) * sr;
        let z = (if broad { 742. } else { 931. } - 159. * opening) * sr;
        a += w * b;
        b += w * (source - a - 0.31 * b);
        c += z * d;
        d += z * (source - c - 0.24 * d);
        let round = 0.37 * source + 0.33 * a + 0.17 * c + breath * 0.27;
        g * round * unit(x * 10.) * unit(3.1 * (1. - x)) * (0.86 + 0.14 * (32. * u).cos())
    })
}
pub fn flap(s: &mut Sound, t: f32, g: f32) {
    wash(s, t, 0.51, 125., 1180., 1.36 * g);
    s.air(t + 0.112, 0.36, 42., 446., 0.015, 0.083, g * 0.85);
    s.grains(t + 0.133, 0.188, 518., 13, 0.18 * g);
}
pub fn paper(s: &mut Sound, t: f32, g: f32) {
    s.air(t, 0.16, 1870., 6240., 0.02, 0.038, 0.63 * g);
    s.grains(t + 0.014, 0.12, 2980., 29, 0.36 * g);
}
pub fn crackle(s: &mut Sound, t: f32, d: f32, g: f32) {
    for i in 0..9 {
        let k = 1. - i as f32 / 10.;
        let a = t + (1. - k) * d;
        s.air(a, 0.23, 380., 4650. * k.sqrt(), 0.007, 0.054, g * 0.56 * k);
        s.grains(a, d * 0.28, 1630. + k * 570., 10, g * 0.32 * k)
    }
}
