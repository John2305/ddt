use super::*;

#[test]
fn seed_theme_and_curses_restore_the_expedition_and_its_public_rules() {
    for (seed, theme, seats, curses) in [
        (97, "letters", 1, vec![]),
        (31, "mixed", 3, vec!["storm".to_owned(), "blind".to_owned()]),
    ] {
        let mut data = Data::expedition(seed, theme, &curses).unwrap();
        assert_eq!(
            data.dungeon.stages.len(),
            if theme == "letters" { 9 } else { 8 }
        );
        data.r.friendly_ice = true;
        let game = Game::new(data, false, seats, seed);
        let mut s = Session::open(
            game,
            seed,
            "expedition",
            vec![None; seats],
            false,
            String::new(),
        )
        .unwrap();
        let hello = s.hello(0);
        assert_eq!(hello["mode"], "expedition");
        assert_eq!(hello["hard"], false);
        let stage = s.stage_message();
        let view = s.game.expedition_view();
        assert!(!view.is_null());
        assert_eq!(stage["expedition"], view);
        assert_eq!(stage["ground"], s.game.map().ground);
        let strata = &view["strata"];
        let thickness = if strata["deep"] == true {
            s.game.map().ground / 4.
        } else {
            0.
        };
        assert_eq!(strata["layer"], thickness);
        assert_eq!(stage["rules"], json!(s.game.r()));
        assert!(stage.get("seed").is_none() && hello.get("seed").is_none());
        let encoded = serde_json::to_value(&s.tape).unwrap();
        assert_eq!(encoded["actions"][0]["theme"], theme);
        assert_eq!(view["theme"], theme);
        if curses.is_empty() {
            assert!(encoded["actions"][0].get("curses").is_none());
        } else {
            assert_eq!(encoded["actions"][0]["curses"], view["curses"]);
        }
        assert_eq!(encoded["actions"][0]["dungeon"], "expedition");
        let tape: Tape = serde_json::from_value(encoded).unwrap();
        let restored = tape.start().unwrap();
        assert_eq!(restored.expedition_view(), view);
        assert_eq!(restored.ground.tiles, s.game.ground.tiles);
        assert!(restored.r().friendly_ice);
        let resumed =
            Session::resume(s.checkpoint(), vec![None; seats], false, String::new()).unwrap();
        assert_eq!(resumed.stage_message(), stage);
        if !s.game.automatic() && !s.game.selecting() {
            assert_eq!(s.message(1000)["progress"]["expedition"], view);
        }
        // Exercise the choice envelope independently of combat and level timing.
        s.game.options = vec!["test_choice".into()];
        let choice = s.message(1000);
        assert_eq!(choice["type"], "choose");
        assert_eq!(choice["expedition"], s.game.expedition_view());
        assert_eq!(choice["options"][0]["id"], s.game.options[0]);
        // Entering a choice and choosing again must both reset the budget,
        // even if the actor, turn and room number remain unchanged.
        for was_choosing in [false, true] {
            s.remaining = Duration::ZERO;
            s.game.elapsed = 8.;
            s.sent = Some(Instant::now());
            s.errors = 3;
            s.error = Some("bad_choice".into());
            s.after(s.game.stage, s.game.turn, was_choosing);
            assert_eq!(s.remaining_ms(), s.think);
            assert_eq!(s.game.elapsed, 0.);
            assert_eq!(s.errors, 0);
            assert!(s.error.is_none() && s.sent.is_none());
        }
    }
}

#[test]
fn incompatible_expedition_starts_are_rejected() {
    for (key, value) in [
        ("duel", json!(true)),
        ("duel_map", json!("random")),
        ("stage", json!(1)),
        ("hard", json!(true)),
        ("seats", json!(0)),
        ("seats", json!(4)),
        ("dungeon", json!("jungle")),
        ("theme", json!("unknown_theme")),
        ("curses", json!(["storm", "storm"])),
        ("curses", json!(["unknown_curse"])),
    ] {
        let mut start =
            json!({"type":"start","duel":false,"seats":2,"dungeon":"expedition","theme":"letters"});
        start[key] = value;
        let tape: Tape = serde_json::from_value(json!({"seed":5,"actions":[start]})).unwrap();
        assert!(tape.start().is_err());
    }
}

#[test]
fn flare_is_a_recorded_action() {
    let input = Input::play(Action::Flare {
        facing: Facing::Left,
        angle: 34,
        power: 61,
    });
    let encoded =
        json!({"type":"do","action":{"kind":"flare","facing":"left","angle":34,"power":61}});
    assert_eq!(json!(input), encoded);
    let saved: Input = serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(json!(saved), encoded);
}

#[test]
fn darkness_hides_species_targets_and_queued_attack_sources() {
    let mut game = Game::new(Data::expedition(53, "letters", &[]).unwrap(), false, 1, 53);
    while game.selecting() {
        game.choose(0).unwrap();
    }
    // Isolate the visibility boundary from combat. Move a single test unit in
    // and out of the party's light, keeping its ID and species unchanged.
    game.stage = 2;
    game.data.expedition.as_mut().unwrap().position = 2;
    assert!(game.dark());
    game.units.truncate(2);
    let mut spec = game.data.monsters[&game.units[1].kind].clone();
    let foe = &mut game.units[1];
    foe.id = "concealed_unit".into();
    foe.kind = "concealed_species".into();
    foe.statuses.clear();
    foe.boss = false;
    foe.x = 1000.;
    game.data.monsters.insert(foe.kind.clone(), spec.clone());
    let mut caster = foe.clone();
    caster.kind = "caster".into();
    caster.id = "visible_unit".into();
    caster.x = game.units[0].x;
    caster.y = game.units[0].y;
    spec.moves.push(Move {
        kind: "concealed_species".into(),
        effect: "summon".into(),
        ..Default::default()
    });
    game.data.monsters.insert(caster.kind.clone(), spec);
    game.units.push(caster);
    game.data.dungeon.stages[game.stage].waves.push(Wave {
        kind: "concealed_species".into(),
        x: vec![1.],
        start: 3,
        every: 1,
        repeats: [1; 3],
    });
    assert!(!game.exposed(1) && game.exposed(2));
    let mut s = Session::open(game, 53, "expedition", vec![None], false, String::new()).unwrap();
    let stage = s.stage_message();
    assert!(stage["kinds"]["caster"].is_object());
    assert!(!stage.to_string().contains("concealed_"));
    let attack = json!({"kind":"attack","target":"concealed_unit"});
    assert!(s.signal(0, attack.clone()).is_err());
    let action = Input::Do {
        action: Action::Turn,
        signal: Some(attack.clone()),
        note: None,
    };
    assert_eq!(s.submit(action).unwrap_err(), "signal");
    assert_eq!(s.tape.actions.len(), 1);
    s.game.units[1].x = s.game.units[0].x;
    s.game.units[1].y = s.game.units[0].y;
    s.signal(0, attack).unwrap();
    let turn = s.message(1000);
    assert!(turn["visible_kinds"]["concealed_species"].is_object());
    assert_eq!(turn["signals"][0]["target"], "concealed_unit");
    s.seats[0].pending.extend([
        json!({"kind":"reveal","target":"concealed_unit","spec":{"kind":"concealed_species"}}),
        json!({"kind":"down","source":"concealed_unit","target":"p0","cause":"concealed_skill","at":[2,3],"hp":0}),
    ]);
    s.game.units[1].x = 1000.;
    let turn = s.message(1000);
    assert!(!turn.to_string().contains("concealed_"));
    assert_eq!(turn["events"][0]["kind"], "down");
    assert!(turn["events"][0]["source"].is_null());
    assert_eq!(turn["signals"], json!([]));
}
