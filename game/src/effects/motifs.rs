//! Small physical effects shared by the encounters. The simulation supplies
//! points in the x/y plane. Positive depth places a graphic in front of a unit.
use super::*;

pub(super) fn star(b: &mut Batch, p: Vec3, r: f32, col: u32) {
    if r < 0.004 {
        return;
    }
    b.rod(p - Vec3::Y * r, p + Vec3::Y * r, r * 0.19, col);
    b.rod(
        p - Vec3::X * r * 0.76,
        p + Vec3::X * r * 0.76,
        r * 0.18,
        col,
    );
}
pub(super) fn ring(b: &mut Batch, p: Vec3, r: f32, thick: f32, tilt: f32, col: u32) {
    if r < 0.01 || thick <= 0.001 {
        return;
    }
    let corner = |j: usize, d: f32| {
        let a = j as f32 * TAU / 40.;
        p + (r + d) * Vec3::new(a.cos(), a.sin() * tilt.cos(), a.sin() * tilt.sin())
    };
    let n = Vec3::new(0., -tilt.sin(), tilt.cos());
    for j in 0..40 {
        b.quad(
            [
                corner(j, 0.),
                corner(j, thick),
                corner(j + 1, thick),
                corner(j + 1, 0.),
            ],
            n,
            col,
        )
    }
}
pub(super) fn rays(b: &mut Batch, p: Vec3, t: f32, r: f32, color: u32) {
    if !(0. ..0.42).contains(&t) {
        return;
    }
    let f = t / 0.42;
    let old = b.emission;
    b.emission = 204;
    for i in 0..11 {
        let a = i as f32 * TAU / 11.;
        let dir = Vec3::new(a.cos(), a.sin(), 0.05) * r;
        let k = f.sqrt() * (0.64 + 0.45 * hash(i + 12));
        let a = p + dir * (k - (1. - f) * 0.31).max(0.);
        let end = p + dir * (k + 0.08);
        b.rod(
            a,
            end,
            (1. - f) * 0.037 + 0.004,
            if i % 3 == 0 { 0xfff7ca } else { color },
        );
    }
    b.emission = old;
}
pub(super) fn lash(b: &mut Batch, a: Vec3, z: Vec3, width: f32, col: u32) {
    if width <= 0.0001 {
        return;
    }
    let d = z - a;
    let n = Vec3::new(-d.y, d.x, 0.).normalize_or_zero() * width;
    b.quad([a - n, z - n * 0.45, z + n * 0.45, a + n], Vec3::Z, col);
    let l = Vec3::Z * 0.008;
    b.quad(
        [
            a + l - n * 0.42,
            z + l - n * 0.14,
            z + l + n * 0.14,
            a + l + n * 0.42,
        ],
        Vec3::Z,
        0xfff9cd,
    );
}
pub(super) fn mark(b: &mut Batch, at: Vec2, r: f32, t: f32, col: u32) {
    let p = at.extend(0.) + Vec3::Y * 0.04;
    let old = b.emission;
    b.emission = 160;
    for i in 0..16 {
        let point = |j: f32| {
            let a = j * TAU / 16. + t * 1.3;
            p + Vec3::new(a.cos() * r, 0., a.sin() * 0.76)
        };
        b.rod(point(i as f32), point(i as f32 + 0.7), 0.026, col);
    }
    b.emission = old;
}
