use crate::*;
fn room(stage: usize, seats: usize) -> Game {
    let mut data = Data::load("letters").unwrap();
    data.isolate(stage).unwrap();
    let mut g = Game::new(data, false, seats, 1);
    while g.selecting() {
        g.choose(0).unwrap()
    }
    g
}

#[test]
fn a_disguise_is_only_a_pickup_until_revealed() {
    let mut g = room(1, 3);
    assert!(g.units.iter().all(|u| u.kind != "mimic"));
    assert_eq!(g.boxes.len(), 1);
    assert!(!g.boxes[0].rotating);
    let count = g.units.len();
    let order = g.order();
    for _ in 0..g.r().box_limit {
        g.drop_box()
    }
    assert_eq!(
        g.boxes.iter().filter(|v| v.rotating).count(),
        g.r().box_limit
    );
    g.take_box(0, None);
    assert_eq!(g.units.len(), count + 1);
    let id = &g.units[count].id;
    assert!(!order.contains(id));
    assert_eq!(g.units[count].kind, "mimic");
    assert!(!g.counts.contains_key("ambush"))
}

fn find(g: &Game, kind: &str) -> usize {
    g.units.iter().position(|u| u.kind == kind).unwrap()
}
#[test]
fn a_touch_or_overflight_costs_one_bite_but_a_shell_does_not() {
    for (action, bitten) in [
        (Action::Walk { dx: 3. }, true),
        (
            Action::Plane {
                facing: Facing::Right,
                angle: 55,
                power: 36,
            },
            true,
        ),
        (
            Action::Shoot {
                facing: Facing::Right,
                angle: 0,
                power: 85,
            },
            false,
        ),
    ] {
        let mut g = room(1, 3);
        // Give all three actions a clear line to the same box.
        g.units[1].x = 3.;
        g.units[2].x = 4.;
        g.units[0].x = g.boxes[0].x - 2.;
        g.wind = 0.;
        g.act(&action).unwrap();
        let j = find(&g, "mimic");
        assert_eq!(
            g.counts.get("ambush").copied().unwrap_or_default(),
            usize::from(bitten),
            "{action:?}"
        );
        assert_eq!(g.units[0].hp < g.r().hp, bitten);
        assert_eq!(g.units[j].hp < g.units[j].hp_max, !bitten);
        assert!(g.events.iter().any(|e| e["kind"] == "reveal"));
        assert!(g.boxes.iter().all(|b| b.rotating))
    }
}
#[test]
fn last_box_reveals_itself_before_the_stage_can_end() {
    let mut g = room(1, 3);
    for j in g.seats..g.units.len() {
        g.down(j)
    }
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.result, None);
    assert_eq!(g.counts["reveal_last"], 1);
    assert!(g.units[find(&g, "mimic")].alive());
    assert!(!g.cleared())
}
fn loot(what: &str) -> (Game, usize, usize) {
    let mut g = room(2, 3);
    let i = find(&g, what);
    g.current = i;
    g.monster_turn();
    let j = g.units[i].status("victim") as usize - 1;
    assert_eq!(g.units[i].status("fleeing"), 1);
    assert!(((g.units[i].x - g.units[j].x).abs() - 6.).abs() < 1e-8);
    g.intents();
    assert_eq!(g.units[i].next_move, "flee");
    (g, i, j)
}
#[test]
fn a_live_thief_can_escape_but_cannot_leave_the_boost_in_the_pool() {
    let (mut g, i, j) = loot("nymph");
    let lost = g.units[i].stolen[0].clone();
    assert_eq!(g.units[j].stolen, [lost.clone()]);
    for _ in 0..12 {
        if g.units[i].alive() {
            g.monster_turn()
        }
    }
    assert_eq!(g.units[i].state, "escaped");
    assert!(!g.units[j].boosts.contains(&lost));
    assert!(!g.counts.contains_key("loot_box"));
    for k in g.seats..g.units.len() {
        if g.units[k].alive() {
            g.down(k)
        }
    }
    assert!(g.cleared());
    g.data.r.options = g.r().boosts.len();
    g.reload(g.data.clone());
    for _ in 0..j {
        g.choose(0).unwrap()
    }
    assert_eq!(g.current, j);
    assert!(!g.options.contains(&lost));
}
#[test]
fn killing_either_thief_returns_loot_and_drops_a_real_box() {
    for thief in ["nymph", "leprechaun"] {
        let (mut g, i, j) = loot(thief);
        if thief == "nymph" {
            assert!(g.units[j].boosts.is_empty())
        } else {
            assert_eq!(g.units[j].status("stamina_cap"), 40)
        }
        g.current = j;
        g.hurt(i, 9999., g.units[i].feet());
        assert_eq!(g.units[j].boosts.len(), 1);
        assert!(g.units[j].stolen.is_empty());
        assert_eq!(g.units[j].status("stamina_cap"), 0);
        assert_eq!(g.boxes.len(), 1);
        assert!(g.boxes[0].rotating);
        assert!(g.events.iter().any(|e| e["kind"] == "recover"))
    }
}
#[test]
fn a_stamina_theft_limits_exactly_one_turn() {
    let (mut g, i, j) = loot("leprechaun");
    g.units[j].due = -1000.;
    g.auto();
    assert_eq!(g.current, j);
    assert_eq!(g.actor().stamina, 40.);
    assert_eq!(g.actor().status("stamina_cap"), 0);
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.actor().stamina, g.actor().stamina_max);
    g.down(i);
    assert_eq!(g.actor().extra, g.actor().stamina_max - 40.);
}

#[test]
fn a_fatal_midair_bite_stops_the_plane_without_a_second_down() {
    for angle in [0, 45] {
        let mut g = room(1, 3);
        g.units[0].hp = 1;
        g.units[0].shield = 0;
        g.units[1].x = 3.;
        g.units[2].x = 4.;
        g.units[0].x = g.boxes[0].x - 2.;
        g.wind = 0.;
        g.act(&Action::Plane {
            facing: Facing::Right,
            angle,
            power: 100,
        })
        .unwrap();
        assert_eq!(g.stats[0].downs, 1);
        assert_eq!(g.goal("lives"), 1);
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "land" && e["aborted"] == true)
        );
        let last = g.motion.paths[0].points.last().unwrap();
        assert!(last[0] <= g.units[find(&g, "mimic")].x + 0.25);
    }
}

#[test]
fn reload_undoes_the_new_choice_even_if_a_thief_holds_it() {
    let (mut g, _, j) = loot("nymph");
    let prior = g
        .r()
        .boosts
        .keys()
        .find(|b| **b != g.chosen[j])
        .unwrap()
        .clone();
    g.units[j].boosts.push(prior.clone());
    g.reload(g.data.clone());
    assert_eq!(g.units[j].boosts, [prior]);
    assert!(g.units[j].stolen.is_empty());
}

#[test]
fn a_real_ice_round_can_be_copied_against_its_shooter() {
    let mut g = room(4, 1);
    g.wind = 0.;
    g.act(&Action::Item { id: "ice".into() }).unwrap();
    g.act(&Action::Shoot {
        facing: Facing::Right,
        angle: 46,
        power: 49,
    })
    .unwrap();
    assert_eq!(g.actor().kind, "mirror");
    assert!(!g.actor().frozen);
    g.wind = 0.;
    g.auto();
    assert_eq!(g.counts["mirror_ice"], 1);
    assert!(g.units[0].frozen);
    assert!(
        g.events
            .iter()
            .any(|e| e["kind"] == "fire" && e["ammo"] == "ice" && e["angle"] == 46.)
    );
}

#[test]
fn walk_and_paper_plane_both_dodge_a_real_collapse() {
    let mut g = room(4, 1);
    for _ in 0..16 {
        if g.actor().human() && g.units[1].next_move == "collapse" {
            break;
        }
        if g.automatic() {
            g.auto()
        } else {
            g.act(&Action::Skip).unwrap()
        }
    }
    assert_eq!(g.current, 0);
    assert_eq!(g.units[1].next_move, "collapse");
    assert!(g.units[1].shadows.contains(&g.actor().feet()));
    for plane in [false, true] {
        let mut trial = g.clone();
        trial.wind = 0.;
        let action = if plane {
            Action::Plane {
                facing: Facing::Right,
                angle: 50,
                power: 12,
            }
        } else {
            Action::Walk { dx: 1. }
        };
        trial.act(&action).unwrap();
        let hp = trial.units[0].hp;
        for _ in 0..4 {
            if trial.automatic() {
                trial.auto()
            } else {
                trial.act(&Action::Skip).unwrap()
            }
            if trial.counts.contains_key("collapse") {
                break;
            }
        }
        assert_eq!(trial.counts["collapse"], 1);
        assert_eq!(trial.units[0].hp, hp, "{action:?}");
    }
}
