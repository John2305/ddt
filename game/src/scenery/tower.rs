//! One masonry frame throughout the ascent. Each room has its own fittings.
//! Keep outlines and colours quieter than the attacks in front of them.
use super::*;

pub(super) fn dress(b: &mut Batch, layer: &crate::theme::Layer, stage: usize) {
    let mut bays = layer
        .items
        .iter()
        .filter(|(name, _)| name == "sky_arch")
        .map(|(_, p)| p.x - 12.)
        .peekable();
    while let Some(x) = bays.next() {
        let Some(&next) = bays.peek() else { break };
        let post = Vec3::new((x + next) * 0.5, 0., 1.41);
        match stage {
            1 => {
                banner(b, post, layer.tone);
                for dx in [-1.32, 1.32] {
                    let at = post + Vec3::new(dx, 3.12, -0.44);
                    b.rod(at, at + Vec3::Y * 5., 0.026, 0x65405b);
                    b.oval(at, Vec3::new(0.19, 0.34, 0.12), 0xc1865d, 10);
                    b.oval(
                        at + Vec3::Z * 0.075,
                        Vec3::new(0.107, 0.23, 0.09),
                        0xe4af74,
                        8,
                    );
                    for end in [-1., 1.] {
                        b.block(
                            at + Vec3::Y * end * 0.32,
                            Vec3::new(0.32, 0.1, 0.18),
                            0x90634f,
                        );
                    }
                }
            }
            2 => {
                wheel(b, post + Vec3::Y * 4.17, 1.38, 14);
                wheel(b, post + Vec3::new(-1.05, 2.36, 0.04), 0.69, 8);
                for dx in [-1.78, 1.78] {
                    let at = post + Vec3::new(dx, if dx > 0. { 2.45 } else { 3.41 }, -0.2);
                    b.rod(at, at + Vec3::Y * 6., 0.022, 0x685061);
                    b.oval(at, Vec3::new(0.18, 0.43, 0.15), 0x8f695c, 10);
                    b.oval(
                        at + Vec3::Z * 0.04,
                        Vec3::new(0.2, 0.15, 0.15),
                        0xb78d62,
                        10,
                    );
                }
            }
            3 => {
                rose(b, post + Vec3::Y * 3.73);
                for dx in [-1.65, 1.65] {
                    let p = post + Vec3::new(dx, 3.72, -0.06);
                    b.rod(p, p + Vec3::Y * 5., 0.024, 0x595381);
                    diamond(b, p, 0.24, 0.68, 0x826799, 0x363c72);
                    diamond(b, p + Vec3::Z * 0.045, 0.12, 0.41, 0xcc83ae, 0x665696);
                }
            }
            _ => {}
        }
    }
}
fn diamond(b: &mut Batch, p: Vec3, w: f32, h: f32, hi: u32, lo: u32) {
    let a = Vec3::X * w;
    let v = Vec3::Y * h;
    b.gradient([p - v, p + a, p + v, p - a], [Vec3::Z; 4], [lo, lo, hi, hi]);
}
fn banner(b: &mut Batch, p: Vec3, shade: u32) {
    let seam = blend(shade, 0xffcd73, 0.61);
    let bottom = p + Vec3::Y * 2.03;
    let v = Vec3::new;
    for (x, w, ink) in [
        (-0.7, 0.17, 0x733352),
        (-0.53, 1.06, 0x8d3f56),
        (0.53, 0.17, 0x682d50),
    ] {
        let at = bottom + Vec3::X * x;
        let tone = blend(shade, ink, 0.68);
        b.gradient(
            [
                at + Vec3::Y * x.abs(),
                at + v(w, (x + w).abs(), 0.),
                at + v(w, 5., 0.),
                at + Vec3::Y * 5.,
            ],
            [Vec3::Z; 4],
            [tone, tone, ink, ink],
        );
    }
    // The centre panel comes to a single point under a double stitched hem.
    b.quad(
        [
            bottom,
            bottom + v(0.53, 0.53, 0.),
            bottom + v(0., 0.54, 0.),
            bottom + v(-0.53, 0.53, 0.),
        ],
        Vec3::Z,
        blend(shade, 0x8d3f56, 0.68),
    );
    for side in [-1., 1.] {
        let edge = bottom + v(side * 0.596, 0.69, 0.047);
        b.rod(bottom + v(0., 0.094, 0.047), edge, 0.034, seam);
        b.rod(edge, edge + Vec3::Y * 4.36, 0.034, seam);
    }
    b.rod(
        bottom + v(-0.92, 5., 0.05),
        bottom + v(0.92, 5., 0.05),
        0.091,
        seam,
    );
    let medallion = bottom + v(0., 1.59, 0.047);
    diamond(b, medallion, 0.44, 0.82, seam, 0x8e565c);
    diamond(
        b,
        medallion + Vec3::Z * 0.037,
        0.26,
        0.57,
        0x672e58,
        0x77314f,
    );
    diamond(
        b,
        medallion + Vec3::Z * 0.071,
        0.126,
        0.24,
        0xe0ac67,
        0xa2695e,
    );
}
fn radial(i: f32, n: usize) -> Vec3 {
    let a = TAU * i / n as f32;
    Vec3::new(a.cos(), a.sin(), 0.)
}
fn band(b: &mut Batch, p: Vec3, r: f32, width: f32, tone: u32) {
    for i in 0..48 {
        let v = radial(i as f32, 48);
        let w = radial(i as f32 + 1., 48);
        b.quad(
            [
                p + v * (r - width),
                p + v * r,
                p + w * r,
                p + w * (r - width),
            ],
            Vec3::Z,
            tone,
        );
    }
}
fn wheel(b: &mut Batch, p: Vec3, r: f32, n: usize) {
    let edge = 0xb28a63;
    let brass = 0x926651;
    for i in 0..n {
        let a = radial(i as f32 - 0.235, n);
        let d = radial(i as f32 + 0.235, n);
        b.quad(
            [
                p + a * r * 0.97,
                p + a * r * 1.11,
                p + d * r * 1.11,
                p + d * r * 0.97,
            ],
            Vec3::Z,
            brass,
        );
        if i % 2 == 0 {
            b.rod(p, p + radial(i as f32, n) * r * 0.91, 0.077 * r, 0x7c5a55);
        }
    }
    band(b, p + Vec3::Z * 0.06, r, r * 0.19, brass);
    band(b, p + Vec3::Z * 0.08, r * 0.97, r * 0.047, edge);
    b.oval(p, r * Vec3::new(0.27, 0.27, 0.12), brass, 12);
    b.oval(
        p + Vec3::Z * r * 0.124,
        r * Vec3::new(0.137, 0.137, 0.06),
        edge,
        12,
    );
}
fn rose(b: &mut Batch, p: Vec3) {
    let rib = 0x48416c;
    let colors = [0x74477e, 0x364883, 0x5262a3, 0x5c498d];
    for i in 0..16 {
        let v = radial(i as f32, 16);
        let w = radial((i + 1) as f32, 16);
        let d = radial(i as f32 + 0.5, 16);
        b.gradient(
            [p + v * 0.27, p + v * 1.28, p + w * 1.28, p + w * 0.27],
            [Vec3::Z; 4],
            [0x894883, colors[i % 4], colors[(i + 1) % 4], 0x634b90],
        );
        b.rod(p, p + v * 1.32, 0.025, rib);
        let mid = p + Vec3::Z * 0.04;
        b.quad(
            [
                mid + d * 0.51,
                mid + v * 0.89,
                mid + d * 1.21,
                mid + w * 0.89,
            ],
            Vec3::Z,
            if i % 2 == 0 { 0xa76595 } else { 0x7183b5 },
        );
    }
    band(b, p + Vec3::Z * 0.05, 1.39, 0.126, rib);
    band(b, p + Vec3::Z * 0.068, 1.35, 0.023, 0xb98a87);
    band(b, p + Vec3::Z * 0.08, 0.51, 0.06, rib);
    b.oval(p, Vec3::new(0.32, 0.32, 0.09), 0x854f88, 16);
    diamond(b, p + Vec3::Z * 0.12, 0.174, 0.38, 0xf89dbd, 0xb15991);
}
