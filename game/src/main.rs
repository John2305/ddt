#![cfg_attr(windows, windows_subsystem = "windows")]
mod actors;
mod aim;
mod capture;
pub mod clip;
mod control;
mod effects;
mod expedition;
mod front;
use front::{Bindings, Menu, Page, Pointer, Report};
pub mod geo;
mod land;
mod language;
use language::Language;
mod lens;
mod pad;
pub mod props;
mod scene;
mod scenery;
pub mod shade;
mod support;
#[cfg(test)]
mod tests;
pub mod theme;
mod timeline;
use timeline::Playback;
mod view;
pub mod voxel;

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::{
    App, ButtonInput, Commands, DefaultPlugins, Handle, KeyCode, MouseButton, PluginGroup, Query,
    Res, Resource, Time, Vec2, Window, WindowPlugin,
};

use ddt_core::*;
use ddt_protocol::*;
use std::sync::Mutex;
use view::{Canvas, H, W};
const ITEMS: [&str; 5] = ["double", "fork", "damage", "ice", "heal"];
fn dungeons() -> Vec<String> {
    let mut out = Data::dungeons().unwrap_or_default();
    // The kiln is still in development and has no playable chapter UI.
    out.retain(|id| id != "kiln");
    if out.is_empty() {
        out.push("jungle".into());
    }
    out
}
#[derive(Clone)]
struct Hud {
    bindings: Bindings,
    volume: [f32; 3],
    members: [&'static str; 3],
    controllers: [String; 3],
    signal: Option<usize>,
    limit: u32,
    time: f64,
    angle: f64,
    facing: Facing,
    last: [i32; 3],
    older: [i32; 3],
    angles: [f64; 3],
    zoom: f64,
    free: f64,
    pause_row: usize,
    keys: aim::Keys,
    charge: Option<f64>,
    plane: bool,
    flare: bool,
    fast: bool,
    journal: bool,
    journal_page: usize,
    hand: usize,
    tool: usize,
    pad: bool,
    seed: u64,
    tribute: f64,
    speed: u32,
    series: front::Series,
    entry: Option<f64>,
    ruler: bool,
    card: usize,
    pan: Point,
    paused: bool,
    invalid: f64,
    attempt: Option<usize>,
    landed: f64,
    replay: bool,
    watching: bool,
    toast: Option<(String, f64)>,
}
impl Hud {
    fn new(r: &Rules, limit: u32) -> Self {
        Self {
            limit,
            bindings: Bindings::default(),
            volume: [0.84, 0.56, 0.87],
            members: ["post", "tide", "star"],
            controllers: Default::default(),
            signal: None,
            time: limit as f64,
            angle: r.initial_angle as f64,
            facing: Facing::Right,
            last: [0; 3],
            older: [0; 3],
            angles: [r.initial_angle as f64; 3],
            zoom: 1.,
            free: 0.,
            pause_row: 0,
            keys: Default::default(),
            charge: None,
            plane: false,
            flare: false,
            fast: false,
            journal: false,
            journal_page: 0,
            hand: 0,
            tool: 0,
            pad: false,
            seed: 0,
            tribute: 0.,
            speed: 1,
            series: front::Series::default(),
            entry: None,
            ruler: false,
            card: 0,
            pan: [0., 0.],
            paused: false,
            invalid: 0.,
            attempt: None,
            landed: 0.,
            replay: false,
            watching: false,
            toast: None,
        }
    }
    fn operator(&self, c: &Canvas, seat: usize) -> String {
        if self.replay {
            c.word("replay")
        } else if self.controllers[seat].is_empty() {
            c.local_player(
                self.controllers[..seat]
                    .iter()
                    .filter(|s| s.is_empty())
                    .count(),
            )
        } else {
            c.word(&self.controllers[seat])
        }
    }
    fn reset(&mut self, g: &Game) {
        self.facing = g.actor().facing;
        self.time = self.limit as f64;
        self.angle = self
            .angles
            .get(g.current)
            .copied()
            .unwrap_or(g.r().initial_angle as f64);
        self.keys = Default::default();
        self.plane = false;
        self.flare = false;
        self.journal = false;
        self.charge = None;
        self.invalid = 0.;
        self.attempt = None;
        self.landed = 0.;
        self.card = 0;
        self.hand = 0;
        self.tool = 0;
        self.limit_angle(g);
    }
    fn limit_angle(&mut self, g: &Game) {
        if !self.plane && !self.flare && g.actor().human() {
            let [lo, hi] = g.actor().angle_limits(g.r());
            self.angle = self.angle.clamp(lo as f64, hi as f64);
        }
    }
}
enum Mode {
    Live(Box<Session>),
    Replay {
        game: Box<Game>,
        tape: Tape,
        index: usize,
    },
}
impl Mode {
    fn game(&self) -> &Game {
        match self {
            Self::Live(s) => &s.game,
            Self::Replay { game, .. } => game,
        }
    }
    fn human(&self) -> bool {
        matches!(self,Self::Live(s) if s.keyboard())
    }
}
struct Client {
    pads: pad::Pads,
    menu: Menu,
    pointer: Pointer,
    report: Report,
    h: Hud,
    mode: Option<Mode>,
    canvas: Canvas,
    show: Option<Playback>,
    delay: f64,
    original: Option<Game>,
    error: Option<String>,
}
impl Client {
    fn replay(&mut self, file: &str, speed: u32) -> Result<(), String> {
        let (tape, initial, members, series) = front::decode(file)?;
        let game = Box::new(initial);
        self.report = Report {
            replay_path: Some(file.into()),
            ..Default::default()
        };
        self.h = Hud::new(game.r(), 0);
        self.h.members = members;
        self.h.series = series;
        self.h.enter_duel(&game);
        self.menu.prefs.apply(&mut self.h, &mut self.canvas);
        self.canvas.lens.initialized = false;
        self.menu.page = Page::Archive;
        if let Some(Input::Start { duel, dungeon, .. }) = tape.actions.first() {
            self.menu.duel = *duel;
            if !*duel {
                self.menu.hard = game.data.hard;
            }
            self.menu.dungeon = self
                .menu
                .dungeons
                .iter()
                .position(|d| d == dungeon)
                .unwrap_or_default();
        }
        self.h.replay = true;
        self.menu.trip.enabled = game.data.expedition.is_some();
        self.h.seed = tape.seed;
        expedition::invalidate();
        self.h.speed = speed.max(1);
        self.h.reset(&game);
        self.h.paused = false;
        self.original = Some((*game).clone());
        self.delay = 0.7;
        self.show = None;
        self.error = None;
        self.mode = Some(Mode::Replay {
            game,
            tape,
            index: 1,
        });
        Ok(())
    }
    fn load_front() -> Self {
        let data = Data::dungeons().and_then(|paths| Data::load(&paths[0]));
        let mut c = Self::new(data.as_ref().map(|v| &v.r).unwrap_or(&Rules::default()));
        c.error = data
            .err()
            .or_else(|| (!c.menu.errors.is_empty()).then(|| c.menu.errors.join("\n")));
        c
    }
    fn new(r: &Rules) -> Self {
        Self {
            pads: pad::Pads::default(),
            menu: Menu::new(r),
            pointer: Pointer::default(),
            report: Report::default(),
            h: Hud::new(r, r.default_seconds),
            mode: None,
            canvas: Canvas::new(),
            show: None,
            delay: 0.,
            original: None,
            error: None,
        }
    }
}
#[derive(Resource)]
struct State(Mutex<Client>);
fn window_mode(full: bool) -> bevy::window::WindowMode {
    if full {
        bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current)
    } else {
        bevy::window::WindowMode::Windowed
    }
}
fn main() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().map(String::as_str) == Some("--film") {
        return capture::run(&args[1..]);
    }
    let mut client = Client::load_front();
    client.restore_settings();
    if let [flag, file] = &args[..] {
        if flag == "--replay" {
            if let Err(err) = client.replay(file, 1) {
                client.error = Some(err);
            }
        }
    }
    let title = client.canvas.word("title");
    let mode = window_mode(client.menu.prefs.full);
    App::new()
        .init_resource::<scene::Preload>()
        .insert_resource(scene::Quality(client.menu.prefs.quality))
        .insert_resource(State(Mutex::new(client)))
        .init_resource::<scene::Opening>()
        .add_plugins(
            DefaultPlugins
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..Default::default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title,
                        mode,
                        resolution: (W as u32, H as u32).into(),
                        present_mode: bevy::window::PresentMode::AutoVsync,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
        )
        .add_plugins(scene::Display)
        .run();
    Ok(())
}
fn update(
    state: Res<State>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mouse: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut windows: Query<&mut Window>,
    mut reader: bevy::prelude::Local<pad::Reader>,
    opening: Option<Res<scene::Opening>>,
    mut quality: bevy::prelude::ResMut<scene::Quality>,
    mut exit: bevy::prelude::MessageWriter<bevy::app::AppExit>,
) {
    if opening.is_some_and(|o| o.covered()) {
        return;
    }
    let mut client = state.0.lock().unwrap();
    let mut scale = 1.;
    if let Some(mut window) = windows.iter_mut().next() {
        if !window.focused {
            client.pads.blur();
            client.h.charge = None;
            client.h.keys = Default::default();
            if client
                .mode
                .as_ref()
                .is_some_and(|m| m.game().result.is_none())
            {
                client.h.paused = true;
            }
            if let Some(Mode::Live(s)) = &mut client.mode {
                s.pause(std::time::Duration::from_secs_f64(time.delta_secs_f64()))
            }
            client.pointer = Pointer::default();
            return;
        }
        client.pads.ports = reader.read(time.delta_secs_f64());
        let screen = Vec2::new(window.width(), window.height()).max(Vec2::ONE);
        scale = screen.x / W as f32;
        let at = window
            .cursor_position()
            .map(|v| v / screen * Vec2::new(W as f32, H as f32));
        client.pointer.set(
            at,
            buttons.just_pressed(MouseButton::Left),
            buttons.pressed(MouseButton::Left),
        );
        let desired = window_mode(client.menu.prefs.full);
        if window.mode != desired {
            window.mode = desired;
        }
    }
    if let Err(e) = client.drive(
        &keys,
        mouse.delta / scale,
        scroll.delta.y
            / if scroll.unit == MouseScrollUnit::Pixel {
                40.
            } else {
                1.
            },
        time.delta_secs_f64(),
    ) {
        client.error = Some(e);
    }
    if let Some(mut window) = windows.iter_mut().next()
        && let Some(title) = client.canvas.title()
        && window.title != title
    {
        window.title = title.to_owned();
    }
    if quality.0 != client.menu.prefs.quality {
        quality.0 = client.menu.prefs.quality;
    }
    if client.menu.quit {
        exit.write(bevy::app::AppExit::Success);
    }
}
