use super::*;

// Exercise choice and turn initialization without depending on the draft pool.
fn boosted(id: &str) -> Game {
    let mut g = Game::new(Data::load("jungle").unwrap(), false, 1, 27);
    g.options = vec![id.into()];
    g.choose(0).unwrap();
    assert_eq!(g.current, 0);
    g.wind = 0.;
    g
}

fn shot(power: i32) -> Action {
    Action::Shoot {
        facing: Facing::Right,
        angle: 0,
        power,
    }
}

const HOP: Action = Action::Plane {
    facing: Facing::Right,
    angle: 0,
    power: 25,
};

#[test]
fn big_crater_digs_the_wider_circle() {
    let mut g = boosted("big_crater");
    let mut ordinary = g.ground.clone();
    let mut enlarged = ordinary.clone();
    g.act(&shot(50)).unwrap();
    let impact = *g.motion.paths[0].points.last().unwrap();
    ordinary.crater(impact, g.r().crater);
    enlarged.crater(impact, g.r().crater * 1.4);
    assert_ne!(ordinary.tiles, enlarged.tiles);
    assert_eq!(g.ground.tiles, enlarged.tiles);
}

#[test]
fn strong_increases_direct_hit_damage() {
    let mut g = boosted("strong");
    g.units[1].x = g.actor().x + 2.;
    g.units[1].hp = 1000;
    g.act(&shot(80)).unwrap();
    assert_eq!(1000 - g.units[1].hp, 240);
    assert_eq!(g.stats[0].damage, 240);
}

#[test]
fn cheap_double_spends_only_twenty_five_stamina() {
    let mut g = boosted("cheap_double");
    let before = g.actor().stamina;
    g.act(&Action::Item {
        id: "double".into(),
    })
    .unwrap();
    assert_eq!(before - g.actor().stamina, 25.);
    g.act(&shot(50)).unwrap();
    assert_eq!(g.motion.paths.len(), 2);
}

#[test]
fn endurance_can_spend_all_one_hundred_twenty_stamina() {
    let mut g = boosted("endurance");
    assert_eq!(g.actor().stamina_max, 120.);
    for id in ["damage", "damage", "fork"] {
        g.act(&Action::Item { id: id.into() }).unwrap();
    }
    assert_eq!(g.actor().stamina, 0.);
}

#[test]
fn quick_brings_forward_the_next_turn() {
    let mut g = boosted("quick");
    let expected = g.actor().due + g.r().delay / 107. * (1. - g.r().early);
    g.act(&Action::Skip).unwrap();
    assert!((g.units[0].due - expected).abs() < 1e-9);
}

#[test]
fn extra_plane_leaves_four_flights_after_takeoff() {
    let mut g = boosted("extra_plane");
    let start = g.actor().x;
    g.act(&HOP).unwrap();
    assert!(g.actor().x > start);
    assert_eq!(g.actor().plane_left, 4);
}

#[test]
fn fast_plane_sets_a_two_turn_cooldown() {
    let mut g = boosted("fast_plane");
    g.act(&HOP).unwrap();
    assert_eq!(g.actor().plane_wait, 2);
    assert_eq!(g.act(&HOP).unwrap_err(), "plane_unavailable");
}

#[test]
fn medic_discounts_the_item_and_heals_more() {
    let mut g = boosted("medic");
    g.units[0].hp = 500;
    let before = g.actor().stamina;
    g.act(&Action::Item { id: "heal".into() }).unwrap();
    assert_eq!(before - g.actor().stamina, 35.);
    g.act(&shot(1)).unwrap();
    assert_eq!(g.units[0].hp, 875);
    assert_eq!(g.stats[0].healing, 375);
}

#[test]
fn sight_doubles_preview_arc_length() {
    let g = boosted("sight");
    let line = g.preview(Facing::Right, 45, 60);
    let length: f64 = line.windows(2).map(|p| distance(p[0], p[1])).sum();
    assert!((length - 2. * g.r().preview).abs() < 1e-9);
}

#[test]
fn steady_halves_wind_for_preview_and_actual_flight() {
    let mut g = boosted("steady");
    g.wind = -4.;
    let mut ordinary = g.clone();
    ordinary.units[0].boosts.clear();
    let preview = g.preview(Facing::Right, 0, 50);
    assert_ne!(preview, ordinary.preview(Facing::Right, 0, 50));
    ordinary.wind = -2.;
    assert_eq!(preview, ordinary.preview(Facing::Right, 0, 50));
    g.act(&shot(50)).unwrap();
    ordinary.act(&shot(50)).unwrap();
    assert_eq!(g.motion.paths[0].points, ordinary.motion.paths[0].points);
}
