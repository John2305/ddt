use super::*;

fn session(duel: bool, stage: usize) -> Session {
    let mut data = Data::load("jungle").unwrap();
    data.dungeon.stages.rotate_left(stage);
    let seed = 18_446_744_073_709_551_613;
    Session::open(
        Game::new(data, duel, 2, seed),
        seed,
        "jungle",
        vec![None, None],
        false,
        format!("dungeon-{seed}"),
    )
    .unwrap()
}

#[test]
fn only_current_stage_and_its_summons_are_disclosed() {
    let kinds = |s: Session| {
        let msg = s.stage_message();
        assert!(msg.get("seed").is_none());
        msg["kinds"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(kinds(session(true, 0)).is_empty());
    assert_eq!(kinds(session(false, 0)), ["crawler", "pitcher"]);
    assert_eq!(kinds(session(false, 1)), ["captain"]);
    let mut tree = session(false, 2);
    assert_eq!(kinds(session(false, 2)), ["old_tree", "spark"]);
    // A summoned monster can itself summon, including its own parent.
    for kind in ["crawler", "old_tree"] {
        tree.game
            .data
            .monsters
            .get_mut("spark")
            .unwrap()
            .traits
            .push(Move {
                effect: "summon".into(),
                kind: kind.into(),
                ..Default::default()
            });
    }
    assert_eq!(kinds(tree), ["crawler", "old_tree", "spark"]);
}

#[test]
fn log_names_do_not_disclose_replay_labels_or_seeds() {
    let a = session(true, 0);
    let b = session(true, 0);
    assert!(!a.label.contains(&a.tape.seed.to_string()));
    assert_ne!(a.label, b.label);
    assert_eq!(a.tape.seed, b.tape.seed);
}
