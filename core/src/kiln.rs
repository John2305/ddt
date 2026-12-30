use crate::*;

#[test]
fn players_can_leave_either_end_of_every_platform_after_the_soil_is_gone() {
    let mut blocked = vec![];
    for stage in 1..=3 {
        for dir in [1., -1.] {
            let mut data = Data::load("kiln").unwrap();
            data.isolate(stage).unwrap();
            let mut g = Game::new(data, false, 2, 7);
            while g.selecting() {
                g.choose(0).unwrap();
            }
            // Check the route itself, without a live guard standing on it.
            g.units.truncate(g.seats);
            for tile in &mut g.ground.tiles {
                if *tile == 1 {
                    *tile = 0;
                }
            }
            let x = if dir > 0. { 0.5 } else { g.ground.span() - 0.5 };
            let y = g.ground.surface(x, g.ground.top(), g.r().width).unwrap();
            for player in &mut g.units[..2] {
                player.x = x;
                player.y = y;
                player.plane_left = 0;
            }
            g.act(&Action::Walk { dx: 3.75 * dir }).unwrap();
            let muzzle = [g.actor().x, g.actor().y + g.r().origin];
            if g.units[1 - g.current].rect().gap(muzzle) <= g.r().radius
                || (g.actor().x - x).abs() < 3.7
            {
                blocked.push((stage, dir));
            }
        }
    }
    assert!(blocked.is_empty(), "{blocked:?}");
}

// Keep the normal three-seat queue and projectile simulation. Use a stone
// floor and delay enemy turns so each shot tests only the room's mechanic.
fn room(n: usize) -> Game {
    let mut data = Data::load("kiln").unwrap();
    data.isolate(n).unwrap();
    data.r.box_limit = 0;
    let map = &mut data.dungeon.stages[0];
    map.size[0] = 24.;
    map.ground = 3.;
    map.blocks = vec![[0., 0., map.size[0], 3., 2.]];
    map.shapes.clear();
    let mut g = Game::new(data, false, 3, 127);
    while g.selecting() {
        g.options = vec!["sight".into()];
        g.choose(0).unwrap();
    }
    for u in &mut g.units[g.seats..] {
        u.due = 10000.;
        if u.role == "monster" {
            u.hp = 10000;
            u.hp_max = u.hp;
        }
    }
    g
}

fn find(g: &Game, kind: &str) -> usize {
    g.units.iter().position(|u| u.kind == kind).unwrap()
}

fn shoot(g: &mut Game, target: Option<usize>, power: i32, items: &[&str]) -> i32 {
    g.wind = 0.;
    for (i, u) in g.units.iter_mut().enumerate() {
        u.x = if i == g.current {
            2.5
        } else if Some(i) == target {
            5.
        } else {
            8. + 2. * i as f64
        };
    }
    for &id in items {
        g.act(&Action::Item { id: id.into() }).unwrap();
    }
    let hp = target.map(|i| g.units[i].hp).unwrap_or_default();
    g.act(&Action::Shoot {
        facing: if target.is_some() {
            Facing::Right
        } else {
            Facing::Left
        },
        angle: 6,
        power,
    })
    .unwrap();
    let Some(i) = target else {
        assert!(!g.events.iter().any(|e| e["kind"] == "damage"));
        return 0;
    };
    let hits = g
        .events
        .iter()
        .filter(|e| e["kind"] == "impact" && e["target"] == g.units[i].id)
        .count();
    assert_eq!(hits, g.motion.paths.len());
    hp - g.units[i].hp
}

fn lit(g: &Game) -> usize {
    let mut lamps = g
        .units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.alive() && u.status("wick") == 1);
    let i = lamps.next().unwrap().0;
    assert!(lamps.next().is_none());
    i
}

#[test]
fn the_wick_moves_after_the_whole_volley_and_stays_on_the_last_lamp() {
    let mut g = room(1);
    let first = lit(&g);
    let dark = (g.seats..g.units.len()).find(|&i| i != first).unwrap();
    let dim = shoot(&mut g, Some(dark), 75, &["double", "fork"]);
    assert_eq!(lit(&g), first);
    shoot(&mut g, None, 75, &[]);
    assert_eq!(lit(&g), first);
    for item in ["ice", "heal"] {
        shoot(&mut g, Some(first), 75, &[item]);
        assert_eq!(lit(&g), first);
    }

    let bright = shoot(&mut g, Some(first), 75, &["double", "fork"]);
    assert!(bright > dim);
    let damage: Vec<_> = g
        .events
        .iter()
        .filter(|e| e["kind"] == "damage" && e["target"] == g.units[first].id)
        .map(|e| &e["value"])
        .collect();
    assert_eq!(damage.len(), 6);
    assert!(damage.windows(2).all(|w| w[0] == w[1]));
    let switches = g
        .events
        .iter()
        .filter(|e| e["kind"] == "status" && e["status"] == "wick" && e["value"] == 1)
        .count();
    assert_eq!(switches, 1);
    assert_ne!(lit(&g), first);

    for _ in 0..2 {
        let i = lit(&g);
        g.units[i].hp = 1;
        shoot(&mut g, Some(i), 75, &[]);
        assert!(!g.units[i].alive());
    }
    let last = lit(&g);
    shoot(&mut g, Some(last), 75, &[]);
    assert_eq!(lit(&g), last);
}

#[test]
fn a_broken_wick_stays_dark_until_all_impacts_have_landed() {
    let mut g = room(1);
    let first = lit(&g);
    g.units[first].hp = 1;
    let shooter = g.current;
    g.hurt(first, 100., g.units[first].feet());
    assert!(!g.units[first].alive());
    for i in g.seats..g.units.len() {
        if i != first {
            let before = g.units[i].hp;
            let scale = g.data.monsters[&g.units[i].kind].traits[0].scale;
            g.hurt(i, 100., g.units[i].feet());
            assert_eq!(before - g.units[i].hp, (100. * scale).round() as i32);
            assert_eq!(g.units[i].status("wick"), 0);
        }
    }
    g.end_activation(shooter);
    assert_ne!(lit(&g), first);
}

#[test]
fn harmless_impacts_cannot_move_the_wick_refill_spend_or_toggle() {
    for (damage, shield) in [(0., 0), (0.49, 0), (25., 25)] {
        let mut g = room(1);
        let i = lit(&g);
        g.units[i].shield = shield;
        g.hurt(i, damage, g.units[i].feet());
        g.end_activation(g.current);
        assert_eq!(lit(&g), i);

        let mut g = room(2);
        let jar = find(&g, "glaze_jar");
        let elephant = find(&g, "bisque_elephant");
        for i in [jar, elephant] {
            g.units[i].shield = shield;
            g.status(elephant, "glaze", 1);
            g.hurt(i, damage, g.units[i].feet());
            g.end_activation(g.current);
            assert_eq!(g.units[elephant].status("glaze"), 1);
        }

        let mut g = room(3);
        let maw = find(&g, "kiln_maw");
        g.units[maw].shield = shield;
        g.trigger(
            maw,
            Phase::Fired {
                source: g.current,
                angle: 40,
                power: 60,
            },
        );
        g.hurt(maw, damage, g.units[maw].feet());
        g.end_activation(g.current);
        assert_eq!(g.units[maw].status("stoke"), 0);
        assert_eq!(g.units[maw].shield, 0);
    }
}

#[test]
fn breaking_a_lit_lamp_on_landing_transfers_it_before_the_next_shot() {
    let mut g = room(1);
    let first = lit(&g);
    g.motion.plane = true;
    g.hurt(first, 50., g.units[first].feet());
    assert_eq!(lit(&g), first);
    g.units[first].hp = 1;
    g.hurt(first, 50., g.units[first].feet());
    let next = lit(&g);
    assert_ne!(next, first);
    assert_eq!(g.units[first].status("wick"), 0);
    g.motion.plane = false;
    shoot(&mut g, Some(next), 75, &[]);
    assert_ne!(lit(&g), next);
}

#[test]
fn glaze_is_shared_refilled_and_spent_per_damaging_volley() {
    let mut g = room(2);
    let jar = find(&g, "glaze_jar");
    let elephant = find(&g, "bisque_elephant");
    let dry = shoot(&mut g, Some(elephant), 75, &[]);
    for item in ["ice", "heal"] {
        shoot(&mut g, Some(jar), 75, &[item]);
        assert_eq!(g.units[elephant].status("glaze"), 0);
    }
    assert_eq!(shoot(&mut g, Some(jar), 75, &["double"]), 0);
    assert_eq!(g.units[elephant].status("glaze"), 3);
    for item in ["ice", "heal"] {
        shoot(&mut g, Some(elephant), 75, &[item]);
        assert_eq!(g.units[elephant].status("glaze"), 3);
    }
    shoot(&mut g, None, 75, &[]);
    assert_eq!(g.units[elephant].status("glaze"), 3);
    shoot(&mut g, Some(elephant), 75, &["double"]);
    assert_eq!(g.units[elephant].status("glaze"), 2);
    shoot(&mut g, Some(jar), 75, &[]);
    for left in (0..3).rev() {
        assert!(shoot(&mut g, Some(elephant), 75, &[]) > dry);
        assert_eq!(g.units[elephant].status("glaze"), left);
    }
    assert_eq!(shoot(&mut g, Some(elephant), 75, &[]), dry);
}

#[test]
fn shared_impacts_use_the_old_glaze_even_when_the_jar_is_hit_first() {
    for jar_first in [false, true] {
        let mut g = room(2);
        let jar = find(&g, "glaze_jar");
        let elephant = find(&g, "bisque_elephant");
        let shooter = g.current;
        let order = if jar_first {
            [jar, elephant]
        } else {
            [elephant, jar]
        };
        for stocked in [false, true] {
            let before = g.units[elephant].hp;
            for i in order {
                g.hurt(i, 200., g.units[i].feet());
            }
            let loss = before - g.units[elephant].hp;
            assert_eq!(loss == 200, stocked);
            assert!(loss > 0);
            assert_eq!(
                g.units[elephant].status("glaze"),
                if stocked { 3 } else { 0 }
            );
            g.end_activation(shooter);
            assert_eq!(g.units[elephant].status("glaze"), 3);
            assert!(g.units[jar].alive());
        }
        g.motion.plane = true;
        g.status(elephant, "glaze", 1);
        for i in order {
            g.hurt(i, 50., g.units[i].feet());
        }
        g.end_activation(shooter);
        assert_eq!(g.units[elephant].status("glaze"), 1);
    }
}

#[test]
fn the_hot_air_warning_follows_every_surviving_player() {
    let mut g = room(3);
    let maw = find(&g, "kiln_maw");
    g.units[maw].times = 1;
    g.units[maw].cursor = 1;
    g.intents();
    assert_eq!(g.units[maw].next_move, "kiln_draft");
    assert_eq!(
        g.units[maw].shadows,
        g.units[..3].iter().map(Unit::feet).collect::<Vec<_>>()
    );
    g.units[1].x += 0.35;
    g.intents();
    assert_eq!(g.units[maw].shadows[1], g.units[1].feet());
    g.down(2);
    g.intents();
    assert_eq!(g.units[maw].shadows, [g.units[0].feet(), g.units[1].feet()]);
    let hp = g.units[1].hp;
    g.current = maw;
    g.start_action();
    g.monster_turn();
    assert!(g.units[1].hp < hp);
    assert_eq!(g.counts.get("unwarned"), None);
}

#[test]
fn only_matching_damage_changes_heat_and_both_boundaries_are_inclusive() {
    let mut g = room(3);
    let maw = find(&g, "kiln_maw");
    let soft = g.units[maw].value("soft_max") as i32;
    let hard = g.units[maw].value("hard_min") as i32;
    assert_eq!((soft, hard), (60, 70));
    let mut mode = g.units[maw].status("stoke");
    assert_eq!(mode, 0);
    for _ in 0..2 {
        let (right, wrong) = if mode == 1 {
            (hard, hard - 1)
        } else {
            (soft, soft + 1)
        };
        shoot(&mut g, None, right, &[]);
        assert_eq!(g.units[maw].status("stoke"), mode);
        for item in ["ice", "heal"] {
            shoot(&mut g, Some(maw), right, &[item]);
            assert_eq!(g.units[maw].status("stoke"), mode);
        }
        let scratch = shoot(&mut g, Some(maw), wrong, &["double"]);
        assert_eq!(g.units[maw].status("stoke"), mode);
        assert!(shoot(&mut g, Some(maw), right, &["double"]) > scratch);
        mode = 1 - mode;
        assert_eq!(g.units[maw].status("stoke"), mode);
    }
}
