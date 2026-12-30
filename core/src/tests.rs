use super::*;

#[test]
fn reference_flights() {
    let r = Rules::default();
    for (angle, power, ranges, time, peak) in [
        (30., 47.5, [9.79, 10.13, 9.45], 1.08, 1.55),
        (50., 48.3, [10.50, 11.25, 9.75], 1.65, 3.58),
        (65., 56., [10.04, 11.33, 8.75], 2.21, 6.43),
        (50., 72.5, [21., 22.50, 19.50], 2.40, 7.58),
        (80., 95., [10.10, 13.54, 6.67], 3.83, 19.19),
        (45., 100., [37.08, 39.30, 34.85], 2.99, 11.72),
    ] {
        for (wind, range) in [0., 2., -2.].into_iter().zip(ranges) {
            let mut f = Flight::new(&r, [0., 0.], 1., angle, power, wind);
            let mut height = 0.0_f64;
            let mut elapsed = 0.;
            loop {
                let p = f.p;
                let q = f.advance();
                height = height.max(q[1]);
                if q[1] < 0. {
                    let t = p[1] / (p[1] - q[1]);
                    let x = lerp(p, q, t)[0];
                    elapsed += DT * t;
                    println!("{angle} {power} {wind} -> {x:.4} {elapsed:.4} {height:.4}");
                    assert!(
                        (x - range).abs() <= 0.02
                            && (height - peak).abs() <= 0.02
                            && (elapsed - time).abs() <= 0.02
                    );
                    break;
                }
                elapsed += DT;
            }
        }
    }
}
fn game() -> Game {
    Game::new(
        Data {
            hard: false,
            expedition: None,
            r: Rules::default(),
            monsters: Default::default(),
            dungeon: Dungeon {
                hard: vec![],
                stages: vec![],
                title: String::new(),
                order: 0,
            },
        },
        true,
        2,
        0,
    )
}
#[test]
fn crater() {
    let mut g = game();
    g.ground.crater([6., 4.], g.r().crater);
    assert!(g.ground.surface(6., 4., 0.5).unwrap() < 4.);
    g.ground.crater([6., 0.], g.r().crater);
    assert_eq!(g.ground.tiles[120], 2)
}
#[test]
fn fall() {
    let mut g = game();
    g.ground.crater([6., 4.], g.r().crater);
    g.settle();
    assert!(g.actor().y < 4. && g.actor().hp == g.r().hp);
    g.ground.tiles.fill(0);
    g.settle();
    assert!(!g.actor().alive())
}
#[test]
fn speed_order() {
    let mut g = game();
    g.units[1].speed = 150.;
    assert_eq!(g.current, 0);
    assert_eq!(&g.order()[..3], ["p1", "p1", "p0"]);
}
#[test]
fn saved_stamina() {
    let mut g = game();
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.units[0].due, 70.);
    g.units[1].stamina = 0.;
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.units[1].due, 100.);
    assert_eq!(g.current, 0)
}
fn plane() -> Action {
    Action::Plane {
        facing: Facing::Right,
        angle: 70,
        power: 10,
    }
}
#[test]
fn plane_cooldown() {
    let mut g = game();
    g.act(&plane()).unwrap();
    assert_eq!(g.current, 0);
    for wait in [2, 1, 0] {
        g.act(&Action::Skip).unwrap();
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.actor().plane_wait, wait);
        if wait > 0 {
            assert!(g.act(&plane()).is_err())
        }
    }
    assert!(g.act(&plane()).is_ok())
}
#[test]
fn plane_limit() {
    let mut g = game();
    for _ in 0..3 {
        g.act(&plane()).unwrap();
        for _ in 0..6 {
            g.act(&Action::Skip).unwrap()
        }
    }
    assert_eq!(g.actor().plane_left, 0);
    assert!(g.act(&plane()).is_err())
}

#[test]
fn unanswered_tree_moves() {
    // The example party normally counters both moves. Leave them unanswered
    // in the actual third stage to exercise the delayed effects.
    let mut data = Data::load("jungle").unwrap();
    data.dungeon.stages.drain(..2);
    // Avoid overkill truncating the delayed attacks.
    data.r.hp = 3000;
    let mut game = Game::new(data, false, 3, 1);
    while game.selecting() {
        game.choose(0).unwrap();
    }
    let mut hits = vec![];
    while game.result.is_none() && game.units[3].times < 5 {
        if game.automatic() {
            game.auto();
        } else {
            game.act(&Action::Skip).unwrap();
        }
        hits.extend(
            game.events
                .iter()
                .filter(|e| e["kind"] == "damage")
                .map(|e| e["value"].as_i64().unwrap()),
        );
    }
    println!("Tree damage with no intervention: {hits:?}");
    assert_eq!(game.counts.get("cage_damage"), Some(&1));
    assert!(hits.contains(&650) && hits.contains(&800));
    assert_eq!(game.counts.get("unwarned"), None);
}
#[test]
fn scheduled_swarm_uses_rounds_and_blocks_early_victory() {
    let mut data = Data::load("jungle").unwrap();
    data.isolate(1).unwrap();
    let mut game = Game::new(data, false, 3, 123);
    while game.selecting() {
        game.choose(0).unwrap()
    }
    for i in 3..game.units.len() {
        game.down(i)
    }
    assert_eq!(game.goal("pending"), 6);
    assert!(!game.cleared());
    let mut reinforcements = vec![];
    while game.result.is_none() && game.round < 7 {
        assert!(!game.automatic());
        game.act(&Action::Skip).unwrap();
        for i in 3..game.units.len() {
            if game.units[i].alive() {
                reinforcements.push((game.round, game.units[i].x));
                game.down(i);
            }
        }
    }
    assert_eq!(
        reinforcements,
        [(3, 2.), (3, 22.), (4, 2.), (4, 22.), (5, 2.), (5, 22.)]
    );
    assert_eq!(game.goal("pending"), 0);
    assert_eq!(game.result, Some(0));
}

#[test]
fn both_tree_threats_are_public_before_damage() {
    let mut data = Data::load("jungle").unwrap();
    data.isolate(3).unwrap();
    data.r.hp = 3000;
    let mut g = Game::new(data, false, 3, 123);
    while g.selecting() {
        g.choose(0).unwrap()
    }
    let mut big = 0;
    while g.units[3].times < 5 {
        let charged = g.units[3].charging;
        if charged {
            assert_eq!(g.units[3].next_move, "release");
            assert_eq!(g.units[3].next_value, 800);
        }
        let cages: Vec<_> = g.units[..3]
            .iter()
            .filter(|a| a.cage > 0)
            .map(|a| a.id.clone())
            .collect();
        if g.automatic() {
            g.auto()
        } else {
            g.act(&Action::Skip).unwrap()
        }
        for e in &g.events {
            if e["kind"] == "damage" && e["value"].as_i64().unwrap() > 400 {
                big += 1;
                assert_eq!(e["warned"], true);
                assert!(charged || cages.iter().any(|id| id == &e["target"]));
            }
        }
    }
    assert_eq!(big, 4);
}
