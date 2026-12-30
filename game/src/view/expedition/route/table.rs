//! Four vertical suit lanes follow the printed table. The server supplies
//! both the legal exits and the public, unordered remainder of the deck.
use super::*;

const SUIT: [&str; 4] = ["spade", "heart", "diamond", "club"];
const TINT: [Ink; 4] = [0x7eb1ff, 0xff887f, 0xffbe71, 0x7de6b3];
const ROAD: [(usize, i32); 5] = [(1, 879), (2, 754), (3, 629), (5, 504), (6, 379)];
fn lane(i: usize) -> i32 {
    18 + (260 + 360 * i as i32) * 54 / 100
}
fn y(px: i32) -> i32 {
    101 + px * 54 / 100
}
fn station(v: &Value, stop: usize, suit: &str) -> Option<usize> {
    array(&v["route"][stop])
        .iter()
        .position(|node| node["modifier"] == suit)
}
fn available(v: &Value, node: &Value) -> bool {
    array(&v["deck"]["open"]).iter().any(|n| n == &node["id"])
}
fn visited(v: &Value, stop: usize, node: &Value) -> bool {
    stop <= count(&v["position"]) && node["id"].is_string() && v["history"][stop] == node["id"]
}
fn route_option(options: &[String], node: &Value) -> Option<usize> {
    options.iter().position(|s| node["id"] == s.as_str())
}
fn dots(c: &mut Canvas, from: (i32, i32), to: (i32, i32), ink: Ink, strong: bool) {
    let (x, y) = from;
    let (dx, dy) = (to.0 - x, to.1 - y);
    if strong {
        c.line(x as f32, y as f32, dx as f32, dy as f32, 7, NIGHT);
        c.line(x as f32, y as f32, dx as f32, dy as f32, 4, BRASS);
    } else {
        let n = ((dx as f32).hypot(dy as f32) / 12.).round() as i32;
        for j in 1..n {
            disc(c, x + dx * j / n, y + dy * j / n, 2, ink);
        }
    }
}
fn name(c: &Canvas, n: &Value) -> String {
    let suit = id(&n["modifier"]);
    let kind = kind(n);
    if suit == "jokers" {
        return c.word("xph_last_laugh");
    }
    if SUIT.contains(&suit) {
        return format!("{}  ·  {}", c.word(&format!("xph_{suit}")), label(c, kind));
    }
    label(c, kind)
}
pub(super) fn draw(
    c: &mut Canvas,
    v: &Value,
    options: &[String],
    focus: Option<usize>,
    local: bool,
    clock: f32,
) {
    c.picture(18, 101, 864, 518, "cover/suits_route", 0xffffff, 255);
    let here = count(&v["position"]);
    let next = here + 1;
    let row = array(&v["route"][next]);
    let courts = count(&v["deck"]["crowns"]);
    let cleared = courts.count_ones();
    let mut previous = None;
    for (stop, sy) in ROAD {
        let Some(i) = array(&v["route"][stop])
            .iter()
            .position(|n| visited(v, stop, n))
        else {
            continue;
        };
        let point = (lane(i), y(sy));
        if let Some(p) = previous {
            dots(c, p, point, BRASS, true);
        }
        previous = Some(point);
    }
    let next_court = row.iter().any(|n| kind(n) == "court");
    for (i, suit) in SUIT.into_iter().enumerate() {
        let x = lane(i);
        let ink = TINT[i];
        let left = array(&v["deck"]["remaining"])
            .iter()
            .filter(|n| n["suit"] == suit && (2..=10).contains(&count(&n["rank"])))
            .count();
        let taken = courts & (1 << i) != 0;
        let top = y(235);
        let card = row.iter().find(|n| n["modifier"] == suit);
        let active = card.and_then(|n| route_option(options, n));
        let legal = next_court && active.is_some();
        let selected = legal && active == focus;
        let offset = if selected {
            (clock.sin() * 3.).round() as i32
        } else {
            0
        };
        if !taken && (legal || here >= 7) {
            disc(c, x, top, 43, if selected { PAPER } else { ink });
            disc(c, x, top, 39, SEA);
        }
        c.picture(
            x - 39,
            top - 39 + offset,
            78,
            78,
            &format!("route/palace_{suit}"),
            0xffffff,
            if taken { 105 } else { 255 },
        );
        if taken {
            c.icon(x - 25, top - 26, 50, "route/cleared");
        }
        if legal && let Some(index) = active {
            badge(c, x + 34, top - 27, index, selected);
            if local {
                c.zone(x - 45, top - 44, 96, 86, Hit::Row(index, 0));
            }
        }
        let label = if taken {
            c.word("xp_routes_clear")
        } else {
            c.word(&format!("xph_{suit}"))
        };
        c.round(x - 66, y(321) - 12, 132, 25, 11, NIGHT);
        c.centered(
            x,
            y(321) - 10,
            118,
            15,
            if taken { BRASS } else { ink },
            &label,
        );
        for pair in ROAD.windows(2) {
            if pair[1].0 <= here {
                continue;
            }
            if left == 0 {
                continue;
            }
            let Some(idx) = station(v, pair[1].0, suit) else {
                continue;
            };
            let node = &v["route"][pair[1].0][idx];
            if pair[1].0 != next || available(v, node) {
                dots(c, (x, y(pair[0].1)), (x, y(pair[1].1)), ink, false);
            }
        }
        if here <= 6
            && let Some(start) = previous
            && let Some((_, py)) = ROAD.iter().find(|p| p.0 == next)
            && active.is_some()
            && start.0 != x
        {
            dots(c, start, (x, y(*py)), ink, false);
        }
        for (stop, sy) in ROAD {
            let pos = y(sy);
            let index = station(v, stop, suit);
            let n = index.map_or(&Value::Null, |j| &v["route"][stop][j]);
            let past = visited(v, stop, n);
            let open = stop == next && active.is_some();
            let selected = open && active == focus;
            if !past && !open && (stop < here || left == 0) {
                c.round(x - 10, pos - 2, 20, 4, 2, 0x365d59);
                continue;
            }
            let r = if selected {
                28
            } else if open || past {
                23
            } else {
                16
            };
            disc(c, x, pos + 3, r + 2, NIGHT);
            disc(
                c,
                x,
                pos,
                r,
                if past {
                    BRASS
                } else if selected {
                    PAPER
                } else if open {
                    ink
                } else {
                    0x407073
                },
            );
            disc(c, x, pos, r - 3, if selected { 0x116c72 } else { NIGHT });
            let icon = if index.is_none() {
                "route/hidden".into()
            } else if stop == 3 {
                "route/elite".into()
            } else {
                format!("suit/{suit}")
            };
            c.icon(x - r + 2, pos - r + 2, r * 2 - 4, &icon);
            if past {
                c.icon(
                    x + 5,
                    pos - 5,
                    28,
                    if stop == here {
                        "route/current"
                    } else {
                        "route/cleared"
                    },
                );
            }
            if open && let Some(i) = active {
                badge(c, x + 28, pos - 14, i, selected);
                if local {
                    c.zone(x - 40, pos - 31, 86, 62, Hit::Row(i, 0));
                }
            }
        }
        let text = if left == 0 {
            c.word("xp_lane_ended")
        } else {
            c.word("xp_stop_left").replace("{0}", &left.to_string())
        };
        c.round(x - 70, 594, 140, 24, 10, NIGHT);
        c.centered(x, 595, 134, 14, if left > 0 { PAPER } else { FADED }, &text);
    }
    c.picture(395, 112, 40, 60, "cards/joker_color", 0xffffff, 255);
    c.picture(465, 112, 40, 60, "cards/joker_plain", 0xffffff, 255);
    c.round(517, 122, 145, 35, 16, NIGHT);
    c.centered(
        590,
        128,
        125,
        16,
        if cleared >= 2 { MINT } else { BRASS },
        &c.word("xph_courts").replace("{0}", &cleared.to_string()),
    );
    c.round(893, 101, 365, 518, 16, NIGHT);
    let message = if here == 0 {
        "xph_deal_tip"
    } else if next_court && cleared >= 2 {
        "xp_court_pass"
    } else {
        "xp_court_take"
    };
    paragraph(c, [907, 112, 337, 62], 17, BRASS, &c.word(message), true);
    if options.is_empty() {
        for (i, suit) in SUIT.into_iter().enumerate() {
            let y = 186 + i as i32 * 105;
            c.round(906, y, 338, 96, 11, SEA);
            c.icon(914, y + 19, 58, &format!("suit/{suit}"));
            paragraph(
                c,
                [982, y + 6, 247, 83],
                16,
                PAPER,
                &c.word(&format!("xp_lane_{suit}")),
                false,
            );
        }
        return;
    }
    let pitch = (426 / options.len().max(1) as i32).min(136);
    let start = 180 + (426 - pitch * options.len() as i32) / 2;
    for (i, node) in options.iter().enumerate() {
        let Some(n) = row.iter().find(|n| n["id"] == node.as_str()) else {
            continue;
        };
        let selected = focus == Some(i);
        let y = start + i as i32 * pitch;
        let h = pitch - 7;
        let ink = if selected { BROWN } else { PAPER };
        c.round(905, y, 341, h, 11, if selected { BRASS } else { SEA });
        c.icon(914, y + h / 2 - 29, 58, &stop_icon(n));
        badge(c, 921, y + 16, i, selected);
        c.words_fit(978, y + 6, 254, 19, ink, &name(c, n));
        let suit = id(&n["modifier"]);
        let key = match kind(n) {
            "court" => "xph_court_tip".into(),
            "elite" => "xp_lane_ace".into(),
            "boss" => "xp_lane_jokers".into(),
            "battle" => format!("xp_lane_{suit}"),
            k => format!("xpo_{k}_tip"),
        };
        paragraph(c, [978, y + 34, 255, h - 37], 15, ink, &c.word(&key), false);
        let rank = count(&v["deck"]["peek_by_suit"][suit]["rank"]);
        if rank > 0 && matches!(kind(n), "battle" | "elite") {
            let label = if rank == 1 {
                "A".into()
            } else {
                rank.to_string()
            };
            disc(c, 961, y + 13, 14, BRASS);
            c.center(961, y + 2, 15, BROWN, &label);
        }
        if local {
            c.zone(905, y, 341, h, Hit::Row(i, 0));
        }
    }
}
