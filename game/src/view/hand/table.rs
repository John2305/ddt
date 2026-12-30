use super::*;

#[derive(Default)]
struct Deck {
    rows: [u16; 5],
    crowns: u8,
    peek: Option<Card>,
    first: [Option<Card>; 4],
}

impl Deck {
    fn soldier(&self, v: &Value) -> Option<Card> {
        Card::read(v)
            .filter(|&card| card.suit < 4 && (2..=10).contains(&card.rank) && self.contains(card))
    }

    fn read(v: &Value) -> Self {
        let mut d = Self::default();
        for card in list(&v["remaining"]).iter().filter_map(Card::read) {
            d.rows[card.suit] |= 1 << card.rank;
        }
        d.crowns = (number(&v["crowns"]) & 15) as u8;
        // The public array is sorted by suit and rank. Neither the front
        // of that array nor the lowest set bit predicts the next draw.
        d.peek = d.soldier(&v["peek"]);
        for (s, name) in SUITS[..4].iter().enumerate() {
            d.first[s] = d
                .soldier(&v["peek_by_suit"][*name])
                .filter(|&card| card.suit == s);
        }
        d
    }

    fn contains(&self, card: Card) -> bool {
        self.rows[card.suit] & (1 << card.rank) != 0
    }

    fn remaining(&self, c: &Canvas) -> String {
        let n = self.rows.iter().map(|r| r.count_ones()).sum::<u32>();
        word(c, "remaining").replace("{0}", &n.to_string())
    }

    fn courts(&self, c: &Canvas) -> String {
        word(c, "courts").replace("{0}", &self.crowns.count_ones().to_string())
    }

    fn forecast(&self, c: &Canvas) -> String {
        if let Some(card) = self.peek {
            word(c, "peek").replace("{0}", &card.name(c))
        } else {
            word(c, "jokers").replace("{0}", &self.rows[4].count_ones().to_string())
        }
    }
}

pub(super) fn compact(c: &mut Canvas, v: &Value, key: &str) {
    let d = Deck::read(v);
    panel(c, 1055, 156, 210, 89);
    c.words_fit(1066, 161, 111, 16, BONE, &d.remaining(c));
    c.round(1181, 161, 74, 22, 7, DEEP);
    let more = word(c, "more").replace("{0}", key);
    c.centered(1218, 162, 69, 14, BRASS, &more);
    for (i, row) in d.rows[..4].iter().enumerate() {
        let x = 1061 + i as i32 * 49;
        pip(c, i, x, 185, 24);
        c.centered(x + 35, 186, 22, 16, PIPS[i], &row.count_ones().to_string());
    }
    c.fill(1066, 212, 188, 1, 0x467071);
    c.words_fit(1066, 215, 84, 14, MINT, &d.courts(c));
    c.centered(1203, 215, 103, 14, BONE, &d.forecast(c));
}

fn rank(c: &mut Canvas, d: &Deck, card: Card, x: i32, y: i32, h: i32) {
    let present = d.contains(card);
    let peek = d.peek == Some(card) || d.first[card.suit] == Some(card);
    let (paper, ink) = if peek {
        (BRASS, 0x4c2d12)
    } else if present {
        (BONE, [0x173154, 0x9a2329, 0x933c17, 0x125139][card.suit])
    } else {
        (DEEP, 0x789394)
    };
    c.round(x, y, 26, h, 4, paper);
    let size = (h - 5).clamp(12, 16);
    c.centered(
        x + 13,
        y + (h - size * 4 / 3) / 2,
        24,
        size,
        ink,
        RANKS[card.rank],
    );
    if peek {
        c.round(x + 4, y + h - 3, 18, 2, 1, 0x955322);
    }
}

pub(super) fn full(c: &mut Canvas, v: &Value) {
    let d = Deck::read(v);
    // Leave the party and objective table intact even in a crowded room.
    let bottom = c
        .marks
        .iter()
        .filter(|m| m.layer == Layer::Details && m.w >= W - 30 && m.y > 163)
        .map(|m| m.y)
        .min()
        .unwrap_or(355);
    let step = ((bottom - 164 - 68) / 4).clamp(19, 28);
    let lower = 197 + step * 4;
    panel(c, 728, 164, 537, lower - 164 + 35);
    c.words_fit(742, 170, 126, 17, BONE, &d.remaining(c));
    let revealed = d.peek.is_some() || d.first.iter().any(Option::is_some);
    let guide = word(c, if revealed { "key_peek" } else { "key" });
    c.centered(1030, 172, 310, 14, SOFT, &guide);
    c.centered(1230, 171, 55, 14, BRASS, &word(c, "court"));
    for (s, name) in SUITS[..4].iter().enumerate() {
        let y = 197 + step * s as i32;
        let size = step.min(25);
        pip(c, s, 737, y + (step - size) / 2, size);
        c.words_fit(763, y + (step - 21) / 2, 73, 14, PIPS[s], &word(c, name));
        for n in 1..=13 {
            rank(
                c,
                &d,
                Card { suit: s, rank: n },
                839 + (n as i32 - 1) * 28,
                y,
                step - 2,
            );
        }
        let captured = d.crowns & (1 << s) != 0;
        let key = if captured { "taken" } else { "standing" };
        let tint = if captured { MINT } else { SOFT };
        c.round(1206, y, 46, step - 2, 5, DEEP);
        c.centered(1229, y + (step - 21) / 2, 40, 13, tint, &word(c, key));
    }
    for i in 0..2 {
        let card = Card {
            suit: 4,
            rank: i + 1,
        };
        let live = d.contains(card);
        let x = 740 + i as i32 * 122;
        let tag = word(c, if i == 0 { "color" } else { "plain" });
        c.picture(
            x,
            lower + 2,
            18,
            27,
            &card.art(),
            0xffffff,
            if live { 255 } else { 75 },
        );
        c.words_fit(
            x + 23,
            lower + 5,
            96,
            14,
            if live { BONE } else { SOFT },
            &tag,
        );
        if !live {
            c.round(x + 23, lower + 15, c.width(&tag, 14).min(96), 2, 1, WARN);
        }
    }
    c.centered(1040, lower + 5, 110, 15, MINT, &d.courts(c));
    c.centered(1176, lower + 5, 150, 15, BONE, &d.forecast(c));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_remaining_list_never_grants_a_free_peek() {
        let mut v = json!({
            "remaining": [
                {"suit":"spade","rank":1}, {"suit":"spade","rank":7},
                {"suit":"club","rank":13}, {"suit":"joker","rank":2}
            ],
            "crowns": 5
        });
        let d = Deck::read(&v);
        assert_eq!(d.crowns.count_ones(), 2);
        assert_eq!(d.rows[0].count_ones(), 2);
        assert!(d.peek.is_none() && d.first.iter().all(Option::is_none));
        v["peek"] = json!({"suit":"spade","rank":7});
        v["peek_by_suit"] = json!({
            "spade":{"suit":"spade","rank":7},
            "club":{"suit":"club","rank":4}
        });
        let d = Deck::read(&v);
        assert_eq!(d.peek, Some(Card { suit: 0, rank: 7 }));
        assert_eq!(d.first[0], d.peek);
        assert!(d.first[3].is_none());
        v["peek"] = json!({"suit":"joker","rank":2});
        v["peek_by_suit"] = json!({
            "spade":{"suit":"spade","rank":1},
            "club":{"suit":"club","rank":13}
        });
        let d = Deck::read(&v);
        assert!(d.peek.is_none() && d.first.iter().all(Option::is_none));
    }
}
