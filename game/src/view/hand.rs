//! The card table has three public sources: the team hand, the sorted
//! list of undealt cards, and the two Jokers' shared pool of colour.
use super::*;
use ddt_core::Game;
use serde_json::Value;

mod jokers;
mod shelf;
mod table;
#[cfg(test)]
mod tests;

const FELT: Ink = 0x123a3e;
const EDGE: Ink = 0x396667;
const DEEP: Ink = 0x0e212c;
const BONE: Ink = 0xffefd0;
const BRASS: Ink = 0xffcc72;
const MINT: Ink = 0x8debc6;
const SOFT: Ink = 0xbad2d5;
const WARN: Ink = 0xff8977;
const SUITS: [&str; 5] = ["spade", "heart", "diamond", "club", "joker"];
const PIPS: [Ink; 5] = [0x87d6ff, 0xff8077, 0xffbc5c, 0x75dfad, 0xd6a9ff];
const RANKS: [&str; 14] = [
    "", "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
];

fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn number(value: &Value) -> usize {
    value.as_u64().unwrap_or_default() as usize
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn word(c: &Canvas, name: &str) -> String {
    c.word(&format!("xph_{name}"))
}

fn suit(value: &Value) -> Option<usize> {
    SUITS.iter().position(|&s| s == text(value))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Card {
    suit: usize,
    rank: usize,
}

impl Card {
    fn read(v: &Value) -> Option<Self> {
        let suit = suit(&v["suit"])?;
        let rank = number(&v["rank"]);
        (1..=if suit == 4 { 2 } else { 13 })
            .contains(&rank)
            .then_some(Self { suit, rank })
    }

    fn name(self, c: &Canvas) -> String {
        if self.suit == 4 {
            word(c, "joker_n").replace("{0}", &self.rank.to_string())
        } else {
            format!("{} {}", word(c, SUITS[self.suit]), RANKS[self.rank])
        }
    }

    fn art(self) -> String {
        if self.suit == 4 {
            let face = if self.rank == 1 { "color" } else { "plain" };
            format!("cards/joker_{face}")
        } else {
            format!(
                "cards/{}_{}",
                SUITS[self.suit],
                RANKS[self.rank].to_ascii_lowercase()
            )
        }
    }
}

fn panel(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    c.round(x, y, w, h, 13, DEEP);
    c.round(x + 1, y + 1, w - 2, h - 3, 12, EDGE);
    c.round(x + 2, y + 2, w - 4, h - 5, 11, FELT);
    c.round(x + 15, y + 1, w - 30, 1, 0, 0x90b79f);
}

/// The suit artwork also appears on the table. If a local art pack is
/// incomplete, retain a small geometric pip and the printed rank.
fn pip(c: &mut Canvas, s: usize, left: i32, top: i32, size: i32) {
    let key = format!("suit/{}", SUITS[s]);
    if !c.art.get(&key).is_some_and(Option::is_none) {
        c.icon(left, top, size, &key);
        return;
    }
    let x = left + size / 2;
    let y = top + size / 2;
    let r = (size / 5).max(2);
    let ink = PIPS[s];
    let mut dot = |x, y| c.round(x - r, y - r, 2 * r, 2 * r, r, ink);
    match s {
        0 | 3 => {
            if s == 3 {
                dot(x, y - r);
            }
            dot(x - r, y);
            dot(x + r, y);
            if s == 0 {
                for j in 0..2 * r {
                    c.fill(x - j, y - 2 * r + j, 2 * j + 1, 1, ink);
                }
            }
            c.round(x - 1, y, 3, 2 * r, 1, ink);
            c.round(x - r, y + r, r * 2, 2, 1, ink);
        }
        1 => {
            dot(x - r + 1, y - r);
            dot(x + r - 1, y - r);
            for i in 0..2 * r {
                c.fill(x - i, y + r - i, 2 * i + 1, 1, ink);
            }
        }
        _ => {
            for i in 0..2 * r {
                let w = r * 2 - i;
                c.fill(x - w, y + i, 2 * w, 1, ink);
                c.fill(x - w, y - i, 2 * w, 1, ink);
            }
        }
    }
}

pub(super) fn dropping(g: &Game, h: &Hud, play: Option<&Playback>) -> bool {
    !h.watching
        && !h.replay
        && !h.ruler
        && !h.paused
        && play.is_none()
        && h.controllers.get(g.current).is_some_and(String::is_empty)
        && g.fallback_discard().is_some()
}

pub(super) fn draw(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>, clock: f32) {
    let v = crate::expedition::view(g);
    let hand = &v["hand"];
    if !hand.is_object() {
        return;
    }
    let previous = c.layer;
    c.layer = Layer::Details;
    let local = play.is_none()
        && !h.watching
        && !h.replay
        && g.current < g.seats
        && h.controllers.get(g.current).is_some_and(String::is_empty)
        && g.actor().alive()
        && !g.automatic()
        && !g.selecting()
        && g.result.is_none();
    let boss = &v["jokers"];
    let crossing = play.and_then(Playback::crossing).is_some();
    let deck = &v["deck"];
    if h.ruler {
        // The ruler's party list occupies the bottom half of the screen.
        // Keep the cards and the rank table together above that list.
        shelf::draw(c, hand, h, local, clock, 327, 164);
        if deck["remaining"].is_array() {
            table::full(c, deck);
        }
        if boss.is_object() {
            jokers::panel(c, g, boss, true, crossing);
        }
    } else {
        if dropping(g, h, play) {
            shelf::overflow(c, hand, h);
        } else {
            shelf::draw(c, hand, h, local, clock, 480, 481);
        }
        if boss.is_object() {
            jokers::panel(c, g, boss, false, crossing);
            jokers::target(c, g, boss, clock);
        } else if deck["remaining"].is_array() {
            table::compact(c, deck, &h.bindings.key(7));
        }
    }
    c.layer = previous;
}
