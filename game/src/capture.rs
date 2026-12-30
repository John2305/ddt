//! Deterministic, silent display fixture. No window or audio plugin.
mod journey;
mod survey;
mod trail;
mod walkthrough;
use crate::{
    Client, State,
    scene::{Display, Quality, Target},
};
use bevy::{
    app::ScheduleRunnerPlugin,
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::{RenderAdapterInfo, RenderDevice},
        settings::{Backends, WgpuSettings},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    time::TimeUpdateStrategy,
    window::ExitCondition,
    winit::WinitPlugin,
};
use ddt_core::{Data, Game};
use std::sync::Mutex;
use std::{path::PathBuf, time::Duration};

/// Pictures before the clock starts, while fonts and models arrive.
const WARM: u32 = 6;

/// Keys with the time they go down and come up.
type Script = Vec<(f64, KeyCode, f64)>;

#[derive(Resource)]
struct Film {
    pads: Option<crate::pad::demo::Demo>,
    journey: journey::Journey,
    album: Option<trail::Album>,
    mouse: bool,
    aim_at: Option<f64>,
    omitted: u32,
    skip_after: Option<f64>,
    survey: Option<survey::Survey>,
    field: Option<bool>,
    script: Vec<(f64, KeyCode, bool)>,
    from: f64,
    frames: u32,
    rate: f64,
    every: u32,
    folder: PathBuf,
    name: String,
    /// Frames shown, and pictures ordered and saved so far.
    shown: u32,
    passed: u32,
    ordered: u32,
    saved: u32,
    clock: f64,
    start: std::time::Instant,
    previous: Option<std::time::Instant>,
    bench: usize,
    times: Vec<f64>,
    raw: Option<std::fs::File>,
}

pub(super) fn scene(name: &str, dir: &str, stage: usize) -> Result<(Client, Script, f64), String> {
    use KeyCode::*;
    if name == "error" {
        let client = Client::load_front();
        if client.error.is_none() {
            return Err("This scene requires incorrect data in a test copy".to_owned());
        }
        return Ok((client, vec![], 0.));
    }
    let data = Data::load(dir)?;
    let mut client = Client::new(&data.r);
    client.menu.dungeon = client
        .menu
        .dungeons
        .iter()
        .position(|d| d == dir)
        .unwrap_or(0);
    let mut keys = vec![];
    match name {
        "atlas" | "lobby" | "options" | "bindings" | "help" | "archive" | "tour" | "mouse"
        | "preferences" | "languages" | "duel_setup" => {
            use crate::Page;
            let m = &mut client.menu;
            let basic = m
                .bots
                .iter()
                .position(|b| b.name == "Basic")
                .map_or(0, |i| i + 1);
            m.slots = [0, basic, basic];
            match name {
                "atlas" => m.open(Page::Atlas, 1),
                "lobby" => m.open(Page::Seats, 7),
                "duel_setup" => {
                    m.load_arenas()?;
                    m.duel = true;
                    m.open(Page::Seats, 5);
                }
                "options" => m.open(Page::Settings, 0),
                "bindings" => m.open(Page::Keys, 4),
                "help" => m.open(Page::Help, 0),
                "archive" => {
                    let _ = m.load_arenas();
                    m.files = crate::front::replay_list();
                    m.open(Page::Archive, 0);
                }
                "tour" => {
                    for (sec, key) in [
                        (1.14, Enter),
                        (2.14, ArrowRight),
                        (2.94, ArrowRight),
                        (3.54, ArrowLeft),
                        (3.87, ArrowLeft),
                        (4.23, Enter),
                        (5.03, ArrowUp),
                        (5.43, ArrowRight),
                        (5.87, ArrowUp),
                        (6.28, ArrowLeft),
                        (6.77, ArrowDown),
                        (7.07, ArrowDown),
                        (7.44, Enter),
                        (8.33, ArrowRight),
                        (8.71, Enter),
                        (11.04, Escape),
                        (11.64, Escape),
                    ] {
                        keys.push((sec, key, sec + 0.065));
                    }
                }
                "languages" => {
                    for (sec, key) in [
                        (0.8, ArrowDown),
                        (1.0, ArrowDown),
                        (1.2, ArrowDown),
                        (1.34, ArrowDown),
                        (1.5, Enter),
                        (2.1, ArrowUp),
                        (2.3, ArrowUp),
                        (2.5, ArrowUp),
                        (3.6, ArrowRight),
                        (5.3, Escape),
                        (6.1, ArrowDown),
                        (6.4, Enter),
                        (8.6, Escape),
                        (9.1, ArrowUp),
                        (9.4, Enter),
                        (10., ArrowUp),
                        (10.2, ArrowUp),
                        (10.4, ArrowUp),
                        (11., ArrowRight),
                        (12.6, Escape),
                        (13.25, ArrowDown),
                        (13.55, Enter),
                        (15.85, Escape),
                        (16.25, ArrowUp),
                        (16.55, Enter),
                        (17., ArrowUp),
                        (17.2, ArrowUp),
                        (17.4, ArrowUp),
                        (18., ArrowRight),
                        (19.55, Escape),
                        (20.2, ArrowDown),
                        (20.5, Enter),
                        (22.8, Escape),
                    ] {
                        keys.push((sec, key, sec + 0.065));
                    }
                }
                "preferences" => {
                    for (sec, key) in [
                        (0.6, ArrowDown),
                        (0.8, ArrowDown),
                        (1., ArrowDown),
                        (1.09, ArrowDown),
                        (1.18, Enter),
                        (1.95, ArrowLeft),
                        (2.23, ArrowDown),
                        (2.48, ArrowLeft),
                        (2.77, ArrowDown),
                        (3.01, ArrowRight),
                        (3.31, ArrowDown),
                        (3.64, ArrowRight),
                        (3.92, ArrowDown),
                        (4.20, ArrowRight),
                        (4.91, ArrowRight),
                        (5.52, ArrowRight),
                        (5.9, ArrowDown),
                        (6.1, ArrowRight),
                        (6.5, ArrowDown),
                        (6.75, ArrowLeft),
                        (7.1, ArrowDown),
                        (7.33, ArrowRight),
                        (7.54, ArrowDown),
                        (7.72, ArrowDown),
                        (7.92, Enter),
                        (8.35, Enter),
                        (9.07, KeyA),
                        (9.63, Escape),
                        (10.06, Escape),
                        (10.44, ArrowDown),
                        (10.84, Enter),
                        (12.72, Escape),
                    ] {
                        keys.push((sec, key, sec + 0.065));
                    }
                }
                _ => (),
            }
            return Ok((client, keys, 0.));
        }
        _ => (),
    }
    if !matches!(name, "menu" | "opening") {
        let duel = matches!(name, "duel" | "drop" | "crawl");
        let mut game = Game::new(data, duel, if duel { 2 } else { 3 }, 5);
        if stage > 0 && !duel {
            game.stage = stage;
            game.reload(game.data.clone());
        }
        if !matches!(name, "choose" | "cards") {
            while game.selecting() {
                game.choose(0)?
            }
        }
        client.h = crate::Hud::new(game.r(), 0);
        client.menu.seats = [0; 3];
        client.menu.duel = duel;
        if matches!(name, "shot" | "bench") {
            // Choose a launch which actually reaches open soil for the timing run.
            let angle = 57;
            client.h.angles[game.current] = angle as f64;
            let step = 1. / 60.;
            let r = game.r();
            let frames = (36..=63)
                .find(|&n| {
                    let mut probe = game.clone();
                    let power =
                        (n as f64 * step / r.charge_time * r.power[1] as f64).round() as i32;
                    probe
                        .act(&ddt_core::Action::Shoot {
                            angle,
                            power,
                            facing: game.actor().facing,
                        })
                        .is_ok()
                        && probe
                            .ground
                            .tiles
                            .iter()
                            .zip(&game.ground.tiles)
                            .filter(|(a, b)| a != b)
                            .count()
                            > 95
                })
                .ok_or_else(|| "No excavating launch in this fixture".to_owned())?;
            keys = vec![(0.76, Space, 0.76 + frames as f64 * step)];
        }
        if matches!(
            name,
            "double" | "fork" | "ice" | "heal" | "plane" | "stone" | "drop" | "high"
        ) {
            let (angle, frames, items) = shot_setup(&mut game, name)?;
            client.h.angles[game.current] = angle as f64;
            for (i, key) in items.into_iter().enumerate() {
                let time = 0.06 + 0.19 * i as f64;
                keys.push((time, key, time + 0.084));
            }
            keys.push((0.56, Space, 0.56 + frames as f64 / 60.));
        }
        match name {
            "cards" => {
                keys = vec![
                    (0.77, ArrowRight, 0.85),
                    (1.22, Enter, 1.29),
                    (2.27, Digit3, 2.35),
                    (3.49, Digit1, 3.57),
                ];
            }
            "panel" => {
                client.h.limit = 20;
                client.h.angles[0] = 57.;
                client.h.last[0] = 60;
                client.h.older[0] = 24;
                keys = vec![
                    (0.45, Digit1, 0.52),
                    (1.02, Digit3, 1.08),
                    (1.43, Space, 2.26),
                ];
            }
            "ruler" => {
                keys = vec![(0.25, Tab, 2.44)];
            }
            "crawl" => {
                let x = game.actor().x;
                let base = game.actor().y;
                let g = &mut game.ground;
                for i in g.cols(x + 0.54, x + 4.4) {
                    let dx = (i as f64 + 0.5) * g.cell - x - 0.54;
                    let height = base + dx.min(3.) * 0.45;
                    for j in g.rows(base, height - g.cell * 0.5) {
                        g.tiles[j * g.width + i] = 1;
                    }
                }
                game.units[1].x = x + 6.;
                game.units[1].y = g
                    .surface(x + 6., g.top(), game.units[1].width)
                    .unwrap_or(base);
                game.units[1].shield = 150;
                keys = vec![
                    (0.16, ArrowRight, 1.90),
                    (0.51, KeyZ, 0.58),
                    (2.81, ArrowLeft, 2.86),
                    (3.08, ArrowLeft, 3.47),
                    (4.25, Digit3, 4.31),
                    (4.95, ArrowUp, 5.8),
                    (5.01, KeyX, 5.09),
                ];
            }
            "cheer" => {
                game.goals.insert("pending".into(), 0);
                for u in game.units.iter_mut().skip(game.seats) {
                    u.hp = if u.x == 17. { 1 } else { 0 };
                }
                client.h.angles[game.current] = 57.;
                keys = vec![(0.56, Space, 0.56 + 50. / 60.)];
            }
            "party" => {
                game.units[0].hp = 0;
                game.units[1].cage = 250;
                game.units[2].frozen = true;
                game.units[1].x -= 0.74;
                game.units[2].x += 0.74;
                game.ghost_left = 3.;
                keys = vec![(0.3, ArrowUp, 0.93), (0.69, KeyV, 0.74), (1.2, KeyP, 1.29)];
            }
            "blocked" => {
                client.h.angles[game.current] = 71.;
                keys = vec![(0.05, KeyF, 0.13), (0.52, Space, 1.72)];
            }
            "sling" | "shove" | "gnaw" => {
                let kind = match name {
                    "sling" => "slinger",
                    "shove" => "mudling",
                    _ => "beetle",
                };
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == kind)
                    .ok_or("Use the escort or nursery stage")?;
                game.current = i;
                match name {
                    "shove" => game.units[i].x = 10.35,
                    "gnaw" => {
                        game.units[i].x = 10.0;
                        game.units[0].x = 8.0;
                        game.units[i].facing = ddt_core::Facing::Right;
                    }
                    _ => (),
                }
            }
            "repair" => {
                let cart = game
                    .units
                    .iter()
                    .position(|u| u.kind == "cart")
                    .ok_or("Use the escort stage")?;
                let i = game.current;
                game.units[cart].x = game.units[i].x + 1.5;
                game.units[cart].hp = game.units[cart].hp_max / 2;
                game.units[i].facing = ddt_core::Facing::Right;
                client.h.angles[i] = 6.;
                keys = vec![(0.09, Digit5, 0.17), (0.44, Space, 0.94)];
            }
            "revival" => {
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == "younger")
                    .ok_or("Use the twin stage")?;
                let j = game
                    .units
                    .iter()
                    .position(|u| u.kind == "elder")
                    .ok_or("Use the twin stage")?;
                game.units[i].hp = 0;
                game.units[i].state = "down".into();
                game.units[j].next_move = "revive".into();
                game.current = j;
            }
            "breath" => {
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == "drake")
                    .ok_or("Use the fire stage")?;
                game.current = i;
                game.units[i].cursor = game.data.monsters["drake"]
                    .moves
                    .iter()
                    .position(|m| m.id == "inhale")
                    .ok_or("Missing breath warning")?;
                game.auto();
                game.current = i;
                if game.units[i].status("inhaling") == 0 {
                    return Err("No fire".into());
                }
            }
            "disguise" | "pass_box" | "shoot_box" => {
                let fake = game
                    .boxes
                    .iter()
                    .find(|b| !b.rotating)
                    .ok_or("Use the ambush room")?
                    .clone();
                game.boxes.push(ddt_core::Pickup {
                    x: fake.x - 4.25,
                    rotating: true,
                    ..fake.clone()
                });
                game.units[1].x = 3.;
                game.units[2].x = 4.;
                game.units[0].x = fake.x - 2.;
                game.current = 0;
                game.wind = 0.;
                game.units[0].facing = ddt_core::Facing::Right;
                if name == "disguise" {
                    keys = vec![(1.28, ArrowRight, 2.43)];
                } else {
                    let plane = name == "pass_box";
                    if plane {
                        keys.push((0.41, KeyF, 0.49));
                    }
                    client.h.angles[0] = if plane { 55. } else { 0. };
                    let power = if plane { 36. } else { 85. };
                    let hold = power * game.r().charge_time / game.r().power[1] as f64;
                    keys.push((1.1, Space, 1.1 + hold));
                }
            }
            "clock_item" | "clock_plane" => {
                let u = game
                    .units
                    .iter_mut()
                    .find(|u| u.kind == "clock")
                    .ok_or("Use the clock room")?;
                u.counters.insert("dial".into(), u.value("twelve") - 1);
                if name == "clock_item" {
                    keys.push((0.82, Digit3, 0.90));
                } else {
                    keys.extend([(0.28, KeyF, 0.36), (0.65, Space, 0.98)]);
                }
            }
            "spike_hit" => {
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == "heart")
                    .ok_or("Use the heart room")?;
                game.current = i;
                game.auto();
                game.current = i;
                if game.actor().shadows.is_empty() {
                    return Err("Heart did not mark a player".into());
                }
                // Refill between activations so all twelve recorded points can score.
                for u in &mut game.units[..game.seats] {
                    u.hp = u.hp_max;
                }
            }
            "chorus" => {
                game.current = game
                    .units
                    .iter()
                    .position(|u| u.kind == "chanter")
                    .ok_or("Use the choir")?;
                for (i, u) in game.units.iter_mut().enumerate() {
                    u.due = if u.human() {
                        1. + i as f64 * 0.1
                    } else {
                        i as f64 * 0.01
                    };
                }
            }
            "tiny_globs" => {
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == "glob")
                    .ok_or("Use the first landing")?;
                game.units[i].hp = 1480;
                game.units[i].statuses.insert("splitting".into(), 1);
                game.current = i;
                game.auto();
                game.current = game
                    .units
                    .iter()
                    .position(|u| u.kind == "glob_mid")
                    .ok_or("No split")?;
                let u = &mut game.units[game.current];
                u.hp = 547;
                u.statuses.insert("splitting".into(), 1);
                u.next_move = "split".into();
                u.next_value = u.hp;
                u.next_count = 2;
                u.shadows.clear();
            }
            "gift" => {
                let i = game.current;
                let u = &mut game.units[i];
                u.hp = 0;
                u.state = "ghost".into();
                u.y = 8.7;
                u.x = 8.;
                game.ghost_left = game.r().ghost_range;
                game.units[(i + 1) % game.seats].hp = 378;
                game.boxes = vec![ddt_core::Pickup {
                    x: 9.36,
                    y: 8.83,
                    kind: "heal".into(),
                    rotating: true,
                }];
                keys.push((0.32, ArrowRight, 1.51));
            }
            "hanging" | "windfall" | "last_life" | "kept_life" | "flag_teeth" | "checkpoint"
            | "spikes" | "door_run" | "fruit_shot" => {
                if game.map().name != "gate" {
                    return Err("Use the obstacle course".into());
                }
                let x = match name {
                    "windfall" | "kept_life" => 7.7,
                    "flag_teeth" => 12.025,
                    "checkpoint" => 9.72,
                    "spikes" => 5.62,
                    "door_run" => 24.95,
                    "fruit_shot" => 3.7,
                    _ => 4.24,
                };
                // Give each isolated shot an unobstructed run-up. The
                // visible contacts and respawns are all made by play.
                game.units[1].x = 3.1;
                game.units[2].x = 1.5;
                let a = &mut game.units[game.current];
                a.x = x;
                a.facing = ddt_core::Facing::Right;
                a.y = game
                    .ground
                    .surface(x, game.ground.top(), a.width)
                    .unwrap_or(3.);
                a.boosts.clear();
                a.shield = 0;
                if name == "last_life" {
                    let used = game.map().limit - 1;
                    game.goals.insert("lives".into(), used);
                    for n in 0..used as usize {
                        game.stats[(n + 1) % game.seats].downs += 1;
                    }
                }
                if matches!(name, "windfall" | "kept_life" | "fruit_shot") {
                    if name == "kept_life" {
                        game.units[game.current].boosts.push("stubborn".into());
                    }
                    game.wind = 0.;
                    if name != "fruit_shot" {
                        keys.push((0.21, KeyF, 0.27));
                    }
                    client.h.angles[game.current] = if name == "fruit_shot" { 67. } else { 45. };
                    keys.push((
                        0.48,
                        Space,
                        0.48 + 40. * game.r().charge_time / game.r().power[1] as f64,
                    ));
                } else {
                    keys.push((
                        0.46,
                        ArrowRight,
                        if name == "door_run" { 5.75 } else { 1.16 },
                    ));
                }
            }
            "wall_return" => {
                if game.map().name != "gate" {
                    return Err("Use the obstacle course".into());
                }
                for (i, u) in game.units[..game.seats].iter_mut().enumerate() {
                    u.boosts.clear();
                    u.shield = 0;
                    u.x = [1.48, 2.54, 3.76][i];
                }
                for _ in 0..game.seats - 1 {
                    game.act(&ddt_core::Action::Skip)?;
                }
                keys.push((0.61, KeyP, 0.69));
            }
            "rain_up" | "rain_down" | "lockout" => {
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == "crown")
                    .ok_or("Use the fruit tree")?;
                if name != "rain_down" {
                    // Ask the rules for a genuine third wave and its marks.
                    for _ in 0..2 {
                        for u in &mut game.units[..game.seats] {
                            u.hp = 10000;
                        }
                        game.current = i;
                        game.auto();
                    }
                    if !game.plane_locked() {
                        return Err("No rising fruit".into());
                    }
                }
                for u in &mut game.units[..game.seats] {
                    u.hp = u.hp_max;
                    u.shield = 0;
                    u.boosts.clear();
                }
                if name == "lockout" {
                    game.current = 0;
                    keys = vec![(0.4, KeyF, 0.49), (1.3, ArrowRight, 2.41)];
                } else {
                    game.current = i;
                }
            }
            "rebound" => {
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == "roller")
                    .ok_or("Use the rolling fruit")?;
                let u = &mut game.units[i];
                u.x = 12.43;
                u.facing = ddt_core::Facing::Right;
                // Let the simulation refresh the forecast at this starting point.
                game.act(&ddt_core::Action::Skip)?;
                game.current = i;
            }
            "eye_line" => {
                let i = game
                    .units
                    .iter()
                    .position(|u| u.kind == "medusa")
                    .ok_or("Use the gaze room")?;
                game.units[0].facing = ddt_core::Facing::Right;
                game.units[1].x = 20.7;
                game.units[1].facing = ddt_core::Facing::Left;
                game.units[2].facing = ddt_core::Facing::Left;
                game.units[i].cursor = game.data.monsters["medusa"]
                    .moves
                    .iter()
                    .position(|m| m.id == "gaze")
                    .ok_or("No gaze")?;
                game.units[i].next_move = "gaze".into();
                game.units[i].shadows = vec![game.units[0].feet()];
                game.units[i].statuses.insert("eyes_next".into(), 1);
                // The third player has turned, the second stands beyond a wall.
                game.units[1].statuses.remove("trapped");
                let key = format!("holds_{}", game.units[1].id);
                for f in game.units.iter_mut().filter(|u| u.kind == "flytrap") {
                    if f.status(&key) > 0 {
                        f.statuses.remove(&key);
                        f.shadows.clear();
                    }
                }
                game.current = i;
            }
            "discharge" => {
                let tree = game
                    .units
                    .iter()
                    .position(|u| u.kind == "old_tree")
                    .ok_or("Use the tree stage")?;
                game.current = tree;
                let moves = &game.data.monsters["old_tree"].moves;
                game.units[tree].cursor = moves
                    .iter()
                    .position(|m| m.id == "charge_light")
                    .ok_or("Missing charge")?;
                game.auto();
                game.current = tree;
                if !game.actor().charging {
                    return Err("Missing charge".into());
                }
            }
            "foe" => {
                game.current = game.units.iter().position(|u| u.boss).unwrap_or(game.seats);
                if stage == 0 {
                    game.units[game.current].x = 9.4;
                }
            }
            _ => (),
        }
        client.start(game, 5)?;
    }
    Ok((client, keys, 0.))
}
/// Controlled starting arrangements for checking the complete input and
/// event paths. Only the inspection process ever sees these fixtures.
pub(super) fn shot_setup(g: &mut Game, scene: &str) -> Result<(i32, u32, Vec<KeyCode>), String> {
    use KeyCode::*;
    use ddt_core::Action;
    let mut keys = vec![];
    let mut angle = 57;
    let mut held = 50;
    let mut plane = false;
    let mut target = "explosion";
    match scene {
        "double" => {
            keys = vec![Digit1, Digit3];
        }
        "fork" => {
            keys = vec![Digit2];
            held = 48;
        }
        "ice" => {
            keys = vec![Digit4];
            target = "freeze";
        }
        "heal" => {
            keys = vec![Digit5];
            g.units[2].hp -= 330;
            angle = 6;
            held = 32;
            target = "heal";
        }
        "plane" => {
            keys = vec![KeyF];
            angle = 71;
            held = 51;
            target = "touchdown";
            plane = true;
        }
        "high" => {
            angle = 87;
            held = 116;
        }
        "stone" => {
            held = 36;
            let x = g.actor().x;
            let y = g.actor().y;
            let ground = &mut g.ground;
            for i in ground.cols(x + 2., x + 4.4) {
                for j in ground.rows(y - 0.74, y - 0.001) {
                    ground.tiles[j * ground.width + i] = 2;
                }
            }
        }
        "drop" => {
            // A duellist supported by a narrow shoulder over a cut in the soil.
            g.units[1].x = g.units[0].x + 3.65;
            let a = g.actor();
            let Some(victim) = g
                .units
                .iter()
                .filter(|u| u.team != a.team && u.x > a.x)
                .min_by(|a, b| a.x.total_cmp(&b.x))
            else {
                return Err("Missing target".into());
            };
            let x = victim.x;
            let y = victim.y;
            let foot = x - victim.width * 0.5;
            let ground = &mut g.ground;
            for i in ground.cols(x - 0.92, x + 0.85) {
                let offset = (i as f64 + 0.5) * ground.cell - foot;
                for j in ground.rows(y - 1.23, y - 0.001) {
                    if offset < -0.18 || offset < 0.31 && (j as f64 + 1.) * ground.cell > y - 0.15 {
                        continue;
                    }
                    ground.tiles[j * ground.width + i] = 0;
                }
            }
            let mut probe = g.clone();
            let (el, n) = (22..=77)
                .flat_map(|a| (25..=68).map(move |n| (a, n)))
                .find(|&(a, n)| {
                    probe.clone_from(g);
                    probe
                        .act(&Action::Shoot {
                            angle: a,
                            power: (n as f64 * 2. / 3.).round() as i32,
                            facing: g.actor().facing,
                        })
                        .is_ok()
                        && probe.units[1].alive()
                        && probe.units[1].y < y - 1.
                        && probe.events.iter().any(|e| {
                            e["kind"] == "impact" && e["what"] == "body" && e["target"] == victim.id
                        })
                        && probe
                            .events
                            .iter()
                            .any(|e| e["kind"] == "fall" && e["target"] == victim.id)
                })
                .ok_or_else(|| "No direct hit removing the ledge".to_string())?;
            angle = el;
            held = n;
            target = "fall";
        }
        _ => return Err("unknown fixture".into()),
    }
    let mut probe = g.clone();
    for &key in &keys {
        let id = match key {
            Digit1 => "double",
            Digit2 => "fork",
            Digit3 => "damage",
            Digit4 => "ice",
            Digit5 => "heal",
            _ => continue,
        };
        probe.act(&Action::Item { id: id.to_string() })?;
    }
    let facing = g.actor().facing;
    let power = (held as f64 / 60. / g.r().charge_time * g.r().power[1] as f64).round() as i32;
    probe.act(&if plane {
        Action::Plane {
            facing,
            angle,
            power,
        }
    } else {
        Action::Shoot {
            facing,
            angle,
            power,
        }
    })?;
    let has = |what: &str| probe.events.iter().any(|e| e["kind"] == what);
    if !has(target) && scene != "high" {
        return Err(format!("{scene}: did not produce {target}"));
    }
    if scene == "stone"
        && (probe.ground.tiles != g.ground.tiles
            || !probe
                .events
                .iter()
                .any(|e| e["kind"] == "impact" && e["what"] == "tile"))
    {
        return Err("Stone test must reach intact rock".into());
    }
    println!(
        "{scene} elevation {angle}, power {power}, {} paths, {} ticks",
        probe.motion.paths.len(),
        probe.tick
    );
    Ok((angle, held, keys))
}
fn press(
    state: Res<State>,
    mut film: ResMut<Film>,
    mut step: ResMut<TimeUpdateStrategy>,
    mut mixer: ResMut<crate::view::sound::Mixer>,
    mut keys: MessageWriter<KeyboardInput>,
    mut cameras: Query<&mut Camera>,
) {
    if film.shown < WARM {
        return;
    }
    if film.shown == WARM && film.omitted > 0 {
        // No input is discarded. Run the same controller and mixer at the
        // recorded frame rate, then leave five seconds for the camera to settle.
        let keys = ButtonInput::default();
        let mut c = state.0.lock().unwrap();
        let dt = Duration::from_secs_f64(1. / film.rate).as_secs_f64();
        for _ in 0..film.omitted {
            c.drive(&keys, Vec2::ZERO, 0., dt)
                .expect("Replay seek failed");
            let _ = mixer.render_step(&c, dt);
        }
    }
    // Nothing is drawn on the way to the first picture.
    let near = film.clock + 3. / film.rate >= film.from;
    for mut camera in &mut cameras {
        if camera.is_active != near {
            camera.is_active = near;
        }
    }
    // The time of the picture that is about to be made.
    let dt = 1. / film.rate;
    *step = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(dt));
    film.clock += dt;
    let now = film.clock;
    let index = film.shown - WARM;
    if let Some(pads) = &mut film.pads
        && let Some(code) = pads.step(&mut state.0.lock().unwrap(), index)
    {
        film.script
            .extend([(now, code, true), (now + dt * 0.5, code, false)]);
    }
    if let Some(album) = &film.album
        && (film.shown - WARM) % trail::STRIDE == 0
        && film.ordered < film.frames
    {
        let mut c = state.0.lock().unwrap();
        let held = album
            .seek(&mut c, film.ordered as usize)
            .expect("Replay still");
        let end = now + (trail::STRIDE - 1) as f64 * dt;
        if let Some(key) = held {
            film.script
                .extend([(now, key, true), (end + dt * 0.5, key, false)]);
        }
    }
    if let Some(mut survey) = film.survey.take() {
        let mut client = state.0.lock().unwrap();
        if let Some(key) = survey
            .input(&mut client, &mut film)
            .expect("Navigation check")
        {
            let duration = if key == client.menu.prefs.keys.0[7] {
                8.
            } else {
                1.
            };
            film.script
                .extend([(now, key, true), (now + duration * dt, key, false)]);
        }
        film.survey = Some(survey);
    }
    if film.mouse {
        const CLICKS: &[(f64, f32, f32)] = &[
            (0.72, 224., 460.),
            (1.33, 423., 201.),
            (1.78, 421., 277.),
            (2.16, 435., 352.),
            (2.56, 922., 504.),
            (3.18, 318., 347.),
            (4.08, 646., 448.),
            (4.48, 652., 606.),
            (4.94, 644., 598.),
            (5.43, 199., 502.),
            (6.37, 646., 604.),
            (6.93, 223., 269.),
            (7.47, 700., 355.),
            (8.04, 280., 589.),
            (8.59, 991., 522.),
            (9.15, 420., 384.),
            (9.68, 985., 450.),
            (10.3, 521., 576.),
            (10.86, 886., 570.),
            (11.66, 635., 294.),
            (13.82, 1224., 60.),
            (14.51, 651., 420.),
        ];
        let mut client = state.0.lock().unwrap();
        if let Some(&(t, x, y)) = CLICKS.iter().rev().find(|v| v.0 <= now) {
            let down = now - t < dt;
            client.pointer.set(Some(Vec2::new(x, y)), down, down);
        }
    }
    if let Some(start) = film.aim_at {
        trail::mouse_aim(&mut state.0.lock().unwrap(), now - start, dt);
    }
    if let Some(plane) = film.field
        && let Some(next) = walkthrough::play(&state.0.lock().unwrap(), now, plane)
    {
        film.script.extend(
            next.into_iter()
                .flat_map(|(a, k, b)| [(a, k, true), (b, k, false)]),
        );
        film.field = None;
    }
    // Exercise the same skip key as a spectator, only during an animation.
    if film.skip_after.is_some_and(|t| now > t) && film.shown % 4 == 0 {
        let client = state.0.lock().unwrap();
        if client.show.is_some() && client.h.watching {
            let key = client.menu.prefs.keys.0[6];
            film.script
                .extend([(now, key, true), (now + dt, key, false)]);
        }
    }
    let due: Vec<_> = film.script.iter().filter(|k| k.0 <= now).copied().collect();
    film.script.retain(|k| k.0 > now);
    for (_, key_code, down) in due {
        keys.write(KeyboardInput {
            key_code,
            logical_key: bevy::input::keyboard::Key::Dead(None),
            state: if down {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            },
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }
}
fn capture(
    mut commands: Commands,
    state: Res<State>,
    target: Res<Target>,
    mut film: ResMut<Film>,
    terrain: Res<crate::scene::Rebuilt>,
    mixer: Res<crate::view::sound::Mixer>,
    adapter: Res<RenderAdapterInfo>,
    device: Res<RenderDevice>,
    mut exit: MessageWriter<AppExit>,
) {
    if film.shown == 0 {
        let kind = format!("{:?}", adapter.device_type);
        assert_eq!(kind != "Cpu", on_card(), "Drawing on {}", adapter.name);
    }
    film.shown += 1;
    if film.shown == 1 {
        println!(
            "{:?} first update in {:.3}s",
            adapter.backend,
            film.start.elapsed().as_secs_f32()
        );
    }
    if film.shown == WARM {
        println!(
            "{} / six initial frames in {:.3}s",
            adapter.name,
            film.start.elapsed().as_secs_f32()
        );
    }
    let running = film.shown > WARM && film.clock >= film.from;
    if running {
        film.passed += 1;
        let (frame, seconds) = (film.passed, film.clock + film.omitted as f64 / film.rate);
        if film
            .journey
            .observe(&state.0.lock().unwrap(), frame, seconds)
        {
            film.frames = film
                .frames
                .min(film.ordered + (1.85 * film.rate / film.every as f64) as u32);
        }
        if terrain.0 > 0 {
            println!("frame {} rebuilt {} terrain strips", film.passed, terrain.0);
        }
    }
    if film.bench > 0 {
        if running && film.passed > 12 {
            let now = std::time::Instant::now();
            if let Some(old) = film.previous.replace(now) {
                film.times
                    .push(now.duration_since(old).as_secs_f64() * 1000.);
            }
            if film.times.len() >= film.bench {
                device.poll(PollType::wait_indefinitely()).unwrap();
                let n = film.times.len();
                film.times.sort_unstable_by(f64::total_cmp);
                println!(
                    "{} {} frames mean {:.3} p99 {:.3} ms",
                    film.name,
                    n,
                    film.times.iter().sum::<f64>() / n as f64,
                    film.times[(n * 99).div_ceil(100) - 1]
                );
                std::fs::write(
                    film.folder.join(format!("{}.txt", film.name)),
                    format!(
                        "{} {} frames mean {:.3} p99 {:.3} ms\n{:?}",
                        adapter.name,
                        n,
                        film.times.iter().sum::<f64>() / n as f64,
                        film.times[(n * 99).div_ceil(100) - 1],
                        film.times
                    ),
                )
                .unwrap();
                exit.write(AppExit::Success);
            }
        }
        return;
    }
    if running && (film.passed - 1) % film.every == 0 && film.ordered < film.frames {
        let index = film.ordered;
        film.ordered += 1;
        commands
            .spawn(Screenshot::image(target.0.clone().unwrap()))
            .observe(move |e: On<ScreenshotCaptured>, mut film: ResMut<Film>| {
                let image = e.image.clone().try_into_dynamic().unwrap().into_rgb8();
                let name = if film.frames == 1 {
                    format!("{}.png", film.name)
                } else {
                    format!("{}-{index:04}.png", film.name)
                };
                if let Some(file) = &mut film.raw {
                    use std::io::Write;
                    file.write_all(image.as_raw()).expect("raw frame");
                } else {
                    image.save(film.folder.join(name)).unwrap();
                }
                film.saved += 1;
            });
    }
    if film.ordered > 0 {
        device
            .poll(PollType::wait_indefinitely())
            .expect("Software readback");
    }
    if film.saved == film.frames {
        if film.raw.is_some() {
            let start = (film.from - 1. / film.rate).max(0.);
            mixer
                .export(
                    &film.folder.join(format!("{}.wav", film.name)),
                    start,
                    film.frames as f64 * film.every as f64 / film.rate,
                )
                .expect("offline audio");
        }
        exit.write(AppExit::Success);
    }
    assert!(film.shown < 1_000_000, "Capture timed out");
}

/// The processor draws unless the graphics card is asked for.
fn on_card() -> bool {
    std::env::args().any(|a| a == "--gpu")
}

pub fn run(args: &[String]) -> Result<(), String> {
    let start = std::time::Instant::now();
    assert!(std::env::var_os("WGPU_ADAPTER_NAME").is_none());

    let option = |name: &str| args.windows(2).find(|a| a[0] == name).map(|a| a[1].clone());
    let name = args.first().expect("Name a scene").clone();

    let number = |name: &str| option(name).map(|v| v.parse::<f64>().expect("A number"));
    let album = if name == "album" {
        if args
            .iter()
            .any(|s| matches!(s.as_str(), "--raw" | "--save" | "--bench"))
        {
            return Err("The album only exports stills".into());
        }
        Some(trail::Album::new(option("--replay"), option("--shots"))?)
    } else {
        None
    };
    let (mut session, mut script, from) = if album.is_some() {
        (Client::new(&ddt_core::Rules::default()), Vec::new(), 0.)
    } else if name == "pads" {
        (Client::load_front(), Vec::new(), 0.)
    } else if name == "expedition" {
        let mut client = Client::load_front();
        let seed = option("--seed")
            .unwrap_or_else(|| "810013".into())
            .parse()
            .map_err(|_| "Invalid seed")?;
        let script = trail::departure(
            &mut client,
            option("--theme").as_deref().unwrap_or("letters"),
            seed,
            args.iter().any(|x| x == "--bots"),
            args.iter().any(|x| x == "--save"),
        )?;
        (client, script, 0.)
    } else if matches!(name.as_str(), "replay" | "result" | "timings" | "cadence") {
        let mut client = Client::new(&ddt_core::Rules::default());
        let file = option("--replay").ok_or("Specify --replay and a tape file")?;
        client.replay(&file, number("--speed").unwrap_or(1.).clamp(1., 4.) as u32)?;
        if name == "cadence" {
            return trail::cadence(&mut client);
        }
        if name == "timings" {
            return trail::inspect(&mut client);
        }
        if name == "result" {
            use KeyCode::*;
            // Replay the original actions and automatic turns through the live
            // controller, skipping only display time before the results page.
            for _ in 0..100_000 {
                if client.menu.page == crate::Page::Result {
                    break;
                }
                let mut keys = ButtonInput::default();
                if client.show.is_some() {
                    keys.press(KeyP)
                }
                let dt = if client
                    .mode
                    .as_ref()
                    .is_some_and(|m| m.game().result.is_some())
                {
                    0.
                } else {
                    6.
                };
                client.tick(&keys, false, Vec2::ZERO, 0., dt)?;
            }
            if client.menu.page != crate::Page::Result {
                return Err("Missing result".into());
            }
            if let Some(best) = client.report.totals.best.as_ref() {
                println!(
                    "Peak {} by {} on turn {}. Angle {}, power {}",
                    best.value, best.before.current, best.before.turn, best.angle, best.power
                );
            }
            (
                client,
                if args.iter().any(|s| s == "--still") {
                    vec![]
                } else {
                    vec![(1.44, ArrowLeft, 1.53), (1.95, Enter, 2.02)]
                },
                0.,
            )
        } else {
            let stage = number("--stage").unwrap_or(1.) as usize;
            let turn = number("--turn").unwrap_or(0.) as u64;
            let (cue, prompt) = (option("--cue"), option("--prompt"));
            if cue.is_some() || prompt.is_some() || option("--stop").is_some() {
                trail::seek(
                    &mut client,
                    cue.as_deref(),
                    prompt.as_deref(),
                    number("--stop").unwrap_or(1.) as usize,
                    number("--nth").unwrap_or(1.) as usize,
                )?;
            } else if stage > 1 || turn > 0 {
                journey::seek(&mut client, stage, turn)?;
            }
            let keys =
                if let Some(command) = prompt.as_deref().and_then(|s| s.strip_prefix("hand_")) {
                    trail::local_hand(&mut client, command)?
                } else {
                    vec![]
                };
            (client, keys, 0.)
        }
    } else if name == "field" || name == "remap_all" {
        let mut client = Client::load_front();
        if args.iter().any(|v| v == "--save") {
            client.restore_settings();
        }
        let script = if name == "field" {
            let seed = option("--seed")
                .unwrap_or_else(|| "57".into())
                .parse()
                .map_err(|_| "Invalid seed")?;
            let map = option("--map").unwrap_or_else(|| "jungle".into());
            let hard = option("--difficulty").as_deref() == Some("hard");
            walkthrough::field(
                &mut client,
                &map,
                seed,
                hard,
                args.iter().any(|v| v == "--clock"),
            )?
        } else {
            walkthrough::keys()
        };
        (client, script, 0.)
    } else if name == "archive_play" {
        let client = Client::load_front();
        let file = option("--replay").ok_or("Specify a replay file")?;
        (client, journey::archive(&file)?, 0.)
    } else if name == "versus" {
        let mut client = Client::load_front();
        if args.iter().any(|v| v == "--save") {
            client.restore_settings();
        }
        let seed = option("--seed")
            .unwrap_or_else(|| "1201".into())
            .parse()
            .map_err(|_| "Invalid seed")?;
        let map = option("--map").unwrap_or_else(|| "random".into());
        let script = journey::versus(
            &mut client,
            seed,
            &map,
            number("--best-of").unwrap_or(3.) as u8,
            number("--speed").unwrap_or(1.) as u32,
        )?;
        (client, script, 0.)
    } else {
        scene(
            if matches!(name.as_str(), "campaign" | "survey") {
                "menu"
            } else {
                &name
            },
            &option("--map").unwrap_or_else(|| "jungle".into()),
            (number("--stage").unwrap_or(1.) as usize).saturating_sub(1),
        )?
    };
    if matches!(name.as_str(), "atlas" | "lobby" | "campaign") {
        session.menu.hard = match option("--difficulty").as_deref() {
            None | Some("normal") => false,
            Some("hard") => true,
            _ => return Err("Expected --difficulty normal or hard".into()),
        };
    }
    if name == "campaign" {
        if args.iter().any(|v| v == "--save") {
            session.restore_settings();
        }
        let seed = option("--seed")
            .unwrap_or_else(|| "57".into())
            .parse()
            .map_err(|_| "Invalid seed")?;
        script = journey::start(&mut session, seed, number("--speed").unwrap_or(1.) as u32)?;
    }
    if name == "survey" && !args.iter().any(|v| v == "--save") {
        return Err(
            "The survey needs --save in a disposable folder to open its last replay".into(),
        );
    }
    if matches!(name.as_str(), "languages" | "survey") && args.iter().any(|v| v == "--save") {
        session.restore_settings();
    }
    let pads = if name == "pads" {
        Some(crate::pad::demo::Demo::new(&mut session, args)?)
    } else {
        None
    };
    if let Some(code) = option("--lang") {
        let lang = crate::Language::parse(&code).ok_or("Expected --lang zh, en or ja")?;
        session.menu.prefs.language = lang;
        session.canvas.change_language(lang);
    }
    if let Some(id) = option("--avatar")
        && let Some(i) = session.h.members.iter().position(|&name| name == id)
    {
        session.h.members.swap(0, i);
    }
    if let Some(rate) = number("--speed") {
        let key = match rate as usize {
            4 => KeyCode::Digit4,
            2 => KeyCode::Digit2,
            _ => KeyCode::Digit1,
        };
        session.h.speed = rate.clamp(1., 4.) as u32;
        if name != "replay"
            && let Some((_, _, t)) = script.iter().find(|(_, k, _)| *k == KeyCode::Space)
        {
            script.push((t + 0.046, key, t + 0.089));
        }
    }
    if let Some(page) = number("--journal") {
        script.push((0., session.menu.prefs.keys.0[18], 30.));
        for i in 0..(page as usize).saturating_sub(1).min(50) {
            let t = 0.15 + 0.15 * i as f64;
            script.push((t, session.menu.prefs.keys.0[1], t + 0.052));
        }
    }
    if args.iter().any(|s| s == "--ruler") {
        script.push((0., session.menu.prefs.keys.0[7], 30.));
    }
    if let Some(t) = number("--hurry-at") {
        script.push((t, session.menu.prefs.keys.0[19], t + 30.));
    }
    if let Some(t) = number("--skip-at") {
        script.push((t, KeyCode::KeyP, t + 0.046));
    }
    if let Some(v) = option("--name")
        && (v.is_empty() || v.contains(['/', '\\', ':']) || v == ".." || v == ".")
    {
        return Err("Give a plain file stem".into());
    }
    let quality = match option("--quality").as_deref() {
        Some("low") => 0,
        Some("high") => 2,
        _ => 1,
    };
    session.menu.prefs.quality = quality;
    let size = option("--size").unwrap_or("1280x720".into());
    let (w, h) = size.split_once('x').expect("Size as 1280x720");
    let folder = PathBuf::from(option("--out").unwrap_or("dist/frames".into()));
    std::fs::create_dir_all(&folder).unwrap();
    let trace = if args.iter().any(|a| a == "--trace") {
        let stem = option("--name").unwrap_or_else(|| name.clone());
        Some(std::io::BufWriter::new(
            std::fs::File::create(folder.join(format!("{stem}.txt"))).map_err(|e| e.to_string())?,
        ))
    } else {
        None
    };
    let opening = matches!(name.as_str(), "opening" | "field" | "remap_all");
    let jump = option("--jump-frames")
        .map(|n| n.parse::<u32>())
        .transpose()
        .map_err(|_| "Expected a frame number")?
        .unwrap_or(0);
    let rate = number("--rate").unwrap_or(if pads.is_some() { 60. } else { 30. });
    if pads.is_some() && rate != 60. {
        return Err("The gamepad scene uses a 60 Hz script".into());
    }
    if jump > 0
        && (name != "replay"
            || !script.is_empty()
            || option("--at").is_some()
            || option("--skip-after").is_some()
            || jump >= 1_000_000
            || !(1.0..=240.).contains(&rate))
    {
        return Err("--jump-frames requires a plain replay and valid frame rate".into());
    }
    let omitted = jump.saturating_sub((5. * rate) as u32);
    let mut film = Film {
        pads,
        omitted,
        album,
        journey: journey::Journey {
            stop: args.iter().any(|v| v == "--until-result"),
            trace,
            ..default()
        },
        aim_at: if name == "expedition" && args.iter().any(|a| a == "--mouse-aim") {
            Some(script.iter().map(|v| v.2).fold(0., f64::max) + 0.40)
        } else {
            None
        },
        mouse: name == "mouse",
        skip_after: number("--skip-after"),
        survey: (name == "survey").then(survey::Survey::default),
        field: (name == "field").then(|| args.iter().any(|v| v == "--fly")),
        script: script
            .into_iter()
            .flat_map(|(a, k, b)| [(a, k, true), (b, k, false)])
            .collect(),
        from: if jump == 0 {
            number("--at").unwrap_or(from)
        } else {
            ((jump - omitted) as f64 + 0.5) / rate
        },
        frames: number("--frames").unwrap_or(1.) as u32,
        rate,
        every: number("--every").unwrap_or(1.).max(1.) as u32,
        raw: if args.iter().any(|a| a == "--raw") {
            Some(
                std::fs::File::create(folder.join(format!(
                    "{}.rgb",
                    option("--name").unwrap_or_else(|| name.clone())
                )))
                .map_err(|e| e.to_string())?,
            )
        } else {
            None
        },
        folder,
        name: option("--name").unwrap_or(name),
        shown: 0,
        passed: 0,
        ordered: 0,
        saved: 0,
        clock: 0.,
        start,
        previous: None,
        times: vec![],
        bench: number("--bench").unwrap_or_default() as usize,
    };
    if let Some(book) = film.album.as_ref() {
        film.frames = book.len() as u32;
        film.from = (trail::STRIDE as f64 - 0.5) / 60.;
        film.rate = 60.;
        film.every = trail::STRIDE;
    }
    let settings = WgpuSettings {
        // Match the desktop renderer on a card. Software uses WARP.
        backends: if on_card() && !args.iter().any(|a| a == "--dx12") {
            WgpuSettings::default().backends
        } else {
            Some(Backends::DX12)
        },
        force_fallback_adapter: !on_card(),
        ..default()
    };
    let mut app = App::new();
    app.init_resource::<crate::scene::Preload>();
    if opening {
        app.init_resource::<crate::scene::Opening>();
    }
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>()
            .set(RenderPlugin {
                render_creation: settings.into(),
                synchronous_pipeline_compilation: true,
                ..default()
            }),
    )
    .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO));
    let mut image = Image::new_target_texture(
        w.parse().unwrap(),
        h.parse().unwrap(),
        TextureFormat::Bgra8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Target(Some(handle)))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(State(Mutex::new(session)))
        .insert_resource(Quality(quality))
        .insert_resource(film)
        .add_plugins(Display)
        .add_systems(Startup, |film: Res<Film>| {
            println!("startup in {:.3}s", film.start.elapsed().as_secs_f32())
        })
        .add_systems(First, press)
        .add_systems(Last, capture)
        .run();
    Ok(())
}
