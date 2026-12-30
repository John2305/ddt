use super::*;
use serde_json::json;

fn inspect(c: &Canvas, left: i32, top: i32, right: i32, bottom: i32) {
    for m in &c.marks {
        let Some(line) = m.text.as_deref() else {
            continue;
        };
        let width = c.width(line, m.h);
        assert!(
            !line.contains(['{', '}', '_', '…']),
            "{:?} {line}",
            c.language
        );
        assert!(
            m.x >= left && m.x + width <= right,
            "{line}: {}..{}",
            m.x,
            m.x + width
        );
        assert!(m.y >= top && m.y + m.h <= bottom, "{line}: {}", m.y);
    }
}

fn clear(c: &mut Canvas) {
    c.hot.clear();
    c.marks.clear();
}

#[test]
fn hand_selection_and_overflow_have_distinct_controls() {
    let game = crate::tests::duel();
    let mut h = Hud::new(game.r(), 20);
    let mut c = Canvas::new();
    let mut v = json!({
        "cards":[{"suit":"diamond","rank":10}, {"suit":"club","rank":10}],
        "play":"hand_pair", "limit":5, "paint":true,
        "paint_options":["spade","heart"], "play_after_paint":["hand_pair","hand_pair"]
    });
    for language in Language::ALL {
        c.change_language(language);
        h.hand = 1;
        h.ruler = false;
        clear(&mut c);
        shelf::draw(&mut c, &v, &h, true, 0., 480, 481);
        inspect(&c, 480, 481, 870, 575);
        assert!(matches!(c.hit(Vec2::new(545., 510.)), Some(Hit::Hand(1))));
        assert!(matches!(
            c.hit(Vec2::new(740., 500.)),
            Some(Hit::Key(KeyCode::KeyH))
        ));
        assert!(matches!(
            c.hit(Vec2::new(740., 555.)),
            Some(Hit::Key(KeyCode::KeyG))
        ));
        clear(&mut c);
        h.ruler = true;
        shelf::draw(&mut c, &v, &h, true, 0., 327, 164);
        inspect(&c, 327, 164, 717, 327);
        assert!(
            !c.hot
                .iter()
                .any(|(_, hit)| matches!(hit, Hit::Key(KeyCode::KeyG)))
        );
        clear(&mut c);
        shelf::draw(&mut c, &v, &h, false, 0., 327, 164);
        assert!(c.hot.is_empty());
    }
    h.ruler = false;
    v["cards"] = json!(vec![json!({"suit":"heart","rank":3}); 10]);
    v["discard"] = json!(5);
    v["play"] = Value::Null;
    v["play_after_discard"] = json!(vec!["hand_four"; 10]);
    v["play_after_discard"][7] = json!("hand_straight_flush");
    for index in 0..10 {
        h.hand = index;
        clear(&mut c);
        shelf::draw(&mut c, &v, &h, true, 0., 480, 481);
        inspect(&c, 480, 481, 870, 575);
        let combo = word(
            &c,
            if index == 7 {
                "hand_straight_flush"
            } else {
                "hand_four"
            },
        );
        assert!(c.marks.iter().any(|m| {
            m.text
                .as_deref()
                .is_some_and(|t| t.contains(combo.as_str()))
        }));
        assert!(matches!(
            c.hit(Vec2::new(714., 524.)),
            Some(Hit::Key(KeyCode::ArrowLeft))
        ));
        assert!(matches!(
            c.hit(Vec2::new(849., 524.)),
            Some(Hit::Key(KeyCode::ArrowRight))
        ));
        assert!(
            c.hot
                .iter()
                .any(|(_, hit)| matches!(hit, Hit::Hand(i) if *i == index))
        );
        assert!(
            !c.hot
                .iter()
                .any(|(_, hit)| matches!(hit, Hit::Key(KeyCode::KeyG)))
        );
    }
}

#[test]
fn mandatory_discard_has_readable_cards_on_each_page() {
    let game = crate::tests::duel();
    let mut c = Canvas::new();
    let mut h = Hud::new(game.r(), 0);
    let v = json!({
        "cards":vec![json!({"suit":"diamond","rank":10}); 8],
        "discard":3,
        "play_after_discard":vec!["hand_straight_flush";8],
    });
    for lang in Language::ALL {
        c.change_language(lang);
        for (index, x) in [(0, 312.), (6, 697.), (7, 514.)] {
            h.hand = index;
            clear(&mut c);
            shelf::overflow(&mut c, &v, &h);
            inspect(&c, 229, 588, 1255, 703);
            assert!(matches!(c.hit(Vec2::new(x, 650.)), Some(Hit::Hand(i)) if i == index));
            assert!(matches!(
                c.hit(Vec2::new(888., 612.)),
                Some(Hit::Key(KeyCode::KeyH))
            ));
            assert!(matches!(
                c.hit(Vec2::new(755., 646.)),
                Some(Hit::Key(KeyCode::ArrowRight))
            ));
        }
    }
}

#[test]
fn all_ranks_jokers_and_laws_fit_their_panels() {
    let game = crate::tests::duel();
    let mut c = Canvas::new();
    let mut remaining = vec![];
    for (i, suit) in SUITS.into_iter().enumerate() {
        let high = if i == 4 { 2 } else { 13 };
        for n in 1..=high {
            let json = json!({"suit":suit,"rank":n});
            assert!(Card::read(&json).is_some());
            remaining.push(json);
        }
    }
    assert_eq!(remaining.len(), 54);
    assert_eq!(Card { suit: 0, rank: 1 }.art(), "cards/spade_a");
    assert_eq!(Card { suit: 3, rank: 10 }.art(), "cards/club_10");
    assert_eq!(Card { suit: 4, rank: 1 }.art(), "cards/joker_color");
    assert!(Card::read(&json!({"suit":"joker","rank":3})).is_none());
    let deck = json!({"remaining":remaining, "crowns":6, "peek":{"suit":"diamond","rank":10}});
    for language in Language::ALL {
        c.change_language(language);
        clear(&mut c);
        table::compact(&mut c, &deck, "Tab");
        inspect(&c, 1055, 156, 1265, 245);
        clear(&mut c);
        table::full(&mut c, &deck);
        inspect(&c, 728, 164, 1265, 355);
        for active in ["wind", "gravity", "blast", "exchange", ""] {
            clear(&mut c);
            let boss = json!({
                "shared_hp":18899,"hp_max":18900,"segments":3,"saturation":0.9,
                "rule":active,"next_rule":"exchange","wild":"queen_club","next_wild":"king_diamond"
            });
            jokers::panel(&mut c, &game, &boss, true, false);
            inspect(&c, 102, 164, 312, 327);
        }
    }
}
