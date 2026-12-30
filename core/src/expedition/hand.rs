//! A single team hand follows the expedition. Only the table bonuses and
//! relic charges refresh at the start of a battle.
use super::*;

const SUITS: [&str; 4] = ["spade", "heart", "diamond", "club"];
const LIMIT: usize = 5;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Balance {
    spade_drill: f64,
    heart_heal: i32,
    diamond_bounces: i32,
    club_angle: i32,
    club_power: i32,
    club_damage: i32,
    rise: f64,
    four_rounds: usize,
    four_forks: usize,
    straight_flush_forks: usize,
    prize_power: f64,
}

#[derive(Clone, Copy, Debug)]
struct Card {
    suit: usize,
    rank: usize,
}

impl Card {
    fn view(self) -> Value {
        json!({"suit":SUITS[self.suit],"rank":self.rank})
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Pattern {
    Pair,
    TwoPair,
    Three,
    Straight,
    Flush(usize),
    Full,
    Four,
    StraightFlush(usize),
}

impl Pattern {
    fn id(self) -> &'static str {
        match self {
            Self::Pair => "hand_pair",
            Self::TwoPair => "hand_two_pair",
            Self::Three => "hand_three",
            Self::Straight => "hand_straight",
            Self::Flush(s) => [
                "hand_flush_spade",
                "hand_flush_heart",
                "hand_flush_diamond",
                "hand_flush_club",
            ][s],
            Self::Full => "hand_full",
            Self::Four => "hand_four",
            Self::StraightFlush(_) => "hand_straight_flush",
        }
    }
}

// Aces can start A2345 or end TJQKA, never wrap around inside a straight.
fn straight(mask: u16, wild: usize) -> bool {
    let mask = mask | ((mask & 2) << 13);
    (1..=10).any(|lo| ((mask >> lo) & 31).count_ones() as usize + wild >= LIMIT)
}

// Find the best subset of up to five cards. This also previews the best
// reachable hand when a volley added several cards at once. Count each rank
// once in a run, even if the pen made two cards identical.
fn classify(cards: &[Card], blank: bool) -> Option<Pattern> {
    use Pattern::*;
    if cards.is_empty() {
        return None;
    }
    let wild = usize::from(blank);
    let mut ranks = [0usize; 14];
    let mut suits = [0usize; 4];
    let mut masks = [0u16; 4];
    for c in cards {
        ranks[c.rank] += 1;
        suits[c.suit] += 1;
        masks[c.suit] |= 1 << c.rank;
    }
    let mut first = 0;
    let mut second = 0;
    for n in ranks {
        if n > first {
            (first, second) = (n, first);
        } else {
            second = second.max(n);
        }
    }
    if let Some(s) = masks.iter().position(|&m| straight(m, wild)) {
        Some(StraightFlush(s))
    } else if first + wild >= 4 {
        Some(Four)
    } else if 3usize.saturating_sub(first) + 2usize.saturating_sub(second) <= wild {
        Some(Full)
    } else if let Some(s) = suits.iter().position(|&n| n + wild >= LIMIT) {
        Some(Flush(s))
    } else if straight(masks.into_iter().fold(0, |a, b| a | b), wild) {
        Some(Straight)
    } else if first + wild >= 3 {
        Some(Three)
    } else if first >= 2 && second + wild >= 2 {
        Some(TwoPair)
    } else if first + wild >= 2 {
        Some(Pair)
    } else {
        None
    }
}

#[derive(Clone, Debug)]
pub(super) struct Hand {
    rules: Balance,
    cards: Vec<Card>,
    pending: Option<Pattern>,
    active: [bool; 4],
    blank: bool,
    paint: bool,
    sleeve: bool,
}

impl Hand {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("hand.toml");
        let b: Balance = crate::config::read(&path)?;
        if !(0.1..=5.).contains(&b.spade_drill)
            || !(1..=200).contains(&b.heart_heal)
            || !(1..=3).contains(&b.diamond_bounces)
            || !(10..=80).contains(&b.club_angle)
            || !(5..=70).contains(&b.club_power)
            || !(1..=500).contains(&b.club_damage)
            || !(0.05..=2.).contains(&b.rise)
            || !(1..=5).contains(&b.four_rounds)
            || !(1..=3).contains(&b.four_forks)
            || !(1..=3).contains(&b.straight_flush_forks)
            || !(1.0..=4.0).contains(&b.prize_power)
        {
            return Err(format!("{}: invalid hand bonus", path.display()));
        }
        Ok(Self {
            rules: b,
            cards: vec![],
            pending: None,
            active: [false; 4],
            blank: false,
            paint: false,
            sleeve: false,
        })
    }

    // The pen targets a slot. Prefer a made hand, then the longest suit.
    // The view advertises the exact replacement before the pen is spent.
    fn repaint(&self, i: usize) -> Option<(usize, Option<Pattern>)> {
        let original = self.cards.get(i)?.suit;
        if !self.paint || self.cards.len() > LIMIT {
            return None;
        }
        let mut cards = self.cards.clone();
        (0..SUITS.len())
            .filter(|&s| s != original)
            .map(|s| {
                cards[i].suit = s;
                let peers = cards.iter().filter(|c| c.suit == s).count();
                (s, classify(&cards, self.blank), peers)
            })
            .max_by_key(|&(_, pattern, peers)| (pattern, peers))
            .map(|(s, pattern, _)| (s, pattern))
    }
}

enum Command {
    Discard,
    Play(Pattern),
    Paint(usize),
}

impl Game {
    fn table_hand(&self) -> Option<&Hand> {
        self.data
            .expedition
            .as_deref()
            .filter(|e| e.theme == "suits")
            .map(|e| &e.hand)
    }

    pub(crate) fn start_hand(&mut self) {
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        if e.theme != "suits" {
            return;
        }
        e.hand.pending = None;
        e.hand.active.fill(false);
        e.hand.blank = e.value("wild_card") > 0;
        e.hand.paint = e.value("paint") > 0;
        e.hand.sleeve = false;
        if e.value("sleeve") > 0
            && let Some((suit, rank)) = self.sleeve_card()
        {
            self.data.expedition.as_mut().unwrap().hand.sleeve = true;
            self.collect_card(suit, rank);
        }
    }

    pub(crate) fn collect_card(&mut self, suit: usize, rank: usize) {
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        if e.theme != "suits" || suit >= SUITS.len() || !(1..=13).contains(&rank) {
            return;
        }
        // A volley can finish several monsters before control returns.
        // Preserve every card, including the last kill in a cleared room.
        let card = Card { suit, rank };
        e.hand.cards.push(card);
        let discard = e.hand.cards.len().saturating_sub(LIMIT);
        self.effect(
            "hand_collect",
            self.current,
            json!({"card":card.view(),"discard":discard}),
        );
    }

    /// On timeout or disconnection discard the newest cards first. Returning
    /// an ordinary action keeps the fallback reproducible in a replay.
    pub fn fallback_discard(&self) -> Option<Action> {
        if !self.must_discard() {
            return None;
        }
        Some(Action::Hand {
            command: "discard".into(),
            index: self.table_hand()?.cards.len() - 1,
        })
    }

    pub(crate) fn must_discard(&self) -> bool {
        self.table_hand().is_some_and(|h| h.cards.len() > LIMIT)
            && self.result.is_none()
            && !self.selecting()
            && self.current < self.seats
            && self.actor().alive()
            && !self.automatic()
    }

    pub(crate) fn hand_view(&self) -> Value {
        let Some(h) = self.table_hand() else {
            return Value::Null;
        };
        let flush = SUITS
            .iter()
            .enumerate()
            .filter_map(|(i, &s)| h.active[i].then_some(s))
            .collect::<Vec<_>>();
        let mut discards = vec![];
        if h.cards.len() > LIMIT {
            for i in 0..h.cards.len() {
                let mut kept = h.cards.clone();
                kept.remove(i);
                discards.push(classify(&kept, h.blank).map(Pattern::id));
            }
        }
        let mut options = vec![];
        let mut after = vec![];
        for i in 0..h.cards.len() {
            if let Some((s, pattern)) = h.repaint(i) {
                options.push(SUITS[s]);
                after.push(pattern.map(Pattern::id));
            }
        }
        let play = if h.cards.len() <= LIMIT && h.pending.is_none() {
            classify(&h.cards, h.blank)
        } else {
            None
        };
        json!({
            "cards":h.cards.iter().map(|c| c.view()).collect::<Vec<_>>(),
            "limit":LIMIT,"discard":h.cards.len().saturating_sub(LIMIT),
            "play":play.map(Pattern::id),"pending":h.pending.map(Pattern::id),
            "play_after_discard":discards,
            "paint":h.paint,"paint_options":options,"play_after_paint":after,
            "blank":h.blank,"sleeve":h.sleeve,"flush":flush
        })
    }

    pub(crate) fn hand_command(&mut self, command: &str, index: usize) -> Result<(), String> {
        let Some(h) = self.table_hand() else {
            return Err("no_hand".into());
        };
        if self.current >= self.seats
            || self.result.is_some()
            || self.selecting()
            || self.automatic()
            || !self.actor().alive()
        {
            return Err("wrong_phase".into());
        }
        let cmd = match command {
            "discard" if h.cards.len() > LIMIT && index < h.cards.len() => Command::Discard,
            _ if h.cards.len() > LIMIT => return Err("discard_required".into()),
            "play" if index == 0 && h.pending.is_none() => {
                Command::Play(classify(&h.cards, h.blank).ok_or("no_pattern")?)
            }
            "paint" => Command::Paint(h.repaint(index).ok_or("no_paint")?.0),
            _ => return Err("invalid_hand_command".into()),
        };

        // Validate first. A rejected retry must keep the previous event stream.
        self.start_action();
        let h = &mut self.data.expedition.as_mut().unwrap().hand;
        let (kind, data) = match cmd {
            Command::Discard => {
                let c = h.cards.remove(index);
                (
                    "hand_discard",
                    json!({"index":index,"card":c.view(),"discard":h.cards.len()-LIMIT}),
                )
            }
            Command::Paint(suit) => {
                h.paint = false;
                let from = h.cards[index].suit;
                h.cards[index].suit = suit;
                (
                    "hand_paint",
                    json!({"index":index,"from":SUITS[from],"card":h.cards[index].view()}),
                )
            }
            Command::Play(p) => {
                let suit = match p {
                    Pattern::Flush(s) | Pattern::StraightFlush(s) => {
                        h.active[s] = true;
                        Some(SUITS[s])
                    }
                    _ => None,
                };
                let data = json!({
                    "cards":h.cards.iter().map(|c| c.view()).collect::<Vec<_>>(),
                    "suit":suit,"blank":h.blank
                });
                if !matches!(p, Pattern::Flush(_)) {
                    h.pending = Some(p);
                }
                h.cards.clear();
                h.blank = false;
                (p.id(), data)
            }
        };
        self.mark(kind);
        self.effect(kind, self.current, data);
        Ok(())
    }

    pub(super) fn consume_hand(&mut self) {
        if let Some(e) = self.data.expedition.as_deref_mut()
            && e.theme == "suits"
        {
            e.hand.pending = None;
        }
    }

    /// Apply the loaded hand to a shot without consuming it during previews.
    pub(super) fn hand_artillery(&self, m: &mut shots::Artillery) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        if e.theme != "suits" {
            return;
        }
        let h = &e.hand;
        let b = &h.rules;
        if h.active[0] {
            m.drill += b.spade_drill;
        }
        if h.active[2] {
            m.ricochets += b.diamond_bounces;
        }
        let Some(p) = h.pending else {
            return;
        };
        let before = (m.volley + 1) * (2 * m.pair + 1);
        match p {
            Pattern::Pair => m.volley += 1,
            Pattern::TwoPair => m.volley += 2,
            Pattern::Three => m.pair += 1,
            Pattern::Full => {
                m.volley += 1;
                m.pair += 1;
            }
            Pattern::Four => {
                m.volley += b.four_rounds;
                m.pair += b.four_forks;
                m.power *= b.prize_power;
            }
            Pattern::Straight | Pattern::StraightFlush(_) => {
                m.volley += 4;
                m.rising = b.rise;
                if matches!(p, Pattern::StraightFlush(_)) {
                    m.pair += b.straight_flush_forks;
                    m.power *= b.prize_power;
                }
            }
            Pattern::Flush(_) => return,
        }
        let after = (m.volley + 1) * (2 * m.pair + 1);
        // A return-damage charge is spread across the final shell count.
        let ratio = before as f64 / after as f64;
        m.extra_damage *= ratio;
        m.power *= libm::pow(ratio, e.settings.spread_power);
    }

    pub(crate) fn hand_heal(&mut self) {
        if self.current < self.seats
            && self.actor().alive()
            && self.actor().hp < self.actor().hp_max
            && let Some(h) = self.table_hand()
            && h.active[1]
        {
            self.heal(self.current, h.rules.heart_heal);
        }
    }

    pub(crate) fn hand_split(&mut self, point: Point) {
        let Some(h) = self.table_hand().filter(|h| h.active[3]) else {
            return;
        };
        let b = &h.rules;
        let angle = b.club_angle as f64;
        let power = b.club_power as f64;
        let damage = b.club_damage as f64;
        for (dir, angle) in [(-1., angle), (1., 90.), (1., angle)] {
            let mut p = [point[0], point[1] + self.r().radius * 1.1];
            let mut flight = Flight::new(self.r(), p, dir, angle, power, self.wind);
            let mut path = vec![p];
            let mut target = None;
            for _ in 0..360 {
                let q = flight.advance();
                if let Some((end, hit)) =
                    trace(&self.ground, &self.units, &[], self.current, p, q, self.r())
                {
                    path.push(end);
                    if let Hit::Body(i) = hit
                        && self.units[i].role == "monster"
                    {
                        target = Some(i);
                    }
                    break;
                }
                path.push(q);
                p = q;
            }
            self.emit(
                "fragment",
                Some(self.current),
                target,
                point,
                json!({"points":path,"ammo":"hand_flush_club"}),
            );
            if let Some(i) = target {
                self.pellet(i, damage, *path.last().unwrap());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Game {
        // Isolate hand rules from the opening draft and route choice.
        let mut g = Game::new(Data::load("jungle").unwrap(), false, 3, 53);
        g.options.clear();
        g.data.expedition = Data::expedition(53, "suits", &[]).unwrap().expedition;
        g.current = 0;
        g.start_hand();
        g
    }

    fn command(name: &str, index: usize) -> Action {
        Action::Hand {
            command: name.into(),
            index,
        }
    }

    fn deal(g: &mut Game, ranks: &[usize]) {
        for (i, &r) in ranks.iter().enumerate() {
            g.collect_card(i % 4, r);
        }
    }

    #[test]
    fn the_blank_covers_one_gap_and_aces_do_not_wrap() {
        let check = |ranks: &[usize], blank| {
            let cards: Vec<_> = ranks
                .iter()
                .enumerate()
                .map(|(i, &rank)| Card { suit: i % 4, rank })
                .collect();
            classify(&cards, blank)
        };
        assert_eq!(check(&[], true), None);
        assert_eq!(check(&[1, 2, 3, 4, 5], false), Some(Pattern::Straight));
        assert_eq!(check(&[10, 11, 12, 13, 1], false), Some(Pattern::Straight));
        assert_eq!(check(&[12, 13, 1, 2, 3], false), None);
        assert_eq!(check(&[7, 8, 9, 10, 10], false), Some(Pattern::Pair));
        assert_eq!(check(&[7, 8, 9, 10, 10], true), Some(Pattern::Straight));
        assert_eq!(check(&[6, 6, 9, 9], true), Some(Pattern::Full));
        assert_eq!(check(&[6, 6, 6], true), Some(Pattern::Four));
        assert_eq!(check(&[6, 6, 9], true), Some(Pattern::Three));
    }

    #[test]
    fn fallback_discards_right_to_left_only_during_overflow() {
        let mut g = table();
        deal(&mut g, &[2, 2, 5, 5, 7, 8, 10]);
        let before = g.hand_view()["cards"].as_array().unwrap()[..5].to_vec();
        for n in [6, 5] {
            let discard = g.fallback_discard().unwrap();
            assert!(matches!(&discard, Action::Hand { index, .. } if *index == n));
            g.act(&discard).unwrap();
        }
        assert_eq!(g.hand_view()["cards"], json!(before));
        assert!(g.fallback_discard().is_none());
        g.act(&Action::Skip).unwrap();
    }

    #[test]
    fn overflow_survives_room_changes_and_illegal_commands_are_atomic() {
        let mut g = table();
        deal(&mut g, &[2, 2, 5, 5, 7, 8, 10]);
        g.start_hand();
        assert_eq!(g.hand_view()["discard"], 2);
        assert!(g.hand_view()["play"].is_null());
        assert_eq!(g.hand_view()["play_after_discard"][6], "hand_two_pair");
        assert!(g.must_discard());
        let before = (g.action_id, g.events.clone(), g.hand_view());
        for a in [
            Action::Skip,
            command("play", 0),
            command("paint", 0),
            command("discard", 7),
        ] {
            assert!(g.act(&a).is_err());
            assert_eq!((g.action_id, g.events.clone(), g.hand_view()), before);
        }
        let turn = (g.turn, g.current, g.step, g.actor().stamina);
        g.act(&command("discard", 6)).unwrap();
        assert_eq!(g.hand_view()["play_after_discard"][5], "hand_two_pair");
        g.act(&command("discard", 5)).unwrap();
        assert!(!g.must_discard());
        assert!(g.act(&command("discard", 0)).is_err());
        g.act(&command("play", 0)).unwrap();
        assert_eq!((g.turn, g.current, g.step, g.actor().stamina), turn);
        assert_eq!(g.hand_view()["cards"], json!([]));
        assert_eq!(g.hand_view()["pending"], "hand_two_pair");
        assert!(g.act(&command("play", 0)).is_err());
        g.artillery(45, true);
        assert_eq!(g.salvo_counts(), (1, 3));
        assert_eq!(g.artillery(45, false).volley, 2);
        assert!(g.hand_view()["pending"].is_null());
        assert_eq!(g.salvo_counts(), (1, 1));
        assert_eq!(g.artillery(45, false).volley, 0);
    }

    #[test]
    fn shot_shapes_stack_with_the_selected_items() {
        let mut g = table();
        g.units[g.current].items = vec!["fork".into(), "double".into()];
        let cases: &[(&[usize], &str, usize, usize)] = &[
            (&[4, 4], "hand_pair", 2, 1),
            (&[3, 3, 3], "hand_three", 1, 2),
            (&[2, 2, 7, 7, 7], "hand_full", 2, 2),
            (&[5, 6, 7, 8, 9], "hand_straight", 5, 1),
        ];
        for &(ranks, id, rounds, forks) in cases {
            deal(&mut g, ranks);
            g.act(&command("play", 0)).unwrap();
            assert_eq!(g.events[0]["kind"], id);
            assert_eq!(g.salvo_counts(), (1 + 2 * forks, 1 + rounds));
            let shot = g.artillery(45, false);
            assert_eq!((shot.volley, shot.pair), (rounds, forks));
            assert_eq!(shot.rising > 0., id == "hand_straight");
        }
        deal(&mut g, &[11, 11, 11, 11]);
        g.act(&command("play", 0)).unwrap();
        assert_eq!(g.events[0]["kind"], "hand_four");
        let preview = g.salvo_counts();
        let shot = g.artillery(45, false);
        assert_eq!(preview, (1 + 2 * shot.pair, 1 + shot.volley));
        assert!(shot.volley > 1 && shot.pair > 1);
    }

    #[test]
    fn salvo_preview_matches_fired_paths_and_leaves_the_hand_loaded() {
        let mut g = draft::arena(Data::expedition(53, "suits", &[]).unwrap(), false, 3, 53);
        let e = g.data.expedition.as_mut().unwrap();
        e.effects.insert("fork_extra".into(), 1);
        e.effects.insert("double_extra".into(), 2);
        deal(&mut g, &[2, 2, 7, 7, 7]);
        let i = g.current;
        g.units[i].items = vec!["double".into(), "fork".into()];
        assert_eq!(g.salvo_counts(), (5, 4));
        g.act(&command("play", 0)).unwrap();
        g.units[i].counters.insert("return".into(), 100);
        let pending = g.hand_view();
        let counters = g.actor().counters.clone();
        let events = g.events.clone();
        let preview = g.salvo_counts();
        assert_eq!(preview, (7, 5));
        assert_eq!(g.salvo_counts(), preview);
        assert_eq!(g.actor().counters, counters);
        assert_eq!(g.events, events);
        assert_eq!(g.hand_view(), pending);
        for item in ["heal", "ice"] {
            let mut special = g.clone();
            special.units[i].items.push(item.into());
            assert_eq!(special.salvo_counts(), (5, 4));
            let mods = special.artillery(45, false);
            assert_eq!((mods.pair, mods.volley), (2, 3));
            assert_eq!(special.hand_view(), pending);
        }
        g.act(&Action::Shoot {
            facing: Facing::Right,
            angle: 30,
            power: 40,
        })
        .unwrap();
        let waves = g.motion.paths.chunk_by(|a, b| a.delay == b.delay);
        assert_eq!(
            waves.map(|v| v.len()).collect::<Vec<_>>(),
            vec![preview.0; preview.1]
        );
        assert!(g.hand_view()["pending"].is_null());
        assert_eq!(g.units[i].value("return"), 0);
    }

    #[test]
    fn ordinary_salvos_and_planes_still_use_their_own_counts() {
        let mut g = Game::new(Data::load("jungle").unwrap(), true, 2, 53);
        g.units[g.current].items = vec!["fork".into(), "double".into(), "double".into()];
        assert_eq!(g.salvo_counts(), (3, 3));
        let plane = g.artillery(40, true);
        assert_eq!((plane.pair, plane.volley), (0, 0));
        g.fire(45, 40, false);
        assert_eq!(g.motion.paths.len(), 9);
    }

    #[test]
    fn pen_preview_and_blank_build_one_straight_flush_per_room() {
        let mut g = table();
        let e = g.data.expedition.as_mut().unwrap();
        e.add("paint", 1);
        e.add("wild_card", 1);
        g.start_hand();
        for (suit, rank) in [(1, 2), (1, 3), (2, 4), (1, 6)] {
            g.collect_card(suit, rank);
        }
        let view = g.hand_view();
        assert_eq!(view["play"], "hand_straight");
        assert_eq!(view["paint_options"][2], "heart");
        assert_eq!(view["play_after_paint"][2], "hand_straight_flush");
        assert!(g.act(&command("paint", 4)).is_err());
        assert_eq!(g.hand_view(), view);
        g.act(&command("paint", 2)).unwrap();
        assert!(g.act(&command("paint", 2)).is_err());
        g.act(&command("play", 0)).unwrap();
        assert_eq!(g.hand_view()["flush"], json!(["heart"]));
        assert_eq!(g.hand_view()["blank"], false);
        let preview = g.salvo_counts();
        let shot = g.artillery(45, false);
        assert!(shot.rising > 0. && shot.volley == 4 && shot.pair >= 1);
        assert_eq!(preview, (1 + 2 * shot.pair, 5));
        g.start_hand();
        assert_eq!(g.hand_view()["paint"], true);
        assert_eq!(g.hand_view()["blank"], true);
        assert_eq!(g.hand_view()["flush"], json!([]));
    }

    #[test]
    fn four_flushes_benefit_a_teammate_until_the_next_battle() {
        let mut g = table();
        for s in 0..4 {
            for rank in [2, 4, 6, 8, 10] {
                g.collect_card(s, rank);
            }
            g.act(&command("play", 0)).unwrap();
            assert_eq!(g.events[0]["kind"], Pattern::Flush(s).id());
        }
        g.current = 1;
        let shot = g.artillery(45, false);
        assert!(shot.drill > 0. && shot.ricochets > 0);
        g.units[1].hp -= 100;
        let before = g.units[1].hp;
        g.hand_heal();
        assert!(g.units[1].hp > before);
        g.hand_split(g.actor().feet());
        assert_eq!(
            g.events
                .iter()
                .filter(|e| e["ammo"] == "hand_flush_club")
                .count(),
            3
        );
        g.start_hand();
        let shot = g.artillery(45, false);
        assert_eq!((shot.drill, shot.ricochets), (0., 0));
        assert_eq!(g.hand_view()["flush"], json!([]));
    }

    #[test]
    fn invalid_draws_and_other_themes_cannot_create_cards() {
        let mut g = table();
        for (s, r) in [(4, 8), (0, 0), (0, 14)] {
            g.collect_card(s, r);
        }
        assert_eq!(g.hand_view()["cards"], json!([]));
        g.data.expedition.as_mut().unwrap().theme = "letters".into();
        g.collect_card(0, 7);
        assert!(g.hand_view().is_null());
        assert!(g.act(&command("play", 0)).is_err());
        assert!(!g.must_discard());
    }
}

impl Hand {
    pub(super) fn public_copy(&self, v: &Value) -> Result<Self, String> {
        // Painting may create identical faces. Multiple kills may temporarily
        // exceed the hand limit. Preserve every slot, in its displayed order.
        let cards: Vec<_> = super::simulation::public_cards(&v["cards"], false)?
            .into_iter()
            .map(|(suit, rank)| Card { suit, rank })
            .collect();
        if v["limit"] != LIMIT || v["discard"] != cards.len().saturating_sub(LIMIT) {
            return Err("invalid public hand size".into());
        }
        let mut active = [false; 4];
        for suit in v["flush"].as_array().ok_or("invalid public flush")? {
            let s = super::simulation::public_suit(suit)?;
            if std::mem::replace(&mut active[s], true) {
                return Err("duplicate public flush".into());
            }
        }
        let pending = match v.get("pending") {
            Some(Value::Null) => None,
            Some(Value::String(id)) => Some(match id.as_str() {
                "hand_pair" => Pattern::Pair,
                "hand_two_pair" => Pattern::TwoPair,
                "hand_three" => Pattern::Three,
                "hand_straight" => Pattern::Straight,
                "hand_full" => Pattern::Full,
                "hand_four" => Pattern::Four,
                // The next shot uses only the pattern. Its suit bonus is
                // already in active, so any visible active suit represents it.
                "hand_straight_flush" => Pattern::StraightFlush(
                    active
                        .iter()
                        .position(|&on| on)
                        .ok_or("missing public flush")?,
                ),
                _ => return Err("invalid public hand bonus".into()),
            }),
            _ => return Err("invalid public hand bonus".into()),
        };
        Ok(Self {
            rules: self.rules.clone(),
            cards,
            pending,
            active,
            blank: v["blank"].as_bool().ok_or("invalid blank charge")?,
            paint: v["paint"].as_bool().ok_or("invalid paint charge")?,
            sleeve: v["sleeve"].as_bool().ok_or("invalid sleeve charge")?,
        })
    }
}
