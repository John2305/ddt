use super::*;
use KeyCode::*;

pub(crate) fn duel() -> Game {
    static ROOT: std::sync::Once = std::sync::Once::new();
    ROOT.call_once(|| {
        std::env::set_current_dir(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap(),
        )
        .unwrap();
    });
    Game::new(Data::load("jungle").unwrap(), true, 2, 99)
}

#[test]
fn tap_hold_and_release_at_three_refresh_rates() {
    let g = duel();
    for rate in [60, 143, 240] {
        let dt = 1. / rate as f64;
        for (key, start, sign) in [(ArrowUp, 0, 1), (ArrowDown, 90, -1)] {
            for seconds in [0.08, 0.24, 0.25, 0.5, 1., 1.25, 1.75, 2.] {
                let mut h = Hud::new(g.r(), 0);
                h.angle = start as f64;
                let mut keys = ButtonInput::default();
                keys.press(key);
                let frames = (seconds / dt).round() as usize;
                for i in 0..=frames {
                    if i == frames {
                        keys.release(key)
                    }
                    assert!(Client::input(&mut h, &g, &keys, dt).is_none());
                    let t = (i as f64 * dt - 0.25).max(0.);
                    let degrees = if t <= 1. {
                        20. * t + 22. * t * t
                    } else {
                        42. + 64. * (t - 1.)
                    };
                    let expected = start + sign * ((degrees + 1e-8).floor() as i32 + 1).min(90);
                    assert_eq!(h.angle, expected as f64, "{rate} Hz frame {i}");
                    keys.clear();
                }
                let final_angle = h.angle;
                Client::input(&mut h, &g, &keys, dt);
                assert_eq!(h.angle, final_angle);
            }
        }
        for seconds in [0., 0.08, 0.25, 1., 1.25, 2.5, 2.8, 4., 5., 6.3] {
            let mut h = Hud::new(g.r(), 0);
            let mut keys = ButtonInput::default();
            keys.press(Space);
            let frames = (seconds / dt).round() as usize;
            assert_eq!(h.power(g.r()), 0);
            for i in 0..=frames {
                if i == frames {
                    keys.release(Space);
                }
                let shot = Client::input(&mut h, &g, &keys, dt);
                let t = (i as f64 / rate as f64) % 5.;
                let value = (t.min(5. - t) * 40. + 1e-7).round() as i32;
                if i < frames {
                    assert!(shot.is_none());
                    assert_eq!(h.power(g.r()), value, "{rate} Hz frame {i}");
                } else {
                    let Some(Input::Do {
                        action: Action::Shoot { power, .. },
                        ..
                    }) = shot
                    else {
                        panic!("missing release")
                    };
                    assert_eq!(power, value.max(1));
                    assert_eq!(h.power(g.r()), 0);
                }
                keys.clear();
            }
        }
    }
}

#[test]
fn balance_stays_level_for_the_wave_while_the_next_turn_is_already_reset() {
    let _ = duel();
    let mut data = Data::load("harbor").unwrap();
    data.isolate(1).unwrap();
    let mut g = Game::new(data, false, 3, 127);
    while g.selecting() {
        g.choose(0).unwrap();
    }
    for (i, u) in g.units.iter_mut().enumerate() {
        u.x = if i == g.current {
            2.5
        } else if i == g.seats {
            5.
        } else {
            8. + 2. * i as f64
        };
    }
    g.units[g.seats].statuses.insert("ballast".into(), 2);
    g.wind = 0.;
    let before = g.clone();
    g.act(&Action::Shoot {
        facing: Facing::Right,
        angle: 6,
        power: 75,
    })
    .unwrap();
    let mut show = Playback::from_action(before, &g, 1., true);
    let at = show
        .cues
        .iter()
        .find(|e| e.kind() == "ballast_even")
        .unwrap()
        .end;
    // Step through the impact pause at recording speed.
    for _ in 0..600 {
        show.advance(1. / 60., &g);
        if show.time >= at + 0.18 {
            break;
        }
    }
    assert!(show.time >= at + 0.18 && show.time < show.duration);
    let counts = |room: &Game| {
        room.units
            .iter()
            .filter(|u| u.kind == "tide_pan")
            .map(|u| u.status("ballast"))
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(&show.before), [3, 3]);
    assert_eq!(counts(&g), [3, 1]);
}

#[test]
fn harbor_and_kiln_have_a_cover_and_a_per_move_performance() {
    let _ = duel();
    let root = voxel::assets();
    let kit = props::Kit::load(Handle::default()).unwrap();
    let wave = |name: &str| assert!(root.join(format!("sound/{name}.wav")).is_file(), "{name}");
    for chapter in ["harbor", "kiln"] {
        let data = Data::load(chapter).unwrap();
        let theme = theme::Theme::open(chapter, theme::WorldStyle::of(chapter));
        assert!(theme.smooth && theme.layers.len() >= 3);
        for (id, _) in theme.layers.iter().flat_map(|l| &l.items) {
            assert!(kit.library.models.contains_key(id), "{chapter} {id}");
        }
        assert!(root.join(format!("themes/covers/{chapter}.png")).is_file());
        wave(chapter);
        wave(&format!("{chapter}_boss"));
        for u in data.dungeon.stages.iter().flat_map(|s| &s.spawns) {
            let id = &u.kind;
            let m = &data.monsters[id];
            assert!(kit.library.models.contains_key(&m.model), "{id}");
            assert!(
                root.join(format!("icons/portrait/{id}.png")).is_file(),
                "{id}"
            );
            for suffix in ["call", "hit", "down"] {
                wave(&format!("{id}_{suffix}"));
            }
            for skill in &m.moves {
                let key = actors::motion_id(id, &skill.id);
                assert!(
                    kit.clips[&m.model].find(key).unwrap().release.is_some(),
                    "{key}"
                );
                assert!(
                    root.join(format!("icons/intent/{id}_{key}.png")).is_file(),
                    "{id}_{key}"
                );
                for suffix in ["prep", "cast"] {
                    wave(&format!("{id}_{key}_{suffix}"));
                }
            }
        }
    }
}

#[test]
fn tap_turn_walk_and_stop() {
    for rate in [60, 143, 240] {
        let mut g = duel();
        let mut h = Hud::new(g.r(), 0);
        h.reset(&g);
        let mut k = ButtonInput::default();
        let x = g.actor().x;
        let dt = 1. / rate as f64;
        k.press(ArrowLeft);
        for j in 0..rate / 10 {
            let command = Client::input(&mut h, &g, &k, dt);
            if j == 0 {
                assert!(matches!(
                    command,
                    Some(Input::Do {
                        action: Action::Turn,
                        ..
                    })
                ));
                let old = g.actor().stamina;
                g.act(&Action::Turn).unwrap();
                assert_eq!(g.actor().facing, Facing::Left);
                assert_eq!(g.actor().stamina, old);
            } else {
                assert!(command.is_none())
            }
            assert_eq!(h.facing, Facing::Left);
            k.clear();
        }
        k.release(ArrowLeft);
        assert!(Client::input(&mut h, &g, &k, dt).is_none());
        k.clear();
        k.press(ArrowLeft);
        for _ in 0..rate {
            let Some(Input::Do { action, .. }) = Client::input(&mut h, &g, &k, dt) else {
                panic!("late stride")
            };
            g.act(&action).unwrap();
            k.clear();
        }
        k.release(ArrowLeft);
        assert!(Client::input(&mut h, &g, &k, dt).is_none());
        assert!((x - g.actor().x - 1.5).abs() < 1e-6);
        assert!((g.actor().stamina - 70.).abs() < 1e-6);
    }
}

#[test]
fn angles_belong_to_seats_and_camera_returns() {
    let mut g = duel();
    let mut h = Hud::new(g.r(), 0);
    let mut k = ButtonInput::default();
    k.press(ArrowDown);
    Client::input(&mut h, &g, &k, DT);
    g.act(&Action::Skip).unwrap();
    h.reset(&g);
    assert_eq!(h.angle, 45.);
    g.act(&Action::Shoot {
        angle: 7,
        power: 62,
        facing: Facing::Left,
    })
    .unwrap();
    h.reset(&g);
    assert_eq!(h.angle, 44.);
    h.pan_camera(true, Vec2::new(50., 100.), 50., 1., DT);
    h.pan_camera(false, Vec2::ZERO, 50., 0., 1.);
    assert_eq!(h.pan, [-1., 2.]);
    assert!(h.zoom > 1.);
    for _ in 0..150 {
        h.pan_camera(false, Vec2::ZERO, 50., 0., DT);
    }
    assert_eq!(h.pan, [0., 0.]);
}

#[test]
fn actor_rigs_and_release_points() {
    let root = voxel::assets();
    let library = voxel::Library::load(&root).unwrap();
    for id in ["post", "star", "tide"] {
        let model = library.model(id);
        let parts: Vec<_> = model.parts.iter().map(|p| p.name.as_str()).collect();
        let clips = clip::Clips::load(&root, &format!("{id}.txt"), &parts).unwrap();
        assert_eq!(clips.get("shoot").release, Some(0.));
        for (i, m) in voxel::meshes(model, &library.palette, voxel::Cut::ALL)
            .iter()
            .enumerate()
        {
            assert!(m.count_vertices() > 0, "{id} {i}");
        }
    }
}

#[test]
fn timed_shots_apply_exactly_once_at_all_three_rates() {
    let _ = duel();
    for name in [
        "double", "fork", "ice", "heal", "plane", "stone", "drop", "high",
    ] {
        let mut g = Game::new(
            Data::load("jungle").unwrap(),
            name == "drop",
            if name == "drop" { 2 } else { 3 },
            5,
        );
        while g.selecting() {
            g.choose(0).unwrap();
        }
        let (angle, held, keys) = capture::shot_setup(&mut g, name).unwrap();
        for key in keys {
            let id = match key {
                Digit1 => "double",
                Digit2 => "fork",
                Digit3 => "damage",
                Digit4 => "ice",
                Digit5 => "heal",
                _ => continue,
            };
            g.act(&Action::Item { id: id.into() }).unwrap()
        }
        let mut after = g.clone();
        let power = (held as f64 * 2. / 3.).round() as i32;
        let facing = g.actor().facing;
        after
            .act(&if name == "plane" {
                Action::Plane {
                    angle,
                    power,
                    facing,
                }
            } else {
                Action::Shoot {
                    angle,
                    power,
                    facing,
                }
            })
            .unwrap();
        for speed in [1., 2., 4.] {
            let mut show = Playback::from_action(g.clone(), &after, speed, false);
            let mut applied = show.next;
            for _ in 0..750 {
                if show.time >= show.duration {
                    break;
                }
                show.advance(1. / 60., &after);
                assert_eq!(show.begin, applied);
                applied = show.next;
                for c in &show.cues[show.begin..show.next] {
                    assert!(c.end <= show.time + 1e-7);
                }
            }
            assert_eq!(applied, show.cues.len());
            assert!(show.before.ground.tiles == after.ground.tiles, "{name}");
            assert_eq!(show.motion.paths.len(), after.motion.paths.len());
            for (a, b) in show.motion.paths.iter().zip(&after.motion.paths) {
                assert_eq!(a.points, b.points);
                assert_eq!(a.delay, b.delay);
            }
            for (a, b) in show.before.units.iter().zip(&after.units) {
                assert_eq!((a.hp, a.frozen), (b.hp, b.frozen), "{name}");
                assert_eq!(a.feet(), b.feet(), "{name} {}", a.id);
            }
        }
    }
}
#[test]
fn debris_stays_above_the_floor() {
    let g = duel();
    let p = Vec2::new(g.actor().x as f32, g.actor().y as f32 + 0.08);
    for i in 1..60 {
        let (at, bounces) = effects::chip(&g.ground, p, Vec2::new(1.4, 3.), i as f32 / 60., 0.055);
        assert!(at.y >= g.actor().y as f32 + 0.04);
        if i == 59 {
            assert_eq!(bounces, 2);
        }
    }
}

#[test]
fn skip_during_flight_reveals_the_resolved_turn() {
    let before = duel();
    let mut after = before.clone();
    after
        .act(&Action::Shoot {
            angle: 44,
            power: 33,
            facing: before.actor().facing,
        })
        .unwrap();
    for t in [0., 0.43, 1.32] {
        let mut client = Client::new(after.r());
        client.menu.seats = [0; 3];
        client.menu.duel = true;
        client.start(after.clone(), 99).unwrap();
        client.h.reset(&before);
        let mut timeline = Playback::from_action(before.clone(), &after, 1., false);
        timeline.advance(t, &after);
        client.show = Some(timeline);
        let mut keys = ButtonInput::default();
        keys.press(KeyP);
        client.tick(&keys, false, Vec2::ZERO, 0., 1. / 60.).unwrap();
        assert!(client.show.is_none());
        let result = client.mode.as_ref().unwrap().game();
        assert_eq!(after.current, result.current);
        assert_eq!(after.turn, result.turn);
        assert_eq!(after.ground.tiles, result.ground.tiles);
        assert_eq!(after.actor().facing, client.h.facing);
        for (u, v) in after.units.iter().zip(&result.units) {
            assert_eq!((u.hp, u.feet()), (v.hp, v.feet()));
        }
    }
}

#[test]
fn flight_end_cannot_overwrite_a_landing_at_a_fractional_frame() {
    let path = ddt_core::Path {
        delay: 0,
        points: vec![[0., 1.]; 237],
        impact: false,
    };
    assert_eq!(
        lens::flight(&path, 236. * DT - 1e-12),
        Some((Vec2::Y, true))
    );
    assert_eq!(
        lens::flight(&path, 236. * DT - 1e-5),
        Some((Vec2::Y, false))
    );
}

#[test]
fn walk_over_stairs_without_stopping_for_landings() {
    let _ = duel();
    let (mut c, _, _) = capture::scene("crawl", "jungle", 0).unwrap();
    let mut k = ButtonInput::default();
    for (key, n) in [(ArrowRight, 100), (ArrowLeft, 65)] {
        k.press(key);
        for frame in 0..n {
            let x = c.mode.as_ref().unwrap().game().actor().x;
            c.tick(&k, false, Vec2::ZERO, 0., 1. / 60.).unwrap();
            assert!(c.show.is_none(), "landing {frame} {x}");
            let g = c.mode.as_ref().unwrap().game();
            if frame >= 9 {
                assert!(
                    ((x - g.actor().x).abs() - g.r().walk / 60.).abs() < 1e-6,
                    "missed step {frame}"
                );
            }
            k.clear();
        }
        k.release(key);
    }
}

#[test]
fn align_three_monster_clips_and_frame_every_boss_target() {
    let _ = duel();
    let kit = props::Kit::load(Handle::default()).unwrap();
    for stage in 0..3 {
        let (mut c, _, _) = capture::scene("foe", "jungle", stage).unwrap();
        c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        let s = c.show.as_mut().unwrap();
        s.sync_clips(&kit);
        let atk = s.attack.as_ref().unwrap();
        let g = &s.before;
        let name = &g.data.monsters[&g.actor().kind].model;
        let clip = kit.clips[name].get(&atk.clip);
        assert!(((atk.hit - atk.begin) * 60. - clip.release.unwrap() as f64).abs() < 1e-5);
        assert!(s.time <= atk.begin && atk.finish <= s.duration);
        if g.actor().boss {
            let mut l = lens::Lens::default();
            l.track(g, &c.h, Some(s), 1. / 60.);
            for u in g.units.iter().filter(|u| u.human() || u.boss) {
                let px = l.project(lens::xy(u.feet()));
                assert!((48. ..=1232.).contains(&px.x), "{px:?}");
            }
        }
    }
}

#[test]
fn win_and_cheer_before_loading_new_terrain() {
    let _ = duel();
    let (c, _, _) = capture::scene("cheer", "jungle", 0).unwrap();
    let before = c.mode.as_ref().unwrap().game().clone();
    let mut g = before.clone();
    g.act(&Action::Shoot {
        angle: 57,
        power: 33,
        facing: g.actor().facing,
    })
    .unwrap();
    let s = Playback::from_action(before, &g, 1., false);
    assert!(s.cues.iter().any(|e| e.kind() == "clear"));
    assert!(
        s.cues
            .iter()
            .all(|e| e.kind() != "stage" && e.end < s.duration - 2.)
    );
    assert_eq!(g.stage, 1);
}

#[test]
fn angle_lock_allows_an_unrestricted_plane_and_returns_to_the_interval() {
    let mut g = duel();
    g.units[0].statuses.insert("last_angle".into(), 21);
    g.units[0].statuses.insert("angle_lock".into(), 7);
    let mut h = Hud::new(g.r(), 0);
    h.reset(&g);
    assert_eq!(h.angle, 27.);
    for (key, expected) in [(ArrowUp, 27.), (KeyF, 27.), (ArrowUp, 28.), (KeyF, 27.)] {
        let mut k = ButtonInput::default();
        k.press(key);
        Client::input(&mut h, &g, &k, 1. / 60.);
        assert_eq!(h.angle, expected);
    }
}

#[test]
fn enter_selects_the_highlighted_option_and_preserves_the_team_choices() {
    let _ = duel();
    let (mut client, _, _) = capture::scene("choose", "jungle", 0).unwrap();
    let mut chosen = vec![];
    for i in 0..3 {
        let g = client.mode.as_ref().unwrap().game();
        assert_eq!(g.current, i);
        assert_eq!(g.chosen, chosen);
        chosen.push(g.options[1].clone());
        for key in [ArrowRight, Enter] {
            let mut keys = ButtonInput::default();
            keys.press(key);
            client.tick(&keys, false, Vec2::ZERO, 0., 1. / 60.).unwrap();
        }
    }
    let g = client.mode.as_ref().unwrap().game();
    assert!(!g.selecting());
    assert_eq!(g.chosen, chosen);
}

fn tap(client: &mut Client, code: KeyCode) {
    let mut k = ButtonInput::default();
    k.press(code);
    client.drive(&k, Vec2::ZERO, 0., 1. / 60.).unwrap();
}
#[test]
fn choice_of_seat_survives_a_gap_and_a_restart() {
    let _ = duel();
    let (mut c, _, _) = capture::scene("lobby", "jungle", 0).unwrap();
    c.menu.slots = [0, c.menu.bots.len() + 1, 0];
    c.menu.cast = [2, 1, 0];
    tap(&mut c, Enter);
    assert_eq!(c.mode.as_ref().unwrap().game().seats, 2);
    assert_eq!(&c.h.members[..2], &["star", "post"]);
    for key in [Digit1, Digit1, Escape, ArrowDown, Enter] {
        tap(&mut c, key)
    }
    assert!(c.mode.as_ref().unwrap().game().selecting());
    assert_eq!(&c.h.members[..2], &["star", "post"]);
    for key in [Escape, ArrowUp, Enter] {
        tap(&mut c, key)
    }
    assert!(c.mode.is_none());
    assert_eq!(c.menu.page, Page::Title);
}
#[test]
fn pointer_uses_the_drawn_buttons_and_releases_after_a_click() {
    let _ = duel();
    let mut c = Client::load_front();
    let mut click = |x: f32, y: f32, expected: Page| {
        c.canvas.hot.clear();
        c.canvas.menu(&c.menu, 0.);
        c.pointer.set(Some(Vec2::new(x, y)), true, true);
        c.drive(&ButtonInput::default(), Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        c.pointer.set(Some(Vec2::new(x, y)), false, false);
        c.drive(&ButtonInput::default(), Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        assert_eq!(expected, c.menu.page);
    };
    click(180., 460., Page::Settings);
    click(382., 198., Page::Settings);
    click(867., 501., Page::Keys);
    click(635., 601., Page::Settings);
    click(634., 600., Page::Title);
    click(188., 509., Page::Help);
    click(634., 608., Page::Title);
    click(188., 268., Page::Atlas);
    click(699., 342., Page::Atlas);
    click(966., 525., Page::Seats);
    assert_eq!(c.menu.prefs.volume[0], 50);
    assert_eq!(c.menu.dungeon, 1);
}
#[test]
fn saved_controls_reconstruct_press_hold_release_and_preserve_unique_keys() {
    let g = duel();
    let mut p = front::Preferences::defaults(g.r());
    assert!(p.keys.set(4, KeyF));
    assert_eq!(p.keys.0[5], Space);
    assert!(p.keys.set(5, KeyD));
    assert!(!p.keys.set(5, Escape));
    p.shake = false;
    assert!(p.full);
    assert_eq!(p.quality, 2);
    assert!(matches!(
        window_mode(p.full),
        bevy::window::WindowMode::BorderlessFullscreen(_)
    ));
    p.quality = 1;
    p.pace = 0;
    p.full = false;
    p.volume = [11, 0, 91];
    assert!(!p.score("a", 0, 1));
    assert!(!p.scores.contains_key("a"));
    assert!(p.score("a", 2, 91));
    assert!(!p.score("a", 1, 22));
    assert!(p.score("a", 2, 90));
    assert!(p.score("a", 3, 107));
    assert!(!p.score("a", 3, 108));
    let mut loaded = front::Preferences::defaults(g.r());
    loaded.read(&p.export());
    assert_eq!(loaded.export(), p.export());
    let mut k = ButtonInput::default();
    k.press(KeyF);
    let pressed = loaded.keys.map(&k, false);
    assert!(pressed.just_pressed(Space) && !pressed.pressed(KeyF));
    k.clear();
    assert!(loaded.keys.map(&k, false).pressed(Space));
    assert!(!loaded.keys.map(&k, false).just_pressed(Space));
    k.release(KeyF);
    assert!(loaded.keys.map(&k, false).just_released(Space));
    assert!(!loaded.keys.map(&k, false).pressed(Space));
}
#[test]
fn keyboard_access_to_every_setting_and_help() {
    let _ = duel();
    let mut c = Client::load_front();
    for k in [ArrowDown, ArrowDown, ArrowDown, ArrowDown, Enter] {
        tap(&mut c, k)
    }
    assert_eq!(c.menu.page, Page::Settings);
    for i in 0..9 {
        assert_eq!(c.menu.row, i);
        let initial = c.menu.prefs.export();
        tap(&mut c, ArrowRight);
        assert_ne!(c.menu.prefs.export(), initial);
        tap(&mut c, ArrowLeft);
        assert_eq!(c.menu.prefs.export(), initial);
        tap(&mut c, ArrowDown);
    }
    tap(&mut c, Enter);
    assert_eq!(c.menu.page, Page::Keys);
    for k in [Enter, KeyA, Escape, Escape, ArrowDown, Enter] {
        tap(&mut c, k)
    }
    assert_eq!(c.menu.page, Page::Help);
    assert_eq!(c.menu.prefs.keys.0[0], KeyA);
}
#[test]
fn highlight_uses_damage_per_action_and_leaves_the_result_untouched() {
    let mut g = duel();
    let mut c = Client::new(g.r());
    c.menu.duel = true;
    c.menu.seats = [0; 3];
    let action = Input::play(Action::Shoot {
        angle: 52,
        power: 47,
        facing: Facing::Right,
    });
    for (i, points) in [287, 900, 325].into_iter().enumerate() {
        let before = g.clone();
        g.stats[0].damage += points;
        g.turn += 1;
        c.report
            .note(&before, &g, Some(&action), i + 2, &[i as i32 * 47, 0, 0]);
    }
    assert_eq!(c.report.totals.best.as_ref().unwrap().value, 900);
    c.start(g, 13).unwrap();
    if let Some(Mode::Live(s)) = &mut c.mode {
        s.game.result = Some(0);
    }
    c.h.speed = 4;
    c.h.last = [28, 43, 56];
    c.h.older = [63, 50, 18];
    c.h.pan = [-2., 1.];
    c.h.angle = 32.;
    tap(&mut c, ArrowLeft);
    for exit in [Some(Escape), Some(KeyP), Some(Enter), None] {
        tap(&mut c, Enter);
        assert!(c.report.playing());
        assert_eq!(c.h.older[0], 47);
        assert_eq!(c.h.speed, 1);
        if let Some(key) = exit {
            tap(&mut c, key);
        } else {
            c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 16.)
                .unwrap();
        }
        assert!(!c.report.playing());
        assert_eq!(c.h.speed, 4);
        assert_eq!(c.h.last, [28, 43, 56]);
        assert_eq!(c.h.older, [63, 50, 18]);
        assert_eq!(c.h.pan, [-2., 1.]);
        assert_eq!(c.h.angle, 32.);
    }
    assert_eq!(c.mode.as_ref().unwrap().game().stats[0].damage, 1512);
    assert_eq!(c.menu.page, Page::Result);
}

#[test]
fn volume_drag_clamps_to_the_captured_rail_until_release() {
    let _ = duel();
    let mut c = Client::load_front();
    c.menu.open(Page::Settings, 0);
    c.canvas.menu(&c.menu, 0.);
    let original = c.menu.prefs.volume;
    for (x, y, click, held, value) in [
        (382., 198., true, true, 50),
        (150., 274., false, true, 0),
        (824., 274., false, true, 100),
        (462., 342., false, true, 90),
        (462., 342., false, false, 90),
        (422., 274., false, false, 90),
    ] {
        c.pointer.set(Some(Vec2::new(x, y)), click, held);
        c.drive(&ButtonInput::default(), Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        assert_eq!(c.menu.prefs.volume, [value, original[1], original[2]]);
    }
}

#[test]
fn tree_releases_against_every_living_target_on_the_light_cue() {
    let _ = duel();
    let kit = props::Kit::load(Handle::default()).unwrap();
    let (mut c, _, _) = capture::scene("discharge", "jungle", 2).unwrap();
    c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)
        .unwrap();
    let s = c.show.as_mut().unwrap();
    s.sync_clips(&kit);
    let a = s.attack.as_ref().unwrap();
    assert_eq!(a.skill, "release");
    assert!(a.hit > s.time && a.finish <= s.duration);
    let hit = a.hit;
    let count = s
        .cues
        .iter()
        .filter(|e| e.kind() == "damage" && e.end == hit)
        .count();
    assert_eq!(count, 3);
    assert!(s.before.actor().charging);
    let final_state = c.mode.as_ref().unwrap().game();
    s.advance(hit - s.time + 0.001, final_state);
    assert!(!s.before.actor().charging);
    for i in 0..3 {
        assert_eq!(s.before.units[i].hp, final_state.units[i].hp)
    }
}

#[test]
fn jungle_roster_has_intent_art_and_animation_for_each_attack() {
    check_roster(
        "jungle",
        &["crawler", "pitcher", "captain", "old_tree", "spark"],
    );
}

#[test]
fn a_rear_hit_precedes_the_captains_turn() {
    let _ = duel();
    let (c, _, _) = capture::scene("panel", "jungle", 1).unwrap();
    let mut g = c.mode.as_ref().unwrap().game().clone();
    g.current = 0;
    let j = g.units.iter().position(|x| x.kind == "captain").unwrap();
    g.units[j].facing = Facing::Left;
    let mut end = g.clone();
    end.units[j].facing = Facing::Right;
    end.events = vec![
        serde_json::json!({"tick":4,"kind":"damage","target":g.units[j].id,"at":g.units[j].feet(),"value":300,"hp":1300}),
        serde_json::json!({"tick":4,"kind":"face","target":g.units[j].id,"at":g.units[j].feet(),"facing":Facing::Right}),
    ];
    let mut play = Playback::from_action(g, &end, 1., false);
    play.advance(0.05, &end);
    assert_eq!(play.before.units[j].facing, Facing::Right);
    assert_eq!(play.swivel(&play.before.units[j]), Some((Facing::Left, 0.)));
    play.advance(0.63, &end);
    assert!((0.1..0.9).contains(&play.swivel(&play.before.units[j]).unwrap().1));
    play.advance(0.26, &end);
    assert!(play.swivel(&play.before.units[j]).is_none());
}

#[test]
fn free_steps_consume_the_allowance_before_stamina() {
    let mut g = duel();
    let i = g.current;
    g.units[i].stamina = 0.;
    g.units[i].free_walk = 0.08;
    let mut h = Hud::new(g.r(), 0);
    h.reset(&g);
    let mut k = ButtonInput::default();
    k.press(if h.facing == Facing::Right {
        ArrowRight
    } else {
        ArrowLeft
    });
    let x = g.actor().x;
    for _ in 0..8 {
        if let Some(Input::Do { action, .. }) = Client::input(&mut h, &g, &k, 1. / 60.) {
            g.act(&action).unwrap();
        }
        k.clear();
    }
    assert!(((g.actor().x - x).abs() - 0.08).abs() < 1e-7);
    assert!(g.actor().free_walk <= 1e-7);
    assert!(Client::input(&mut h, &g, &k, 1. / 60.).is_none());
}
fn check_roster(map: &str, list: &[&str]) {
    let _ = duel();
    let data = Data::load(map).unwrap();
    let kit = props::Kit::load(Handle::default()).unwrap();
    for &id in list {
        let def = &data.monsters[id];
        assert!(kit.library.models.contains_key(&def.model), "{id}");
        for spec in &def.moves {
            let key = actors::motion_id(id, &spec.id);
            assert!(
                voxel::assets()
                    .join(format!("icons/intent/{id}_{key}.png"))
                    .exists(),
                "{id} {key}"
            );
            assert!(kit.clips[&def.model].find(key).is_some(), "{id} {key}");
        }
    }
}
#[test]
fn temple_assets_cover_every_tactic_and_object() {
    check_roster(
        "temple",
        &[
            "cart",
            "gate",
            "mudling",
            "slinger",
            "sprout",
            "beetle",
            "elder",
            "younger",
            "totem_heavy",
            "totem_lock",
            "drake",
            "spring",
            "ice_wall",
        ],
    )
}

#[test]
fn unguarded_fire_and_revival_take_effect_at_the_authored_release() {
    let _ = duel();
    let kit = props::Kit::load(Handle::default()).unwrap();
    for (name, stage, skill, frames, kind, count) in [
        ("breath", 3, "breathe", 25, "breath", 3),
        ("revival", 2, "revive", 41, "revive", 1),
    ] {
        let (mut c, _, _) = capture::scene(name, "temple", stage).unwrap();
        c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        let s = c.show.as_mut().unwrap();
        s.sync_clips(&kit);
        let a = s.attack.as_ref().unwrap();
        assert_eq!(a.skill, skill);
        let hit = a.hit;
        assert_eq!(((hit - a.begin) * 60.).round() as usize, frames);
        assert_eq!(
            s.cues
                .iter()
                .filter(|e| e.kind() == kind && e.end == hit)
                .count(),
            count
        );
        let end = c.mode.as_ref().unwrap().game();
        s.advance(hit - s.time - 0.0001, end);
        assert!(s.latest(kind, "").is_none());
        s.advance(0.001, end);
        assert!(s.latest(kind, "").is_some());
        for u in s
            .before
            .units
            .iter()
            .filter(|u| u.kind == "younger" || u.human())
        {
            assert_eq!(
                u.hp,
                end.units.iter().find(|next| next.id == u.id).unwrap().hp
            );
        }
    }
}

#[test]
fn cart_shots_melee_and_wind_use_the_attackers_facing_and_model() {
    let _ = duel();
    let kit = props::Kit::load(Handle::default()).unwrap();
    for (scene, stage, clip, target) in [
        ("sling", 0, "shoot", "cart"),
        ("shove", 0, "push", "player"),
        ("gnaw", 1, "bite", "sprout"),
        ("foe", 3, "wind", "player"),
    ] {
        let (mut c, _, _) = capture::scene(scene, "temple", stage).unwrap();
        c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        let s = c.show.as_mut().unwrap();
        s.sync_clips(&kit);
        let atk = s.attack.as_ref().unwrap();
        assert_eq!(atk.clip, clip);
        assert_eq!(
            atk.facing,
            if clip == "bite" {
                Facing::Right
            } else {
                Facing::Left
            },
            "{clip}"
        );
        let contact = s
            .cues
            .iter()
            .find(|e| e.kind() == if clip == "wind" { "push" } else { "damage" })
            .unwrap();
        let victim = s
            .before
            .units
            .iter()
            .find(|u| u.id == contact.target())
            .unwrap();
        assert_eq!(victim.kind, target, "{clip}");
    }
}

#[test]
fn difficulty_persists_across_reload_and_tape_and_has_separate_records() {
    let _ = duel();
    let (mut c, _, _) = capture::scene("atlas", "letters", 0).unwrap();
    let normal = c.menu.record_key();
    tap(&mut c, ArrowUp);
    tap(&mut c, ArrowRight);
    assert!(c.menu.hard);
    let hard = c.menu.record_key();
    assert_ne!(normal, hard);
    c.menu.prefs.score(&hard, 4, 111);
    assert!(!c.menu.prefs.scores.contains_key(&normal));
    c.menu.prefs.friendly_ice = false;
    c.menu.slots = [0; 3];
    for key in [ArrowDown, Enter, Enter, F5] {
        tap(&mut c, key);
    }
    let Some(Mode::Live(s)) = c.mode.as_ref() else {
        panic!("start")
    };
    assert!(s.game.data.hard);
    let game = s.tape.start().unwrap();
    assert!(game.data.hard && !game.r().friendly_ice);
    let count = |g: &Game| {
        g.data.monsters["mirror"]
            .moves
            .iter()
            .find(|m| m.id == "collapse")
            .unwrap()
            .count
    };
    assert_eq!(count(&s.game), 5);
    assert_eq!(count(&game), 5);
}

#[test]
fn letter_moves_have_icons_and_contact_clips() {
    check_roster(
        "letters",
        &[
            "bat",
            "snake",
            "hob",
            "mimic",
            "nymph",
            "leprechaun",
            "orc",
            "medusa",
            "flytrap",
            "mirror",
        ],
    );
    for id in [
        "bat",
        "snake",
        "hob",
        "mimic",
        "nymph",
        "leprechaun",
        "orc",
        "medusa",
        "flytrap",
        "mirror",
    ] {
        assert_eq!(
            scene::turn(id, Facing::Left),
            scene::turn(id, Facing::Right)
        );
    }
}
#[test]
fn warning_and_gaze_rays_agree_with_the_three_counterexamples() {
    let _ = duel();
    let (mut c, _, _) = capture::scene("eye_line", "letters", 2).unwrap();
    c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)
        .unwrap();
    let s = c.show.as_mut().unwrap();
    s.sync_clips(&props::Kit::load(Handle::default()).unwrap());
    let outcomes: Vec<_> = s
        .cues
        .iter()
        .filter(|c| c.kind() == "gaze")
        .map(|c| timeline::tag(&c.event, "blocked"))
        .collect();
    assert_eq!(outcomes, ["", "ground", "back"]);
    assert_eq!(s.attack.as_ref().unwrap().clip, "gaze");
    let end = c.mode.as_ref().unwrap().game();
    assert_eq!(end.units[0].status("stone"), 1);
    assert_eq!(
        end.units[1].status("stone") + end.units[2].status("stone"),
        0
    );
    assert_eq!(s.before.units[0].status("stone"), 0);
    s.advance(0.64, end);
    assert_eq!(s.before.units[0].status("stone"), 1);
}

#[test]
fn false_pickup_is_replaced_once_without_eating_the_genuine_one() {
    let _ = duel();
    for (act, reason) in [
        (Action::Walk { dx: 3. }, "contact"),
        (
            Action::Plane {
                facing: Facing::Right,
                angle: 55,
                power: 36,
            },
            "plane",
        ),
        (
            Action::Shoot {
                facing: Facing::Right,
                angle: 0,
                power: 85,
            },
            "shot",
        ),
    ] {
        let (c, _, _) = capture::scene("disguise", "letters", 0).unwrap();
        let before = c.mode.as_ref().unwrap().game().clone();
        let mut g = before.clone();
        let hp = g.units[0].hp;
        assert_eq!(g.boxes.len(), 2);
        assert!(!g.units.iter().any(|u| u.kind == "mimic"));
        g.act(&act).unwrap();
        let mut play = Playback::from_action(before, &g, 1., false);
        let reveal = play.cues.iter().find(|e| e.kind() == "reveal").unwrap();
        let hit = reveal.end;
        assert_eq!(reveal.event["reason"], reason);
        assert_eq!(reveal.event["spec"]["model"], "mimic");
        assert_eq!(g.units[0].hp < hp, reason != "shot");
        play.advance(hit - play.time - 0.0001, &g);
        assert!(play.before.boxes.iter().any(|b| !b.rotating));
        play.advance(0.05, &g);
        assert!(play.before.boxes.iter().all(|b| b.rotating));
        assert_eq!(
            play.before
                .units
                .iter()
                .filter(|u| u.kind == "mimic")
                .count(),
            1
        );
    }
}
#[test]
fn trapped_keyboard_can_turn_and_shoot_but_cannot_walk_or_fly() {
    let _ = duel();
    let (mut c, _, _) = capture::scene("panel", "letters", 2).unwrap();
    let g = c.mode.as_ref().unwrap().game();
    assert!(g.actor().status("trapped") > 0);
    let mut keys = ButtonInput::default();
    keys.press(KeyF);
    assert!(Client::input(&mut c.h, g, &keys, 1. / 60.).is_none());
    assert!(!c.h.plane);
    let mut keys = ButtonInput::default();
    let first = if g.actor().facing == Facing::Right {
        ArrowRight
    } else {
        ArrowLeft
    };
    keys.press(first);
    assert!(Client::input(&mut c.h, g, &keys, 1. / 60.).is_none());
    let mut keys = ButtonInput::default();
    keys.press(if first == ArrowRight {
        ArrowLeft
    } else {
        ArrowRight
    });
    assert!(matches!(
        Client::input(&mut c.h, g, &keys, 1. / 60.),
        Some(Input::Do {
            action: Action::Turn,
            ..
        })
    ));
    keys = ButtonInput::default();
    keys.press(Space);
    Client::input(&mut c.h, g, &keys, 1. / 60.);
    keys.clear();
    keys.release(Space);
    assert!(matches!(
        Client::input(&mut c.h, g, &keys, 1. / 60.),
        Some(Input::Do {
            action: Action::Shoot { .. },
            ..
        })
    ));
}

#[test]
fn tower_marks_each_contact_and_hands_the_timed_view_to_the_next_actor() {
    let _ = duel();
    let kit = props::Kit::load(Handle::default()).unwrap();
    for (scene, stage, clip, tick, kind, count) in [
        ("tiny_globs", 0, "split", 37, "spawn", 2),
        ("foe", 1, "chant", 34, "status", 4),
        ("foe", 2, "pendulum", 32, "fire", 1),
        ("spike_hit", 3, "spikes", 31, "fire", 12),
    ] {
        let (mut c, _, _) = capture::scene(scene, "tower", stage).unwrap();
        c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        let s = c.show.as_mut().unwrap();
        s.sync_clips(&kit);
        let a = s.attack.as_ref().unwrap();
        assert_eq!(a.clip, clip);
        assert_eq!(((a.hit - a.begin) * 60.).round() as i32, tick);
        assert_eq!(
            s.cues.iter().filter(|e| e.kind() == kind).count(),
            count,
            "{clip}"
        );
        if clip == "spikes" {
            assert_eq!(s.cues.iter().filter(|e| e.kind() == "damage").count(), 12);
            assert_eq!(s.motion.paths[11].delay - s.motion.paths[0].delay, 88);
            assert!(s.before.actor().value("barrage_target") > 0);
        }
        let end = c.mode.as_ref().unwrap().game();
        s.advance(s.duration + 3., end);
        for u in &s.before.units {
            let v = end.units.iter().find(|a| a.id == u.id).unwrap();
            assert_eq!(u.hp, v.hp, "{clip}");
            assert_eq!(u.status("attack_pct"), v.status("attack_pct"), "{clip}");
            assert_eq!(u.value("barrage_target"), v.value("barrage_target"));
        }
        if clip == "split" {
            assert_eq!(
                s.before
                    .units
                    .iter()
                    .filter(|u| u.kind == "glob_small" && u.hp == 547)
                    .count(),
                2
            );
        }
    }
}
#[test]
fn twelfth_item_gets_a_visible_chime_before_the_inserted_turn() {
    let _ = duel();
    let (mut c, _, _) = capture::scene("clock_item", "tower", 2).unwrap();
    tap(&mut c, Digit3);
    let s = c.show.as_ref().unwrap();
    assert!(s.latest("chime", "").is_some());
    assert!(s.duration > 0.9);
    assert_eq!(s.before.units[3].value("dial"), 12);
    assert_eq!(
        s.before.actor().items.last().map(String::as_str),
        Some("damage")
    );
    assert!(s.before.actor().stamina < s.before.actor().stamina_max);
    let now = c.mode.as_ref().unwrap().game();
    assert_eq!(now.actor().value("dial"), 0);
    assert_eq!(now.actor().status("attack_pct"), 20);
    assert_eq!(now.actor().kind, "clock");
}

#[test]
fn tower_roster_has_icons_poses_and_audible_windups() {
    let _ = duel();
    let ids = [
        "glob",
        "glob_mid",
        "glob_small",
        "chanter",
        "warden",
        "clock",
        "heart",
    ];
    check_roster("tower", &ids);
    let data = Data::load("tower").unwrap();
    for id in ids {
        for m in &data.monsters[id].moves {
            for suffix in ["prep", "cast"] {
                assert!(
                    voxel::assets()
                        .join(format!("sound/{id}_{}_{suffix}.wav", m.id))
                        .is_file(),
                    "{id} {} {suffix}",
                    m.id
                );
            }
        }
    }
    for id in ["clock", "heart", "glob", "glob_mid", "glob_small"] {
        assert_eq!(
            scene::turn(id, Facing::Left),
            bevy::prelude::Transform::IDENTITY
        );
    }
}
#[test]
fn choir_raises_all_four_labels_before_the_swing() {
    let _ = duel();
    let (c, _, _) = capture::scene("chorus", "tower", 1).unwrap();
    let mut g = c.mode.as_ref().unwrap().game().clone();
    for n in 1..=3 {
        assert_eq!(g.actor().kind, "chanter");
        g.auto();
        assert!(
            g.units[g.seats..]
                .iter()
                .all(|u| u.status("attack_pct") == 15 * n)
        );
    }
    assert_eq!(g.actor().kind, "warden");
    assert!(g.actor().next_value > 230);
}

fn orchard_action(scene: &str, stage: usize) -> Client {
    let _ = duel();
    let (mut client, script, _) = capture::scene(scene, "orchard", stage).unwrap();
    let mut keys = ButtonInput::default();
    for i in 0..300 {
        let t = i as f64 / 60.;
        keys.clear();
        for &(start, key, end) in &script {
            if (start..end).contains(&t) {
                keys.press(key);
            } else if t >= end {
                keys.release(key);
            }
        }
        client.tick(&keys, false, Vec2::ZERO, 0., 1. / 60.).unwrap();
        if client.show.is_some() {
            return client;
        }
    }
    panic!("No action for {scene}");
}

#[test]
fn orchard_traps_only_expose_their_actual_contacts() {
    for (scene, kind, delta) in [
        ("hanging", "fruit_down", 1),
        ("flag_teeth", "flag_false", 1),
        ("spikes", "spike", 1),
        ("windfall", "fruit_up", 1),
        ("kept_life", "fruit_up", 0),
    ] {
        let mut client = orchard_action(scene, 0);
        let s = client.show.as_mut().unwrap();
        let end = client.mode.as_ref().unwrap().game();
        assert!(
            s.cues
                .iter()
                .any(|c| c.kind() == "trap" && c.event["trap"] == kind),
            "{scene}"
        );
        assert_eq!(end.goal("lives"), delta, "{scene}");
        assert_eq!(
            s.cues.iter().filter(|c| c.kind() == "life").count() as i64,
            delta
        );
        if kind == "fruit_up" {
            assert!(s.motion.plane);
            assert!(s.orchard_interception());
            assert_eq!(client.h.last[0], 40);
            let path = &s.motion.paths[0];
            let dt = (path.delay + path.points.len()) as f64 * ddt_core::DT - s.time;
            s.advance(dt, end);
            assert!(s.orchard_airborne());
            let recall = s.cues.iter().find(|e| e.rescue());
            assert_eq!(recall.is_some(), scene == "kept_life");
            if let Some(r) = recall {
                let (start, finish, from, to) = (r.start, r.end, r.from(), r.at);
                assert!(finish - start > 0.4);
                s.advance((start + finish) * 0.5 - s.time, end);
                let mid = s.before.actor().feet();
                assert!(mid[1] > (from[1] + to[1]) * 0.5 + 0.6);
                assert!((mid[0] - (from[0] + to[0]) * 0.5).abs() < 0.001);
                s.advance(finish - s.time + 0.001, end);
                assert_eq!(s.before.actor().feet(), end.units[s.before.current].feet());
            }
        }
        let hidden = |g: &Game| {
            g.units
                .iter()
                .filter(|u| u.kind == "spike" && u.visible())
                .count()
        };
        assert_eq!(hidden(&s.before), 0);
        s.advance(s.duration + 2., end);
        assert_eq!(s.before.goal("lives"), delta, "{scene}");
        assert_eq!(hidden(&s.before), if scene == "spikes" { 3 } else { 0 });
        for (u, v) in s.before.units.iter().zip(&end.units) {
            assert_eq!(u.alive(), v.alive(), "{scene} {}", u.id);
            if u.human() {
                assert_eq!(u.hp, v.hp, "{scene}");
            }
        }
    }
}
#[test]
fn orchard_gate_saves_and_returns_after_the_wall_crosses() {
    for (scene, kind) in [
        ("checkpoint", "checkpoint"),
        ("door_run", "walk"),
        ("wall_return", "revive"),
        ("last_life", "loss"),
    ] {
        let mut c = orchard_action(scene, 0);
        let s = c.show.as_mut().unwrap();
        let end = c.mode.as_ref().unwrap().game();
        assert!(s.cues.iter().any(|e| e.kind() == kind), "{scene}");
        if scene == "door_run" {
            let door = s
                .cues
                .iter()
                .find(|e| e.kind() == "walk" && e.at[0] - e.from()[0] > 3.9)
                .unwrap();
            let want = door.from()[0] + 2.;
            let dt = door.start - s.time + 32. / 60.;
            s.advance(dt, end);
            let post = s.before.units.iter().find(|u| u.kind == "door").unwrap();
            assert!((post.x - want).abs() < 0.01);
        }
        if scene == "wall_return" {
            let who = &end.actor().id;
            let down = s
                .cues
                .iter()
                .find(|e| e.kind() == "down" && e.target() == who)
                .unwrap();
            let up = s
                .cues
                .iter()
                .find(|e| e.kind() == "revive" && e.target() == who)
                .unwrap();
            assert!(up.end - down.end > 0.75);
        }
        if scene == "last_life" {
            assert_eq!(
                end.stats.iter().map(|u| u.downs).sum::<usize>(),
                end.map().limit as usize
            );
            assert_eq!(end.result, Some(1));
        }
        s.advance(s.duration + 2., end);
        assert_eq!(s.before.goal("lives"), end.goal("lives"));
        for (u, v) in s.before.units.iter().zip(&end.units) {
            assert_eq!(u.status("active"), v.status("active"));
            assert_eq!(u.status("covered"), v.status("covered"));
            assert_eq!(u.hp, v.hp, "{scene} {}", u.id);
        }
    }
}
#[test]
fn orchard_planes_charge_to_the_room_limit_and_respect_the_rising_wave() {
    let _ = duel();
    let (c, _, _) = capture::scene("windfall", "orchard", 0).unwrap();
    let g = c.mode.as_ref().unwrap().game();
    let mut h = c.h;
    h.plane = true;
    let per = g.r().charge_time / g.r().power[1] as f64;
    for (n, want) in [(0, 0), (21, 21), (40, 40), (46, 34), (80, 0), (103, 23)] {
        h.charge = Some(n as f64 * per);
        assert_eq!(h.ceiling(g), 40);
        assert_eq!(h.strength(g), want);
    }
    h.plane = false;
    assert_eq!(h.ceiling(g), g.r().power[1]);
    let (mut c, _, _) = capture::scene("lockout", "orchard", 1).unwrap();
    tap(&mut c, KeyF);
    assert!(!c.h.plane);
    assert!(c.h.invalid > 0.);
}
#[test]
fn orchard_boss_volleys_stay_in_the_marked_lanes_and_the_roll_turns() {
    let _ = duel();
    let kit = props::Kit::load(Handle::default()).unwrap();
    for (scene, stage, skill, clip) in [
        ("rain_down", 1, "fruit_down", "drop"),
        ("rain_up", 1, "fruit_up", "rise"),
        ("rebound", 2, "roll", "roll"),
    ] {
        let mut c = orchard_action(scene, stage);
        let s = c.show.as_mut().unwrap();
        s.sync_clips(&kit);
        let a = s.attack.as_ref().unwrap();
        assert_eq!(a.clip, clip);
        assert_eq!(a.skill, skill);
        let u = s.before.actor();
        if clip == "roll" {
            assert!(u.shadows.iter().any(|mark| mark[0] > u.x));
            assert!(u.shadows.last().is_some_and(|mark| mark[0] < u.x));
            let dx = s
                .cues
                .iter()
                .filter(|c| c.kind() == "walk" && c.target() == u.id)
                .map(|c| c.at[0] - c.from()[0])
                .collect::<Vec<_>>();
            assert!(dx.iter().any(|&x| x > 0.) && dx.iter().any(|&x| x < 0.));
        } else {
            assert_eq!(s.motion.paths.len(), u.shadows.len() * 4);
            for (i, path) in s.motion.paths.iter().enumerate() {
                assert_eq!(s.fire(i).unwrap().event["ammo"], skill);
                let spot = u.shadows[i % u.shadows.len()];
                assert_eq!(
                    if skill == "fruit_up" {
                        path.points[0]
                    } else {
                        *path.points.last().unwrap()
                    },
                    spot
                );
            }
        }
    }
}
#[test]
fn orchard_has_the_models_telegraphs_and_contact_sounds() {
    let ids = [
        "crown",
        "roller",
        "door",
        "spike",
        "thorn_wall",
        "fruit_down",
        "fruit_up",
        "flag_false",
    ];
    check_roster("orchard", &ids);
    let d = Data::load("orchard").unwrap();
    let sound = |k: &str| {
        assert!(
            voxel::assets().join(format!("sound/{k}.wav")).is_file(),
            "{k}"
        )
    };
    for i in ids.into_iter().chain(["flag"]) {
        for m in &d.monsters[i].moves {
            sound(&format!("{i}_{}_prep", m.id));
            sound(&format!("{i}_{}_cast", m.id));
        }
    }
    for k in [
        "orchard",
        "orchard_boss",
        "orchard_life",
        "orchard_revive",
        "door_reach",
        "fruit_splat",
        "orchard_lock",
        "roller_rebound",
        "roller_stuck",
        "roller_shell",
        "roller_soft",
        "roller_climb",
    ] {
        sound(k);
    }
}

#[test]
fn arena_selection_previews_support_and_entry_without_any_actions() {
    let _ = duel();
    let mut c = Client::load_front();
    tap(&mut c, ArrowDown);
    tap(&mut c, Enter);
    assert_eq!(c.menu.page, Page::Seats);
    assert_eq!((c.menu.row, c.menu.arena, c.menu.goal), (7, 0, 2));
    assert_eq!(c.menu.arenas.len(), Data::duel_maps().unwrap().len() + 1);
    for key in [ArrowUp, ArrowUp, ArrowRight] {
        tap(&mut c, key);
    }
    assert_eq!(c.menu.goal, 3);
    tap(&mut c, ArrowRight);
    assert_eq!(c.menu.goal, 1);
    tap(&mut c, ArrowRight);
    tap(&mut c, ArrowUp);
    assert_eq!(c.menu.row, 4);
    for i in 1..c.menu.arenas.len() {
        tap(&mut c, ArrowRight);
        let arena = &c.menu.arenas[i];
        assert_eq!(c.menu.arena, i);
        assert_eq!(arena.profile.len(), 92);
        let mut data = Data::load(c.menu.dungeon()).unwrap();
        data.select_duel(&arena.id, 12).unwrap();
        let game = Game::new(data, true, 2, 12);
        assert_eq!(game.map().title, arena.title);
        let mut h = Hud::new(game.r(), 15);
        h.enter_duel(&game);
        let mut x = 0.;
        for frame in 0..=130 {
            h.entry = Some(frame as f64 / 60.);
            let view = h.entering(&game).unwrap();
            let (a, b) = (&view.units[0], &view.units[1]);
            assert!(x <= a.x && a.x <= game.units[0].x);
            assert!((view.ground.span() - a.x - b.x).abs() < 1e-7);
            assert!((a.y - b.y).abs() < 1e-7);
            assert!(
                view.ground.free(a.rect()) && view.ground.free(b.rect()),
                "{} frame {}",
                arena.id,
                frame
            );
            if frame > 0 {
                assert!((a.x - x).abs() < 0.1);
            }
            x = a.x;
        }
        assert_eq!(x, game.units[0].x);
    }
}

#[test]
fn series_scores_each_result_once_and_preserves_the_replay_start() {
    let _ = duel();
    let mut c = Client::load_front();
    c.menu.duel = true;
    c.menu.slots = [0; 3];
    c.menu.next_seed = Some(1206);
    c.begin_game().unwrap();
    assert_eq!(c.mode.as_ref().unwrap().game().map().name, "isles");
    tap(&mut c, KeyP);
    if let Some(Mode::Live(s)) = &c.mode {
        assert_eq!(s.tape.actions.len(), 1);
        assert_eq!(s.tape.start().unwrap().ground.tiles, s.game.ground.tiles);
    }
    for (i, side) in [0, 2, 1, 0].into_iter().enumerate() {
        assert_eq!(c.h.series.round(), i as u64 + 1);
        let start = c.h.series;
        assert_eq!(front::Series::load(&start.record()), Some(start));
        if let Some(Mode::Live(s)) = &mut c.mode {
            s.game.result = Some(side);
        }
        c.finish_match().unwrap();
        c.finish_match().unwrap();
        assert_eq!(c.h.series, start);
        assert_eq!(c.menu.page, Page::Result);
        assert!(c.report.intermission.is_none());
        c.menu.next_seed = Some(i as u64 + 5);
        tap(&mut c, Enter);
        assert_eq!(c.menu.page, Page::Seats);
        if i != 3 {
            assert_eq!(c.h.series, start.scored(side));
        } else {
            assert_eq!(c.h.series, front::Series::new(2));
        }
        let snapshot = c.h.series;
        tap(&mut c, F5);
        assert_eq!(c.h.series, snapshot);
        assert!(c.h.entry.is_some());
        tap(&mut c, KeyP);
    }
    assert!(front::Series::load(&serde_json::json!({"goal":2,"wins":[2,1],"draws":0})).is_none());
    assert!(front::Series::new(1).scored(2).finished());
    assert!(!front::Series::new(3).scored(0).scored(0).finished());
}

#[test]
fn finishing_clock_and_lens_share_the_contact_point_across_speeds() {
    let before = duel();
    let mut after = before.clone();
    let loser = &before.units[1];
    after.result = Some(0);
    after.units[1].hp = 0;
    after.events =
        vec![serde_json::json!({"kind":"down","target":loser.id,"at":loser.feet(),"tick":120})];
    let h = Hud::new(before.r(), 0);
    for speed in [1., 2., 4.] {
        let mut p = Playback::from_action(before.clone(), &after, speed, true);
        let mut lens = lens::Lens::default();
        let mut close_frames = 0;
        let mut slow_frames = 0;
        while p.time < p.duration {
            p.advance(1. / 60., &after);
            lens.track(&p.before, &h, Some(&p), 1. / 60.);
            if p.time >= 0.76 && p.time < 1.24 {
                assert!(p.time - p.previous < speed * 0.48 / 60.);
                slow_frames += 1;
            }
            if p.time >= 1.15 && p.time < 1.42 {
                assert!(lens.width < 10.3);
                let at = lens.project(lens::xy(loser.feet()));
                assert!((150. ..1130.).contains(&at.x) && (110. ..560.).contains(&at.y));
                close_frames += 1;
            }
        }
        assert!(slow_frames >= 30 && close_frames >= 8);
        assert!(!p.before.units[1].alive());
    }
}

#[test]
fn a_plane_crossing_the_island_gap_exits_at_the_last_flight_sample() {
    let _ = duel();
    let mut data = Data::load("jungle").unwrap();
    data.select_duel("isles", 1204).unwrap();
    let g = Game::new(data, true, 2, 1204);
    let mut after = g.clone();
    after
        .act(&Action::Plane {
            angle: 52,
            power: 43,
            facing: g.actor().facing,
        })
        .unwrap();
    assert!(
        after
            .events
            .iter()
            .any(|e| e["kind"] == "land" && e["out"] == true)
    );
    let original = after.events.clone();
    let mut show = Playback::from_action(g.clone(), &after, 1., false);
    let at = *show.motion.paths[0].points.last().unwrap();
    assert_ne!(at, g.actor().feet());
    assert!(show.lost_plane);
    let (time, center) = show.finish.unwrap();
    assert_eq!(center, at);
    assert!(!show.departed());
    show.advance(time + 0.7, &after);
    assert!(show.departed());
    assert_eq!(show.before.actor().feet(), at);
    assert_eq!(original, after.events);
}

#[test]
fn a_keyboard_turn_preserves_the_countdown_during_pause_and_explains_conflicts() {
    let g = duel();
    let mut c = Client::new(g.r());
    c.menu.duel = true;
    c.menu.seats = [0; 3];
    c.start(g, 99).unwrap();
    c.h.entry = None;
    c.h.limit = 10;
    c.h.time = 4.1;
    tap(&mut c, Escape);
    let left = c.h.time;
    c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 2.)
        .unwrap();
    assert_eq!(left, c.h.time);
    tap(&mut c, Escape);
    tap(&mut c, Digit3);
    tap(&mut c, Digit4);
    assert_eq!(c.h.attempt, Some(3));
    assert!(c.h.invalid > 0.);
    assert_eq!(c.mode.as_ref().unwrap().game().actor().count("ice"), 0);
    assert!(c.h.time < left);
    let g = c.mode.as_ref().unwrap().game();
    c.h.charge = Some(g.r().charge_time * 0.9);
    assert!(!c.h.returning(g));
    c.h.charge = Some(g.r().charge_time * 1.1);
    assert!(c.h.returning(g));
}

fn fresh_solo(seed: u64) -> Client {
    let _ = duel();
    let (mut c, _, _) = capture::scene("lobby", "jungle", 0).unwrap();
    c.menu.next_seed = Some(seed);
    let none = c.menu.bots.len() + 1;
    c.menu.slots = [0, none, none];
    tap(&mut c, Enter);
    assert_eq!(c.mode.as_ref().unwrap().game().seats, 1);
    c
}

#[test]
fn reload_does_not_reroll_the_opening_or_heal_a_completed_stage_twice() {
    let mut c = fresh_solo(1);
    let initial = c.mode.as_ref().unwrap().game().options.clone();
    tap(&mut c, F5);
    assert_eq!(c.mode.as_ref().unwrap().game().options, initial);
    let Some(Mode::Live(mut live)) = c.mode.take() else {
        panic!()
    };
    let mut tape = live.tape.clone();
    tape.actions.push(Input::Choose { index: 0 });
    tape.actions.push(Input::play(Action::Skip));
    for (index, power) in [46, 4, 36, 34, 4, 4].into_iter().enumerate() {
        tape.actions.push(Input::play(Action::Item {
            id: "damage".into(),
        }));
        if index == 1 || index == 4 {
            tape.actions.push(Input::play(Action::Turn));
        }
        tape.actions.push(Input::play(Action::Shoot {
            facing: if (1..4).contains(&index) {
                Facing::Left
            } else {
                Facing::Right
            },
            angle: 35,
            power,
        }));
    }
    let game = tape.start().unwrap();
    live.tape = tape.clone();
    c.mode = Some(Mode::Replay {
        game: Box::new(game),
        tape,
        index: 1,
    });
    c.h.replay = true;
    for _ in 0..500 {
        if c.mode.as_ref().unwrap().game().stage == 1 {
            break;
        }
        c.delay = 0.;
        tap(&mut c, KeyP);
    }
    let g = c.mode.as_ref().unwrap().game().clone();
    assert_eq!(g.stage, 1);
    assert_eq!(g.units[0].hp, 969);
    assert_eq!(c.h.last[0], 4);
    assert!(c.show.is_some());
    tap(&mut c, KeyP);
    assert_eq!(c.h.last[0], 0);
    live.game = g.clone();
    c.mode = Some(Mode::Live(live));
    c.h.replay = false;
    for _ in 0..2 {
        tap(&mut c, F5);
        let Some(Mode::Live(s)) = &c.mode else {
            panic!()
        };
        assert_eq!(s.game.units[0].hp, 969);
        assert_eq!(s.game.options, g.options);
        let (replayed, _) = Report::rebuild(&s.tape, s.tape.actions.len(), Some(1)).unwrap();
        assert_eq!(replayed.units[0].hp, s.game.units[0].hp);
        assert_eq!(replayed.wind, s.game.wind);
    }
}

#[test]
fn pause_suppresses_signals_and_number_bindings_have_one_owner() {
    let mut c = fresh_solo(1);
    tap(&mut c, Enter);
    assert!(c.menu.prefs.keys.set(13, KeyB));
    tap(&mut c, Escape);
    assert!(c.h.paused);
    for key in [KeyZ, KeyX, KeyC, KeyV, KeyB] {
        tap(&mut c, key);
        assert!(c.h.toast.is_none());
        assert!(c.mode.as_ref().unwrap().game().signals.is_empty());
    }
    tap(&mut c, Escape);
    tap(&mut c, KeyZ);
    assert!(c.h.toast.is_none());
    tap(&mut c, KeyB);
    assert_eq!(c.h.toast.as_ref().unwrap().0, "help");
    assert!(c.menu.prefs.keys.set(13, Digit1));
    let mut raw = ButtonInput::default();
    raw.press(Digit1);
    raw.press(Digit2);
    let mapped = c.menu.prefs.keys.map(&raw, true);
    assert!(mapped.just_pressed(KeyZ));
    assert!(!mapped.just_pressed(Digit1));
    assert!(mapped.just_pressed(Digit2));
}

#[test]
fn kiln_feedback_follows_the_resolved_volley_without_editing_the_tape() {
    let _ = duel();
    for (room, kind, power, wanted) in [
        (1, "lit", 75, "kiln_wick"),
        (1, "dark", 75, "kiln_dim"),
        (2, "glaze_jar", 75, "kiln_glaze"),
        (2, "bisque_elephant", 75, "kiln_empty"),
        (3, "kiln_maw", 60, "kiln_stoke"),
        (3, "kiln_maw", 69, "kiln_miss"),
    ] {
        let mut data = Data::load("kiln").unwrap();
        data.isolate(room).unwrap();
        data.dungeon.stages[0].blocks = vec![[0., 0., 24., 3., 2.]];
        let mut after = Game::new(data, false, 3, 127);
        while after.selecting() {
            after.choose(0).unwrap();
        }
        let target = (after.seats..after.units.len())
            .find(|&i| {
                let u = &after.units[i];
                match kind {
                    "lit" => u.status("wick") == 1,
                    "dark" => u.status("wick") == 0,
                    _ => u.kind == kind,
                }
            })
            .unwrap();
        for (i, u) in after.units.iter_mut().enumerate() {
            u.x = if i == after.current {
                2.5
            } else if i == target {
                5.
            } else {
                8. + 2. * i as f64
            };
        }
        after.wind = 0.;
        after
            .act(&Action::Item {
                id: "double".into(),
            })
            .unwrap();
        let before = after.clone();
        after
            .act(&Action::Shoot {
                facing: Facing::Right,
                angle: 6,
                power,
            })
            .unwrap();
        let tape = after.events.clone();
        let anim = Playback::from_action(before, &after, 1., false);
        assert_eq!(tape, after.events);
        let signals = anim
            .cues
            .iter()
            .filter(|e| e.event["signal"] == wanted)
            .collect::<Vec<_>>();
        assert_eq!(signals.len(), 1, "{wanted} {:?}", after.counts);
        if matches!(wanted, "kiln_stoke" | "kiln_wick" | "kiln_glaze") {
            assert!(
                anim.cues
                    .iter()
                    .filter(|e| e.kind() == "impact")
                    .all(|e| e.end <= signals[0].end)
            );
        }
    }
}
