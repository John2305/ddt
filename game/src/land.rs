//! A shared lattice keeps the seams of independently rebuilt strips closed.
//! Relax a corner towards the solid quadrant by at most half a simulation cell.
use crate::{
    geo::*,
    shade::Glow,
    theme::{Theme, WorldStyle},
};
use bevy::prelude::*;
use ddt_core::Ground;

const CHUNK: usize = 40;
const FRONT: f32 = 1.;
const BACK: f32 = -1.;

#[derive(Default)]
pub struct Strips {
    parts: Vec<(u64, Option<Entity>)>,
    style: Option<WorldStyle>,
    pub rebuilt: usize,
}
fn tile(g: &Ground, x: i32, y: i32) -> u8 {
    if x < 0 || y < 0 || x >= g.width as i32 || y >= g.height as i32 {
        0
    } else {
        g.tiles[y as usize * g.width + x as usize]
    }
}
fn corner(g: &Ground, x: i32, y: i32) -> Vec2 {
    let f = |i, j| f32::from(tile(g, i, j) != 0);
    let (a, b, c, d) = (f(x - 1, y - 1), f(x, y - 1), f(x, y), f(x - 1, y));
    let dir = Vec2::new(b + c - a - d, c + d - a - b);
    let shift = if a + b + c + d == 1. {
        0.33
    } else if a + b + c + d == 3. {
        -0.33
    } else {
        0.
    };
    Vec2::new(x as f32, y as f32) * g.cell as f32
        + (dir * shift * g.cell as f32).clamp_length_max(0.024)
}
fn hash_strip(g: &Ground, idx: usize) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (g.width, g.height, g.cell.to_bits()).hash(&mut h);
    let a = (idx * CHUNK).saturating_sub(2);
    let b = ((idx + 1) * CHUNK + 2).min(g.width);
    for row in g.tiles.chunks_exact(g.width) {
        h.write(&row[a..b]);
    }
    h.finish()
}
impl Strips {
    pub fn invalidate(&mut self) {
        self.style = None;
    }
    pub fn draw(
        &mut self,
        g: &Ground,
        original: Option<&Ground>,
        style: WorldStyle,
        theme: &Theme,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        light: &Glow,
    ) {
        let count = g.width.div_ceil(CHUNK);
        while self.parts.len() > count {
            if let Some((_, Some(e))) = self.parts.pop() {
                commands.entity(e).despawn();
            }
        }
        self.parts.resize(count, (0, None));
        self.rebuilt = 0;
        for (k, (prev, entity)) in self.parts.iter_mut().enumerate() {
            let stamp = hash_strip(g, k);
            if stamp == *prev && self.style == Some(style) {
                continue;
            }
            self.rebuilt += 1;
            *prev = stamp;
            let b = strip(g, k, style, original, theme);
            if let Some(e) = entity.take() {
                commands.entity(e).despawn();
            }
            if !b.empty() {
                *entity = Some(
                    commands
                        .spawn((
                            Mesh3d(meshes.add(b.mesh())),
                            MeshMaterial3d(light.material.clone()),
                        ))
                        .id(),
                );
            }
        }
        self.style = Some(style);
    }
}

fn strip(
    g: &Ground,
    k: usize,
    style: WorldStyle,
    original: Option<&Ground>,
    theme: &Theme,
) -> Batch {
    let mut b = Batch::default();
    let colors = theme.palette;
    let table = theme.world == "suits";
    let cut = match theme.world.as_str() {
        "isles" => 0x457da2,
        "steps" => 0x655839,
        "pillars" => 0x493158,
        "bowl" => 0x964226,
        "kiln" => 0xad4a2d,
        "harbor" => 0x40818c,
        _ => 0x543129,
    };

    for x in (k * CHUNK) as i32..((k + 1) * CHUNK).min(g.width) as i32 {
        let mut depth = 0.;
        for y in (0..g.height as i32).rev() {
            let kind = tile(g, x, y);
            if kind == 0 {
                depth = 0.;
                continue;
            }
            let seed = (x as u32).wrapping_mul(7919) + y as u32;
            let rock = kind == 2;
            let top = tile(g, x, y + 1) == 0;
            let left = tile(g, x - 1, y) == 0;
            let right = tile(g, x + 1, y) == 0;
            let bottom = tile(g, x, y - 1) == 0;
            let exposed = top && original.is_some_and(|base| tile(base, x, y + 1) == 1);
            if exposed {
                let mut d = y + 1;
                while original.is_some_and(|base| tile(base, x, d) == 1) {
                    d += 1;
                }
                depth += (d - y - 1) as f32 * g.cell as f32;
            }
            let surface = g.surface_name(x as usize, y as usize);
            let stratum = match surface {
                "stone" | "hard" | "hard_soil" => 1,
                "bone" => 2,
                "ore" => 3,
                _ => 0,
            };
            let card = table && surface == "cardhouse";
            let grass = match surface {
                "moss" if theme.surface != "snow" => 0x5a883f,
                "sand" => 0xe4af64,
                _ => colors.grass,
            };
            let row = |d: f32| {
                let t = (d + 0.065 * (x as f32 * 0.072).sin()).max(0.);
                if rock {
                    colors.rock
                } else if card {
                    0xfceaca
                } else if theme.deep_room && (t >= 0.29 || stratum != 0) {
                    let seam = if top || bottom || left || right {
                        0.51
                    } else {
                        0.18 + 0.14 * (y as f32 * 0.97 + x as f32 * 0.24).sin()
                    };
                    blend(theme.strata.soil[stratum], theme.strata.seam[stratum], seam)
                } else if let Some(finish) = theme.table {
                    // Anchor each band to the original felt, so a fresh
                    // crater cannot grow a second decorated edge.
                    let z = finish.level - y as f32 * g.cell as f32;
                    if z < 0.32 {
                        finish.felt
                    } else if z < 1.08 {
                        finish.wood
                    } else {
                        colors.deep
                    }
                } else if exposed {
                    blend(cut, colors.deep, 0.3)
                } else if t < 0.15 {
                    blend(grass, colors.root, (t / 0.15).min(1.))
                } else if t < 0.32 {
                    blend(colors.root, colors.clay, (t - 0.15) / 0.17)
                } else {
                    blend(colors.clay, colors.deep, ((t - 0.32) * 0.83).min(1.))
                }
            };
            let layer = [
                row(depth + g.cell as f32),
                row(depth + g.cell as f32),
                row(depth),
                row(depth),
            ];
            depth += g.cell as f32;
            let pts = [
                corner(g, x, y),
                corner(g, x + 1, y),
                corner(g, x + 1, y + 1),
                corner(g, x, y + 1),
            ];
            let front = pts.map(|p| p.extend(FRONT));
            b.tag = if rock {
                2
            } else if card {
                -7
            } else if theme.table.is_some() {
                -9
            } else {
                1
            };
            b.gradient(front, [Vec3::Z; 4], layer);
            b.tag = 0;
            for (j, boundary) in [bottom, right, top, left].into_iter().enumerate() {
                if !boundary {
                    continue;
                }
                let a = pts[j];
                let z = pts[(j + 1) % 4];
                let d = (z - a).normalize_or_zero();
                let n = Vec3::new(d.y, -d.x, 0.);
                let smooth = |v: Vec2| {
                    if rock {
                        return n;
                    }
                    let q = (v / g.cell as f32).round().as_ivec2();
                    let mut r = Vec2::ZERO;
                    for i in -2..2 {
                        for j in -2..2 {
                            if tile(g, q.x + i, q.y + j) != 0 {
                                r -= Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                            }
                        }
                    }
                    let w = r.normalize_or_zero().extend(0.);
                    if w.dot(n) > 0.05 { w } else { n }
                };
                let (na, nz) = (smooth(a), smooth(z));
                let scar = !rock
                    && original.is_some_and(|base| match j {
                        0 => tile(base, x, y - 1) == 1,
                        1 => tile(base, x + 1, y) == 1,
                        2 => exposed,
                        _ => tile(base, x - 1, y) == 1,
                    });
                let color = if rock {
                    blend(colors.rock, 0xffffff, 0.13)
                } else if card {
                    0xf4e3c7
                } else if theme.deep_room && stratum != 0 {
                    theme.strata.seam[stratum]
                } else if let Some(finish) = theme.table
                    && !scar
                    && j == 2
                {
                    blend(finish.felt, colors.tips, 0.23)
                } else if scar {
                    cut
                } else if j == 2 || (top && na.y + nz.y > 0.96) {
                    grass
                } else {
                    colors.clay
                };
                let shade = blend(color, 0x14222d, 0.27);
                let mid = blend(color, 0xffffff, 0.11);
                let face = |p: Vec2, w: f32| p.extend(w);
                let band = |b: &mut Batch, near, far, c1, c2| {
                    b.gradient(
                        [face(a, near), face(a, far), face(z, far), face(z, near)],
                        [na, na, nz, nz],
                        [c1, c2, c2, c1],
                    )
                };
                band(&mut b, 0., BACK, mid, shade);
                if card {
                    band(&mut b, FRONT, 0., 0xfceace, 0xfaf1dd);
                } else if scar {
                    band(&mut b, 0.8, 0., color, mid);
                    band(&mut b, FRONT, 0.8, blend(cut, 0x14162c, 0.46), color);
                } else {
                    band(&mut b, FRONT, 0., color, mid);
                }
                if j == 2
                    && exposed
                    && !theme.deep_room
                    && !table
                    && x % 49 == 6
                    && y > 5
                    && tile(g, x, y - 3) == 1
                {
                    let pos = (a + z) * 0.5 - Vec2::Y * 0.18;
                    let q = Quat::from_rotation_z(0.4);
                    if x % 2 == 0 {
                        b.oval(
                            pos.extend(1.007),
                            Vec3::new(0.094, 0.096, 0.022),
                            0xf6bc45,
                            16,
                        );
                        b.oval(
                            pos.extend(1.023),
                            Vec3::new(0.072, 0.073, 0.015),
                            0xa25c28,
                            16,
                        );
                        b.oval(
                            pos.extend(1.04),
                            Vec3::new(0.062, 0.062, 0.011),
                            0xffcb52,
                            16,
                        );
                        b.block(pos.extend(1.052), Vec3::new(0.039, 0.039, 0.005), 0x8d461d);
                        b.rod(
                            pos.extend(1.055) + Vec3::new(-0.028, 0.043, 0.),
                            pos.extend(1.055) + Vec3::new(0.01, 0.049, 0.),
                            0.007,
                            0xffffc6,
                        );
                    } else {
                        for sign in [-1., 1.] {
                            let tip = pos.extend(1.02) + q * Vec3::X * 0.087 * sign;
                            b.rod(pos.extend(1.02), tip, 0.023, 0xf7d2a1);
                            for dy in [-0.024, 0.024] {
                                b.oval(tip + q * Vec3::Y * dy, Vec3::splat(0.029), 0xffe8bf, 8);
                            }
                        }
                    }
                }
                if (j == 2 && !rock) && !exposed && !table && !matches!(style, WorldStyle::Letters)
                {
                    let mid = face((a + z) * 0.5, -0.55 + hash(seed) * 0.43);
                    if x % 2 == 0 {
                        let tint = blend(colors.grass, colors.tips, hash(seed + 17));
                        b.sway = 96;
                        b.tilted(
                            mid,
                            Vec3::new(0.085, 0.025 + 0.08 * hash(seed + 15), 0.09),
                            Quat::from_rotation_z(hash(seed + 28) - 0.5),
                            tint,
                            6,
                        );
                        b.sway = 0;
                    }
                    if hash(seed + 509) > 0.923 {
                        let mid = face((a + z) * 0.5, 0.57 + hash(seed + 88) * 0.37);
                        for j in 0..4 {
                            let angle = j as f32 * 0.52 - 0.94 + hash(seed + 95) * 0.37;
                            let leaf = mid + Vec3::new(-angle * 0.064, 0.02, 0.);
                            b.sway = 70;
                            b.tilted(
                                leaf,
                                Vec3::new(0.035, 0.065 + 0.072 * hash(seed + j), 0.043),
                                Quat::from_rotation_z(angle),
                                blend(colors.grass, colors.tips, 0.62),
                                8,
                            );
                        }
                        b.sway = 0;
                    }
                }
                if j == 2 && y > 2 && !rock && !exposed && !table && hash(seed + 111) > 0.89 {
                    let p = (a + z) * 0.5;
                    let mut r = p.extend(FRONT + 0.004);
                    for j in 1..=4 {
                        let t = r + Vec3::new(
                            hash(seed + j) * 0.08 - 0.04,
                            -hash(seed + j + 7) * 0.08 - 0.025,
                            0.,
                        );
                        if tile(
                            g,
                            (t.x / g.cell as f32) as i32,
                            (t.y / g.cell as f32) as i32,
                        ) == 0
                        {
                            break;
                        }
                        b.rod(r, t, 0.017 - j as f32 * 0.002, colors.root);
                        r = t;
                    }
                }
                if j == 2
                    && !exposed
                    && !table
                    && x % 53 == 6
                    && y > 2
                    && tile(g, x, y + 2) == 0
                    && !rock
                {
                    // Occasional stones on the back of the ledge.
                    b.oval(
                        face((a + z) * 0.5, -0.84),
                        Vec3::new(0.23, 0.14, 0.16),
                        colors.rock,
                        10,
                    );
                }
            }
            if !rock && !table && depth > 0.35 && hash(seed) > 0.990 {
                let r = 0.023 + hash(seed + 1).powi(3) * 0.126;
                if theme.deep_room && stratum == 2 && hash(seed + 6) > 0.68 {
                    let p = front[0] + Vec3::Z * 0.019;
                    let axis = Quat::from_rotation_z(hash(seed + 2) * 2.6) * Vec3::X;
                    let cross = Vec3::new(-axis.y, axis.x, 0.);
                    for sign in [-1., 1.] {
                        let end = p + axis * (0.098 * sign);
                        b.rod(p, end, 0.023, 0xe1bc9b);
                        for side in [-1., 1.] {
                            b.oval(
                                end + cross * (side * 0.022),
                                Vec3::splat(0.032),
                                0xf3d6b2,
                                6,
                            );
                        }
                    }
                    continue;
                }
                if theme.deep_room && stratum == 3 {
                    b.emission = 88;
                    for j in 0..3 {
                        let v = Quat::from_rotation_z(hash(seed + j) * 2. - 1.) * Vec3::Y;
                        b.taper(
                            front[0] + Vec3::Z * 0.022,
                            front[0] + v * (0.073 + r) + Vec3::Z * 0.053,
                            0.044,
                            0.001,
                            blend(0x40c8c9, 0xb6f4e9, hash(seed + 3 * j)),
                        );
                    }
                    b.emission = 0;
                    continue;
                }
                let color = if theme.deep_room {
                    theme.strata.soil[stratum]
                } else {
                    blend(colors.clay, colors.deep, hash(seed + 3))
                };
                b.tilted(
                    front[0],
                    Vec3::new(r * 1.38, r * 0.71, r * 0.37),
                    Quat::from_rotation_z(hash(seed + 6) - 0.5),
                    blend(color, 0xf2d8ae, 0.19),
                    8,
                );
            }
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_excavation_and_lattice_error() {
        let r = ddt_core::Rules::default();
        let mut g = Ground::new(&r, &r.duel);
        let before: Vec<_> = (0..g.width.div_ceil(CHUNK))
            .map(|k| hash_strip(&g, k))
            .collect();
        for i in 0..g.tiles.len() {
            let (x, y) = ((i % g.width) as f32, (i / g.width) as f32);
            if Vec2::new(x - 142., y - 78.).length() < 11. {
                g.tiles[i] = 0;
            }
        }
        assert_eq!(
            before
                .iter()
                .enumerate()
                .filter(|(k, h)| hash_strip(&g, *k) != **h)
                .count(),
            1
        );
        for x in 0..=g.width as i32 {
            for y in 0..=g.height as i32 {
                let original = Vec2::new(x as f32, y as f32) * g.cell as f32;
                assert!(corner(&g, x, y).distance(original) < 0.03);
            }
        }
    }
}
