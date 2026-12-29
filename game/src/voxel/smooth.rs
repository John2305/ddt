//! A surface net on the dual lattice. Each change from solid to air owns
//! one quad. Relax the shared corners before calculating normals and culling.
//! The palette, pivots, clips and mesh layout are the same as for blocks.
use super::*;

pub fn smooth_meshes(m: &Model, palette: &Palette, cut: Cut) -> Vec<Mesh> {
    let block = Block::new(m, cut.grounded);
    m.parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if cut.faces == Faces::Front {
                return carpet(p, palette);
            }
            if (p.size == [1; 3]
                || matches!(
                    m.name.as_str(),
                    "dust_s"
                        | "smoke_s"
                        | "puff_s"
                        | "spore"
                        | "ember"
                        | "petal"
                        | "leaf_a"
                        | "leaf_b"
                ))
                && p.cells.iter().any(|&c| c != 0)
            {
                return bead(p, palette);
            }
            let mut net = Net::new(p, palette);
            net.relax();
            let mut mesh = net.finish(m.rest(i) - p.pivot, &block, p, cut);
            if i == 0 {
                let design = match m.name.as_str() {
                    "bomb_1" => 1,
                    "bomb_2" => 2,
                    "bomb_3" => 3,
                    "pot_a" => 4,
                    "pot_b" => 5,
                    "egg_a" | "egg_b" | "egg_c" => 6,
                    "pillar_a" | "pillar_b" | "pillar_c" => 7,
                    "pod_1" | "pod_2" => 8,
                    _ => 0,
                };
                if design != 0
                    && let Some(bevy::mesh::VertexAttributeValues::Snorm8x4(ns)) =
                        mesh.attribute_mut(FACING)
                {
                    for n in ns {
                        n[3] = design;
                    }
                }
            }
            mesh
        })
        .collect()
}

impl Builder {
    fn vertex(&mut self, pos: Vec3, n: Vec3, color: Vec4, sky: f32, sway: f32, gloss: u8) {
        let [x, y, z] = (n * 127.).round().to_array().map(|a| a as i8);
        let [r, g, b, l] = color.round().to_array().map(|a| a as u8);
        self.places.push((pos / TILE).to_array());
        self.facing.push([x, y, z, 0]);
        self.tints.push([r, g, b, 255]);
        self.traits.push([
            (sky * 255.) as u8,
            l,
            (sway * pos.y / TILE * 255.) as u8,
            gloss,
        ]);
    }
}

fn pigment(palette: &Palette, c: u8) -> Vec4 {
    Vec3::from(palette.ink(c).map(f32::from)).extend(palette.glow[c as usize] * 127.5)
}

// Even a single grain has a round silhouette.
fn bead(p: &Part, palette: &Palette) -> Mesh {
    let mut out = Builder::default();
    let colors: Vec<_> = p
        .cells
        .iter()
        .filter(|&&c| c != 0)
        .map(|&c| pigment(palette, c))
        .collect();
    let color = colors.iter().copied().sum::<Vec4>() / colors.len() as f32;
    let size = IVec3::from(p.size).as_vec3();
    for side in 0..6 {
        let k = side / 2;
        let u = (k + if side % 2 == 1 { 1 } else { 2 }) % 3;
        let v = 3 - k - u;
        for j in 0..=5 {
            for i in 0..=5 {
                let mut n = Vec3::ZERO;
                n[k] = if side % 2 == 1 { 1. } else { -1. };
                n[u] = i as f32 * 2. / 5. - 1.;
                n[v] = j as f32 * 2. / 5. - 1.;
                let n = n.normalize();
                let a = out.places.len() as u32;
                out.vertex(
                    size * (Vec3::splat(0.5) + n * 0.53) - p.pivot,
                    n,
                    color,
                    1.,
                    0.,
                    130,
                );
                if i < 5 && j < 5 {
                    out.order.extend([a, a + 1, a + 7, a, a + 7, a + 6]);
                }
            }
        }
    }
    out.build()
}

// A continuous carpet. Keep the perimeter exactly level to meet differently
// rotated neighbours without cracks. Small tufts raise only the interior.
fn carpet(p: &Part, palette: &Palette) -> Mesh {
    let [w, h, d] = p.size;
    let mut out = Builder::default();
    let nx = w.div_euclid(2).max(1);
    let nz = d.div_euclid(2).max(1);
    for j in 0..=nz {
        for i in 0..=nx {
            let x = (i * w) as f32 / nx as f32;
            let z = (j * d) as f32 / nz as f32;
            let mut ink = Vec4::ZERO;
            let mut height = 0.;
            for dz in -1..1 {
                for dx in -1..1 {
                    let a = (x as i32 + dx).clamp(0, w - 1);
                    let b = (z as i32 + dz).clamp(0, d - 1);
                    if let Some(y) = (0..h).rev().find(|&y| p.cell([a, y, b]) != 0) {
                        ink += pigment(palette, p.cell([a, y, b])) * 0.25;
                        height += ((y + 1) as f32 - p.pivot.y) * 0.25;
                    }
                }
            }
            let edge = i == 0 || i == nx || j == 0 || j == nz;
            let pos = Vec3::new(
                x - p.pivot.x,
                if edge { 0. } else { height * 0.45 },
                z - p.pivot.z,
            );
            out.vertex(pos, Vec3::Y, ink, 1., 0., 0);
            if i < nx && j < nz {
                let a = (i + j * (nx + 1)) as u32;
                let b = a + nx as u32 + 1;
                out.order.extend([a, b, b + 1, a, b + 1, a + 1]);
            }
        }
    }
    out.build()
}

#[derive(Default)]
struct Node {
    home: Vec3,
    pos: Vec3,
    normal: Vec3,
    color: Vec4,
    count: f32,
    sum: Vec3,
}

#[derive(Default)]
struct Net {
    nodes: Vec<Node>,
    faces: Vec<[usize; 4]>,
}
impl Net {
    fn new(p: &Part, palette: &Palette) -> Self {
        let mut net = Self::default();
        let [w, h, d] = p.size;
        let mut table = vec![usize::MAX; ((w + 1) * (h + 1) * (d + 1)) as usize];
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let cell = [x, y, z];
                    let c = p.cell(cell);
                    if c == 0 {
                        continue;
                    }
                    let color = pigment(palette, c);
                    for (side, dir) in SIDES.into_iter().enumerate() {
                        if p.cell(std::array::from_fn(|i| cell[i] + dir[i])) != 0 {
                            continue;
                        }
                        let k = side / 2;
                        let u = (k + if side % 2 == 1 { 1 } else { 2 }) % 3;
                        let v = 3 - k - u;
                        let face = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[a, b]| {
                            let mut q = cell;
                            q[k] += (side % 2) as i32;
                            q[u] += a;
                            q[v] += b;
                            let slot =
                                &mut table[(q[0] + (w + 1) * (q[2] + (d + 1) * q[1])) as usize];
                            if *slot == usize::MAX {
                                *slot = net.nodes.len();
                                let home = IVec3::from(q).as_vec3();
                                net.nodes.push(Node {
                                    home,
                                    pos: home,
                                    ..default()
                                });
                            }
                            let n = &mut net.nodes[*slot];
                            n.color += color;
                            n.count += 1.;
                            *slot
                        });
                        net.faces.push(face);
                    }
                }
            }
        }
        net
    }

    fn relax(&mut self) {
        let nodes = &mut self.nodes;
        // Shorter diffusion on wires, stamens and slivers of broken shells.
        let small = nodes.len() < 90;
        for _ in 0..if small { 2 } else { 6 } {
            for &[a, b, c, d] in &self.faces {
                let ac = nodes[a].pos + nodes[c].pos;
                let bd = nodes[b].pos + nodes[d].pos;
                nodes[a].sum += bd;
                nodes[c].sum += bd;
                nodes[b].sum += ac;
                nodes[d].sum += ac;
            }
            for n in &mut *nodes {
                let target = n.sum * (0.5 / n.count);
                let next = n.pos.lerp(target, if small { 0.48 } else { 0.72 });
                n.pos = n.home + (next - n.home).clamp_length_max(if small { 0.42 } else { 1.15 });
                n.sum = Vec3::ZERO;
            }
        }
        for &face in &self.faces {
            let [a, b, c, d] = face.map(|i| nodes[i].pos);
            let normal = (c - a).cross(d - b);
            for i in face {
                nodes[i].normal += normal;
            }
        }
        // A second pass over the one-ring removes the last lighting ridges.
        for &face in &self.faces {
            let normal: Vec3 = face.iter().map(|&i| nodes[i].normal).sum();
            for i in face {
                nodes[i].sum += normal;
            }
        }
        for n in &mut *nodes {
            n.normal = (n.normal + n.sum * (0.55 / n.count))
                .try_normalize()
                .unwrap_or(Vec3::Y);
            n.color /= n.count;
            n.sum = Vec3::ZERO;
        }
        // Keep the painted motifs in focus without hard seams in the lighting.
        for &[a, b, c, d] in &self.faces {
            let ac = (nodes[a].color + nodes[c].color).truncate();
            let bd = (nodes[b].color + nodes[d].color).truncate();
            nodes[a].sum += bd;
            nodes[c].sum += bd;
            nodes[b].sum += ac;
            nodes[d].sum += ac;
        }
        for n in nodes {
            let rgb = n.color.truncate();
            n.color = (rgb + (rgb - n.sum * (0.5 / n.count)) * 0.85).extend(n.color.w);
        }
    }

    fn finish(&self, origin: Vec3, block: &Block, p: &Part, cut: Cut) -> Mesh {
        let nodes = &self.nodes;
        let mut out = Builder::default();
        let mut index = vec![u32::MAX; nodes.len()];
        let view = Vec3::new(0., 0.36, 0.93);
        let sun = Vec3::new(-0.52, 0.66, 0.54);
        for &face in &self.faces {
            let [a, b, c, d] = face.map(|i| nodes[i].pos);
            let normal = (c - a).cross(d - b);
            if cut.faces == Faces::Upright
                && normal.dot(view) < 0.
                && normal.y < 0.
                && normal.dot(sun) < 0.
            {
                continue;
            }
            let [ia, ib, ic, id] = face.map(|i| {
                if index[i] == u32::MAX {
                    index[i] = out.places.len() as u32;
                    let n = &nodes[i];
                    let from = origin + n.pos + n.normal * 0.48;
                    let (u, v) = n.normal.any_orthonormal_pair();
                    let mut dark = 0.;
                    for [x, y] in [
                        [0.72, 0.],
                        [-0.72, 0.],
                        [0., 0.72],
                        [0., -0.72],
                        [0.38, 0.38],
                        [-0.38, 0.38],
                        [0.38, -0.38],
                        [-0.38, -0.38],
                    ] {
                        let ray = u * x + v * y + n.normal * f32::sqrt(1. - x * x - y * y);
                        dark += block.shade(from, ray);
                    }
                    let sky = 1. - 0.67 * dark / 8.;
                    out.vertex(
                        n.pos - p.pivot,
                        n.normal,
                        n.color,
                        sky,
                        cut.sway,
                        if cut.sway > 0. { 60 } else { 180 },
                    );
                }
                index[i]
            });
            if a.distance_squared(c) < b.distance_squared(d) {
                out.order.extend([ia, ib, ic, ia, ic, id]);
            } else {
                out.order.extend([ib, ic, id, ib, id, ia]);
            }
        }
        out.build()
    }
}
