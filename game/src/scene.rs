//! One presentation path for both a live window and frame capture.
use crate::{
    Client, Hud, State,
    clip::Pose,
    land::Strips,
    lens::xy,
    props::{Kit, Props, Rig},
    scenery::Vista,
    shade::{self, Cubes, Finish, Glow},
    theme::{Theme, WorldStyle},
    view::{Canvas, W, sound::Mixer},
    voxel,
};
use bevy::{
    camera::{Hdr, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, ShadowFilteringMethod},
    prelude::*,
};
mod title;
use ddt_core::{Facing, Game};
use std::collections::HashMap;
const SKY: Color = Color::srgb(0.57, 0.79, 0.88);

/// Leave the screen opaque while the scene warms up. Time spent on initial
/// shader compilation must not advance the fade.
#[derive(Resource, Default)]
pub struct Opening {
    frames: u32,
    elapsed: f32,
}
impl Opening {
    pub fn covered(&self) -> bool {
        self.frames < 6
    }
    fn alpha(&mut self, dt: f32) -> f32 {
        if self.covered() {
            self.frames += 1;
            return 1.;
        }
        self.elapsed += dt.min(1. / 30.);
        let k = (self.elapsed / 0.48).clamp(0., 1.);
        1. - k * k * (3. - 2. * k)
    }
}

#[derive(Component)]
struct Curtain;
fn uncover(
    mut commands: Commands,
    opening: Option<ResMut<Opening>>,
    mut overlay: Query<(Entity, &mut BackgroundColor), With<Curtain>>,
    mut clear: ResMut<ClearColor>,
    time: Res<Time>,
) {
    let Some(mut opening) = opening else { return };
    let Ok((entity, mut color)) = overlay.single_mut() else {
        return;
    };
    let alpha = opening.alpha(time.delta_secs());
    if !opening.covered() && clear.0 != SKY {
        clear.0 = SKY;
    }
    if alpha <= 0. {
        commands.entity(entity).despawn();
        commands.remove_resource::<Opening>();
    } else {
        color.0 = Color::srgba(0., 0., 0., alpha);
    }
}

#[cfg(test)]
#[test]
fn curtain_waits_for_complete_pictures_before_a_smooth_reveal() {
    let mut o = Opening::default();
    for _ in 0..6 {
        assert_eq!(o.alpha(2.), 1.);
    }
    let mut last = o.alpha(1.);
    assert!(last > 0.98);
    for _ in 0..30 {
        let now = o.alpha(1. / 60.);
        assert!(now <= last && last - now < 0.06);
        last = now;
    }
    assert_eq!(last, 0.);
}

// Start reading local assets before renderer initialization. Only CPU
// data crosses this boundary. Device setup stays on the normal startup path.
struct Prepared {
    kit: Kit,
    font: Vec<u8>,
    mixer: Mixer,
}
#[derive(Resource)]
pub(crate) struct Preload(Option<std::thread::JoinHandle<Prepared>>);
impl Default for Preload {
    fn default() -> Self {
        Self(Some(std::thread::spawn(|| Prepared {
            kit: Kit::load(default()).expect("model library"),
            font: std::fs::read(voxel::assets().join("font/NotoSansSC.ttf")).expect("bundled font"),
            mixer: Mixer::load(),
        })))
    }
}

#[derive(Resource, Default)]
pub struct Target(pub Option<Handle<Image>>);
#[derive(Resource)]
pub struct Stage {
    font: Handle<Font>,
}
#[derive(Resource)]
pub struct Quality(pub u8);
impl Default for Quality {
    fn default() -> Self {
        Self(1)
    }
}
#[derive(Resource, Default)]
pub struct Rebuilt(pub usize);
pub struct Display;
impl Plugin for Display {
    fn build(&self, app: &mut App) {
        app.add_plugins(shade::ShadePlugin)
            .init_resource::<Rebuilt>()
            .init_resource::<Target>()
            .init_resource::<Quality>()
            .insert_resource(ClearColor(SKY))
            .add_systems(Startup, (setup, title::setup))
            .add_systems(
                Update,
                (
                    crate::update,
                    refresh_quality,
                    shade::clear,
                    frame,
                    shade::paint,
                    uncover,
                    crate::view::sound::update,
                )
                    .chain(),
            );
    }
}
fn setup(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut preload: ResMut<Preload>,
    target: Res<Target>,
    glow: Res<Glow>,
    quality: Res<Quality>,
    mut shadows: ResMut<DirectionalLightShadowMap>,
    opening: Option<Res<Opening>>,
    mut clear: ResMut<ClearColor>,
) {
    let Prepared {
        mut kit,
        font: data,
        mut mixer,
    } = preload
        .0
        .take()
        .expect("asset loader")
        .join()
        .expect("reading assets");
    commands.remove_resource::<Preload>();
    mixer.set_target(&target);
    commands.insert_resource(mixer);
    kit.cubes = glow.material.clone();
    kit.shell = glow.shell.clone();
    commands.insert_resource(kit);
    let font = fonts.add(Font::from_bytes(data));
    commands.insert_resource(Stage { font });
    let mut cam = commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        ShadowFilteringMethod::Hardware2x2,
        if quality.0 >= 2 {
            Msaa::Sample4
        } else {
            Msaa::Off
        },
    ));
    if quality.0 >= 2 {
        cam.insert((Hdr, Finish::default()));
    }
    if let Some(image) = &target.0 {
        cam.insert(RenderTarget::Image(image.clone().into()));
    }
    if opening.is_some() {
        clear.0 = Color::BLACK;
        let camera = cam.id();
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            UiTargetCamera(camera),
            BackgroundColor(Color::BLACK),
            GlobalZIndex(i32::MAX),
            Curtain,
        ));
    }
    shadows.size = [1024, 2048, 3072][quality.0 as usize];
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.008,
            shadow_normal_bias: 0.78,
            ..default()
        },
        Transform::default().looking_to(-WorldStyle::Jungle.light(0.).sun, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 39.,
            maximum_distance: 53.,
            ..default()
        }
        .build(),
    ));
}

fn refresh_quality(
    mut commands: Commands,
    quality: Res<Quality>,
    mut cfg: ResMut<DirectionalLightShadowMap>,
    cameras: Query<(Entity, &Msaa, Option<&Hdr>), With<Camera3d>>,
) {
    if !quality.is_changed() {
        return;
    }
    cfg.size = [1024, 2048, 3072][quality.0 as usize];
    for (entity, msaa, hdr) in &cameras {
        let mut e = commands.entity(entity);
        if quality.0 == 2 {
            if hdr.is_none() {
                e.insert((Hdr, Finish::default(), Msaa::Sample4));
            }
        } else if *msaa != Msaa::Off || hdr.is_some() {
            e.remove::<(Hdr, Finish)>().insert(Msaa::Off);
        }
    }
}

#[derive(Default)]
pub struct Cast {
    rigs: HashMap<String, (Rig, u64)>,
    absent: std::collections::HashSet<String>,
    serial: u64,
}
impl Cast {
    pub fn draw(
        &mut self,
        props: &mut Props,
        id: &str,
        name: &str,
        mut tr: Transform,
        pose: &Pose,
        shadow: bool,
    ) {
        let name = if props.kit.library.models.contains_key(name) {
            name
        } else {
            if self.absent.insert(name.to_owned()) {
                eprintln!("Missing model {name}");
            }
            tr.scale *= 10.;
            "block"
        };
        if self.rigs.get(id).is_some_and(|(r, _)| r.model.name != name) {
            props.despawn(self.rigs.remove(id).unwrap().0.root);
        }
        let (rig, seen) = self.rigs.entry(id.into()).or_insert_with(|| {
            (
                props.rig(
                    name,
                    tr,
                    shadow,
                    if name == "red_nose" {
                        -5
                    } else if id.starts_with("inlay/") {
                        -10
                    } else if id.starts_with("spirit/") {
                        -2
                    } else if id.starts_with("stone/") {
                        -3
                    } else {
                        0
                    },
                ),
                0,
            )
        });
        *seen = self.serial;
        props.put(rig.root, tr);
        props.pose(rig, pose);
    }
    fn finish(&mut self, props: &mut Props) {
        self.rigs.retain(|_, (rig, seen)| {
            if *seen == self.serial {
                return true;
            }
            props.despawn(rig.root);
            false
        });
        self.serial += 1;
    }
}
#[derive(Default)]
struct Set {
    scenery: Vista,
    effects: crate::effects::Effects,
    cast: Cast,
    actors: crate::actors::Actors,
    tags: crate::view::tags::Names,
    land: Strips,
    clock: f32,
    theme: String,
    room: String,
    sheet: Theme,
    wind_phase: f32,
}
pub fn sample(props: &Props, name: &str, clip: &str, t: f32) -> Pose {
    props
        .kit
        .clips
        .get(name)
        .and_then(|m| m.find(clip).or_else(|| m.find("idle")))
        .map(|c| c.sample(t))
        .unwrap_or_default()
}
pub fn turn(name: &str, facing: Facing) -> Transform {
    if matches!(
        name,
        "exp_bat"
            | "exp_snake"
            | "exp_t"
            | "exp_d"
            | "exp_z"
            | "eclipse"
            | "club_leaf"
            | "joker_color"
            | "joker_plain"
            | "red_nose"
    ) || ["suit_", "jack_", "queen_", "king_"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
    {
        return Transform::IDENTITY;
    }
    match name {
        "cart" => {
            return Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        }
        "thorn_wall" | "flag" | "flag_false" | "door" | "spike" | "fruit_up" | "fruit_down"
        | "crown" | "roller" | "glob" | "glob_mid" | "glob_small" | "clock" | "heart" | "bat"
        | "snake" | "hob" | "mimic" | "nymph" | "leprechaun" | "orc" | "medusa" | "flytrap"
        | "mirror" | "gate" | "sprout" | "spring" | "ice_wall" | "totem_lock" | "totem_heavy" => {
            return Transform::IDENTITY;
        }
        _ => {}
    }
    let native = if matches!(name, "star" | "tide") {
        -1.
    } else {
        1.
    };
    let flipped = native * facing.sign() as f32;
    Transform::from_rotation(Quat::from_rotation_y(
        facing.sign() as f32 * 52_f32.to_radians(),
    ))
    .with_scale(Vec3::new(flipped, 1., 1.))
}
fn guide(c: &mut Canvas, g: &Game, h: &Hud) {
    let a = g.actor();
    if a.human() && !g.selecting() && a.alive() && g.result.is_none() {
        for path in &a.last {
            for p in path.iter().step_by(5) {
                let (x, y) = c.pos(*p);
                c.fill(x - 1, y - 1, 3, 3, 0xe2e6cb);
            }
        }
        let mut old = Vec2::splat(-100.);
        for p in g.preview_path(h.facing, h.angle as i32, h.preview_power(g), h.plane) {
            if a.rect().gap(p) < 0.035 {
                continue;
            }
            let v = c.lens.project(xy(p));
            if v.distance(old) > 8. {
                c.fill(v.x as i32 - 3, v.y as i32 - 3, 6, 6, 0x56311c);
                c.fill(v.x as i32 - 2, v.y as i32 - 2, 4, 4, 0xffeb8a);
                old = v;
            }
        }
    }
}

fn frame(
    mut props: Props,
    stage: Res<Stage>,
    title: Res<title::Board>,
    state: Res<State>,
    time: Res<Time>,
    mut set: Local<Set>,
    mut rebuilt: ResMut<Rebuilt>,
    mut glow: ResMut<Glow>,
    mut materials: ResMut<Assets<Cubes>>,
    mut images: ResMut<Assets<Image>>,
    mut cameras: Query<
        (
            Entity,
            &Camera,
            &mut Transform,
            &mut Projection,
            Option<&mut Finish>,
        ),
        With<Camera3d>,
    >,
) {
    let Ok((camera, cam, mut transform, mut projection, finish)) = cameras.single_mut() else {
        return;
    };
    let mut client = state.0.lock().unwrap();
    let Client {
        canvas: c,
        menu,
        h,
        mode,
        show,
        error,
        original,
        report,
        ..
    } = &mut *client;
    c.hot.clear();
    let idle = mode.is_none();
    if let Some(s) = show.as_mut() {
        s.sync_clips(&props.kit);
    }
    let game = show
        .as_ref()
        .map(|s| &s.before)
        .or_else(|| mode.as_ref().map(|m| m.game()));
    let staged = game.and_then(|g| h.entering(g));
    let game = staged.as_ref().or(game);
    let dt = if h.paused || h.journal {
        0.
    } else {
        time.delta_secs()
    };
    set.clock += dt;
    let clock = set.clock;
    if let Some(sz) = cam.logical_viewport_size() {
        c.lens.aspect = sz.x / sz.y.max(1.)
    }
    if let Some(g) = game {
        title.hide(&mut props.commands);
        let run = g
            .data
            .expedition
            .as_ref()
            .map(|_| crate::expedition::view(g));
        let theme = if let Some(view) = &run {
            view["dungeon"]
                .as_str()
                .filter(|key| !key.is_empty())
                .unwrap_or(&g.map().surface)
        } else if g.duel && !g.map().name.is_empty() {
            g.map().name.as_str()
        } else {
            menu.dungeon()
        };
        let style = WorldStyle::of(theme);
        if set.theme != theme || set.room != g.map().name {
            if style == WorldStyle::Tower
                && set.theme == "tower"
                && c.lens.focus.y > g.map().ground as f32 + 7.
            {
                c.lens.focus.y = g.map().ground as f32 - 2.1;
            }
            set.theme = theme.to_owned();
            set.room = g.map().name.clone();
            let sheet = match g.map().name.as_str() {
                "choir" => "tower_2",
                "clock" => "tower_3",
                "heart" => "tower_4",
                _ => theme,
            };
            set.sheet = Theme::open(sheet, style);
            set.sheet.arrange(&g.map().name);
            if run.is_some() {
                set.sheet.expedition(g);
            }
            let smooth = set.sheet.smooth;
            set.land.invalidate();
            set.scenery.invalidate();
            if props.kit.smooth != smooth {
                for (_, (rig, _)) in set.cast.rigs.drain() {
                    props.despawn(rig.root);
                }
                props.kit.smooth = smooth;
            }
        }
        let set = &mut *set;
        let mut weather = set.sheet.weather(g.wind as f32);
        if let Some(view) = &run {
            crate::effects::expedition::light(&mut weather, &mut glow, g, view, show.as_ref());
        }
        c.lens.track(g, h, show.as_ref(), dt);
        c.scale = W as f64 / c.lens.width as f64;
        let (tr, proj) = c.lens.camera();
        *transform = tr;
        *projection = proj;
        if let Some(mut finish) = finish {
            finish.look = Vec4::new(if h.paused { 0.4 } else { 0. }, 0., 0.28, 0.);
        }
        set.scenery.prepare(
            style,
            g.stage,
            &set.sheet,
            &props.kit,
            &mut props.commands,
            &mut props.meshes,
            &glow,
        );
        let bulb = set.scenery.drift(
            c.lens.focus,
            g.map().ground as f32,
            clock,
            &mut props.commands,
        );
        if let (Some(at), Some(table)) = (bulb, set.sheet.table) {
            weather.pendant = at.extend(table.level);
            weather.lamplight = crate::geo::rgb(table.glow).powf(2.2).extend(1.);
        }
        if g.map().name == "harbor_mist"
            && let Some(lamp) = g.units.iter().find(|u| u.status("lit") == 1)
        {
            weather.beacon = Vec4::new(
                lamp.x as f32,
                lamp.value("reach") as f32 / 1000.,
                g.map().ground as f32,
                clock,
            );
        }
        shade::light(&mut materials, &glow.material, &weather);
        if style == WorldStyle::Tower || run.is_some() {
            shade::light(&mut materials, &glow.shell, &weather);
        }
        if style == WorldStyle::Letters && g.map().name != "escape" {
            for (name, item) in set.sheet.layers.iter().flat_map(|layer| &layer.items) {
                if name != "torch" {
                    continue;
                }
                let at = Vec2::new(item.x, g.map().ground as f32 + item.y + 0.79 * item.z);
                let phase = clock * 8.1 + item.x;
                let energy = 0.96 + 0.09 * phase.sin() + 0.05 * (phase * 2.12).sin();
                glow.lamp(
                    at,
                    Vec2::ZERO,
                    Vec3::new(1.84, 0.59, 0.13) * energy * (1. - weather.night * 0.86),
                    3.95,
                );
            }
        }
        set.land.draw(
            &g.ground,
            original
                .as_ref()
                .filter(|base| !idle && base.stage == g.stage)
                .map(|base| &base.ground),
            style,
            &set.sheet,
            &mut props.commands,
            &mut props.meshes,
            &glow,
        );
        rebuilt.0 = set.land.rebuilt;
        set.wind_phase += dt * g.wind as f32;
        foliage(
            &mut props,
            &mut set.cast,
            &set.sheet,
            g,
            original.as_ref().filter(|o| o.stage == g.stage && !idle),
            clock,
            set.wind_phase,
        );
        set.actors.draw(
            &mut props,
            &mut set.cast,
            &mut glow,
            g,
            h,
            show.as_ref(),
            clock,
            dt,
            idle,
        );
        {
            set.effects.render(
                &mut props,
                &mut set.cast,
                &mut glow,
                c,
                g,
                h,
                show.as_ref(),
                set.sheet.palette,
                clock,
            );
            if show.is_none() && g.result.is_some() && menu.page == crate::Page::Result {
                c.result(menu, g, h, report);
            } else {
                if h.entry.is_none() {
                    if show.is_none() && !h.journal && !g.selecting() {
                        guide(c, g, h);
                    }
                    c.layer = crate::view::Layer::Names;
                    set.tags.draw(c, g, h, show.as_ref(), clock);
                }
                if let Some(s) = show.as_ref() {
                    c.layer = crate::view::Layer::Hits;
                    crate::effects::feedback(c, g, h, s, &mut set.tags);
                }
                c.layer = crate::view::Layer::Objective;
                c.battle(g, h, show.as_ref(), dt, clock);
                c.layer = crate::view::Layer::Overlay;
                if !report.playing() {
                    crate::view::tactics::draw(c, g, h, show.as_ref());
                }
                if let Some(t) = show
                    .as_ref()
                    .filter(|_| g.data.expedition.is_none())
                    .and_then(crate::Playback::ascent)
                    .filter(|t| *t > 0.31)
                {
                    c.dim((((t - 0.31) * 1.45).min(1.) * 186.) as u8);
                    c.round(W / 2 - 148, 249, 296, 70, 31, 0xcb9955);
                    c.round(W / 2 - 145, 252, 290, 64, 29, 0x272139);
                    c.center(
                        W / 2,
                        261,
                        32,
                        0xffebad,
                        &c.word("tower_up")
                            .replace("{0}", &(g.stage + 2).to_string()),
                    );
                }
                if report.playing() {
                    c.hot.clear();
                    let message = format!(
                        "{}  ·  {}",
                        c.word("numbered_turn").replace("{0}", &g.turn.to_string()),
                        c.word("watch_best")
                    );
                    c.label(W / 2, 110, &message, 0xffdb67);
                    c.zone(360, 102, 560, 50, crate::front::Hit::Key(KeyCode::Escape));
                }
            }
        }
    }
    if idle {
        title.draw(
            &mut props,
            &mut set.cast,
            c,
            clock,
            materials.get_mut(&glow.material).as_deref_mut(),
            &mut transform,
            &mut projection,
        );
        if error.is_none() {
            c.menu(menu, clock);
        }
    }
    c.notice(error.as_deref(), h, game);
    c.finish(&mut props.commands, camera, &stage.font, &mut images);
    set.cast.finish(&mut props);
}

fn foliage(
    props: &mut Props,
    cast: &mut Cast,
    t: &Theme,
    g: &Game,
    base: Option<&Game>,
    clock: f32,
    wind: f32,
) {
    use crate::geo::hash;
    if props.kit.library.models.contains_key(&t.mote) {
        for j in 0..(t.density * 73.) as u32 {
            let seed = j * 117;
            let drift = 0.26 + hash(seed + 4) * 0.41;
            let x = (hash(seed + 1) * 28. + wind * drift).rem_euclid(28.) - 2.;
            let y = g.map().ground as f32
                + if t.world == "isles" { 3.4 } else { 0. }
                + 0.22
                + (hash(seed + 2) * 7.5
                    + clock
                        * drift
                        * if matches!(t.mote.as_str(), "ember" | "kiln_ember") {
                            1.1
                        } else {
                            -0.67
                        })
                .rem_euclid(7.5);
            let x = x + 0.18 * (y * 3. + hash(seed + 5) * 9.).cos();
            let size = 0.26 + hash(seed + 3) * 0.34;
            let tr = Transform::from_xyz(x, y, -1.3)
                .with_scale(Vec3::splat(size))
                .with_rotation(Quat::from_rotation_z(clock * 2. + j as f32));
            cast.draw(props, &format!("air{j}"), &t.mote, tr, &default(), false);
        }
    }
    let soil = &g.ground;
    if let Some(table) = t.table {
        table_inlays(props, cast, soil, &t.buried, table.level);
        return;
    }
    for x in (8..soil.width).step_by(15) {
        let Some(y) = (0..soil.height)
            .rev()
            .find(|&y| soil.tiles[y * soil.width + x] != 0)
        else {
            continue;
        };
        if soil.tiles[y * soil.width + x] != 1 {
            continue;
        }
        let exposed =
            base.is_some_and(|a| a.ground.tiles.get((y + 1) * soil.width + x) == Some(&1));
        let group = if exposed { &t.buried } else { &t.grass };
        if group.is_empty() || hash(x as u32 * 393) < if exposed { 0.8 } else { 0.5 } {
            continue;
        }
        let k = x as u32 * 23;
        let name = &group[(hash(k + 7) * group.len() as f32) as usize % group.len()];
        if !props.kit.library.models.contains_key(name) {
            continue;
        }
        let surface = Vec3::new(
            (x as f32 + 0.5) * soil.cell as f32,
            (y + 1) as f32 * soil.cell as f32,
            -0.75,
        );
        let mut tr =
            Transform::from_translation(surface).with_scale(Vec3::splat(0.32 + hash(k + 4) * 0.33));
        if exposed {
            tr.translation += Vec3::new(0., -0.23, 1.75)
        } else {
            tr.rotation = Quat::from_rotation_z(
                -t.light.wind.abs()
                    * (g.wind as f32 * 0.80
                        + (clock * (1.25 + g.wind.abs() as f32 * 0.55) + surface.x * 1.8).sin()
                            * (0.26 + g.wind.abs() as f32 * 0.26)),
            );
        }
        cast.draw(props, &format!("tuft{x}"), name, tr, &default(), true);
    }
}

// Place the room's actual chips, tokens and card backs in the front cut.
// A crater removes an entire trinket when it first uncovers the socket.
fn supported(soil: &ddt_core::Ground, at: Vec2, radius: f32) -> bool {
    let a = ((at - radius) / soil.cell as f32).floor().as_ivec2();
    let b = ((at + radius) / soil.cell as f32).ceil().as_ivec2();
    if a.x < 0 || a.y < 0 || b.x > soil.width as i32 || b.y > soil.height as i32 {
        return false;
    }
    (a.y..b.y).all(|y| {
        let start = y as usize * soil.width;
        soil.tiles[start + a.x as usize..start + b.x as usize]
            .iter()
            .all(|&t| t == 1)
    })
}

fn table_inlays(
    props: &mut Props,
    cast: &mut Cast,
    soil: &ddt_core::Ground,
    models: &[String],
    level: f32,
) {
    use crate::geo::hash;
    if models.is_empty() {
        return;
    }
    // Offset the deeper row. Keep a few inlays in the narrow strip
    // between the edge of the table and the controls at default zoom.
    for j in 0..(soil.span() / 1.04) as u32 {
        let key = 91 * (j + 1);
        let name = &models[j as usize % models.len()];
        let Some(model) = props.kit.library.models.get(name) else {
            continue;
        };
        let Some(part) = model.parts.first() else {
            continue;
        };
        let (size, depth) = if j % 2 == 0 {
            (0.34 + 0.13 * hash(key), 1.31 + 0.12 * hash(key + 5))
        } else {
            (0.36 + 0.30 * hash(key), 1.92 + 1.34 * hash(key + 5))
        };
        let at = Vec2::new(
            0.64 + 1.04 * j as f32 + 0.37 * (hash(key + 3) - 0.5),
            level - depth,
        );
        if !supported(soil, at, size * 0.68) {
            continue;
        }
        let scale = size / part.size[1] as f32;
        let rotation = Quat::from_rotation_z((hash(key + 7) - 0.5) * 1.37);
        let offset = Vec3::from(part.size.map(|x| x as f32)) * 0.5 - part.pivot;
        let tr = Transform::from_translation(at.extend(1.012) - rotation * offset * scale)
            .with_scale(Vec3::splat(scale * voxel::TILE))
            .with_rotation(rotation);
        cast.draw(props, &format!("inlay/{j}"), name, tr, &default(), false);
    }
}

#[cfg(test)]
mod table_tests {
    use super::*;
    #[test]
    fn inlays_require_intact_earth_across_their_footprint() {
        let r = ddt_core::Rules::default();
        let mut g = ddt_core::Ground::new(&r, &r.duel);
        g.tiles.fill(1);
        let c = g.cell as f32;
        let at = Vec2::splat(c * 15.5);
        assert!(supported(&g, at, c * 2.));
        g.tiles[15 * g.width + 17] = 0;
        assert!(!supported(&g, at, c * 2.));
        assert!(!supported(&g, Vec2::ZERO, c));
    }
}
