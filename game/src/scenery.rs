//! Deep scenery has real depth. The far domes, the middle ridge and the
//! plants behind the stage slide at different rates under a long lens.
use crate::{
    geo::*,
    props::Kit,
    shade::Glow,
    theme::{Palette, Theme, WorldStyle},
    voxel,
};
use bevy::{light::NotShadowCaster, prelude::*};
use std::f32::consts::TAU;
mod temple;
mod tower;

#[derive(Default)]
pub struct Vista {
    style: Option<(WorldStyle, usize)>,
    layers: Vec<(Entity, f32, f32)>,
    pendant: Option<(Entity, Vec3)>,
}
impl Vista {
    pub fn invalidate(&mut self) {
        self.style = None;
    }
    pub fn prepare(
        &mut self,
        style: WorldStyle,
        stage: usize,
        theme: &Theme,
        kit: &Kit,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        glow: &Glow,
    ) {
        if self.style == Some((style, stage)) {
            return;
        }
        for (e, _, _) in self.layers.drain(..) {
            commands.entity(e).despawn();
        }
        self.style = Some((style, stage));
        self.pendant = None;
        let authored = theme.layers.iter().any(|l| {
            l.items
                .iter()
                .any(|(n, _)| kit.library.models.contains_key(n))
        });
        for idx in 0..4 {
            let batch = if idx > 0 && authored {
                if style != WorldStyle::Temple || stage == 0 || idx != 2 {
                    continue;
                }
                temple::ruins(stage)
            } else {
                backdrop(style, stage, idx, theme, authored)
            };
            if !batch.empty() {
                let entity = commands
                    .spawn((
                        Mesh3d(meshes.add(batch.mesh())),
                        MeshMaterial3d(glow.material.clone()),
                        NotShadowCaster,
                    ))
                    .id();
                self.layers.push((
                    entity,
                    [
                        if matches!(
                            style,
                            WorldStyle::Tower | WorldStyle::Harbor | WorldStyle::Kiln
                        ) {
                            -78.
                        } else {
                            -55.
                        },
                        -28.,
                        -13.,
                        -4.,
                    ][idx as usize],
                    [0., 0.47, 0.74, 0.94][idx as usize],
                ));
            }
        }
        // A cool shadow underneath the rear lip keeps the far plants out of excavations.
        let mut ledge = Batch::default();
        let p = theme.palette;
        let v = Vec3::new;
        ledge.tag = 3;
        let base = blend(p.deep, p.foliage, 0.6);
        ledge.gradient(
            [
                v(-32., -22., 0.),
                v(32., -22., 0.),
                v(32., -0.015, 0.),
                v(-32., -0.015, 0.),
            ],
            [Vec3::Z; 4],
            [p.deep, p.deep, base, base],
        );
        // Scallop the far silhouette to soften the cut behind deep craters.
        for i in 0..128u32 {
            let x = -32. + i as f32 * 0.5;
            let tint = blend(base, p.foliage, 0.13 + hash(i + 814) * 0.2);
            ledge.oval(
                v(x, -0.21 + hash(i + 32) * 0.09, 0.03),
                v(0.52, 0.18 + hash(i + 52) * 0.23, 0.12),
                tint,
                8,
            );
        }
        if theme.world == "bowl" {
            // The ridge behind the gully descends into the valley. A flat
            // strip would make the pit read like a wall across the screen.
            ledge = Batch::default();
            ledge.tag = 3;
            for i in 0..112u32 {
                let x = -28. + i as f32 * 0.5;
                let ridge = |x: f32| {
                    -0.23 - 2.7 * (1. - (x.abs() / 8.).min(1.)).powf(1.18)
                        + 0.11 * (x * 2.6).sin()
                        + 0.08 * (x * 0.87).sin()
                };
                let tint = blend(p.clay, p.hills, 0.68);
                ledge.gradient(
                    [
                        v(x, -24., 0.),
                        v(x + 0.5, -24., 0.),
                        v(x + 0.5, ridge(x + 0.5), 0.),
                        v(x, ridge(x), 0.),
                    ],
                    [Vec3::Z; 4],
                    [p.deep, p.deep, tint, tint],
                );
                ledge.oval(
                    v(x, ridge(x) - 0.16, 0.07),
                    v(0.51, 0.24, 0.14),
                    blend(tint, p.clay, hash(i + 51) * 0.24),
                    10,
                );
            }
        }
        let back = commands
            .spawn((
                Mesh3d(meshes.add(ledge.mesh())),
                MeshMaterial3d(glow.material.clone()),
                NotShadowCaster,
            ))
            .id();
        self.layers.push((back, -1.31, 1.));
        for layer in &theme.layers {
            use bevy::mesh::VertexAttributeValues::{Snorm8x4, Unorm8x4};
            let mut models = std::collections::HashMap::<String, Vec<Handle<Mesh>>>::new();
            let root = commands
                .spawn((Transform::IDENTITY, Visibility::default()))
                .id();
            self.layers.push((root, layer.z, layer.scroll));
            if let Some(level) = layer.waterline {
                let moon = theme
                    .layers
                    .iter()
                    .flat_map(|l| &l.items)
                    .find(|(name, _)| name == "crescent")
                    .map_or(12., |(_, t)| t.x);
                let mut water = Batch::default();
                water.tag = -11;
                water.gradient(
                    [
                        v(-45., -10., 0.),
                        v(45., -10., 0.),
                        v(45., 0., 0.),
                        v(-45., 0., 0.),
                    ],
                    [Vec3::Z; 4],
                    [p.deep, p.deep, p.grass, p.grass],
                );
                commands.spawn((
                    Mesh3d(meshes.add(water.mesh())),
                    MeshMaterial3d(glow.material.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(moon - 12., level, -0.6),
                    ChildOf(root),
                ));
            }
            if matches!(style, WorldStyle::Tower | WorldStyle::Kiln)
                || theme.world == "isles" && layer.z > -6.
            {
                let supports = if style == WorldStyle::Kiln {
                    kiln_terrace(layer, p)
                } else if style == WorldStyle::Tower {
                    foundations(layer, stage)
                } else {
                    let mut b = Batch::default();
                    b.tag = 3;
                    for (name, t) in &layer.items {
                        if name == "snow_fir" {
                            b.oval(v(t.x - 12., t.y - 0.11, 0.), v(0.81, 0.28, 0.4), p.root, 14);
                            b.oval(
                                v(t.x - 12., t.y + 0.025, 0.),
                                v(0.87, 0.16, 0.46),
                                p.tips,
                                14,
                            );
                        }
                    }
                    b
                };
                if !supports.empty() {
                    commands.spawn((
                        Mesh3d(meshes.add(supports.mesh())),
                        MeshMaterial3d(glow.material.clone()),
                        NotShadowCaster,
                        Transform::IDENTITY,
                        ChildOf(root),
                    ));
                }
            }
            for (copy, (name, item)) in layer.items.iter().enumerate() {
                if style == WorldStyle::Tower && stage > 0 && name == "orrery" {
                    continue;
                }
                let Some(model) = kit.library.models.get(name) else {
                    continue;
                };
                let stone = style == WorldStyle::Letters;
                let glyph = matches!(
                    name.as_str(),
                    "door_plus" | "wall_dash" | "wall_bar" | "hall_hash" | "stairs_gt"
                );
                let step = if style == WorldStyle::Orchard
                    && matches!(name.as_str(), "windmill" | "pickets" | "bushel")
                    || stone && (glyph || name == "torch")
                    || theme.table.is_some()
                    || matches!(style, WorldStyle::Harbor | WorldStyle::Kiln)
                    || theme.world == "mound" && matches!(name.as_str(), "pickets" | "bushel")
                    || matches!(
                        name.as_str(),
                        "crescent" | "star_field" | "orrery" | "sail_mill"
                    ) {
                    1
                } else if theme.smooth {
                    if layer.z < -10. && name != "pippin" {
                        3
                    } else {
                        2
                    }
                } else {
                    1
                };
                let handles = models.entry(name.clone()).or_insert_with(|| {
                    let build = if theme.smooth {
                        voxel::smooth_meshes
                    } else {
                        voxel::meshes
                    };
                    let reduced = coarse(model, step);
                    let mut parts = build(&reduced, &kit.library.palette, voxel::Cut::ALL);
                    for mesh in &mut parts {
                        if let Some(Snorm8x4(values)) = mesh.attribute_mut(voxel::FACING) {
                            for n in values {
                                n[3] = if theme.table.is_some() {
                                    if name == "card_lamp" { 10 } else { 9 }
                                } else if matches!(style, WorldStyle::Harbor | WorldStyle::Kiln) {
                                    11
                                } else if stone {
                                    match name.as_str() {
                                        "torch" => 7,
                                        _ if glyph => 8,
                                        _ => 6,
                                    }
                                } else if layer.z < -45. {
                                    3
                                } else if layer.z < -15. {
                                    4
                                } else {
                                    5
                                };
                            }
                        }
                        if let Some(Unorm8x4(values)) = mesh.attribute_mut(voxel::TINT) {
                            for pixel in values {
                                let tone = rgb(layer.tone) * 255.;
                                let col =
                                    Vec3::new(pixel[0] as f32, pixel[1] as f32, pixel[2] as f32);
                                let mix = col.lerp(tone, layer.fog).as_uvec3();
                                *pixel = [mix.x as u8, mix.y as u8, mix.z as u8, 255];
                            }
                        }
                    }
                    parts.into_iter().map(|m| meshes.add(m)).collect()
                });
                let height = model
                    .parts
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        // The lamp hangs below its pivot. Other landmarks
                        // stand above theirs.
                        if name == "card_lamp" {
                            p.size[1] as f32
                        } else {
                            model.rest(i).y + p.size[1] as f32 - p.pivot.y
                        }
                    })
                    .fold(1., f32::max);
                let scale = voxel::TILE * item.z / height;
                let reflection = if stone
                    || matches!(style, WorldStyle::Harbor | WorldStyle::Kiln)
                    || copy % 2 == 0
                {
                    1.
                } else {
                    -1.
                };
                // Compress the far axis to prevent canopies projecting through the playing lane.
                let thickness = if name == "type_pier" { 0.51 } else { 1. };
                let size = Vec3::new(
                    scale * reflection * thickness,
                    scale,
                    scale.min(layer.z.abs() * 0.29) * thickness,
                );
                for (i, mesh) in handles.iter().enumerate() {
                    let place = Transform::from_translation(
                        Vec3::new(
                            item.x - 12.,
                            item.y
                                - if matches!(style, WorldStyle::Harbor | WorldStyle::Kiln) {
                                    0.
                                } else if layer.z < -18. && layer.z > -40. {
                                    1.52
                                } else if layer.z < -7. && layer.z > -18. {
                                    0.57
                                } else {
                                    0.
                                },
                            0.,
                        ) + model.rest(i) * size / voxel::TILE,
                    )
                    .with_scale(size * step as f32);
                    if name == "card_lamp"
                        && i == 0
                        && let Some(table) = theme.table
                    {
                        let mut cord = Batch::default();
                        cord.tag = 9;
                        let hook = place.translation - 0.11 * Vec3::Y;
                        cord.rod(hook, hook + 22. * Vec3::Y, 0.038, 0x956542);
                        commands.spawn((
                            Mesh3d(meshes.add(cord.mesh())),
                            MeshMaterial3d(glow.material.clone()),
                            NotShadowCaster,
                            ChildOf(root),
                        ));
                        self.pendant =
                            Some((root, place.translation - Vec3::Y * item.z * table.lamp_drop));
                    }
                    commands.spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(glow.material.clone()),
                        NotShadowCaster,
                        place,
                        ChildOf(root),
                    ));
                }
            }
        }
    }
    pub fn drift(
        &self,
        focus: Vec2,
        height: f32,
        clock: f32,
        commands: &mut Commands,
    ) -> Option<Vec3> {
        let mut bulb = None;
        for &(e, z, scroll) in &self.layers {
            let dx = 1. - scroll;
            let dy = if z > -2. {
                0.
            } else {
                (1. - scroll * 0.9) * 0.76
            };
            let offset = if z < -40. {
                (clock * 0.105).sin() * 1.2
            } else {
                0.
            };
            let transform = Transform::from_xyz(
                12. + (focus.x - 12.) * dx + offset,
                height + (focus.y - height - 1.3) * dy + z * 0.176327,
                z,
            );
            if let Some((parent, local)) = self.pendant
                && e == parent
            {
                bulb = Some(transform.transform_point(local));
            }
            commands.entity(e).insert(transform);
        }
        bulb
    }
}
fn backdrop(style: WorldStyle, stage: usize, layer: u32, theme: &Theme, authored: bool) -> Batch {
    let p = theme.palette;
    let mut b = Batch::default();

    let s = stage as u32 * 499;
    let v = Vec3::new;
    b.tag = 3;
    if layer == 0 {
        let z = if style == WorldStyle::Tower {
            blend(p.zenith, 0x11102f, stage as f32 * 0.23)
        } else {
            p.zenith
        };
        b.gradient(
            [
                v(-65., -6., -3.),
                v(65., -6., -3.),
                v(65., 12., -3.),
                v(-65., 12., -3.),
            ],
            [Vec3::Z; 4],
            [p.horizon, p.horizon, z, z],
        );
        b.quad(
            [
                v(-65., 12., -3.),
                v(65., 12., -3.),
                v(65., 82., -3.),
                v(-65., 82., -3.),
            ],
            Vec3::Z,
            z,
        );
        b.quad(
            [
                v(-65., -70., -3.),
                v(65., -70., -3.),
                v(65., -6., -3.),
                v(-65., -6., -3.),
            ],
            Vec3::Z,
            p.horizon,
        );
        if style == WorldStyle::Temple && stage > 0 {
            temple::sky(&mut b, stage);
        } else if !matches!(
            style,
            WorldStyle::Letters | WorldStyle::Harbor | WorldStyle::Kiln
        ) && theme.world != "suits"
            && !(style == WorldStyle::Tower && stage >= 2)
            && !(theme.world == "pillars" && theme.sky == "stars")
            && !(theme.world == "steps" && theme.sky == "rain")
        {
            let sun = v(
                -5.5 + stage as f32 * 2.,
                if style == WorldStyle::Tower {
                    4.6 - 1.35 * stage as f32
                } else {
                    6.
                },
                -0.5,
            );
            b.oval(
                sun,
                v(1.7, 1.7, 0.35),
                if style == WorldStyle::Tower {
                    0xffce8a
                } else {
                    0xfff8d8
                },
                44,
            );
        }
        if authored {
            return b;
        }
        for i in 0..23 {
            let pos = v(i as f32 * 3.7 - 40., 2.8 + hash(i + 2 + s) * 9., 0.);
            for j in 0..7 {
                let t = hash(i * 33 + j + s);
                b.oval(
                    pos + v(j as f32 * 0.6, t * 0.85, t),
                    v(1.1 + t, t + 0.2, 0.6),
                    blend(p.horizon, 0xffffff, 0.54),
                    14,
                );
            }
        }
    } else if layer == 1 || layer == 2 {
        let far = layer == 1;
        let c = if far { p.far } else { p.hills };
        let w = if far { 5. } else { 3.5 };
        let base = if far { 1.8 } else { 0.1 };
        for i in 0..24 {
            let seed = i * 170 + layer * 151 + s;
            let x = (i as f32 - 12.) * w;
            let y = base + hash(seed) * 3.;
            let tint = blend(c, p.horizon, 0.08 + hash(seed + 1) * 0.22);
            b.tag = 4;
            b.oval(v(x, y - 6., -1.), v(w * 0.91, 6., 1.4), tint, 24);
            if matches!(
                style,
                WorldStyle::Temple | WorldStyle::Letters | WorldStyle::Tower
            ) {
                ruin(
                    &mut b,
                    v(x, y - 0.7, 0.),
                    1.6 + hash(seed + 9) * 4.,
                    style,
                    tint,
                );
            } else {
                for j in 0..13 {
                    let at = v(
                        x + (hash(seed + 3 * j) - 0.5) * w,
                        y + hash(seed + j * 3 + 1) * 0.9 - 0.38,
                        hash(seed + j) * 0.86,
                    );
                    b.oval(
                        at,
                        v(1.15, 0.56 + hash(seed + 2 * j), 0.58),
                        blend(tint, c, hash(seed + j + 114)),
                        12,
                    );
                }
                if !far && i % 3 == 1 {
                    b.gradient(
                        [
                            v(x - 0.45, -8., 1.5),
                            v(x + 0.42, -8., 1.5),
                            v(x + 0.64, y - 0.3, 1.5),
                            v(x - 0.61, y - 0.3, 1.5),
                        ],
                        [Vec3::Z; 4],
                        [p.hills, p.hills, 0xbce8df, 0xe0f5ee],
                    );
                }
            }
        }
    } else {
        b.tag = 5;
        for i in 0..49 {
            let seed = i * 163 + s;
            let x = i as f32 * 1.2 - 29. + (hash(seed + 37) - 0.5) * 0.5;
            let y = -0.32 + hash(seed + 7) * 1.08;
            let tint = blend(p.hills, p.foliage, hash(seed) * 0.7 + 0.25);
            b.oval(v(x, y - 3., -0.3), v(1.55, 3.1, 1.4), tint, 14);
            if matches!(style, WorldStyle::Letters | WorldStyle::Tower) {
                if i % 4 == 0 {
                    ruin(
                        &mut b,
                        v(x, -2., 0.),
                        6. + hash(seed + 2) * 4.,
                        style,
                        p.foliage,
                    );
                }
            } else {
                if i % 5 == 0 || (style == WorldStyle::Orchard && i % 3 == 0) {
                    tree(&mut b, &p, v(x, -1., -0.6), seed, style);
                }
                let at = v(x, y - 0.17, 0.68);
                for j in 0..8 {
                    let a = j as f32 * 0.39 - 1.4;
                    let r = hash(seed + 49 + j);
                    let dir = Quat::from_rotation_z(a);
                    b.sway = (90. + r * 90.) as u8;
                    b.tilted(
                        at + dir * v(0., 0.28 + r * 0.21, 0.07 * j as f32),
                        v(0.13 + r * 0.14, 0.44 + r * 0.3, 0.11),
                        dir,
                        blend(tint, p.grass, r * 0.65),
                        10,
                    );
                }
                b.sway = 0;
                if i % 4 == 0 {
                    for j in 0..5 {
                        let a = j as f32 * TAU / 5.;
                        b.oval(
                            at + v(a.cos() * 0.16, 0.39 + a.sin() * 0.15, 0.67),
                            v(0.13, 0.14, 0.11),
                            p.fruit,
                            10,
                        );
                    }
                    b.oval(at + v(0., 0.39, 0.82), Vec3::splat(0.13), 0xffed79, 10);
                }
            }
        }
    }
    b
}
fn tree(b: &mut Batch, p: &Palette, base: Vec3, seed: u32, style: WorldStyle) {
    let v = Vec3::new;
    let h = 4.7 + hash(seed + 41) * 4.;
    let wood = blend(p.foliage, p.deep, 0.45);
    let top = base + v(hash(seed) * 1.2 - 0.6, h, 0.);
    let start = base - v(0., 2., 0.);
    let lean = (hash(seed + 920) - 0.5) * 1.65;
    let trunk = |t: f32| start.lerp(top, t) + Vec3::X * (t * TAU * 0.65).sin() * lean;
    for i in 0..12 {
        let t = i as f32 / 12.;
        let a = trunk(t);
        let z = trunk(t + 1. / 12.);
        b.rod(a, z, 0.62 - 0.33 * t, blend(wood, p.deep, 0.27));
        for j in 0..5 {
            let a1 = j as f32 * 1.01 + t * 4.1;
            let offset = |a: f32, r: f32| v(a.sin() * r, 0., a.cos() * r);
            let r = 0.61 - 0.33 * t;
            b.rod(
                a + offset(a1, r),
                z + offset(a1 + 0.342, r - 0.028),
                0.07,
                blend(wood, p.foliage, hash(seed + j) * 0.42),
            );
        }
    }
    for k in 0..3 {
        let mut at = top + v(-1.4 + k as f32 * 1.22, 0., 1.3);
        let length = 1.5 + hash(seed + 91 + k) * 2.8;
        for j in 0..17 {
            let a = j as f32 * 0.57 + k as f32;
            let next = at + v(a.cos() * 0.092, -length / 17., 0.01);
            b.rod(at, next, 0.021, blend(wood, p.foliage, 0.83));
            if j % 2 == 0 {
                let dir = if j % 4 == 0 { 1. } else { -1. };
                b.tilted(
                    at + v(0.105 * dir, -0.12, 0.02),
                    v(0.098, 0.19, 0.043),
                    Quat::from_rotation_z(dir * 0.77),
                    blend(p.foliage, p.grass, hash(seed + k * 2 + j) * 0.76),
                    8,
                );
            }
            at = next;
        }
    }
    for i in 0..6 {
        let tip = top
            + v(
                (i as f32 - 2.5) * 0.78,
                hash(seed + i) * 1.1 - 0.5,
                hash(seed + i + 12),
            );
        b.rod(trunk(0.64), tip, 0.155, wood);
        let c = blend(p.foliage, p.grass, hash(seed + i + 18) * 0.54);
        b.oval(tip, v(1.5, 1.28, 0.9), c, 22);
        for j in 0..7 {
            let a = j as f32 * TAU / 7.;
            let at = tip + v(a.sin(), a.cos(), 0.6);
            b.oval(
                at,
                v(
                    0.6 + hash(seed + 7 * i + j) * 0.38,
                    0.42 + hash(seed + 8 * i + j) * 0.48,
                    0.54,
                ),
                blend(c, p.hills, hash(seed + 7 * i + j) * 0.41),
                14,
            );
            if style == WorldStyle::Orchard && j % 3 == 0 {
                b.oval(at + Vec3::Z * 0.6, Vec3::splat(0.23), p.fruit, 12);
            }
        }
        if style == WorldStyle::Jungle && i % 2 == 0 {
            let mut at = tip;
            for j in 0..13 {
                let next = at + v((j as f32 * 0.7).sin() * 0.11, -0.21, 0.02);
                b.rod(at, next, 0.034, wood);
                if j % 2 == 0 {
                    b.tilted(
                        next + v(0.08, 0., 0.),
                        v(0.085, 0.17, 0.06),
                        Quat::from_rotation_z(0.72),
                        c,
                        8,
                    );
                }
                at = next;
            }
        }
    }
}
fn ruin(b: &mut Batch, base: Vec3, h: f32, style: WorldStyle, c: u32) {
    let v = Vec3::new;
    let gold = blend(c, 0xffbd5d, 0.61);
    b.block(base + v(0., h * 0.5, 0.), v(0.87, h, 0.95), c);
    for j in 0..3 {
        b.block(
            base + v(0., h - j as f32 * 0.24, 0.),
            v(1.78 - j as f32 * 0.31, 0.24, 1.37),
            blend(c, 0x293046, j as f32 * 0.15),
        );
    }
    b.block(base + v(0., h - 0.31, 0.), v(1.61, 0.084, 1.4), gold);
    if style == WorldStyle::Letters {
        b.block(base + v(0., h - 1., 0.6), v(1.29, 0.21, 0.25), gold);
        b.block(base + v(0., h - 1., 0.6), v(0.21, 1.29, 0.25), gold);
    } else if style == WorldStyle::Tower {
        b.oval(base + v(0., h - 1.35, 0.58), v(0.61, 0.61, 0.23), gold, 20);
        b.oval(base + v(0., h - 1.35, 0.68), v(0.47, 0.47, 0.23), c, 20);
    }
}

// A far tree spans many fewer pixels per cell than a playing piece.
// Pool the source geometry first, keeping small coloured features.
fn coarse(src: &voxel::Model, step: i32) -> voxel::Model {
    let mut model = src.clone();
    if step < 2 {
        return model;
    }
    for (p, orig) in model.parts.iter_mut().zip(&src.parts) {
        p.pivot /= step as f32;
        p.joint /= step as f32;
        p.size = orig.size.map(|v| (v + step - 1) / step);
        p.cells.clear();
        let [nx, ny, nz] = p.size;
        for y in 0..ny {
            for z in 0..nz {
                for x in 0..nx {
                    let mut n = 0;
                    let mut pigment = 0;
                    for dz in 0..step {
                        for dy in 0..step {
                            for dx in 0..step {
                                let c = orig.cell([x * step + dx, y * step + dy, z * step + dz]);
                                if c != 0 {
                                    n += 1;
                                    pigment = c;
                                }
                            }
                        }
                    }
                    p.cells.push(if n * 5 >= step * step * step {
                        pigment
                    } else {
                        0
                    });
                }
            }
        }
    }
    model
}

// Keep a strip of fired brick under each kiln terrace. The camera can
// climb well above the roofs on a lob, exposing the gap between layers.
fn kiln_terrace(layer: &crate::theme::Layer, p: Palette) -> Batch {
    let mut b = Batch::default();
    if !layer.items.iter().any(|(id, _)| id.starts_with("kiln_")) {
        return b;
    }
    b.tag = 3;
    let v = Vec3::new;
    let ground = blend(layer.tone, p.deep, 0.42);
    let facing = blend(ground, p.root, 0.23);
    let bed = -0.17;
    b.gradient(
        [
            v(-38., -20., -1.1),
            v(38., -20., -1.1),
            v(38., bed, -1.1),
            v(-38., bed, -1.1),
        ],
        [Vec3::Z; 4],
        [p.deep, p.deep, ground, ground],
    );
    for row in 0..3 {
        let y = bed - row as f32 * 0.28;
        for i in 0..62 {
            let x = (i as f32 - 31.) * 1.08 + (row % 2) as f32 * 0.54;
            let heat = layer
                .items
                .iter()
                .filter(|(id, _)| id == "kiln_firebox" || id == "kiln_stacks")
                .map(|(_, t)| (1. - (x - (t.x - 12.)).abs() * 0.55).max(0.))
                .fold(0., f32::max);
            let brick = blend(facing, p.root, hash(223 * row + i) * 0.2 + heat * 0.27);
            let edge = blend(
                brick,
                p.tips,
                if row == 0 { 0.08 + 0.3 * heat } else { 0.024 },
            );
            b.gradient(
                [
                    v(x, y - 0.27, -1.),
                    v(x + 1.062, y - 0.27, -1.),
                    v(x + 1.062, y, -1.),
                    v(x, y, -1.),
                ],
                [Vec3::Z; 4],
                [brick, brick, edge, edge],
            );
        }
    }
    b
}

// The high camera on a lob or a floor change sees below the authored roof
// models. Continue the masonry on its own parallax layer down into the haze.
fn foundations(layer: &crate::theme::Layer, stage: usize) -> Batch {
    let mut b = Batch::default();
    b.tag = 3;
    let v = Vec3::new;
    if layer.z > -7. {
        b.block(v(0., -3., 0.), v(28., 6.12, 0.32), layer.tone);
        b.block(
            v(0., -0.11, 0.17),
            v(28., 0.16, 0.21),
            blend(layer.tone, 0x716587, 0.44),
        );
        return b;
    }
    if layer.z > -18. {
        b.block(v(0., -4.4, 0.), v(31., 7.4, 0.79), layer.tone);
        tower::dress(&mut b, layer, stage);
        return b;
    }
    let facade = blend(layer.tone, 0x745375, 0.19);
    for (i, (name, item)) in layer.items.iter().enumerate() {
        let width = match name.as_str() {
            "cupola" => item.z * 0.316,
            "steeple" => item.z * 0.167,
            _ => continue,
        };
        let x = item.x - 12.;
        let high = item.y - if layer.z > -40. { 1.52 } else { 0. } + item.z * 0.1;
        let shade = blend(facade, 0x473769, hash(i as u32) * 0.27);
        let offset = -0.18 - i as f32 * 0.015;
        b.block(v(x, high - 7.5, offset), v(width, 15., 0.19), shade);
        b.block(
            v(x, high - width * 0.23, offset + 0.1),
            v(width * 1.14, width * 0.1, 0.13),
            blend(shade, 0xc99a6a, 0.21),
        );
        for j in 1..=8 {
            for side in [-1., 1.] {
                let at = v(
                    x + side * width * 0.205,
                    high - width * (0.03 + j as f32 * 0.49),
                    offset + 0.103,
                );
                let light = blend(shade, 0xffdd9a, 0.12 + 0.29 * hash((i * 100 + j) as u32));
                b.oval(at, v(width * 0.063, width * 0.105, 0.032), light, 6);
            }
        }
    }
    b
}
