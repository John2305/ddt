use super::*;

fn game(theme: &str, seed: u64) -> Game {
    draft::arena(Data::expedition(seed, theme, &[]).unwrap(), false, 3, seed)
}

fn jump(g: &mut Game, p: usize) {
    let e = g.data.expedition.as_mut().unwrap();
    e.position = p;
    e.lane = 0;
    let count = e.route[..=p].iter().filter(|r| r[0].map.is_some()).count();
    g.stage = count - 1;
    g.reset_stage();
}

#[test]
fn pressure_scales_the_chosen_theme_and_original_party_size_only() {
    let mut pool = ExpeditionPool::load("mixed", &[]).unwrap();
    let settings = Arc::make_mut(&mut pool.settings);
    settings.theme_pressure.clear();
    settings.theme_pressure.insert("letters".into(), [4.; 3]);
    for seats in 1..=3 {
        let mut g = draft::arena(pool.draw(61).unwrap(), false, seats, 61);
        let base = g.expedition_pressure();
        let e = g.data.expedition.as_mut().unwrap();
        Arc::make_mut(&mut e.route)[e.position][e.lane].dungeon = "letters".into();
        Arc::make_mut(&mut e.settings)
            .theme_pressure
            .insert("mixed".into(), [0.5, 1., 1.5]);
        assert_eq!(g.expedition_pressure(), base * seats as f64 * 0.5);
        if seats > 1 {
            g.units[0].hp = 0;
            assert_eq!(g.expedition_pressure(), base * seats as f64 * 0.5);
        }
    }
}

#[test]
fn malformed_pressure_rows_and_inverted_calamities_are_rejected() {
    let pool = ExpeditionPool::load("mixed", &[]).unwrap();
    let mut settings = (*pool.settings).clone();
    for (name, value) in [
        ("typo", 1.),
        ("suits", f64::NAN),
        ("mixed", 0.),
        ("tower", 5.01),
    ] {
        settings.theme_pressure.insert(name.into(), [1., value, 1.]);
        assert!(
            settings
                .check_overrides(&pool.routes)
                .unwrap_err()
                .contains(name)
        );
        settings.theme_pressure.remove(name);
    }
    settings.calamity_monster_damage = Some(settings.calamity_damage);
    assert!(settings.check_overrides(&pool.routes).is_err());
}

#[test]
fn seed_draw_is_separate_from_combat_and_new_runs_are_clean() {
    let pool = ExpeditionPool::load("letters", &[]).unwrap();
    let mut a = draft::arena(pool.draw(u64::MAX).unwrap(), false, 3, u64::MAX);
    let mut b = draft::arena(pool.draw(u64::MAX).unwrap(), false, 3, u64::MAX);
    assert_eq!(a.expedition_view(), b.expedition_view());
    assert_eq!(a.data.expedition.as_ref().unwrap().schools.len(), 4);
    assert_eq!(a.data.dungeon.stages.len(), 9);
    for _ in 0..90 {
        a.random();
    }
    a.expedition_clear();
    b.expedition_clear();
    assert_eq!(a.options, b.options);
    assert_eq!(a.options.len(), 4);
    let hp = a.r().hp;
    a.choose(0).unwrap();
    if a.expedition_view()["choice"] == "use" {
        a.choose(0).unwrap();
    }
    let first = draft::arena(pool.draw(u64::MAX).unwrap(), false, 3, u64::MAX);
    assert!(first.data.expedition.as_ref().unwrap().cards.is_empty());
    assert!(first.r().hp < hp);
}

#[test]
fn combinations_are_optional_and_do_not_hide_progression() {
    let all = Data::curses().unwrap().into_keys().collect::<Vec<_>>();
    assert_eq!(all.len(), 24);
    assert!(ExpeditionPool::load("letters", &["oops".into()]).is_err());
    assert!(ExpeditionPool::load("letters", &["dim".into(), "dim".into()]).is_err());
    let mut g = draft::arena(Data::expedition(19, "letters", &all).unwrap(), false, 3, 19);
    let view = g.expedition_view();
    assert_eq!(view["route"][1][0]["kind"], "hidden");
    assert_eq!(view["curses"].as_array().unwrap().len(), all.len());
    assert_eq!(g.units[0].stamina_max, 80.);
    g.units[0].hp -= 100;
    let start = g.units[0].hp;
    g.heal(0, 50);
    assert_eq!(g.units[0].hp, start);
    jump(&mut g, 11);
    assert_eq!(g.units[3].status("segments"), 4);
    assert!(g.expedition_score() > game("letters", 19).expedition_score());
}

#[test]
fn fifteen_pellets_have_independent_ids_and_a_rest_upgrade_doubles_an_extra_row() {
    let mut g = game("mixed", 12);
    for id in ["double", "double", "fork", "fork"] {
        g.act(&Action::Item { id: id.into() }).unwrap();
    }
    g.act(&Action::Shoot {
        facing: Facing::Right,
        angle: 30,
        power: 40,
    })
    .unwrap();
    assert_eq!(g.events.iter().filter(|e| e["kind"] == "fire").count(), 15);
    assert_eq!(g.motion.paths.len(), 15);
    let mut g = game("letters", 6);
    g.data.expedition.as_mut().unwrap().choice = "upgrade".into();
    g.options = vec!["double".into()];
    g.choose(0).unwrap();
    assert_eq!(g.expedition_effect("double_extra"), 1);
    g.units[0].items = vec!["double".into(), "fork".into()];
    let shots = g.artillery(45, false);
    assert_eq!((shots.volley, shots.pair), (2, 1));
    assert!((0.0..1.0).contains(&shots.power));
}

#[test]
fn a_crowd_telegraphs_together_before_any_damage() {
    let mut g = game("letters", 72);
    for _ in 0..g.seats {
        g.act(&Action::Skip).unwrap();
    }
    assert!(g.automatic());
    g.auto();
    assert_eq!(g.events[0]["kind"], "wave_start");
    assert!(g.events[0]["attackers"].as_array().unwrap().len() >= 2);
    assert!(
        g.events
            .iter()
            .filter(|e| e["kind"] == "damage")
            .all(|e| (144..=288).contains(&e["tick"].as_u64().unwrap()))
    );
    assert_eq!(g.events.last().unwrap()["kind"], "wave_end");
    let totals = g.events.last().unwrap()["totals"].as_array().unwrap();
    for row in totals {
        let amount: i64 = g
            .events
            .iter()
            .filter(|v| v["kind"] == "damage" && v["id"] == row["id"])
            .map(|v| v["value"].as_i64().unwrap())
            .sum();
        assert_eq!(row["damage"], amount);
    }
    assert!(
        g.tick <= 360
            && g.events
                .windows(2)
                .all(|w| w[0]["tick"].as_u64() <= w[1]["tick"].as_u64())
    );
    assert!(g.current < g.seats);
}

#[test]
fn flare_preserves_the_shot_and_is_per_player() {
    let mut g = game("letters", 12);
    assert!(!g.dark());
    jump(&mut g, 1);
    assert!(g.dark());
    let action = Action::Flare {
        angle: 8,
        power: 62,
        facing: Facing::Left,
    };
    let before = g.actor().stamina;
    g.act(&action).unwrap();
    assert_eq!(g.actor().stamina, before);
    assert_eq!(g.data.expedition.as_ref().unwrap().lights[0].rounds, 3);
    assert!(g.act(&action).is_err());
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.current, 1);
    g.act(&action).unwrap();
    assert_eq!(g.data.expedition.as_ref().unwrap().lights.len(), 2);
    for _ in 0..3 {
        g.expedition_round();
    }
    assert!(g.data.expedition.as_ref().unwrap().lights.is_empty());
}

#[test]
fn one_salvo_cannot_break_two_boss_phases() {
    let mut g = game("letters", 70);
    jump(&mut g, 11);
    let i = g.seats;
    assert_eq!(g.units[i].kind, "eclipse");
    // The rail is suspended scenery. Players must start below the cage.
    for u in &g.units[..g.seats] {
        assert!(u.y < g.units[i].y && (u.y - g.map().ground).abs() <= g.r().cell);
    }
    let p = g.units[i].feet();
    g.start_action();
    for _ in 0..15 {
        g.pellet(i, 100000., p);
    }
    assert!(g.units[i].alive());
    assert_eq!(g.units[i].status("phase"), 2);
    assert_eq!(g.units[i].hp, g.units[i].hp_max * 2 / 3);
    g.start_action();
    g.pellet(i, 100000., p);
    assert_eq!(g.units[i].status("phase"), 3);
    g.start_action();
    g.pellet(i, 100000., p);
    assert!(!g.units[i].alive());
}

#[test]
fn the_amulet_requires_a_living_carrier_at_the_exit() {
    let mut g = game("letters", 7);
    jump(&mut g, 12);
    let i = (0..3).find(|&i| g.units[i].status("amulet") > 0).unwrap();
    g.down(i);
    let j = (0..3).find(|&j| g.units[j].status("amulet") > 0).unwrap();
    assert_ne!(i, j);
    assert_eq!(g.goal("reach"), 0);
    g.units[j].x = 21.;
    g.expedition_gate();
    assert!(g.cleared());
    g.expedition_clear();
    assert_eq!(g.result, Some(0));
}

#[test]
fn protected_contacts_and_mark_bursts_are_limited_per_salvo() {
    for (boss, limit, percent) in [(true, 2, 5), (false, 3, 12)] {
        let pool = ExpeditionPool::load("letters", &[])
            .unwrap()
            .with_boss_rule("none")
            .unwrap();
        let mut g = draft::arena(pool.draw(36).unwrap(), false, 3, 36);
        let j = g.seats;
        g.units[j].boss = boss;
        g.units[j].weak = [1.; 3];
        g.units[j].hp_max = 100000;
        g.units[j].hp = 100000;
        g.units[j].shield = 0;
        g.units[j].statuses.insert("elite".into(), 1);
        let run = g.data.expedition.as_mut().unwrap();
        run.add("hit", 7);
        run.add("mark", 14);
        let point = g.units[j].feet();
        g.start_action();
        for _ in 0..21 {
            g.pellet(j, 1., point);
        }
        let amount = limit * percent * 1000 + 15 * 7 + 21;
        assert_eq!(g.units[j].hp, 100000 - amount);
        assert_eq!(g.units[j].value("burst_count"), i64::from(limit));
        g.start_action();
        g.pellet(j, 1., point);
        assert_eq!(g.units[j].hp, 100000 - amount - percent * 1000 - 8);
    }
}

#[test]
fn an_extra_boss_move_keeps_the_regular_turn() {
    let mut g = game("letters", 70);
    jump(&mut g, 4);
    let i = g.units.iter().position(|u| u.boss).unwrap();
    assert_eq!(g.units[i].status("segments"), 2);
    g.start_action();
    let due = g.units[i].due;
    g.hurt(i, 100000., g.units[i].feet());
    assert_eq!(g.units[i].status("immediate"), 1);
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.current, i);
    assert!(g.automatic());
    g.auto();
    assert_eq!(g.units[i].status("immediate"), 0);
    assert_eq!(g.units[i].due, due);
}
