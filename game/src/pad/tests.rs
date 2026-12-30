use super::*;
use crate::tests::duel;

fn press(buttons: u32) -> Sample {
    Sample {
        buttons: buttons as u16,
        ..Default::default()
    }
}
fn frame(c: &mut Client, p1: Option<Sample>, p2: Option<Sample>, keyboard: Option<KeyCode>) {
    c.pads.ports = [None, p1, None, p2];
    let mut keys = ButtonInput::default();
    if let Some(key) = keyboard {
        keys.press(key);
    }
    c.drive(&keys, Vec2::ZERO, 0., 1. / 60.).unwrap();
}
fn ready(c: &mut Client) {
    frame(c, Some(press(0)), Some(press(0)), None);
}
fn setup() -> Client {
    let g = duel();
    let mut c = Client::new(g.r());
    c.menu.seats = [0; 3];
    c.menu.duel = true;
    c.start(g, 99).unwrap();
    ready(&mut c);
    c
}

#[test]
fn title_and_seats_stay_on_keyboard_until_the_first_pad_action() {
    let _ = duel();
    let mut c = Client::load_front();
    ready(&mut c);
    let title = c.canvas.word("title_keys");
    let keys = c.canvas.word("keyboard");
    for rx in [0, 8500, -9100, 0] {
        frame(
            &mut c,
            Some(Sample { rx, ..press(0) }),
            Some(press(0)),
            None,
        );
        assert!(!c.h.pad);
        assert_eq!(c.canvas.local_player(0), keys);
        assert_eq!(c.canvas.word("title_keys"), title);
    }
    frame(&mut c, Some(press(DOWN)), Some(press(0)), None);
    assert!(c.h.pad);
    assert_ne!(c.canvas.word("title_keys"), title);
    assert_ne!(c.canvas.local_player(0), keys);
    ready(&mut c);
    assert!(c.h.pad);
    frame(&mut c, Some(press(0)), Some(press(0)), Some(ArrowUp));
    ready(&mut c);
    assert!(!c.h.pad);
    assert_eq!(c.canvas.word("title_keys"), title);
    assert_eq!(c.canvas.local_player(1), keys);
}

#[test]
fn discovery_ignores_held_controls_and_keeps_the_other_port() {
    let mut p = Pads::default();
    let pushed = Sample {
        rt: 220,
        ..press(A)
    };
    p.ports = [None, Some(pushed), None, Some(press(0))];
    assert!(!p.sample(0.1).0[0].activity);
    assert!(!p.sample(0.1).0[0].activity);
    p.ports[1] = Some(press(0));
    assert_eq!(p.sample(0.1).0[0].released, 0);
    p.ports[1] = Some(pushed);
    assert!(p.sample(0.1).0[0].tap(RT));
    p.ports[1] = None;
    p.ports[3] = Some(press(A));
    let (frame, lost) = p.sample(0.1);
    assert_eq!(lost, [true, false]);
    assert_eq!(frame[0].released, 0);
    assert!(frame[1].tap(A));
    p.ports[0] = Some(pushed);
    assert_eq!(p.sample(0.1).0[0].held, 0);
    assert_eq!(p.devices[1].port, Some(3));
    p.blur();
    assert!(!p.sample(0.1).0[1].down(A));
}

#[test]
fn stick_drift_trigger_hysteresis_and_menu_repeat() {
    let mut d = Device::default();
    let s = Sample {
        lx: 3000,
        ry: -3000,
        rt: 9,
        ..press(0)
    };
    assert!(!d.sample(s, 0.01).activity);
    assert!(!d.sample(s, 0.01).activity);
    assert_eq!(d.sample(press(DOWN), 0.01).nav, DOWN);
    assert_eq!(d.sample(press(DOWN), 0.35).nav, 0);
    assert_eq!(d.sample(press(DOWN), 0.05).nav, DOWN);
    assert!(d.sample(Sample { rt: 58, ..s }, 0.01).tap(RT));
    for rt in [41, 54, 60, 43] {
        let f = d.sample(Sample { rt, ..s }, 0.01);
        assert!(f.down(RT) && !f.tap(RT));
    }
    assert_eq!(d.sample(s, 0.01).released, RT);
    assert_eq!(d.sample(s, 0.01).released, 0);
}

#[test]
fn point_in_either_direction_fine_aim_and_power_are_frame_rate_independent() {
    let g = duel();
    for fps in [30, 60, 144] {
        let mut p = Pads::default();
        let mut h = Hud::new(g.r(), 0);
        let dt = 1. / fps as f64;
        for (x, facing) in [(-0.866, Facing::Left), (0.866, Facing::Right)] {
            let f = Frame {
                right: Vec2::new(x, 0.5),
                ..Default::default()
            };
            p.aim(f, &mut h, &mut ButtonInput::default(), dt);
            assert_eq!(h.facing, facing);
            assert_eq!(h.angle, 30.);
        }
        for _ in 0..fps {
            let f = Frame {
                left: Vec2::new(0., 0.625),
                ..Default::default()
            };
            p.aim(f, &mut h, &mut ButtonInput::default(), dt);
        }
        assert_eq!(h.angle, 46.);
        for n in 0..=fps {
            let mut k = ButtonInput::default();
            let f = Frame {
                held: if n < fps { RT } else { 0 },
                hit: if n == 0 { RT } else { 0 },
                released: if n == fps { RT } else { 0 },
                ..Default::default()
            };
            p.trigger(0, f, &mut h, &mut k);
            let cmd = Client::input(&mut h, &g, &k, dt);
            if n == fps {
                assert!(matches!(
                    cmd,
                    Some(Input::Do {
                        action: Action::Shoot {
                            angle: 46,
                            power: 40,
                            ..
                        },
                        ..
                    })
                ));
            } else {
                assert!(cmd.is_none());
            }
        }
    }
}

#[test]
fn disconnect_cancels_a_charge_and_keyboard_can_resume() {
    let mut c = setup();
    let pull = Sample {
        rt: 255,
        ..press(0)
    };
    for _ in 0..8 {
        frame(&mut c, Some(pull), Some(pull), None);
    }
    assert!(c.h.charge.is_some());
    let turn = c.mode.as_ref().unwrap().game().turn;
    frame(&mut c, None, None, None);
    assert!(c.h.paused && c.h.charge.is_none());
    assert!(!c.h.pad && c.canvas.pads.lost == Some(0));
    frame(&mut c, Some(pull), Some(pull), None);
    assert!(c.h.paused && !c.canvas.pads.ready[0]);
    frame(&mut c, Some(pull), Some(pull), Some(Enter));
    assert!(!c.h.paused);
    ready(&mut c);
    assert!(c.show.is_none() && c.h.charge.is_none());
    assert_eq!(c.mode.as_ref().unwrap().game().turn, turn);
    let angle = c.h.angle;
    frame(&mut c, Some(press(UP)), Some(press(UP)), None);
    assert_eq!(c.h.angle, angle + 1.);
}

#[test]
fn wrong_pad_cannot_act_and_physical_keyboard_remaps_still_apply() {
    let mut c = setup();
    let angle = c.h.angle;
    let owner = c.mode.as_ref().unwrap().game().current;
    let mut ports = [Some(press(0)); 2];
    ports[1 - owner] = Some(press(B | DOWN));
    frame(&mut c, ports[0], ports[1], None);
    assert_eq!(c.h.angle, angle);
    assert_eq!(c.mode.as_ref().unwrap().game().current, owner);
    c.menu.prefs.keys.set(2, KeyQ);
    frame(&mut c, ports[0], ports[1], Some(KeyQ));
    assert_eq!(c.h.angle, angle + 1.);
    assert!(!c.pads.hints.active);
    ports[owner] = Some(press(UP));
    frame(&mut c, ports[0], ports[1], None);
    assert_eq!(c.h.angle, angle + 2.);
    assert!(c.pads.hints.active);
    c.pointer.set(Some(Vec2::new(25., 25.)), true, true);
    frame(&mut c, ports[0], ports[1], None);
    assert!(!c.pads.hints.active);
}

#[test]
fn two_pads_play_from_title_to_result_and_replay_the_recorded_turns() {
    let _ = duel();
    let mut c = Client::load_front();
    let mut demo = demo::Demo::new(&mut c, &["--switch".to_string()]).unwrap();
    let mut resumed = false;
    let mut interrupted = false;
    let mut seen = [false; 2];
    for n in 0..3600 {
        let mut keys = ButtonInput::default();
        if let Some(key) = demo.step(&mut c, n) {
            keys.press(key);
        }
        c.drive(&keys, Vec2::ZERO, 0., 1. / 60.).unwrap();
        if c.h.paused {
            assert!(!c.h.pad && c.canvas.pads.lost.is_some());
            interrupted = true;
        }
        if interrupted && !c.h.paused {
            resumed = true;
        }
        if let Some(Mode::Live(s)) = &c.mode
            && c.h.charge.is_some()
            && s.keyboard()
        {
            seen[s.game.current] = true;
        }
        if c.menu.page == Page::Result {
            assert!(resumed);
            assert_eq!(seen, [true, true]);
            let Some(Mode::Live(s)) = &c.mode else {
                panic!()
            };
            assert_eq!(s.game.map().name, "mound");
            assert_eq!(c.h.series.goal, 1);
            assert_eq!(&c.menu.seats[..2], &[0, 0]);
            let mut game = s.tape.start().unwrap();
            let mut index = 1;
            while game.result.is_none() {
                s.tape.next(&mut game, &mut index).unwrap();
                assert!(game.turn < 100);
            }
            assert_eq!(game.result, s.game.result);
            assert_eq!(game.turn, s.game.turn);
            assert_eq!(game.ground.tiles, s.game.ground.tiles);
            assert!(
                game.units
                    .iter()
                    .zip(&s.game.units)
                    .all(|(a, b)| a.hp == b.hp)
            );
            println!("two-pad match ended on frame {n}, turn {}", game.turn);
            c.pads.ports[1] = Some(press(B));
            c.drive(&ButtonInput::default(), Vec2::ZERO, 0., 1. / 60.)
                .unwrap();
            assert!(c.mode.is_none() && c.menu.page == Page::Title);
            return;
        }
    }
    panic!("two-pad match did not finish");
}

#[test]
fn menus_and_reference_do_not_edit_the_keyboard_layout() {
    let _ = duel();
    let mut c = Client::load_front();
    let bindings = c.menu.prefs.keys.0;
    let mut demo = demo::Demo::new(&mut c, &["--guide".to_string()]).unwrap();
    for n in 0..520 {
        demo.step(&mut c, n);
        c.drive(&ButtonInput::default(), Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        let page = match n {
            0..68 | 306..363 | 505.. => Page::Title,
            68..140 | 282..306 => Page::Settings,
            140..282 => Page::Keys,
            _ => Page::Help,
        };
        assert_eq!(c.menu.page, page, "frame {n}");
        assert!(c.menu.binding.is_none());
    }
    assert_eq!(c.menu.prefs.keys.0, bindings);
}

#[test]
fn route_drafts_journal_and_pause_obey_the_active_seat() {
    let _ = duel();
    let mut c = Client::load_front();
    c.menu.slots = [0, 0, c.menu.bots.len() + 1];
    c.menu.next_seed = Some(740100);
    ready(&mut c);
    let tap = |c: &mut Client, bits| {
        frame(c, Some(press(bits)), Some(press(bits)), None);
        ready(c);
    };
    for key in [DOWN, DOWN, A] {
        tap(&mut c, key);
    }
    assert_eq!(c.menu.page, Page::Expedition);
    for key in [DOWN, RIGHT] {
        tap(&mut c, key);
    }
    assert_eq!(c.menu.trip.theme(), "suits");
    for key in [DOWN, DOWN, DOWN, A] {
        tap(&mut c, key);
    }
    assert_eq!(c.menu.page, Page::Seats);
    tap(&mut c, A);
    for _ in 0..20 {
        let m = c.mode.as_ref().unwrap();
        if !m.game().selecting() {
            break;
        }
        tap(&mut c, RIGHT);
        tap(&mut c, A);
    }
    assert!(!c.mode.as_ref().unwrap().game().selecting());
    frame(&mut c, Some(press(VIEW)), Some(press(VIEW)), None);
    assert!(c.h.journal);
    frame(
        &mut c,
        Some(press(VIEW | RIGHT)),
        Some(press(VIEW | RIGHT)),
        None,
    );
    assert_eq!(c.h.journal_page, 1);
    ready(&mut c);
    assert!(!c.h.journal);
    tap(&mut c, START);
    assert!(c.h.paused);
    tap(&mut c, B);
    assert!(!c.h.paused);
}
