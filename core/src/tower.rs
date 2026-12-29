use crate::*;

fn room(stage: usize, seats: usize) -> Game {
    let mut d = Data::load("tower").unwrap();
    d.isolate(stage).unwrap();
    let mut g = Game::new(d, false, seats, 31);
    while g.selecting() {
        g.choose(0).unwrap()
    }
    g
}
#[test]
fn the_clock_starts_with_a_public_next_hit() {
    let g = room(3, 3);
    assert_eq!(g.units[3].next_move, "pendulum");
    assert!(!g.units[3].shadows.is_empty());
    assert!(g.units[3].next_value > 0)
}

#[test]
fn the_twelfth_action_interrupts_the_player_without_advancing_the_normal_slot() {
    for (kind, a) in [
        (
            "shoot",
            Action::Shoot {
                angle: 55,
                power: 36,
                facing: Facing::Right,
            },
        ),
        (
            "item",
            Action::Item {
                id: "damage".into(),
            },
        ),
        (
            "plane",
            Action::Plane {
                angle: 45,
                power: 15,
                facing: Facing::Left,
            },
        ),
    ] {
        let mut g = room(3, 3);
        g.units[3].counters.insert("dial".into(), 11);
        let due = g.units[3].due;
        let before = g.units[3].next_value;
        g.act(&a).unwrap();
        assert_eq!(g.current, 3);
        assert!(g.automatic());
        assert_eq!(g.actor().status("immediate"), 1);
        assert_eq!(g.actor().status("attack_pct"), 20);
        assert!(g.actor().next_value > before);
        assert_eq!(g.actor().value("dial"), 0);
        assert_eq!(g.counts[&format!("chime_{kind}")], 1);
        assert_eq!(g.order()[0], "p1");
        assert_eq!(g.counts.contains_key("shots"), kind == "shoot");
        assert!(
            g.events
                .iter()
                .any(|v| v["kind"] == "chime" && v["target"] == "p0")
        );
        g.auto();
        assert_eq!(g.current, 1);
        assert_eq!(g.units[3].times, 1);
        assert_eq!(g.units[3].due, due);
        assert_eq!(g.units[3].status("immediate"), 0);
        assert_eq!(g.units[3].shadows.len(), 3);
        g.act(&Action::Skip).unwrap();
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.current, 3);
        g.auto();
        assert_eq!(g.units[3].times, 2);
        assert!(g.units[3].due > due)
    }
}
#[test]
fn the_dial_charges_paid_actions_once_per_volley() {
    let mut g = room(3, 3);
    assert!(
        g.act(&Action::Item {
            id: "unknown".into()
        })
        .is_err()
    );
    g.act(&Action::Turn).unwrap();
    g.act(&Action::Walk { dx: 0.2 }).unwrap();
    assert_eq!(g.units[3].value("dial"), 0);
    for id in ["double", "fork"] {
        g.act(&Action::Item { id: id.into() }).unwrap()
    }
    assert_eq!(g.units[3].value("dial"), 2);
    g.act(&Action::Shoot {
        angle: 35,
        power: 42,
        facing: Facing::Right,
    })
    .unwrap();
    assert_eq!(g.motion.paths.len(), 6);
    assert_eq!(g.units[3].value("dial"), 3);
    assert_eq!(g.counts["tick_shoot"], 1);
    g.act(&Action::Plane {
        angle: 55,
        power: 7,
        facing: Facing::Left,
    })
    .unwrap();
    assert_eq!(g.units[3].value("dial"), 4);
    assert!(
        g.act(&Action::Plane {
            angle: 55,
            power: 7,
            facing: Facing::Left
        })
        .is_err()
    );
    assert_eq!(g.units[3].value("dial"), 4);
}

#[test]
fn the_last_chanter_removes_the_whole_bonus_and_the_intent_tracks_it() {
    let mut g = room(2, 3);
    let w = g.units.len() - 1;
    let raw = g.units[w].next_value;
    for i in 3..w {
        g.current = i;
        g.monster_turn();
        assert_eq!(g.units[w].status("attack_pct"), 15 * (i as i64 - 2));
    }
    assert_eq!(g.units[w].status("attack_pct"), 45);
    let threat = g.units[w].next_value;
    assert!(threat > raw);
    g.current = w;
    g.units[w].x = g.units[2].x + 1.25;
    g.units[2].shield = 0;
    let hp = g.units[2].hp;
    g.auto();
    assert_eq!(hp - g.units[2].hp, threat);
    g.down(3);
    g.down(4);
    assert_eq!(g.units[w].status("attack_pct"), 45);
    g.down(5);
    assert_eq!(g.units[w].status("attack_pct"), 0);
    assert_eq!(g.units[w].next_value, raw);
}

#[test]
fn slime_affects_one_whole_volley_and_not_an_earlier_flight() {
    let mut g = room(1, 3);
    g.units[0].boosts.clear();
    g.units[0].bonus = 0.;
    g.units[0].x = 10.8;
    g.units[2].x = 4.;
    g.wind = 0.;
    g.status(0, "slime", 30);
    g.act(&Action::Plane {
        angle: 60,
        power: 1,
        facing: Facing::Left,
    })
    .unwrap();
    assert_eq!(g.actor().status("slime"), 30);
    g.act(&Action::Item {
        id: "double".into(),
    })
    .unwrap();
    g.act(&Action::Shoot {
        angle: 0,
        power: 95,
        facing: Facing::Right,
    })
    .unwrap();
    assert_eq!(g.units[0].status("slime"), 0);
    let values: Vec<_> = g
        .events
        .iter()
        .filter(|e| e["kind"] == "damage" && e["target"] == "boss")
        .map(|e| e["value"].as_i64().unwrap())
        .collect();
    let expected = (g.r().damage * g.r().double_scale * 0.7).round() as i64;
    assert_eq!(values, [expected, expected]);
}

#[test]
fn one_living_player_can_move_before_the_next_clock_strike() {
    for seats in 1..=3 {
        let mut g = room(3, seats);
        for _ in 1..seats {
            g.act(&Action::Skip).unwrap()
        }
        g.units[seats].counters.insert("dial".into(), 11);
        g.act(&Action::Item {
            id: "damage".into(),
        })
        .unwrap();
        assert_eq!(g.current, seats);
        let next = g.order()[0].clone();
        assert!(next.starts_with('p'));
        g.auto();
        assert!(g.current < seats);
        assert_eq!(g.actor().id, next);
        assert_eq!(g.units[seats].times, 1)
    }
}

#[test]
fn the_first_and_subsequent_heavy_slams_allow_a_response() {
    let mut g = room(2, 3);
    let w = g.units.len() - 1;
    for u in &mut g.units {
        u.due = 100.
    }
    g.units[w].due = 0.;
    g.current = 3;
    for _ in 0..20 {
        g.monster_turn();
        if g.units[w].next_value > 400 {
            break;
        }
    }
    assert!(g.units[w].next_value > 400);
    assert_eq!(g.units[w].due, 100.);
    for u in &mut g.units[..w] {
        u.due = 200.
    }
    g.current = w;
    assert_eq!(g.order()[0], "p0");
    g.auto();
    assert_eq!(g.current, 0);
    assert_eq!(g.units[w].due, 200.)
}
