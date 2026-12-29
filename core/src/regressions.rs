use super::*;
fn jungle(stage: usize, n: usize) -> Game {
    let mut d = Data::load("jungle").unwrap();
    d.dungeon.stages.drain(..stage);
    let mut g = Game::new(d, false, n, 27);
    while g.selecting() {
        g.choose(0).unwrap()
    }
    g
}
#[test]
fn stone_under_every_tree_seat() {
    let mut g = jungle(2, 3);
    for u in &g.units[..3] {
        for _ in 0..10 {
            let x = u.x;
            let y = g.ground.surface(x, g.ground.top(), u.width).unwrap();
            g.ground.crater([x, y], 0.6);
        }
        assert!(g.ground.surface(u.x, g.ground.top(), u.width).is_some());
    }
}
#[test]
fn turn_only_after_whole_volley() {
    let mut g = jungle(1, 1);
    g.units[1].facing = Facing::Right;
    g.units[1].hp = 5000;
    g.units[0].boosts.clear();
    g.units[0].x = 15.;
    g.act(&Action::Item {
        id: "double".into(),
    })
    .unwrap();
    g.act(&Action::Shoot {
        angle: 4,
        power: 90,
        facing: Facing::Right,
    })
    .unwrap();
    assert_eq!(g.stats[0].damage, 420);
    assert_eq!(g.units[1].facing, Facing::Left);
}
#[test]
fn unique_offers_and_price_floor() {
    let mut g = jungle(0, 1);
    g.units[0].boosts = g.r().boosts.keys().cloned().collect();
    g.units[0].boosts.extend(vec!["cheap_double".into(); 3]);
    assert_eq!(g.actor().cost(g.r(), "double"), 15.);
    g.units[0]
        .boosts
        .retain(|b| !matches!(b.as_str(), "medic" | "quick" | "strong"));
    g.units.truncate(1);
    g.goals.clear();
    g.act(&Action::Skip).unwrap();
    assert!(g.options.iter().all(|id| !g.actor().boosts.contains(id)));
}
#[test]
fn plane_checks_grounded_body() {
    let mut g = jungle(1, 1);
    let p = [
        g.units[1].x,
        g.units[1].y + g.units[1].height + g.r().radius,
    ];
    g.land(p);
    assert!(!g.units[0].rect().overlaps(g.units[1].rect()));
    assert!(g.actor().x > 10.);
}
#[test]
fn reload_starts_full() {
    let mut g = jungle(0, 1);
    let mut d = g.data.clone();
    d.r.hp = 2000;
    g.reload(d);
    assert_eq!(g.actor().hp, 2000);
}
#[test]
fn captain_moves_do_not_reverse_armor() {
    let mut g = jungle(1, 1);
    g.units[1].facing = Facing::Right;
    g.act(&Action::Skip).unwrap();
    g.auto();
    assert_eq!(g.units[1].facing, Facing::Right);
}
#[test]
fn forced_skip_gets_no_discount() {
    for frozen in [false, true] {
        let mut g = jungle(1, 1);
        let delay = g.r().delay / g.actor().speed;
        g.units[0].frozen = frozen;
        g.units[0].cage = if frozen { 0 } else { 250 };
        g.auto();
        assert_eq!(g.units[0].due, delay);
    }
}
#[test]
fn ghost_does_not_drop_a_box_or_save_time() {
    let mut g = jungle(0, 2);
    g.down(0);
    g.team_actions = g.r().box_period - 1;
    let delay = g.r().delay / g.actor().speed;
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.units[0].due, delay);
    assert!(g.boxes.is_empty());
}
#[test]
fn walking_ignores_friends_but_stops_at_foes() {
    let mut g = jungle(0, 2);
    g.units[0].x = 9.;
    g.units[1].x = 8.;
    g.act(&Action::Walk { dx: -3. }).unwrap();
    assert!(g.actor().x < 8. && g.actor().x > 7.5);
}
#[test]
fn friendly_ice_is_off() {
    let mut g = jungle(0, 2);
    g.act(&Action::Item { id: "ice".into() }).unwrap();
    g.act(&Action::Shoot {
        angle: 0,
        power: 80,
        facing: Facing::Left,
    })
    .unwrap();
    assert!(!g.units[1].frozen);
}
#[test]
fn climb_out_of_wide_crater() {
    let mut g = jungle(2, 1);
    let p = g.actor().feet();
    g.ground.crater(p, g.r().crater * 1.4);
    g.settle();
    g.act(&Action::Walk { dx: 1.2 }).unwrap();
    assert!(g.actor().x > p[0] + 1.);
}
#[test]
fn summons_use_current_time_and_owner_death_frees_captives() {
    let mut g = jungle(2, 2);
    g.units[0].due = 333.;
    g.spawn("spark", 11., String::new());
    assert!(g.units.last().unwrap().due > 333.);
    g.units[2].captured = Some(1);
    g.units[1].cage = 250;
    g.down(2);
    assert_eq!(g.units[1].cage, 0);
}
#[test]
fn no_chain_freeze_after_thaw() {
    let mut g = jungle(0, 1);
    let j = 1;
    g.units[j].frozen = true;
    g.current = j;
    g.auto();
    assert!(g.units[j].thaw_guard);
    g.current = 0;
    g.units[0].x = g.units[j].x + 1.;
    g.units[0].items = vec!["ice".into()];
    g.units[0].facing = Facing::Left;
    g.fire(0, 80, false);
    assert!(!g.units[j].frozen);
    g.current = j;
    g.auto();
    assert!(!g.units[j].thaw_guard);
}
#[test]
fn repeated_crater_is_climbable() {
    let mut g = jungle(2, 1);
    let x = g.actor().x;
    for _ in 0..2 {
        g.ground.crater(g.actor().feet(), g.r().crater);
        g.settle();
    }
    g.act(&Action::Walk { dx: 1.2 }).unwrap();
    assert!(g.actor().x > x + 1.);
}

#[test]
fn prone_hitbox_and_shot_origin_match_the_public_rules() {
    let mut g = jungle(0, 3);
    let p = g.actor().feet();
    for player in &g.units[..3] {
        assert_eq!((player.width, player.height), (0.9, 0.5));
    }
    assert_eq!(g.r().origin, 0.3);
    let first = g.preview(Facing::Right, 50, 60)[0];
    g.act(&Action::Shoot {
        facing: Facing::Right,
        angle: 50,
        power: 60,
    })
    .unwrap();
    assert_eq!(first, [p[0], p[1] + 0.3]);
    assert_eq!(g.motion.paths[0].points[0], first);
    assert_eq!(
        g.events.iter().find(|e| e["kind"] == "fire").unwrap()["at"],
        json!(first)
    );
}

#[test]
fn a_shot_can_clear_the_prone_back_by_one_cell() {
    let g = Game::new(Data::load("jungle").unwrap(), true, 2, 19);
    let u = &g.units[1];
    let sweep = |above: f64| {
        let y = u.y + u.height + g.r().radius + above;
        trace(
            &g.ground,
            &g.units,
            &[],
            0,
            [u.x - 1., y],
            [u.x + 1., y],
            g.r(),
        )
    };
    assert!(sweep(g.r().cell).is_none());
    assert!(matches!(sweep(-g.r().cell), Some((_, Hit::Body(1)))));
}
