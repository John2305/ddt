//! The aiming client sees a set of remaining cards and an ordered hand.
//! No shuffle, future draw, route or reward state is needed for one shot.
use super::*;

pub(super) fn public_suit(value: &Value) -> Result<usize, String> {
    deck::SUITS
        .iter()
        .position(|&name| value.as_str() == Some(name))
        .ok_or_else(|| "invalid public suit".into())
}

pub(super) fn public_cards(v: &Value, include_jokers: bool) -> Result<Vec<(usize, usize)>, String> {
    let limit = if include_jokers { 54 } else { 52 };
    let cards = v
        .as_array()
        .filter(|cards| cards.len() <= limit)
        .ok_or("invalid public card list")?;
    cards
        .iter()
        .map(|card| {
            let joker = include_jokers && card["suit"] == "joker";
            let suit = if joker {
                deck::SUITS.len()
            } else {
                public_suit(&card["suit"])?
            };
            let max = if joker { 2 } else { 13 };
            let rank = card["rank"]
                .as_u64()
                .filter(|n| (1..=max).contains(n))
                .ok_or("invalid public card rank")?;
            Ok((suit, rank as usize))
        })
        .collect()
}

impl Expedition {
    pub(super) fn restore_table(&mut self, v: &Value) -> Result<(), String> {
        if self.theme != "suits" {
            return Ok(());
        }
        // Build independent values first. A malformed final field cannot
        // partially replace a previously usable simulation.
        let deck = deck::Deck::from_public(&v["deck"])?;
        let hand = self.hand.public_copy(&v["hand"])?;
        let jokers = self.jokers.public_copy(&v["jokers"])?;
        self.deck = deck;
        self.hand = hand;
        self.jokers = jokers;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn court() -> Game {
        let mut g = Game::new(Data::expedition(86, "suits", &[]).unwrap(), false, 3, 86);
        g.current = 0;
        g.options.clear();
        let e = g.data.expedition.as_mut().unwrap();
        e.position = e
            .route
            .iter()
            .position(|row| row[0].kind == "court")
            .unwrap();
        e.lane = 0;
        e.choice.clear();
        g.data.dungeon.stages[g.stage] = e.node().map.clone().unwrap();
        g.start_hand();
        g
    }

    fn aiming_copy(g: &Game, view: &Value) -> Game {
        let mut sim = g.clone();
        sim.data.expedition = None;
        sim.public_expedition(view).unwrap();
        sim
    }

    #[test]
    fn partial_card_kinds_keep_the_host_values_and_fill_only_card_definitions() {
        let seed = 841200000;
        let data = Data::expedition(seed, "suits", &[]).unwrap();
        for suit in ["heart", "spade", "diamond", "club"] {
            let mut g = Game::new(data.clone(), false, 3, seed);
            g.options.clear();
            let e = g.data.expedition.as_mut().unwrap();
            e.position = 5;
            e.lane = e.route[5].iter().position(|n| n.modifier == suit).unwrap();
            e.choice.clear();
            e.draft.opening = false;
            g.stage = 2;
            g.enter_battle().unwrap();
            assert_eq!(g.map().name, format!("battle_5_{suit}"));
            let view = g.expedition_view();
            let kind = format!("suit_{suit}");
            assert!(g.units.iter().any(|u| u.kind == kind));
            // A stage only advertises its own visible monsters.
            g.data.monsters.retain(|id, _| id == &kind);
            g.data.monsters.get_mut(&kind).unwrap().hp = 123;
            g.data.expedition = None;
            for _ in 0..2 {
                g.public_expedition(&view).unwrap();
                assert_eq!(g.data.monsters[&kind].hp, 123);
                for id in [
                    "suit_spade",
                    "queen_diamond",
                    "club_leaf",
                    "joker_plain",
                    "joker_color",
                ] {
                    assert!(g.data.monsters.contains_key(id), "{id}");
                }
                assert!(!g.data.monsters.contains_key("crawler"));
            }
        }
    }

    #[test]
    fn the_visible_set_has_a_canonical_order_independent_of_message_order() {
        let g = court();
        let mut v = g.expedition_view();
        v.as_object_mut().unwrap().remove("route");
        v["deck"] = json!({
            "remaining":[{"suit":"joker","rank":2},{"suit":"spade","rank":9},
                {"suit":"club","rank":3},{"suit":"spade","rank":2}],
            "crowns":10,
            "peek":{"suit":"club","rank":3}
        });
        let mut a = aiming_copy(&g, &v);
        v["deck"]["remaining"].as_array_mut().unwrap().reverse();
        v["deck"]["peek"] = Value::Null;
        let mut b = aiming_copy(&g, &v);
        let order = a.data.expedition.as_ref().unwrap().deck_view();
        assert_eq!(order["crowns"], 10);
        assert_eq!(
            order["remaining"],
            json!([
                {"suit":"spade","rank":2},{"suit":"spade","rank":9},
                {"suit":"club","rank":3},{"suit":"joker","rank":2}
            ])
        );
        for sim in [&mut a, &mut b] {
            assert_eq!(sim.sleeve_card(), Some((0, 2)));
            assert_eq!(sim.sleeve_card(), Some((0, 9)));
            assert_eq!(sim.sleeve_card(), Some((3, 3)));
            assert!(sim.sleeve_card().is_none());
        }
    }

    #[test]
    fn a_straight_flush_is_spent_once_and_previous_flushes_stay_active() {
        let mut host = court();
        for (suit, ranks) in [
            (0, [2, 4, 6, 8, 10]),
            (2, [2, 4, 6, 8, 10]),
            (3, [2, 3, 4, 5, 6]),
        ] {
            for r in ranks {
                host.collect_card(suit, r);
            }
            host.hand_command("play", 0).unwrap();
        }
        let v = host.expedition_view();
        assert_eq!(v["hand"]["pending"], "hand_straight_flush");
        let mut sim = aiming_copy(&host, &v);
        assert_eq!(host.hand_view(), sim.hand_view());
        for first in [true, false] {
            let a = host.artillery(45, false);
            let b = sim.artillery(45, false);
            assert_eq!(
                (a.volley, a.pair, a.ricochets, a.drill, a.power, a.rising),
                (b.volley, b.pair, b.ricochets, b.drill, b.power, b.rising)
            );
            assert_eq!(b.rising > 0., first);
            assert!(b.drill > 0. && b.ricochets > 0);
        }
    }

    #[test]
    fn duplicate_painted_cards_and_overflow_keep_their_discard_slots() {
        let mut g = court();
        for (s, r) in [(1, 4), (2, 8), (1, 4), (3, 12), (0, 13), (0, 5)] {
            g.collect_card(s, r);
        }
        let mut v = g.expedition_view();
        v["hand"]["sleeve"] = json!(true);
        let sim = aiming_copy(&g, &v);
        assert_eq!(sim.hand_view(), v["hand"]);
        assert_eq!(sim.hand_view()["discard"], 1);
        assert!(sim.must_discard());
    }

    #[test]
    fn joker_geometry_is_local_to_one_simulation_and_live_physics_are_unchanged() {
        let mut g = court();
        let e = g.data.expedition.as_mut().unwrap();
        e.position = e.route.len() - 1;
        e.deck.crowns = 10;
        e.draft.opening = false;
        g.stage = g.data.dungeon.stages.len() - 2;
        g.enter_battle().unwrap();
        assert!(g.joker_view().is_object());
        let mut v = g.expedition_view();
        assert_eq!(v["jokers"], g.joker_view());
        for visible in ["joker_plain", "joker_color"] {
            let mut partial = g.clone();
            partial.data.monsters.retain(|id, _| id == visible);
            let sim = aiming_copy(&partial, &v);
            assert!(sim.data.monsters.contains_key("joker_color"));
            assert!(sim.data.monsters.contains_key("joker_plain"));
            assert_eq!(sim.joker_view(), v["jokers"]);
        }
        let original = v["jokers"]["nose_radius"].clone();
        v["jokers"]["nose_radius"] = json!(0.7);
        let sim = aiming_copy(&g, &v);
        assert_eq!(sim.joker_view(), v["jokers"]);
        assert_eq!(g.joker_view()["nose_radius"], original);
        assert_eq!(json!(sim.r()), json!(g.r()));
        assert_eq!(json!(sim.units), json!(g.units));
    }

    #[test]
    fn invalid_table_cannot_replace_even_the_valid_parts_of_an_earlier_view() {
        let mut g = court();
        let good = g.expedition_view();
        for (section, field, value) in [
            ("deck", "crowns", json!(16)),
            ("deck", "remaining", json!([{"suit":"joker","rank":3}])),
            (
                "deck",
                "remaining",
                json!([{"suit":"club","rank":1},{"suit":"club","rank":1}]),
            ),
            ("hand", "cards", json!([{"suit":"spade","rank":0}])),
            ("hand", "cards", json!([{"suit":"joker","rank":1}])),
            ("hand", "flush", json!(["heart", "heart"])),
            ("hand", "pending", json!("hand_straight_flush")),
            ("hand", "pending", json!("unknown")),
            ("jokers", "nose_radius", json!(-0.5)),
        ] {
            let mut bad = good.clone();
            bad["deck"]["crowns"] = json!(5);
            bad["hand"]["paint"] = json!(true);
            bad[section][field] = value;
            let e = g.data.expedition.as_mut().unwrap();
            assert!(e.restore_table(&bad).is_err(), "{section}.{field}");
            assert_eq!(g.expedition_view(), good);
        }
    }
}
