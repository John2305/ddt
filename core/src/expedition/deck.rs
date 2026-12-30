//! The shuffle is independent of combat, draft order and player count.
//! Only ranks from the matching part of the deck may be drawn.
use super::*;

pub(super) const SUITS: [&str; 4] = ["spade", "heart", "diamond", "club"];
const JOKER: usize = 4;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Card(usize, usize);
impl Card {
    fn view(self) -> Value {
        json!({"suit":SUITS.get(self.0).copied().unwrap_or("joker"),"rank":self.1})
    }
    fn spawn(self, x: f64) -> Spawn {
        let name = SUITS[self.0];
        let face = match self.1 {
            11 => "jack",
            12 => "queen",
            13 => "king",
            _ => "suit",
        };
        Spawn {
            kind: format!("{face}_{name}"),
            x,
            id: format!("{name}_{}", self.1),
        }
    }
    fn number(self) -> bool {
        self.0 < JOKER && (2..=10).contains(&self.1)
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Deck {
    pub(super) crowns: u8,
    cards: Vec<Card>,
}

impl Deck {
    pub(super) fn new(seed: u64) -> Self {
        let mut cards: Vec<_> = (0..4)
            .flat_map(|s| (1..=13).map(move |r| Card(s, r)))
            .collect();
        cards.extend([Card(JOKER, 1), Card(JOKER, 2)]);
        let mut state = seed ^ 0x175ac03ea5912fad;
        for i in (1..cards.len()).rev() {
            state = state.wrapping_add(0x9e3779b97f4a7c15);
            cards.swap(i, (mix(state) % (i + 1) as u64) as usize);
        }
        Self { cards, crowns: 0 }
    }
    fn take(&mut self, card: Card) -> Result<Card, String> {
        let n = self
            .cards
            .iter()
            .position(|&c| c == card)
            .ok_or("card already dealt")?;
        Ok(self.cards.remove(n))
    }
    fn number(&self, suit: usize) -> Option<Card> {
        self.cards
            .iter()
            .copied()
            .find(|c| c.0 == suit && c.number())
    }
    fn permits(&self, n: &Node) -> bool {
        let Some(s) = suit(n) else {
            return true;
        };
        match n.kind.as_str() {
            "battle" => self.number(s).is_some(),
            "elite" => self.cards.contains(&Card(s, 1)),
            "court" => self.crowns & (1 << s) == 0 && self.cards.contains(&Card(s, 13)),
            _ => true,
        }
    }
}

fn suit(n: &Node) -> Option<usize> {
    SUITS.iter().position(|v| v == &n.modifier)
}

pub(super) fn route(house: &house::House) -> Vec<Vec<Node>> {
    let mut rows = vec![];
    for (i, k) in [
        "deal", "battle", "battle", "elite", "rest", "battle", "battle", "event", "court", "court",
        "court", "court", "boss",
    ]
    .into_iter()
    .enumerate()
    {
        let mut row = vec![];
        let mut push = |kind: &str, name: &str, stage: bool| {
            let id = format!("{kind}_{i}_{name}");
            row.push(Node {
                id: id.clone(),
                kind: kind.into(),
                dungeon: "suits".into(),
                rule: "cardhouse".into(),
                modifier: name.into(),
                name: id.clone(),
                map: stage.then(|| house.stage(i, &id)),
            });
        };
        match k {
            "deal" => push(k, "table", false),
            "battle" | "elite" | "court" => {
                for s in SUITS {
                    push(k, s, true);
                }
                if i == 10 || i == 11 {
                    push("rest", "table", false);
                }
            }
            "boss" => push(k, "jokers", true),
            _ => {
                push(k, "table", false);
                push(if k == "rest" { "event" } else { "rest" }, "break", false);
            }
        }
        rows.push(row);
    }
    rows
}

impl Expedition {
    pub(super) fn path_open(&self, node: &Node) -> bool {
        if self.theme != "suits" {
            return true;
        }
        if !self.deck.permits(node) {
            return false;
        }
        // A pair of linked floors in each half. A lane with no remaining
        // soldiers opens an emergency crossing to every other suit.
        if self.position + 1 >= self.route.len() {
            return false;
        }
        let row = &self.route[self.position + 1];
        if !row.iter().any(|v| v.id == node.id) {
            return true;
        }
        if matches!(self.position, 1 | 5)
            && let Some(last) = suit(self.node())
            && self.deck.number(last).is_some()
            && let Some(next) = suit(node)
        {
            return next.abs_diff(last) <= 1;
        }
        true
    }
    pub(super) fn complete_court(&mut self) {
        if self.theme == "suits"
            && self.node().kind == "court"
            && let Some(s) = suit(self.node())
        {
            self.deck.crowns |= 1 << s;
        }
    }
    pub(super) fn deck_view(&self) -> Value {
        let mut sorted = self.deck.cards.clone();
        sorted.sort_unstable();
        let choices = self
            .route
            .get(self.position + 1)
            .into_iter()
            .flatten()
            .filter(|n| self.path_open(n))
            .collect::<Vec<_>>();
        let peek = self.value("peek") > 0;
        let first = choices
            .iter()
            .filter_map(|n| suit(n).and_then(|s| self.deck.number(s)))
            .next();
        let by_suit = if peek {
            SUITS
                .iter()
                .enumerate()
                .filter_map(|(s, name)| self.deck.number(s).map(|c| (name.to_string(), c.view())))
                .collect::<BTreeMap<_, _>>()
        } else {
            BTreeMap::new()
        };
        json!({"remaining":sorted.into_iter().map(Card::view).collect::<Vec<_>>(),
            "crowns":self.deck.crowns,"peek":if peek{first.or_else(||self.deck.cards.iter().copied().find(|c|c.number())).map(Card::view)}else{None},
            "peek_by_suit":by_suit,"open":choices.iter().map(|n|&n.id).collect::<Vec<_>>()})
    }
    pub(super) fn card_stage(&mut self, mut stage: Stage, seats: usize) -> Result<Stage, String> {
        let node = self.node().clone();
        let twins = self.cursed("twins");
        let h = &self.house;
        let d = &mut self.deck;
        let mut line = vec![];
        match node.kind.as_str() {
            "boss" => {
                if d.crowns.count_ones() < 2 {
                    return Err("reach two courts first".into());
                }
                for (i, k) in ["joker_color", "joker_plain"].into_iter().enumerate() {
                    d.take(Card(JOKER, i + 1))?;
                    line.push(Spawn {
                        kind: k.into(),
                        id: if i == 0 { "boss" } else { "partner" }.into(),
                        x: h.jokers[i],
                    });
                }
                stage.clear = "boss".into();
                stage.name = "last_laugh".into();
            }
            "court" => {
                let s = suit(&node).ok_or("unknown court")?;
                for (i, x) in h.court.iter().enumerate() {
                    let at = if stage.params.get("mirror") == Some(&1.) {
                        stage.size[0] - *x
                    } else {
                        *x
                    };
                    line.push(d.take(Card(s, i + 11))?.spawn(at));
                }
            }
            "battle" | "elite" => {
                let s = suit(&node).ok_or("unknown suit")?;
                let limit = if node.kind == "elite" {
                    line.push(d.take(Card(s, 1))?.spawn(h.soldiers[0]));
                    h.elite[seats - 1] + usize::from(twins)
                } else {
                    h.counts[seats - 1]
                };
                while line.len() < limit {
                    let Some(card) = d.number(s) else {
                        break;
                    };
                    line.push(d.take(card)?.spawn(h.soldiers[line.len()]));
                }
            }
            _ => return Err("not a card battle".into()),
        }
        if line.is_empty() {
            return Err("no cards left in lane".into());
        }
        stage.spawns = line;
        Ok(stage)
    }
}

impl Game {
    pub(crate) fn has_soldier(&self, suit: usize) -> bool {
        self.data
            .expedition
            .as_ref()
            .is_some_and(|e| e.theme == "suits" && e.deck.number(suit).is_some())
    }
    pub(crate) fn deal_soldier(&mut self, suit: usize, x: f64) -> Option<usize> {
        let d = &mut self.data.expedition.as_mut()?.deck;
        let c = d.number(suit)?;
        let spawn = d.take(c).ok()?.spawn(x);
        let i = self.units.len();
        self.spawn(&spawn.kind, x, spawn.id);
        Some(i)
    }
    pub(crate) fn sleeve_card(&mut self) -> Option<(usize, usize)> {
        let d = &mut self.data.expedition.as_mut()?.deck;
        let i = d.cards.iter().position(|c| c.number())?;
        let c = d.cards.remove(i);
        Some((c.0, c.1))
    }
    pub(crate) fn assign_card(&mut self, i: usize) {
        if let Some((name, r)) = self.units[i].id.split_once('_')
            && let Ok(rank) = r.parse()
            && let Some(s) = SUITS.iter().position(|v| *v == name)
        {
            self.court_spawn(i, s, rank);
        }
    }
    pub(crate) fn capture_card(&mut self, i: usize) {
        let u = &self.units[i];
        let (s, r) = (u.status("suit"), u.status("rank"));
        if s > 0 && r > 0 {
            self.collect_card((s - 1) as usize, r as usize);
        }
        if s > 0 {
            self.court_death(i);
        }
    }
}

impl Deck {
    pub(super) fn from_public(v: &Value) -> Result<Self, String> {
        let crowns = v["crowns"]
            .as_u64()
            .filter(|&mask| mask < 1_u64 << SUITS.len())
            .ok_or("invalid public crowns")? as u8;
        let mut cards: Vec<_> = super::simulation::public_cards(&v["remaining"], true)?
            .into_iter()
            .map(|(s, r)| Card(s, r))
            .collect();
        // Even an out-of-order message cannot supply the private draw order.
        cards.sort_unstable();
        if cards.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err("duplicate public deck card".into());
        }
        Ok(Self { crowns, cards })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_sleeve_draws_from_the_same_deck_and_the_window_never_reveals_order() {
        let mut g = Game::new(Data::expedition(71, "suits", &[]).unwrap(), false, 2, 71);
        assert_eq!(
            g.expedition_view()["deck"]["remaining"]
                .as_array()
                .unwrap()
                .len(),
            54
        );
        assert!(g.expedition_view()["deck"]["peek"].is_null());
        let e = g.data.expedition.as_mut().unwrap();
        let next = e
            .deck
            .cards
            .iter()
            .copied()
            .find(|c| c.number())
            .unwrap()
            .view();
        e.add("sleeve", 1);
        e.add("peek", 1);
        let mut sorted = e.deck.cards.clone();
        sorted.sort_unstable();
        assert_eq!(
            e.deck_view()["remaining"],
            json!(sorted.iter().map(|c| c.view()).collect::<Vec<_>>())
        );
        g.start_hand();
        assert_eq!(g.hand_view()["cards"][0], next);
        let v = g.expedition_view();
        let left = v["deck"]["remaining"].as_array().unwrap();
        assert_eq!(left.len(), 53);
        assert!(!left.contains(&next));
        assert!(left.contains(&v["deck"]["peek"]));
        for name in SUITS {
            let card = &v["deck"]["peek_by_suit"][name];
            assert_eq!(card["suit"], name);
            assert!(left.contains(card));
        }
    }

    #[test]
    fn all_nine_soldiers_then_the_queen_has_no_one_to_deal() {
        let mut d = Deck::new(100);
        for suit in 0..4 {
            for _ in 0..9 {
                let c = d.number(suit).unwrap();
                assert_eq!(d.take(c).unwrap(), c);
                assert!(d.take(c).is_err());
            }
            assert!(d.number(suit).is_none());
            assert!(d.cards.contains(&Card(suit, 1)));
        }
        assert_eq!(d.cards.len(), 18);
    }
}
