use crate::*;

fn room(stage: usize, team: usize) -> Game {
    let mut d = Data::load("temple").unwrap();
    d.isolate(stage).unwrap();
    let mut g = Game::new(d, false, team, 47);
    while g.selecting() {
        g.choose(0).unwrap();
    }
    g
}

fn live(g: &Game, name: &str) -> usize {
    g.units
        .iter()
        .position(|u| u.alive() && u.kind == name)
        .unwrap()
}

#[test]
fn only_cart_impacts_open_the_gate() {
    let mut g = room(1, 3);
    let door = live(&g, "gate");
    g.hurt(door, 9000., g.units[door].feet());
    assert_eq!(g.units[door].hp, 2);
    for n in 1..=2 {
        let i = live(&g, "cart");
        g.current = i;
        g.units[i].x = g.units[door].x - 1.25;
        g.monster_turn();
        assert!(!g.units[i].alive());
        assert_eq!(g.goal("ram"), n);
        assert_eq!(g.goal("broken"), 0);
        assert_eq!(g.cleared(), n == 2);
        assert_eq!(g.units[door].hp as i64, 2 - n);
    }
    assert!(!g.units.iter().any(|u| u.kind == "cart" && u.alive()));
}

#[test]
fn three_broken_carts_end_the_run() {
    let mut g = room(1, 3);
    for n in 1..=3 {
        let i = live(&g, "cart");
        g.down(i);
        assert_eq!(g.goal("broken"), n);
        assert_eq!(g.failed(), n == 3);
    }
    assert!(!g.units.iter().any(|u| u.kind == "cart" && u.alive()));
}

#[test]
fn only_one_replacement_arrives_two_rounds_later() {
    let mut g = room(1, 3);
    let i = live(&g, "slinger");
    g.down(i);
    for n in 1..=3 {
        assert_eq!(
            g.units
                .iter()
                .filter(|u| u.kind == "slinger" && u.alive())
                .count(),
            usize::from(n == 3)
        );
        for j in 0..g.seats {
            g.end_activation(j);
        }
    }
    assert_eq!(g.counts["slinger_replaced"], 1);
}

#[test]
fn the_sapling_shares_one_scaled_allowance_across_the_party() {
    for team in 1..=3 {
        let mut g = room(2, team);
        let i = live(&g, "sprout");
        let start = g.units[i].hp;
        let initial_height = g.units[i].height;
        let cap = [180, 300, 400][team - 1];
        assert_eq!(start, [135, 225, 300][team - 1]);
        for _ in 0..3 {
            g.heal(i, 500);
        }
        assert_eq!(g.units[i].hp, start + cap);
        assert_eq!(g.units[i].status("heal_left"), 0);
        assert!(g.units[i].height > initial_height);
        for _ in 0..5 {
            assert!(!g.cleared());
            for j in 0..team {
                g.end_activation(j);
            }
            g.heal(i, 500);
        }
        assert!(g.cleared());
        assert_eq!(g.units[i].hp, g.units[i].hp_max);
    }
}

#[test]
fn intercept_beetles_and_repair_the_moving_cart() {
    let mut g = room(2, 3);
    let j = live(&g, "sprout");
    let i = live(&g, "beetle");
    g.current = i;
    g.units[i].x = 8.;
    g.monster_turn();
    assert_eq!(g.units[j].hp, 300);
    assert_eq!(g.counts["blocked_beetle"], 1);
    g.units[0].x = 16.;
    g.units[2].x = 17.;
    g.monster_turn();
    assert!(g.units[j].hp < 300);
    assert_eq!(g.counts["leaf_bite"], 1);
    let mut g = room(1, 3);
    let j = live(&g, "cart");
    let i = live(&g, "mudling");
    g.units[i].x = g.units[j].x + 2.;
    let hp = g.units[j].hp;
    let impact =
        (g.data.monsters["mudling"].moves[0].damage * g.map().params["trio_ally"]).round() as i32;
    g.current = j;
    g.monster_turn();
    assert!(!g.units[i].alive());
    assert_eq!(g.units[j].hp, hp - impact);
    g.heal(j, 250);
    assert_eq!(g.units[j].hp, hp - impact + 250);
}

#[test]
fn mudling_pushes_a_player_who_intercepts_the_charge() {
    let mut g = room(1, 3);
    let i = live(&g, "mudling");
    let x = g.units[2].x;
    g.units[i].x = x + 2.;
    g.current = i;
    g.monster_turn();
    assert_eq!(g.counts["bump"], 1);
    assert_eq!(g.units[2].hp, 900);
    assert!(g.units[2].x < x);
    assert!(g.units[i].alive());
}

#[test]
fn moving_the_party_exposes_both_contact_attacks_in_live_encounters() {
    for (stage, event) in [(1, "bump"), (2, "leaf_bite")] {
        let mut g = room(stage, 3);
        while g.result.is_none() && g.round < 5 && !g.counts.contains_key(event) {
            if g.automatic() {
                g.auto();
            } else if g.round == 1
                && g.step == 0
                && g.actor().alive()
                && ((stage == 1 && g.current == 2) || (stage == 2 && g.actor().x < 12.))
            {
                g.act(&Action::Walk { dx: 4.5 }).unwrap();
            } else {
                g.act(&Action::Skip).unwrap();
            }
        }
        assert_eq!(g.counts.get(event), Some(&1), "{event}: {:?}", g.counts);
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "damage" && e["value"].as_i64().unwrap() > 0)
        );
    }
}
