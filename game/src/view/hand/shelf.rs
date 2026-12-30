use super::*;

const VISIBLE: usize = 7;
const CONTROLS: i32 = 224;
const BUTTON: i32 = 157;

fn pattern(c: &Canvas, p: &str) -> String {
    c.localized(&format!("xph_{p}"), &word(c, "none"))
}

fn effect(c: &Canvas, p: &str) -> String {
    c.localized(&format!("xph_{p}_tip"), "")
}

fn slot(c: &mut Canvas, card: Option<Card>, x: i32, y: i32, span: i32, selected: bool) {
    let w = (span - 4) / 2 * 2;
    let h = 3 * w / 2;
    let left = x + (span - w) / 2;
    let top = y + (57 - h) / 2 + if selected { 6 } else { 10 };
    let Some(card) = card else {
        c.round(left, top, w, h, 5, DEEP);
        c.picture(left + 2, top + 2, w - 4, h - 4, "cards/back", 0xffffff, 58);
        return;
    };
    c.round(left - 1, top + 2, w + 2, h + 1, 5, DEEP);
    if selected {
        c.round(left - 2, top - 2, w + 4, h + 4, 6, BRASS);
    }
    let key = card.art();
    if c.art.get(&key).is_some_and(Option::is_none) {
        c.round(left, top, w, h, 4, BONE);
        c.center(x + span / 2, top + 1, 16, DEEP, RANKS[card.rank]);
        pip(c, card.suit, x + span / 2 - 9, top + h - 20, 18);
    } else {
        c.picture(left, top, w, h, &key, 0xffffff, 255);
    }
    // Small corner numerals can disappear at low resolution. Repeat the
    // rank beside a suit pip and leave the original painting untouched.
    let size = if span >= 35 { 17 } else { 13 };
    let center = x + span / 2;
    let leg = if span >= 35 { 8 } else { 6 };
    if selected {
        c.round(x + 1, y + 68, span - 2, 21, 6, DEEP);
    }
    pip(
        c,
        card.suit,
        center - leg - size / 2,
        y + 78 - size / 2,
        size,
    );
    c.centered(
        center + leg,
        y + 67,
        span - size,
        15,
        if selected { BRASS } else { BONE },
        RANKS[card.rank],
    );
}

fn key_button(c: &mut Canvas, x: i32, y: i32, bind: &str, title: &str, tint: Ink, key: KeyCode) {
    c.zone(x, y, BUTTON, 26, Hit::Key(key));
    c.round(x, y, BUTTON, 26, 8, DEEP);
    let w = (c.width(bind, 14) + 12).clamp(24, 56);
    c.panel("key", x + 1, y + 1, w, 24);
    c.centered(x + w / 2 + 1, y + 2, w - 5, 14, 0x462a20, bind);
    c.centered(
        x + w + (BUTTON - w) / 2,
        y + 2,
        BUTTON - w - 6,
        15,
        tint,
        title,
    );
}

fn preview(c: &Canvas, v: &Value, selected: usize, after: &str) -> String {
    let p = text(&v[after][selected]);
    if p.is_empty() {
        String::new()
    } else {
        pattern(c, p)
    }
}

fn discard(c: &mut Canvas, v: &Value, h: &Hud, local: bool, x: i32, y: i32, selected: usize) {
    let n = number(&v["discard"]);
    let count = list(&v["cards"]).len();
    let title = word(c, "discard").replace("{0}", &n.to_string());
    if local {
        key_button(
            c,
            x,
            y + 6,
            &h.bindings.key(20),
            &title,
            WARN,
            KeyCode::KeyH,
        );
        if count > VISIBLE {
            let marker = format!("{} / {count}", selected + 1);
            c.centered(x + 78, y + 36, 86, 15, BONE, &marker);
            for (dx, key, label) in [
                (0, KeyCode::ArrowLeft, "‹"),
                (124, KeyCode::ArrowRight, "›"),
            ] {
                c.round(x + dx, y + 34, 33, 25, 6, DEEP);
                c.center(x + dx + 16, y + 31, 21, BRASS, label);
                c.zone(x + dx, y + 34, 33, 25, Hit::Key(key));
            }
        } else {
            let arrows = format!("{}  {}", h.bindings.key(0), h.bindings.key(1));
            let hint = word(c, "choose").replace("{0}", &arrows);
            c.centered(x + 78, y + 36, BUTTON, 14, BONE, &hint);
        }
    } else {
        c.centered(x + 78, y + 8, BUTTON, 16, WARN, &title);
        c.centered(x + 78, y + 36, BUTTON, 14, SOFT, &word(c, "shared"));
        return;
    }
    // Even a long overflow has a public best remaining combination for
    // every slot. Never infer the best five or a bot's choice locally.
    let kept = preview(c, v, selected, "play_after_discard");
    let result = if kept.is_empty() {
        word(c, "none")
    } else {
        word(c, "keep").replace("{0}", &kept)
    };
    c.centered(x + 78, y + 63, BUTTON, 15, MINT, &result);
}

// While a discard is mandatory the firing controls cannot be used.
// Give those controls' space to the hand and its live discard preview.
pub(super) fn overflow(c: &mut Canvas, v: &Value, h: &Hud) {
    let cards = list(&v["cards"]);
    let selected = h.hand.min(cards.len().saturating_sub(1));
    let start = selected / VISIBLE * VISIBLE;
    let shown = cards.len().saturating_sub(start).min(VISIBLE);
    panel(c, 229, 588, 1026, 115);
    let first = 514 - 32 * shown as i32;
    for (j, item) in cards.iter().skip(start).take(shown).enumerate() {
        let Some(card) = Card::read(item) else {
            continue;
        };
        let x = first + 64 * j as i32;
        let picked = j + start == selected;
        let top = if picked { 594 } else { 600 };
        if picked {
            c.round(x + 4, top - 3, 56, 81, 8, BRASS);
        }
        c.picture(x + 7, top, 50, 75, &card.art(), 0xffffff, 255);
        pip(c, card.suit, x + 10, 677, 20);
        c.centered(
            x + 42,
            676,
            23,
            16,
            if picked { BRASS } else { BONE },
            RANKS[card.rank],
        );
        c.zone(x, 590, 64, 110, Hit::Hand(j + start));
    }
    for (at, code, sign) in [
        (240, KeyCode::ArrowLeft, "‹"),
        (746, KeyCode::ArrowRight, "›"),
    ] {
        c.round(at, 611, 41, 67, 12, DEEP);
        c.center(at + 20, 619, 33, BRASS, sign);
        c.zone(at, 600, 41, 87, Hit::Key(code));
    }
    c.fill(798, 601, 1, 87, EDGE);
    let hkey = h.bindings.key(20);
    let title = word(c, "discard").replace("{0}", &number(&v["discard"]).to_string());
    key_button(c, 820, 598, &hkey, &title, WARN, KeyCode::KeyH);
    if let Some(card) = cards.get(selected).and_then(Card::read) {
        let label = format!("{}  ·  {} / {}", card.name(c), selected + 1, cards.len());
        c.centered(1110, 599, 245, 17, BRASS, &label);
    }
    let arrows = format!("{}  {}", h.bindings.key(0), h.bindings.key(1));
    let hint = word(c, "drop_hint")
        .replace("{0}", &arrows)
        .replace("{1}", &hkey);
    c.centered(1026, 633, 424, 16, BONE, &hint);
    let preview = preview(c, v, selected, "play_after_discard");
    let kept = if preview.is_empty() {
        word(c, "none")
    } else {
        word(c, "keep").replace("{0}", &preview)
    };
    c.centered(1026, 663, 424, 19, MINT, &kept);
}

fn state_line(c: &mut Canvas, v: &Value, x: i32, y: i32, can_play: bool) {
    let flush = list(&v["flush"]);
    if !flush.is_empty() {
        let shown = flush.len().min(4);
        let room = BUTTON - 23 * shown as i32;
        c.centered(x + room / 2, y + 2, room, 14, MINT, &word(c, "active"));
        for (i, s) in flush.iter().filter_map(suit).take(4).enumerate() {
            pip(c, s, x + room + i as i32 * 23, y, 23);
        }
    } else {
        let key = if v["blank"] == true {
            "wild"
        } else if can_play {
            "free"
        } else if v["sleeve"] == true {
            "sleeve"
        } else {
            "shared"
        };
        c.centered(x + 78, y + 2, BUTTON, 14, SOFT, &word(c, key));
    }
}

fn controls(c: &mut Canvas, v: &Value, h: &Hud, local: bool, x: i32, y: i32, selected: usize) {
    if number(&v["discard"]) > 0 {
        discard(c, v, h, local, x, y, selected);
        return;
    }
    let ready = text(&v["play"]);
    let pending = text(&v["pending"]);
    let target = suit(&v["paint_options"][selected]);
    let detail = if !pending.is_empty() {
        let label = word(c, "loaded").replace("{0}", &pattern(c, pending));
        c.centered(x + 78, y + 7, BUTTON, 16, BRASS, &label);
        effect(c, pending)
    } else if !ready.is_empty() {
        let kind = pattern(c, ready);
        if local {
            let key = h.bindings.key(20);
            let label = word(c, "play").replace("{0}", &kind);
            let room = BUTTON - (c.width(&key, 14) + 12).clamp(24, 56) - 6;
            let caption = if c.width(&label, 12) <= room {
                &label
            } else {
                &kind
            };
            key_button(c, x, y + 6, &key, caption, BRASS, KeyCode::KeyH);
        } else {
            c.centered(x + 78, y + 7, BUTTON, 16, BRASS, &kind);
        }
        effect(c, ready)
    } else {
        let count = list(&v["cards"]).len();
        let caption = word(c, "count")
            .replace("{0}", &count.to_string())
            .replace("{1}", &number(&v["limit"]).max(1).to_string());
        c.centered(x + 78, y + 7, BUTTON, 17, BONE, &caption);
        if local && !h.ruler && v["paint"] == true && target.is_some() {
            word(c, "focus").replace("{0}", &h.bindings.key(7))
        } else {
            word(c, if count == 0 { "collect" } else { "pair_hint" })
        }
    };
    c.centered(x + 78, y + 35, BUTTON, 15, MINT, &detail);
    if local
        && v["paint"] == true
        && let Some(s) = target
    {
        let next = preview(c, v, selected, "play_after_paint");
        let key = &h.bindings.key(21);
        if h.ruler {
            let release = word(c, "release").replace("{0}", key);
            c.centered(x + 78, y + 63, BUTTON, 14, BRASS, &release);
        } else {
            let label = word(c, "paint").replace("{0}", &word(c, SUITS[s]));
            key_button(c, x, y + 61, key, &label, MINT, KeyCode::KeyG);
        }
        if h.ruler {
            let effect = if next.is_empty() {
                word(c, "none")
            } else {
                next
            };
            let description = word(c, "paint_next")
                .replace("{0}", &word(c, SUITS[s]))
                .replace("{1}", &effect);
            c.centered(x - 29, y + 132, 362, 15, BRASS, &description);
        }
    } else {
        state_line(c, v, x, y + 61, !ready.is_empty());
    }
}

fn ruler_note(c: &mut Canvas, v: &Value, h: &Hud, local: bool, x: i32, y: i32, selected: usize) {
    panel(c, x, y + 100, 390, 63);
    let dropping = number(&v["discard"]) > 0;
    let paint = !dropping && v["paint"] == true && suit(&v["paint_options"][selected]).is_some();
    let arrows = format!("{}  {}", h.bindings.key(0), h.bindings.key(1));
    let note = if local && dropping {
        word(c, "drop_hint")
            .replace("{0}", &arrows)
            .replace("{1}", &h.bindings.key(20))
    } else if local && paint {
        word(c, "pick_hint").replace("{0}", &arrows)
    } else {
        word(c, "rules")
    };
    c.centered(x + 195, y + 105, 362, 15, BONE, &note);
    if !local || !paint {
        let mut facts = Vec::new();
        if v["blank"] == true {
            facts.push(word(c, "wild"));
        }
        if v["sleeve"] == true {
            facts.push(word(c, "sleeve"));
        }
        if facts.is_empty() {
            facts.push(word(c, "free"));
        }
        c.centered(x + 195, y + 132, 362, 15, BRASS, &facts.join("  ·  "));
    }
}

pub(super) fn draw(c: &mut Canvas, v: &Value, h: &Hud, local: bool, clock: f32, x: i32, y: i32) {
    panel(c, x, y, 390, 94);
    let cards = list(&v["cards"]);
    let selected = if local {
        h.hand.min(cards.len().saturating_sub(1))
    } else {
        0
    };
    let offset = selected / VISIBLE * VISIBLE;
    let slots = cards.len().max(number(&v["limit"])).clamp(1, VISIBLE);
    let span = 210 / slots as i32;
    for j in 0..slots {
        let index = j + offset;
        let left = x + 8 + j as i32 * span;
        let card = cards.get(index).and_then(Card::read);
        let focus = index == selected && local && card.is_some();
        slot(c, card, left, y, span, focus);
        if local && card.is_some() {
            c.zone(left, y + 3, span, 88, Hit::Hand(index));
        }
    }
    c.fill(x + 219, y + 11, 1, 70, EDGE);
    if h.ruler {
        ruler_note(c, v, h, local, x, y, selected);
    }
    controls(c, v, h, local, x + CONTROLS, y, selected);
    if local && (number(&v["discard"]) > 0 || v["play"].is_string()) {
        let w = 36 + ((clock * 3.2).sin() * 9.).round() as i32;
        let col = if number(&v["discard"]) > 0 {
            WARN
        } else {
            BRASS
        };
        c.round(x + CONTROLS + (BUTTON - w) / 2, y + 31, w, 2, 1, col);
    }
}
