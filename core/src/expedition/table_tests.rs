//! Walk the actual draft, forks and reward prompts. Only combat is shortened:
//! remove the ordinary enemies and fire directly at the shared boss bar.
use super::*;
use std::collections::BTreeSet;

const SUITS: [&str; 4] = ["spade", "heart", "diamond", "club"];
type Cards = BTreeSet<(String, usize)>;

fn run(g: &Game) -> &Expedition {
    g.data.expedition.as_deref().unwrap()
}

fn cards(list: &Value) -> Cards {
    let mut result = Cards::new();
    for card in list.as_array().unwrap() {
        let suit = card["suit"].as_str().unwrap().to_owned();
        let rank = card["rank"].as_u64().unwrap() as usize;
        assert!(result.insert((suit, rank)), "repeated card {card}");
    }
    result
}

fn route_choice(g: &Game, extra: [bool; 2]) -> usize {
    let e = run(g);
    let floor = e.position + 1;
    let row = &e.route[floor];
    let view = e.deck_view();
    let open = view["open"].as_array().unwrap();
    assert_eq!(open.len(), g.options.len());
    assert!(
        g.options
            .iter()
            .all(|id| open.iter().any(|v| v.as_str() == Some(id.as_str())))
    );
    let offered = |kind: &str, suit: &str| {
        row.iter().find(|n| {
            n.kind == kind && (suit.is_empty() || n.modifier == suit) && g.options.contains(&n.id)
        })
    };
    let (kind, suit) = match floor {
        1 | 5 => ("battle", "spade"),
        2 => {
            // From a stocked spade lane there is only one sideways exit.
            assert!(offered("battle", "heart").is_some());
            assert!(offered("battle", "diamond").is_none());
            assert!(offered("battle", "club").is_none());
            ("battle", "spade")
        }
        3 => ("elite", "diamond"),
        4 if extra == [true, false] => ("event", ""),
        4 => ("rest", ""),
        6 if g.seats == 3 => {
            // Four, four, then the final spade. A depleted lane must allow
            // a crossing even to the opposite edge of the table.
            assert!(!g.has_soldier(0));
            assert!(offered("battle", "spade").is_none());
            ("battle", "club")
        }
        6 => ("battle", "heart"),
        7 if extra == [true, false] => ("rest", ""),
        7 => ("event", ""),
        8..=11 => {
            let mask = e.deck.crowns;
            for (i, name) in SUITS.iter().enumerate() {
                assert_eq!(offered("court", name).is_some(), mask & (1 << i) == 0);
            }
            assert_eq!(offered("rest", "").is_some(), floor >= 10);
            if floor >= 10 && !extra[floor - 10] {
                ("rest", "")
            } else {
                // Cover nonconsecutive suit bits as well as the straight route.
                let order = if extra[0] {
                    ["club", "heart", "spade", "diamond"]
                } else {
                    SUITS
                };
                ("court", order[mask.count_ones() as usize])
            }
        }
        12 => {
            assert!(e.deck.crowns.count_ones() >= 2);
            ("boss", "")
        }
        _ => panic!("unexpected fork {floor}"),
    };
    let node = offered(kind, suit)
        .unwrap_or_else(|| panic!("missing {kind} {suit} at {floor}: {:?}", g.options));
    g.options.iter().position(|id| id == &node.id).unwrap()
}

fn choose(g: &mut Game, extra: [bool; 2]) {
    let e = run(g);
    let position = e.position;
    let choice = e.choice.clone();
    // Excess cards from the clearing blow must not trap the party in a
    // reward or route prompt where hand commands cannot be used.
    assert!(!g.must_discard());
    let index = match choice.as_str() {
        "route" => route_choice(g, extra),
        // Keep the physical deck fully accounted for by monster spawns.
        "relic" => g
            .options
            .iter()
            .position(|id| id != "suits_sleeve")
            .unwrap(),
        "card" => g.options.iter().position(|id| id != "redraw").unwrap(),
        "rest" if position <= 7 => g.options.iter().position(|id| id == "upgrade").unwrap(),
        "rest" => g.options.iter().position(|id| id == "recover").unwrap(),
        _ => 0,
    };
    let id = g.options[index].clone();
    g.choose(index)
        .unwrap_or_else(|err| panic!("floor {position}, {choice} {id}: {err}"));
    if choice == "route" {
        assert_eq!(run(g).position, position + 1);
        assert_eq!(run(g).history.last(), Some(&id));
    }
}

fn trim_hand(g: &mut Game) -> usize {
    let before = g.hand_view();
    let excess = before["discard"].as_u64().unwrap() as usize;
    let turn = (g.turn, g.current, g.step, g.actor().stamina);
    if excess > 0 {
        assert!(g.must_discard());
        assert!(g.act(&Action::Skip).is_err());
        assert_eq!(g.hand_view(), before);
    }
    for n in (1..=excess).rev() {
        let index = 5 + n - 1;
        g.act(&Action::Hand {
            command: "discard".into(),
            index,
        })
        .unwrap();
        assert_eq!(g.hand_view()["discard"], n - 1);
    }
    assert!(!g.must_discard());
    assert!(g.hand_view()["cards"].as_array().unwrap().len() <= 5);
    // Keeping the first five spades must leave a playable hand across rooms.
    if run(g).position == 3 && g.seats >= 2 {
        assert!(matches!(
            g.hand_view()["play"].as_str(),
            Some("hand_flush_spade" | "hand_straight_flush")
        ));
        g.act(&Action::Hand {
            command: "play".into(),
            index: 0,
        })
        .unwrap();
        assert_eq!(g.hand_view()["cards"], json!([]));
        assert_eq!(g.hand_view()["flush"], json!(["spade"]));
    }
    assert_eq!((g.turn, g.current, g.step, g.actor().stamina), turn);
    excess
}

fn clear_cards(g: &mut Game, remaining: &mut Cards) {
    let node = run(g).node();
    let mut hand = cards(&g.hand_view()["cards"]);
    let mut ranks = BTreeSet::new();
    for u in &g.units[g.seats..] {
        let rank = u.status("rank") as usize;
        if rank == 0 {
            continue;
        }
        let suit = SUITS[u.status("suit") as usize - 1];
        assert_eq!(suit, node.modifier);
        let card = (suit.to_owned(), rank);
        assert!(remaining.remove(&card), "redealt {card:?} at {}", node.id);
        assert!(hand.insert(card));
        assert!(ranks.insert(rank));
    }
    match node.kind.as_str() {
        "battle" => assert!(!ranks.is_empty() && ranks.iter().all(|n| (2..=10).contains(n))),
        "elite" => assert!(ranks.contains(&1)),
        "court" => assert_eq!(ranks, BTreeSet::from([11, 12, 13])),
        _ => panic!("not a battle: {}", node.id),
    }
    assert_eq!(cards(&run(g).deck_view()["remaining"]), *remaining);
    // Club deaths append three leaves. They too must be defeated for 'all',
    // but none of those extra bodies should turn into another playing card.
    g.start_action();
    for _ in 0..64 {
        if g.cleared() {
            break;
        }
        let i = (g.seats..g.units.len())
            .find(|&i| g.units[i].alive() && g.units[i].role == "monster")
            .expect("no enemy left in an uncleared room");
        g.down(i);
    }
    assert!(g.cleared());
    assert_eq!(cards(&g.hand_view()["cards"]), hand);
    let old = run(g).deck.crowns;
    let next = if run(g).node().kind == "court" {
        let suit = SUITS
            .iter()
            .position(|&s| s == run(g).node().modifier)
            .unwrap();
        old | (1 << suit)
    } else {
        old
    };
    g.expedition_clear();
    assert_eq!(run(g).deck.crowns, next);
    assert!(g.result.is_none() && g.selecting());
}

fn finale(g: &mut Game, remaining: &mut Cards) {
    assert_eq!(g.map().name, "last_laugh");
    assert_eq!(g.map().clear, "boss");
    for (rank, kind) in [(1, "joker_color"), (2, "joker_plain")] {
        assert!(remaining.remove(&("joker".into(), rank)));
        assert_eq!(
            g.units.iter().filter(|u| u.boss && u.kind == kind).count(),
            1
        );
    }
    assert_eq!(cards(&run(g).deck_view()["remaining"]), *remaining);
    let view = g.joker_view();
    assert_eq!(view["next_wild"] == "", run(g).deck.crowns == 15);
    if run(g).deck.crowns != 15 {
        let form = view["next_wild"].as_str().unwrap();
        let (_, suit) = form.split_once('_').unwrap();
        let index = SUITS.iter().position(|&s| s == suit).unwrap();
        assert_eq!(run(g).deck.crowns & (1 << index), 0);
    }
    for _ in 0..3 {
        let view = g.joker_view();
        let id = view["colored"].as_str().unwrap();
        let i = g.units.iter().position(|u| u.id == id).unwrap();
        g.start_action();
        g.pellet(i, 1e6, g.units[i].feet());
        assert!(!g.cleared());
    }
    let view = g.joker_view();
    let nose: Point = serde_json::from_value(view["nose"].clone()).unwrap();
    let id = view["colored"].as_str().unwrap();
    let i = g.units.iter().position(|u| u.id == id).unwrap();
    g.start_action();
    g.pellet(i, 1e6, nose);
    assert!(g.cleared());
    g.act(&Action::Skip).unwrap();
    assert_eq!(g.result, Some(0));
    assert!(!g.selecting());
}

fn tour(seed: u64, seats: usize, extra: [bool; 2]) {
    let mut g = Game::new(
        Data::expedition(seed, "suits", &[]).unwrap(),
        false,
        seats,
        seed,
    );
    assert_eq!(run(&g).node().kind, "deal");
    assert_eq!(run(&g).choice, "card");
    assert_eq!(g.units.len(), seats);
    let mut remaining: Cards = SUITS
        .into_iter()
        .flat_map(|suit| (1..=13).map(move |rank| (suit.to_owned(), rank)))
        .chain([("joker".into(), 1), ("joker".into(), 2)])
        .collect();
    assert_eq!(cards(&run(&g).deck_view()["remaining"]), remaining);
    let mut rooms = BTreeSet::new();
    let mut discarded = 0;
    for _ in 0..128 {
        if g.result.is_some() {
            break;
        }
        if g.selecting() {
            choose(&mut g, extra);
            continue;
        }
        let floor = run(&g).position;
        assert!(rooms.insert(floor), "repeated battle on floor {floor}");
        discarded += trim_hand(&mut g);
        if floor == 12 {
            finale(&mut g, &mut remaining);
        } else {
            clear_cards(&mut g, &mut remaining);
        }
    }
    let courts = 2 + extra.into_iter().filter(|&yes| yes).count();
    assert_eq!(g.result, Some(0), "stuck at {:?}", run(&g).history);
    assert_eq!(run(&g).history.len(), 13);
    assert_eq!(run(&g).deck.crowns.count_ones() as usize, courts);
    assert_eq!(rooms.len(), 6 + courts);
    assert!(discarded > 0);
}

#[test]
fn depleted_lane_crosses_the_table_and_two_rests_still_reach_the_jokers() {
    tour(19, 3, [false, false]);
}

#[test]
fn the_four_courts_can_all_be_cleared_in_one_run() {
    tour(43, 1, [true, true]);
}

#[test]
fn a_rest_between_courts_does_not_reopen_a_defeated_palace() {
    tour(97, 2, [false, true]);
}

#[test]
fn the_party_can_rest_after_the_third_palace_instead_of_entering_the_fourth() {
    tour(122, 3, [true, false]);
}
