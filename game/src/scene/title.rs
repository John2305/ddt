//! The title is a small stage far outside the battle. Its backdrop contains
//! only the landscape. Actors, shadows and the plane are rendered live.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, ImageType},
    light::{NotShadowCaster, NotShadowReceiver},
};

#[derive(Resource)]
pub struct Board {
    backdrop: Entity,
    shadows: [Entity; 3],
    light: Theme,
    layout: toml::Value,
}
pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let dir = voxel::assets().join("themes");
    let layout = std::fs::read_to_string(dir.join("title.toml"))
        .ok()
        .and_then(|s| s.parse::<toml::Value>().ok())
        .and_then(|s| s.get("title").cloned())
        .unwrap_or(toml::Value::Table(Default::default()));
    let bytes = std::fs::read(dir.join("covers/title_back.png")).unwrap_or_default();
    let texture = Image::from_buffer(
        &bytes,
        ImageType::Extension("png"),
        default(),
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .ok()
    .map(|image| images.add(image));
    let backdrop = commands
        .spawn((
            Mesh3d(meshes.add(Rectangle::new(1., 1.))),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color_texture: texture,
                unlit: true,
                ..default()
            })),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
        ))
        .id();
    let shadow = meshes.add(Circle::new(1.));
    let dark = mats.add(StandardMaterial {
        base_color: Color::srgba(0.07, 0.11, 0.10, 0.41),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let shadows = std::array::from_fn(|_| {
        commands
            .spawn((
                Mesh3d(shadow.clone()),
                MeshMaterial3d(dark.clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
            ))
            .id()
    });
    commands.insert_resource(Board {
        backdrop,
        shadows,
        light: Theme::open("title", WorldStyle::Jungle),
        layout,
    });
}

fn number(v: Option<&toml::Value>, otherwise: f32) -> f32 {
    v.and_then(|v| v.as_float().or_else(|| v.as_integer().map(|x| x as f64)))
        .map_or(otherwise, |v| v as f32)
}
impl Board {
    pub fn hide(&self, commands: &mut Commands) {
        for id in self.shadows.into_iter().chain([self.backdrop]) {
            commands.entity(id).insert(Visibility::Hidden);
        }
    }
    pub fn draw(
        &self,
        props: &mut Props,
        cast: &mut Cast,
        c: &mut Canvas,
        clock: f32,
        material: Option<&mut Cubes>,
        cam: &mut Transform,
        projection: &mut Projection,
    ) {
        if let Some(m) = material {
            let mut sky = self.light.weather(0.32);
            // Preserve the paper creases and the ink on the bright wing.
            sky.warm *= 0.68;
            sky.sky *= 0.85;
            m.weather.shine(&sky);
        }
        let d = &self.layout;
        let get = |field: &str, v: f32| number(d.get(field), v);
        let step = get("pixels_per_voxel_at_1920", 9.).max(1.);
        let lens = &mut c.lens;
        lens.width = 1920. / (step * 40.);
        lens.focus = Vec2::new(-135., 0.);
        lens.initialized = false;
        (*cam, *projection) = lens.camera();
        let distance = cam.translation.distance(lens.focus.extend(0.));
        let width = lens.width;
        let height = width / lens.aspect.max(0.1);
        let screen = |x: f32, y: f32, depth: f32| {
            let ratio = (distance + depth) / distance;
            cam.translation
                + cam.rotation
                    * Vec3::new(
                        (x - 0.5) * width * ratio,
                        (0.5 - y) * height * ratio,
                        -distance - depth,
                    )
        };
        let tr = Transform::from_translation(screen(0.5, 0.5, 1.8))
            .with_rotation(cam.rotation)
            .with_scale(Vec3::new(width, height, 1.) * (distance + 1.81) / distance);
        props
            .commands
            .entity(self.backdrop)
            .insert((Visibility::Visible, tr));
        let field = |name: &str, i: usize| d.get(name).and_then(|a| a.get(i));
        let tick = clock * 60.;
        for (i, (model, x, y, offset)) in [
            ("tide", 0.485, 0.714, 5.),
            ("post", 0.667, 0.673, 15.),
            ("star", 0.847, 0.712, 5.),
        ]
        .into_iter()
        .enumerate()
        {
            let coords = field("positions", i);
            let x = number(coords.and_then(|a| a.get(0)), x);
            let y = number(coords.and_then(|a| a.get(1)), y);
            let name = field("players", i)
                .and_then(toml::Value::as_str)
                .unwrap_or(model);
            let flip = field("mirrored", i)
                .and_then(toml::Value::as_bool)
                .unwrap_or(i == 0);
            let native = name == "post";
            let face = if native != flip {
                Facing::Right
            } else {
                Facing::Left
            };
            let mut t = turn(name, face);
            t.translation = screen(x, y, 0.);
            let mut pose = sample(
                props,
                name,
                "idle",
                (tick + number(field("idle_phase", i), offset)) % 120.,
            );
            // Stay low while watching the letter cross the hillside.
            let gaze = 0.54 + 0.18 * (clock * 1.38 + i as f32).sin();
            pose.add_delta(
                &sample(props, name, "aim", 62.),
                &sample(props, name, "aim", 16.),
                gaze,
            );
            cast.draw(props, &format!("title{i}"), name, t, &pose, false);
            let tr = Transform::from_translation(screen(x, y + 0.002, 0.48))
                .with_rotation(cam.rotation)
                .with_scale(Vec3::new(0.38, 0.043, 1.));
            props
                .commands
                .entity(self.shadows[i])
                .insert((Visibility::Visible, tr));
        }
        let u = (tick / get("loop_ticks", 360.).max(1.)).fract();
        let a = std::f32::consts::TAU * u;
        let x = get("plane_start", 0.195) + get("plane_span", 1.) * u;
        let y = 0.182 + 0.048 * (a - 0.71).sin() + 0.028 * (a * 2.).sin();
        let fade = ((x - 0.326) / 0.124).clamp(0., 1.);
        if fade > 0.01 {
            for j in 0..8 {
                let p = u - 0.047 - 0.014 * j as f32;
                let px = get("plane_start", 0.195) + get("plane_span", 1.) * p;
                if px < 0.33 {
                    continue;
                }
                let b = std::f32::consts::TAU * p;
                let py = 0.182 + 0.048 * (b - 0.71).sin() + 0.028 * (b * 2.).sin();
                let r = 6 - j / 2;
                c.round(
                    (px * 1280.) as i32 - r / 2,
                    (py * 720.) as i32 - r / 2,
                    r,
                    r,
                    r / 2,
                    0xffe9a8,
                );
            }
            let yaw = 96. - 16. * a.cos();
            let pitch = -12. + 6. * (a - 0.71).cos() + 6. * (a * 2.).cos();
            let roll = 23. - 8. * a.cos();
            let tr = Transform::from_translation(screen(x, y, 0.))
                .with_rotation(Quat::from_euler(
                    EulerRot::ZXY,
                    pitch.to_radians(),
                    roll.to_radians(),
                    yaw.to_radians(),
                ))
                .with_scale(Vec3::splat(
                    0.73 * get("plane_scale", 0.67) * fade * fade * (3. - 2. * fade),
                ));
            cast.draw(props, "title-plane", "plane", tr, &default(), false);
        }
    }
}
