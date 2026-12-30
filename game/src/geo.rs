//! Batched geometry sharing the small vertex format of the model kit.
use crate::voxel::{FACING, TINT, TRAIT};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

pub fn hash(mut x: u32) -> f32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    ((x ^ (x >> 16)) & 65535) as f32 / 65535.
}
pub fn rgb(c: u32) -> Vec3 {
    Vec3::new(
        (c >> 16 & 255) as f32,
        (c >> 8 & 255) as f32,
        (c & 255) as f32,
    ) / 255.
}
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    let [r, g, b] = (rgb(a).lerp(rgb(b), t).clamp(Vec3::ZERO, Vec3::ONE) * 255.)
        .to_array()
        .map(|x| x.round() as u32);
    r << 16 | g << 8 | b
}
#[derive(Default)]
pub struct Batch {
    pos: Vec<[f32; 3]>,
    normal: Vec<[i8; 4]>,
    colors: Vec<[u8; 4]>,
    traits: Vec<[u8; 4]>,
    indices: Vec<u32>,
    pub tag: i8,
    pub emission: u8,
    pub sway: u8,
    pub gloss: u8,
}
impl Batch {
    pub fn mesh(self) -> Mesh {
        use bevy::mesh::VertexAttributeValues::*;
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(FACING, Snorm8x4(self.normal))
        .with_inserted_attribute(TINT, Unorm8x4(self.colors))
        .with_inserted_attribute(TRAIT, Unorm8x4(self.traits))
        .with_inserted_indices(Indices::U32(self.indices))
    }
    pub fn empty(&self) -> bool {
        self.pos.is_empty()
    }
    pub fn point(&mut self, p: Vec3, n: Vec3, c: u32) -> u32 {
        let i = self.pos.len() as u32;
        self.pos.push(p.to_array());
        let [x, y, z] = (n.normalize_or_zero() * 127.)
            .round()
            .to_array()
            .map(|s| s as i8);
        self.normal.push([x, y, z, self.tag]);
        self.colors
            .push([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        self.traits
            .push([255, self.emission, self.sway, self.gloss]);
        i
    }
    fn join(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.indices.extend([a, b, c, c, d, a]);
    }
    pub fn quad(&mut self, v: [Vec3; 4], n: Vec3, c: u32) {
        self.gradient(v, [n; 4], [c; 4]);
    }
    pub fn gradient(&mut self, v: [Vec3; 4], n: [Vec3; 4], c: [u32; 4]) {
        let start = self.pos.len() as u32;
        for k in 0..4 {
            self.point(v[k], n[k], c[k]);
        }
        self.join(start, start + 1, start + 2, start + 3);
    }
    pub fn block(&mut self, p: Vec3, size: Vec3, c: u32) {
        let h = size * 0.5;
        for (n, u, v) in [
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::Y, Vec3::Z, Vec3::X),
        ] {
            for sign in [-1., 1.] {
                let a = p + n * h * sign;
                let u = u * h * sign;
                let v = v * h;
                self.quad([a - u - v, a + u - v, a + u + v, a - u + v], n * sign, c);
            }
        }
    }
    pub fn oval(&mut self, p: Vec3, r: Vec3, c: u32, steps: u32) {
        self.tilted(p, r, Quat::IDENTITY, c, steps);
    }
    pub fn tilted(&mut self, p: Vec3, r: Vec3, q: Quat, c: u32, steps: u32) {
        let start = self.pos.len() as u32;
        let rings = (steps / 2).max(3);
        for j in 0..=rings {
            let (y, rho) = ((j as f32 / rings as f32 - 0.5) * std::f32::consts::PI).sin_cos();
            for i in 0..steps {
                let (x, z) = (i as f32 * std::f32::consts::TAU / steps as f32).sin_cos();
                let dir = Vec3::new(x * rho, y, z * rho);
                self.point(p + q * (r * dir), q * (dir / r), c);
                if j > 0 {
                    let a = start + (j - 1) * steps + i;
                    let b = start + (j - 1) * steps + (i + 1) % steps;
                    self.join(a, b, b + steps, a + steps);
                }
            }
        }
    }
    /// A tapered shaft between rounded joints. The two radii follow the
    /// same surface normals so the shaft stays solid through each bend.
    pub fn taper(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, c: u32) {
        let d = b - a;
        let Some(axis) = d.try_normalize() else {
            return;
        };
        let q = Quat::from_rotation_arc(Vec3::Y, axis);
        let start = self.pos.len() as u32;
        let slope = (ra - rb) / d.length();
        const N: u32 = 10;
        for (p, r) in [(a, ra), (b, rb)] {
            for i in 0..N {
                let (x, z) = (i as f32 * std::f32::consts::TAU / N as f32).sin_cos();
                self.point(
                    p + q * Vec3::new(x * r, 0., z * r),
                    q * Vec3::new(x, slope, z),
                    c,
                );
            }
        }
        for i in 0..N {
            let j = start + i;
            let k = start + (i + 1) % N;
            self.join(j, k, k + N, j + N);
        }
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: u32) {
        let d = b - a;
        if d.length_squared() < 1e-9 {
            return;
        }
        self.tilted(
            (a + b) * 0.5,
            Vec3::new(r, d.length() * 0.5 + r * 0.4, r),
            Quat::from_rotation_arc(Vec3::Y, d.normalize()),
            c,
            8,
        );
    }
}
