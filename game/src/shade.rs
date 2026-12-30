//! The one material of all cubes, the map of light on the field, and the last
//! pass over the picture.
use crate::{
    theme::Light,
    voxel::{FACING, TINT, TRAIT},
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    core_pipeline::{
        Core3dSystems,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        tonemapping::tonemapping,
    },
    ecs::{schedule::ScheduleConfigs, system::BoxedSystem},
    image::ImageSampler,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        RenderApp,
        extract_component::ExtractComponent,
        render_resource::{
            AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType,
            SpecializedMeshPipelineError, TextureDimension, TextureFormat, TextureUsages,
        },
    },
    shader::ShaderRef,
};

#[derive(Clone, Copy, Debug, ShaderType, PartialEq)]
pub struct Weather {
    sun: Vec4,
    warm: Vec4,
    sky: Vec4,
    ground: Vec4,
    map: Vec4,
    air: Vec4,
    pendant: Vec4,
    lamplight: Vec4,
    beacon: Vec4,
}
impl Weather {
    /// Take over the light of a map.
    pub fn shine(&mut self, l: &Light) {
        self.sun = l.sun.normalize().extend(0.);
        self.warm = l.warm.extend(0.);
        self.sky = l.sky.extend(0.);
        self.ground = l.below.extend(l.transfer);
        self.air = Vec4::new(l.clouds, l.wind, l.night, l.bleach);
        self.pendant = l.pendant;
        self.lamplight = l.lamplight;
        self.beacon = l.beacon;
    }
}
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Cubes {
    #[uniform(0)]
    pub weather: Weather,
    #[texture(1)]
    #[sampler(2)]
    map: Handle<Image>,
    translucent: bool,
}
pub fn light(materials: &mut Assets<Cubes>, handle: &Handle<Cubes>, l: &Light) {
    if let Some(m) = materials.get(handle) {
        let mut weather = m.weather;
        weather.shine(l);
        if m.weather != weather
            && let Some(mut changed) = materials.get_mut(handle)
        {
            changed.weather = weather;
        }
    }
}
impl Material for Cubes {
    fn alpha_mode(&self) -> AlphaMode {
        if self.translucent {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }
    fn vertex_shader() -> ShaderRef {
        "embedded://ddt_game/cubes.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://ddt_game/cubes.wesl".into()
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // A reflected character keeps the near hand and reverses winding.
        descriptor.primitive.cull_mode = None;
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            FACING.at_shader_location(1),
            TINT.at_shader_location(2),
            TRAIT.at_shader_location(3),
        ])?];
        Ok(())
    }
}

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(RenderApp)]
pub struct Finish {
    /// How dark the picture is, how gray, how strong the rim is, white flash.
    pub look: Vec4,
}
impl FullscreenMaterial for Finish {
    fn fragment_shader() -> ShaderRef {
        "embedded://ddt_game/finish.wesl".into()
    }
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core3dSystems::PostProcess).after(tonemapping)
    }
}

/// Fire, glowing things and shade near the ground, collected anew each frame.
#[derive(Resource, Default)]
pub struct Glow {
    /// Middle on the ground, half of its extent, color, reach in cells.
    lamps: Vec<(Vec2, Vec2, Vec3, f32)>,
    /// Shade below something in the air: middle, radius, strength.
    blobs: Vec<(Vec2, f32, f32)>,
    /// Clearings in the dark. They overlap by maximum, so a slow section
    /// of a tracer cannot get brighter just because it has more samples.
    sight: Vec<(Vec2, f32, f32)>,
    /// Cells with something solid in them, as x, z and height in tiles.
    solids: Vec<(Vec2, f32)>,
    image: Handle<Image>,
    pub material: Handle<Cubes>,
    pub shell: Handle<Cubes>,
    /// Closeness of the solids, and what it was made from.
    close: Vec<f32>,
    known: Vec<(Vec2, f32)>,
    previous_lamps: Vec<(Vec2, Vec2, Vec3, f32)>,
    previous_blobs: Vec<(Vec2, f32, f32)>,
    previous_sight: Vec<(Vec2, f32, f32)>,
}
/// Corner of the map in the world, its size in cells and texels per cell.
const CORNER: Vec2 = Vec2::new(-2., -2.);
const CELLS: UVec2 = UVec2::new(36, 22);
const FINE: u32 = 7;
const WIDE: usize = (CELLS.x * FINE) as usize;
const DEEP: usize = (CELLS.y * FINE) as usize;

impl Glow {
    pub fn lamp(&mut self, at: Vec2, half: Vec2, color: Vec3, reach: f32) {
        self.lamps.push((at, half, color, reach))
    }
    pub fn blob(&mut self, at: Vec2, radius: f32, strength: f32) {
        self.blobs.push((at, radius, strength))
    }
    pub fn reveal(&mut self, at: Vec2, radius: f32, strength: f32) {
        if radius > 0. && strength > 0. {
            self.sight.push((at, radius, strength.min(1.)));
        }
    }
    pub fn solid(&mut self, at: Vec2, height: f32) {
        self.solids.push((at, height))
    }
    fn texel(x: usize, y: usize) -> Vec2 {
        CORNER + (Vec2::new(x as f32, y as f32) + 0.5) / FINE as f32
    }
    /// Texels that a circle around a point can touch.
    fn span(at: Vec2, reach: Vec2) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let low = ((at - reach - CORNER) * FINE as f32)
            .floor()
            .max(Vec2::ZERO);
        let high = ((at + reach - CORNER) * FINE as f32).ceil().max(Vec2::ZERO);
        (
            low.x as usize..(high.x as usize).min(WIDE),
            low.y as usize..(high.y as usize).min(DEEP),
        )
    }
    fn paint(&mut self) -> Vec<u8> {
        if self.known != self.solids {
            self.known.clone_from(&self.solids);
            self.close = vec![0.; WIDE * DEEP];
            for &(at, height) in &self.solids {
                let reach = 0.5 + 0.55;
                let (xs, ys) = Self::span(at, Vec2::splat(reach));
                for y in ys {
                    for x in xs.clone() {
                        let gap = ((Self::texel(x, y) - at).abs() - 0.5).max(Vec2::ZERO);
                        let v = height.min(1.) * (1. - gap.length() / 0.55).max(0.);
                        // Two walls make a corner darker than one.
                        let old = &mut self.close[y * WIDE + x];
                        *old = 1. - (1. - *old) * (1. - v);
                    }
                }
            }
        }
        // The two halves share a row. Write only lit texels instead of
        // converting the entire field to RGB on every frame of an explosion.
        let mut data = vec![0u8; WIDE * DEEP * 8];
        if !self.solids.is_empty() {
            for (i, v) in self.close.iter().enumerate() {
                data[(i + i / WIDE * WIDE) * 4 + 3] = (v * 255.) as u8;
            }
        }
        if !self.lamps.is_empty() {
            let mut light = vec![Vec3::ZERO; WIDE * DEEP];
            let mut touched = Vec::new();
            for &(at, half, color, reach) in &self.lamps {
                let (xs, ys) = Self::span(at, half + reach);
                for y in ys {
                    for x in xs.clone() {
                        let gap = ((Self::texel(x, y) - at).abs() - half).max(Vec2::ZERO);
                        let v = 1. - gap.length() / reach;
                        if v > 0. {
                            let i = y * WIDE + x;
                            if light[i] == Vec3::ZERO {
                                touched.push(i);
                            }
                            light[i] += color * v * v;
                        }
                    }
                }
            }
            for i in touched {
                let rgb = (light[i] / 3. * 255.).min(Vec3::splat(255.));
                let k = (i + i / WIDE * WIDE) * 4;
                data[k..k + 3].copy_from_slice(&[rgb.x as u8, rgb.y as u8, rgb.z as u8]);
            }
        }
        for &(at, radius, strength) in &self.blobs {
            let (xs, ys) = Self::span(at, Vec2::splat(radius * 1.5));
            for y in ys {
                for x in xs.clone() {
                    let d = (Self::texel(x, y) - at).length() / radius;
                    let v = strength * (1.5 - d).clamp(0., 1.);
                    let texel = &mut data[((y * 2 + 1) * WIDE + x) * 4];
                    *texel = (*texel).max((v * 255.) as u8);
                }
            }
        }
        // The green channel beside the contact shadows is a visibility
        // mask in world space, independent of the camera and quality tier.
        for &(at, radius, strength) in &self.sight {
            let penumbra = (radius * 0.26).clamp(0.28, 0.85);
            let reach = radius + penumbra;
            let (xs, ys) = Self::span(at, Vec2::splat(reach));
            for y in ys {
                for x in xs.clone() {
                    let d = Self::texel(x, y).distance(at);
                    let f = ((reach - d) / (penumbra * 1.55)).clamp(0., 1.);
                    let texel = &mut data[((y * 2 + 1) * WIDE + x) * 4 + 1];
                    *texel = (*texel).max((255. * strength * f * f * (3. - 2. * f)) as u8);
                }
            }
        }
        data
    }
}
/// Forget the lamps of the last frame.
pub fn clear(mut glow: ResMut<Glow>) {
    glow.lamps.clear();
    glow.blobs.clear();
    glow.sight.clear();
    glow.solids.clear();
}
/// Bring the map to the graphics card.
pub fn paint(
    mut glow: ResMut<Glow>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Cubes>>,
) {
    let g = &mut *glow;
    if g.known == g.solids
        && g.previous_lamps == g.lamps
        && g.previous_blobs == g.blobs
        && g.previous_sight == g.sight
    {
        return;
    }
    g.previous_lamps.clone_from(&g.lamps);
    g.previous_blobs.clone_from(&g.blobs);
    g.previous_sight.clone_from(&g.sight);
    let data = g.paint();
    if images.get(&g.image).and_then(|img| img.data.as_ref()) != Some(&data)
        && let Some(mut image) = images.get_mut(&g.image)
    {
        image.data = Some(data);
        // Refresh both bindings when the GPU image is replaced.
        for key in [&g.material, &g.shell] {
            if let Some(mut m) = materials.get_mut(key) {
                m.map = g.image.clone();
            }
        }
    }
}

pub struct ShadePlugin;
impl Plugin for ShadePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "cubes.wesl");
        embedded_asset!(app, "finish.wesl");
        app.add_plugins((
            MaterialPlugin::<Cubes>::default(),
            FullscreenMaterialPlugin::<Finish>::default(),
        ));
        let size = Extent3d {
            width: WIDE as u32 * 2,
            height: DEEP as u32,
            depth_or_array_layers: 1,
        };
        let mut image = Image::new_fill(
            size,
            TextureDimension::D2,
            &[0; 4],
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::all(),
        );
        image.sampler = ImageSampler::linear();
        image.texture_descriptor.usage |= TextureUsages::COPY_DST;
        let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
        let material = Cubes {
            weather: Weather {
                // The map brings its own light, see `theme::follow`.
                sun: Vec4::Y,
                warm: Vec4::ONE,
                sky: Vec4::ZERO,
                ground: Vec4::ZERO,
                map: Vec4::new(CORNER.x, CORNER.y, 1. / CELLS.x as f32, 1. / CELLS.y as f32),
                air: Vec4::ZERO,
                pendant: Vec4::ZERO,
                lamplight: Vec4::ZERO,
                beacon: Vec4::ZERO,
            },
            map: image.clone(),
            translucent: false,
        };
        let shell = app.world_mut().resource_mut::<Assets<Cubes>>().add(Cubes {
            translucent: true,
            ..material.clone()
        });
        let material = app
            .world_mut()
            .resource_mut::<Assets<Cubes>>()
            .add(material);
        app.insert_resource(Glow {
            image,
            material,
            shell,
            close: vec![0.; WIDE * DEEP],
            ..default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_tracers_do_not_burn_out_the_mask_or_erase_the_shadow() {
        let mut light = Glow::default();
        let (x, y) = (WIDE / 2, DEEP / 2);
        let center = Glow::texel(x, y);
        let index = ((2 * y + 1) * WIDE + x) * 4;
        light.blob(center, 0.3, 0.8);
        light.reveal(center, 1.5, 0.66);
        let once = light.paint();
        assert_eq!(once[index], 204);
        assert_eq!(once[index + 1], 168);
        assert_eq!(once[index + 1 + 4 * 2 * FINE as usize], 0);
        light.reveal(center, 1.5, 0.66);
        assert_eq!(light.paint(), once);
        light.reveal(center, 1.5, 1.);
        assert_eq!(light.paint()[index + 1], 255);
        light.sight.clear();
        let dark = light.paint();
        assert_eq!(dark[index], 204);
        assert_eq!(dark[index + 1], 0);
    }

    #[test]
    fn a_flare_crossing_the_arena_edges_cannot_wrap_onto_the_opposite_side() {
        let mut light = Glow::default();
        light.reveal(Vec2::new(-2., -2.), 1., 1.);
        light.reveal(Vec2::new(200., 300.), 3., 1.);
        let data = light.paint();
        assert!(data[WIDE * 4 + 1] > 0);
        assert_eq!(data[(WIDE * 2 - 1) * 4 + 1], 0);
        assert_eq!(data[(WIDE * DEEP * 2 - 1) * 4 + 1], 0);
    }
}
