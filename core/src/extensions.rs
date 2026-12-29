use super::*;
fn bat() -> Game {
    let mut d = Data::load("jungle").unwrap();
    let s = &mut d.dungeon.stages[0];
    s.spawns = vec![Spawn {
        kind: "bat".into(),
        x: 7.,
        id: "test".into(),
    }];
    s.waves.clear();
    s.solo_spawns.clear();
    s.duo_spawns.clear();
    let mut g = Game::new(d, false, 1, 23);
    g.choose(0).unwrap();
    g
}
#[test]
fn one_data_file_and_one_effect() {
    let ids = Data::dungeons().unwrap();
    assert!(ids.iter().any(|s| s == "jungle"));
    let mut g = bat();
    let old = g.units[1].feet();
    assert_eq!(g.units[1].next_move, "flutter");
    g.act(&Action::Skip).unwrap();
    assert!(g.automatic());
    g.auto();
    assert_eq!(g.counts.get("flutter"), Some(&1));
    let new = g.units[1].feet();
    assert!((2.0..=4.0).contains(&(new[0] - old[0]).abs()));
    assert!(new[1] > g.map().ground);
    assert!(
        g.events
            .iter()
            .any(|e| e["kind"] == "float" && e["target"] == "test")
    );
}
#[test]
fn conditional_plans_and_custom_state() {
    let mut g = bat();
    let monster = g.data.monsters.get_mut("bat").unwrap();
    let mut special = monster.moves[0].clone();
    special.id = "test".into();
    special.status = "surprised".into();
    special.previous = "flutter".into();
    special.activation = 2;
    special.allies = Some(0);
    monster.moves.insert(0, special);
    g.units[1].times = 1;
    g.units[1].previous = "flutter".into();
    g.intents();
    assert_eq!(g.units[1].next_move, "flutter");
    g.status(1, "surprised", 1);
    g.intents();
    assert_eq!(g.units[1].next_move, "test");
    g.spawn("bat", 9., String::new());
    g.intents();
    assert_eq!(g.units[1].next_move, "flutter");
}
#[test]
fn goals_and_turn_order() {
    let mut g = bat();
    g.units[1].passive = true;
    assert!(g.order().iter().all(|s| s == "p0"));
    g.units[1].role = "ally".into();
    let s = &mut g.data.dungeon.stages[0];
    s.clear = "full".into();
    s.targets = vec!["test".into()];
    g.units[1].hp -= 1;
    assert!(!g.cleared());
    g.heal(1, 1);
    assert!(g.cleared());
    g.data.dungeon.stages[0].clear = "together".into();
    assert!(!g.cleared());
    g.down(1);
    assert!(g.cleared());
    for kind in ["ram", "reach"] {
        g.data.dungeon.stages[0].clear = kind.into();
        g.data.dungeon.stages[0].required = 2;
        g.add_goal(kind, 1);
        assert!(!g.cleared());
        g.add_goal(kind, 1);
        assert!(g.cleared());
    }
    g.data.dungeon.stages[0].fail = "broken".into();
    g.data.dungeon.stages[0].limit = 2;
    assert!(!g.failed());
    g.add_goal("broken", 1);
    assert!(g.failed());
    g.data.dungeon.stages[0].fail = "lives".into();
    assert!(!g.failed());
    g.add_goal("lives", 2);
    assert!(g.failed());
}
#[test]
fn local_text_is_complete() {
    for name in Data::dungeons().unwrap() {
        let d = Data::load(&name).unwrap();
        assert!(!d.dungeon.title.is_empty());
        assert!(
            d.dungeon
                .stages
                .iter()
                .all(|s| !s.hint.is_empty() && !s.title.is_empty())
        );
        for (id, m) in &d.monsters {
            assert!(
                !m.title.is_empty()
                    && m.moves
                        .iter()
                        .all(|a| !a.title.is_empty() && !a.description.is_empty()),
                "{id}"
            );
        }
    }
}
#[test]
fn escapes_and_spawn_ids() {
    let mut g = bat();
    g.units[1].id = "m1".into();
    g.spawn("bat", 10., String::new());
    assert_ne!(g.units[1].id, g.units[2].id);
    g.down(1);
    g.down(2);
    g.units[1].state = "escaped".into();
    assert!(!g.cleared());
    g.data.dungeon.stages[0].clear = "empty".into();
    assert!(g.cleared());
}
#[test]
fn stale_telegraphs_clear_on_replan() {
    let mut g = bat();
    g.data.monsters.get_mut("bat").unwrap().moves[0].effect = "quake".into();
    g.intents();
    assert!(!g.units[1].shadows.is_empty());
    g.data.monsters.get_mut("bat").unwrap().moves[0].effect = "flutter".into();
    g.intents();
    assert!(g.units[1].shadows.is_empty());
}
