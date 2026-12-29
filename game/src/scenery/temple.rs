//! Distant silhouettes behind the temple's courtyards.
use super::*;

pub(super) fn sky(b: &mut Batch, stage: usize) {
    let v = Vec3::new;
    if stage == 1 {
        let sun = v(4., 6.9, -1.);
        for (i, color) in [0xe0e5be, 0xffefbc, 0xfffad6].into_iter().enumerate() {
            let r = 2.36 - i as f32 * 0.41;
            b.oval(sun + Vec3::Z * i as f32 * 0.13, v(r, r, 0.1), color, 48);
        }
        for i in 0..16 {
            let x = (hash(i + 2) - 0.5) * 50.;
            let y = 2. + hash(i + 9) * 8.;
            b.oval(
                v(x, y, 0.),
                v(2.4 + hash(i) * 1.9, 0.19, 0.26),
                0xd7e7d9,
                18,
            );
            b.oval(v(x + 0.9, y + 0.14, 0.), v(1.47, 0.29, 0.27), 0xd7e7d9, 18);
        }
    } else if stage == 2 {
        for i in 0..166 {
            let x = hash(i + 65) * 45. - 22.5;
            let y = hash(i + 112) * 14. + 2.;
            let at = v(x, y, -0.4);
            let size = 0.018 + hash(i) * 0.026;
            if i % 8 == 1 {
                b.oval(at, v(size, size * 4., size), 0xf8dcfa, 6);
                b.oval(at, v(size * 3., size, size), 0xfff6e1, 6);
            } else {
                b.oval(at, Vec3::splat(size), 0xcdb9e9, 5);
            }
        }
        b.oval(v(-5.3, 6.65, -1.), v(1.18, 1.18, 0.09), 0xcddfff, 36);
        b.oval(v(-4.91, 6.94, -0.79), v(1.04, 1.04, 0.08), 0x524373, 36);
    } else {
        for i in 0..10 {
            let x = (i as f32 - 4.8) * 5.;
            let h = 5. + hash(i + 7) * 4.;
            let p = v(x, h, 0.);
            let color = if i % 2 == 0 { 0x9f4950 } else { 0x903f4c };
            b.gradient(
                [
                    v(x - 8., -4., -1.),
                    v(x + 8., -4., -1.),
                    p + v(1.05, 0., -0.4),
                    p - v(1.05, 0., 0.4),
                ],
                [Vec3::Z; 4],
                [0xe78b54, 0xe78b54, color, color],
            );
            b.oval(p, v(1.03, 0.14, 0.28), 0xffc56f, 24);
            for j in 0..5 {
                let mut pos = p + v(hash(i * 11 + j) * 1.7 - 0.85, 0., 0.);
                for k in 0..4 {
                    let next = pos
                        + v(
                            (hash(i * 100 + j * 13 + k) - 0.5) * 0.89,
                            -0.29 - hash(i + k) * 0.61,
                            0.,
                        );
                    b.rod(pos, next, 0.067 - k as f32 * 0.014, 0xfc9657);
                    pos = next;
                }
            }
            for j in 0..15 {
                let t = j as f32 * 0.09;
                b.sway = 128;
                b.oval(
                    p + v(t * 2.22 + hash(j + i) * 0.86 - 0.46, t * 3.75 + 0.68, -0.5),
                    v(0.65 + t * 0.91, 0.61 + t * 0.52, 0.26),
                    blend(0xad5250, 0x6f3248, t.min(1.)),
                    13,
                );
                b.sway = 0;
            }
        }
    }
}

pub(super) fn ruins(stage: usize) -> Batch {
    let mut b = Batch::default();
    b.tag = 4;
    let v = Vec3::new;
    if stage == 1 {
        for i in 0..13 {
            let pos = v(i as f32 * 3.55 - 21., -0.5, 0.5);
            for j in 0..7 {
                let h = 0.58 + hash(i * 33 + j) * 0.96;
                let q = Quat::from_rotation_z((j as f32 - 3.) * 0.4);
                b.sway = 128;
                b.tilted(
                    pos + q * v(0., h, 0.),
                    v(0.33, h, 0.14),
                    q,
                    blend(0x397668, 0x86ad60, hash(i + j)),
                    12,
                );
            }
            for j in 0..3 {
                let tip = pos + v(j as f32 * 0.63 - 0.79, 2.46 + hash(i * 5 + j) * 0.97, 0.34);
                b.rod(pos, tip, 0.05, 0x609676);
                for k in 0..5 {
                    let angle = k as f32 * TAU / 5.;
                    b.oval(
                        tip + v(angle.cos() * 0.18, angle.sin() * 0.18, 0.),
                        v(0.163, 0.163, 0.1),
                        0xf2c3a6,
                        10,
                    );
                }
                b.oval(tip + Vec3::Z * 0.118, Vec3::splat(0.13), 0xffdf8a, 10);
            }
        }
    } else if stage == 2 {
        for i in 0..6 {
            for side in [-1., 1.] {
                let x = (i as f32 - 2.5) * 8.62 + side * 1.42;
                let h = 4. + hash(i + 6) * 2.05;
                let tone = if side > 0. { 0x43547c } else { 0x554776 };
                let p = v(x, h, -0.63);
                b.rod(v(x, -3., -0.63), p, 0.61, tone);
                for dy in [-1.32, -0.13, 0.15] {
                    b.oval(p + Vec3::Y * dy, v(0.83, 0.17, 0.77), 0x645e8d, 12);
                }
                b.oval(p + Vec3::Y * 0.36, v(0.52, 0.86, 0.54), tone, 8);
                b.tilted(
                    p + v(0., -0.74, 0.62),
                    v(0.25, 0.25, 0.076),
                    Quat::from_rotation_z(TAU / 8.),
                    if side > 0. { 0x8bbdd2 } else { 0xe6af77 },
                    4,
                );
            }
        }
    } else {
        for i in 0..60 {
            let x = hash(i + 24) * 40. - 20.;
            let y = hash(i + 93) * 6.5;
            b.sway = 226;
            b.tilted(
                v(x, y, -0.6),
                v(0.026, 0.076, 0.04),
                Quat::from_rotation_z(-0.4),
                0xffc575,
                6,
            );
        }
    }
    b
}
