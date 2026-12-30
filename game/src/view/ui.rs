//! Shared controls. Hit regions use the same logical coordinates as the art.
use super::*;
mod duel;
mod gamepad;
mod results;
mod settings;
mod trip;
pub(super) use results::result;
const CREAM: Ink = 0xffedcd;
const TEAL: Ink = 0x92e5d9;
const DIM: Ink = 0xabc2bd;
const DARK: Ink = 0x442517;
const PAGES: Ink = 0x10242a;

fn centered(c: &mut Canvas, x: i32, y: i32, w: i32, size: i32, tint: Ink, s: &str) {
    c.centered(x, y, w, size, tint, s);
}
fn button(c: &mut Canvas, m: &Menu, row: usize, x: i32, y: i32, w: i32, h: i32, key: &str) {
    let on = m.row == row;
    c.zone(x, y, w, h, Hit::Row(row, 0));
    c.round(x, y + 4, w, h, 12, 0x0d181f);
    c.panel(if on { "sun" } else { "slot" }, x, y, w, h);
    centered(
        c,
        x + w / 2,
        y + (h - 29) / 2 - 1,
        w - 36,
        22,
        if on { DARK } else { CREAM },
        &c.word(key),
    );
    if on {
        c.center(x + 19, y + (h - 26) / 2 - 1, 20, DARK, "›");
        c.center(x + w - 19, y + (h - 26) / 2 - 1, 20, DARK, "‹");
    }
}
fn arrows(c: &mut Canvas, m: &Menu, i: usize, x: i32, y: i32, w: i32, s: &str) {
    let on = i == m.row;
    if on {
        c.round(x - 2, y - 2, w + 4, 50, 11, GOLD);
    }
    c.round(x, y, w, 46, 9, if on { 0x61341e } else { PAGES });
    for (glyph, left) in [("‹", x + 2), ("›", x + w - 42)] {
        c.round(left, y + 2, 40, 42, 8, if on { 0xfabb50 } else { 0x36504d });
        c.center(left + 20, y, 30, if on { DARK } else { GOLD }, glyph);
    }
    centered(
        c,
        x + w / 2,
        y + 9,
        w - 92,
        19,
        if on { GOLD } else { LIGHT },
        s,
    );
    c.zone(x, y, 46, 46, Hit::Row(i, -1));
    c.zone(x + 46, y, w - 46, 46, Hit::Row(i, 1));
}
fn header(c: &mut Canvas, title: &str) {
    c.dim(158);
    c.panel("slate", 51, 69, 1178, 596);
    c.panel("wood", 426, 29, 428, 86);
    centered(c, 640, 48, 365, 31, CREAM, title);
    c.panel("key", 79, 92, 111, 38);
    c.centered(134, 99, 98, 16, DARK, &c.word("esc_back"));
    c.zone(67, 78, 144, 63, Hit::Key(KeyCode::Escape));
}
fn footer(c: &mut Canvas, key: &str) {
    let hint = c.word(key);
    let w = (c.width(&hint, 16) + 72).clamp(200, 1152);
    c.round((W - w) / 2, 667, w, 40, 20, 0x0c2029);
    centered(c, 640, 675, w - 20, 16, CREAM, &hint);
}
pub(super) fn menu(c: &mut Canvas, m: &Menu, clock: f32) {
    match m.page {
        Page::Title => title(c, m, clock),
        Page::Atlas => atlas(c, m),
        Page::Expedition => trip::depart(c, m, clock),
        Page::Curses => trip::curses(c, m),
        Page::Seats => seats(c, m),
        Page::Settings => settings::page(c, m),
        Page::Keys if c.pads.active && m.binding.is_none() => gamepad::diagram(c),
        Page::Keys => settings::bindings(c, m),
        Page::Help => settings::guide(c, m),
        Page::Archive => results::archive(c, m),
        Page::Result => (),
    }
}
fn title(c: &mut Canvas, m: &Menu, clock: f32) {
    let w = 356;
    let x = 56;
    let y = 65 + (clock * 1.42).sin().mul_add(3., 0.).round() as i32;
    for dx in [x + 44, x + w - 50] {
        c.fill(dx - 2, 0, 9, y + 12, 0x442f26);
        c.fill(dx, 0, 5, y + 12, 0xc49050);
    }
    c.round(x - 9, y + 7, w + 18, 128, 24, 0x211b22);
    c.panel("wood", x - 9, y, w + 18, 129);
    let title = c.word("title");
    let size = if title == "DDT" { 68 } else { 61 };
    let mid = x + w / 2;
    let separation = c.width(&title, size).min(205) / 2 + 38;
    for sign in [-1, 1] {
        let bx = mid + separation * sign;
        c.panel("seal", bx - 20, y + 48, 40, 40);
        for j in 0..3 {
            let len = 18 - j * 4;
            let dx = if sign < 0 { bx - 22 - len } else { bx + 22 };
            c.round(dx, y + 60 + j * 7, len, 3, 1, 0xffc35b);
        }
    }
    centered(c, mid + 2, y + 25, 207, size, 0x48211c, &title);
    centered(c, mid, y + 18, 207, size, 0xffef99, &title);
    centered(c, mid, y + 20, 207, size, 0xffc555, &title);
    for dx in [x + 44, x + w - 50] {
        c.panel("coin", dx - 6, y + 10, 16, 16);
    }
    c.panel("slate", x + 8, 208, w - 16, 414);
    for (i, text) in front::TITLE.iter().enumerate() {
        let y = 227 + 53 * i as i32;
        let active = m.row == i;
        let pad = if active { 25 } else { 37 };
        let width = w - 2 * pad;
        c.zone(x + 22, y - 2, w - 44, 51, Hit::Row(i, 0));
        if active {
            c.round(x + pad - 4, y - 3, width + 8, 53, 14, 0x142024);
            c.panel("sun", x + pad, y, width, 47);
            let p = 3. + (clock * 5.).cos() * 3.;
            for side in [-1, 1] {
                let px = x + w / 2 + side * (width / 2 - 28 - p as i32);
                c.panel("coin", px - 8, y + 15, 16, 16);
                c.round(px - 4, y + 19, 8, 8, 4, 0x8e4626);
            }
        } else if i + 1 < front::TITLE.len() && m.row != i + 1 {
            c.fill(x + 58, y + 50, w - 116, 1, 0x3b5251);
        }
        c.centered(
            x + w / 2,
            y + 7,
            width - 73,
            23,
            if active { DARK } else { CREAM },
            &c.word(text),
        );
    }
    c.round(
        68,
        642,
        334,
        42,
        20,
        if c.pads.active { 0x103c40 } else { 0x142029 },
    );
    c.centered(235, 651, 309, 16, 0xcde0cf, &c.word("title_keys"));
}
fn atlas(c: &mut Canvas, m: &Menu) {
    header(c, &c.word("campaign"));
    let id = m.dungeon();
    let ch = &m.chapters[m.dungeon];
    c.panel("wood", 84, 151, 674, 388);
    c.picture(101, 165, 640, 360, &format!("cover/{id}"), 0xffffff, 255);
    c.round(116, 452, 610, 62, 12, 0x10252d);
    c.words_fit(
        145,
        462,
        395,
        28,
        GOLD,
        &c.localized(&format!("chapter_{id}"), &ch.title),
    );
    let count = c
        .word("stage_count")
        .replace("{0}", &ch.names.len().to_string());
    c.center(657, 467, 21, CREAM, &count);
    for (x, dir, glyph) in [(109, -1, "‹"), (684, 1, "›")] {
        c.round(x, 302, 48, 76, 13, PAGES);
        c.center(x + 24, 303, 45, CREAM, glyph);
        c.zone(x, 296, 48, 90, Hit::Row(1, dir));
    }
    let line = c.words.get(&format!("story_{id}")).unwrap_or(&ch.hint);
    let line = line.clone();
    let left = 798;
    let w = 389;
    c.text(
        left,
        156,
        19,
        TEAL,
        &format!(
            "{}  {} / {}",
            c.word("route"),
            m.dungeon + 1,
            m.dungeons.len()
        ),
    );
    let (a, b) = c.pair(&line, w, 20);
    c.words_fit(left, 196, w, 20, CREAM, a);
    if !b.is_empty() {
        c.words_fit(left, 226, w, 20, CREAM, b);
    }
    let names = ch
        .names
        .iter()
        .map(|(name, title)| c.localized(&format!("map_{name}"), title))
        .collect::<Vec<_>>()
        .join("  ·  ");
    let (a, b) = c.pair(&names, w, 16);
    c.words_fit(
        left,
        if b.is_empty() { 273 } else { 257 },
        w,
        16,
        DIM,
        a.trim_end_matches([' ', '·']),
    );
    if !b.is_empty() {
        c.words_fit(left, 281, w, 16, DIM, b.trim_start_matches([' ', '·']));
    }
    c.fill(left, 312, w, 2, 0x4d6460);
    let best = m.prefs.scores.get(&m.record_key()).copied();
    let cleared = best.is_some_and(|v| v.0 >= ch.names.len() && v.0 > 0);
    c.text(
        left,
        330,
        19,
        if cleared { GOLD } else { CREAM },
        &c.word(if cleared {
            "completed"
        } else {
            "not_completed"
        }),
    );
    let score = best.map_or_else(
        || c.word("none_yet"),
        |(a, b)| {
            c.word("best_line")
                .replace("{0}", &a.to_string())
                .replace("{1}", &b.to_string())
        },
    );
    c.words_fit(
        left,
        365,
        w,
        17,
        0xc5d7cd,
        &format!("{}   {score}", c.word("record")),
    );
    c.text(left, 423, 18, TEAL, &c.word("difficulty"));
    arrows(
        c,
        m,
        0,
        left + 107,
        412,
        w - 107,
        &c.word(if m.hard { "hard" } else { "normal" }),
    );
    button(c, m, 1, left, 499, w, 69, "build_team");
    centered(
        c,
        left + w / 2,
        601,
        w,
        16,
        if m.hard { GOLD } else { DIM },
        &c.word(if m.hard { "hard_guide" } else { "atlas_guide" }),
    );
    let n = m.dungeons.len().min(7);
    let step = (660 / n as i32).min(132);
    let w = step - 12;
    let h = w * 9 / 16;
    let y = 595 - h / 2;
    let offset = m.dungeon.saturating_sub(n / 2).min(m.dungeons.len() - n);
    for i in 0..n {
        let j = i + offset;
        let x = 421 - step * n as i32 / 2 + i as i32 * step;
        let on = j == m.dungeon;
        c.round(x - 3, y - 4, w + 6, h + 8, 5, if on { GOLD } else { PAGES });
        c.picture(
            x,
            y,
            w,
            h,
            &format!("cover/{}", m.dungeons[j]),
            if on { 0xffffff } else { 0xb4b7be },
            255,
        );
        c.zone(x - 5, 552, step - 1, 85, Hit::Chapter(j));
    }
    footer(c, "atlas_hint");
}
fn seats(c: &mut Canvas, m: &Menu) {
    let id = if m.duel {
        c.word("duel")
    } else if m.trip.enabled {
        c.word(&format!("xp_theme_{}", m.trip.theme()))
    } else {
        format!(
            "{} · {}",
            c.localized(
                &format!("chapter_{}", m.dungeon()),
                &m.chapters[m.dungeon].title
            ),
            c.word(if m.hard { "hard" } else { "normal" })
        )
    };
    header(c, &format!("{}   ·   {id}", c.word("team")));
    let count = m.places();
    for i in 0..count {
        let x = if m.duel {
            110 + i as i32 * 364
        } else {
            640 + (i as i32 * 2 - count as i32 + 1) * 182 - 166
        };
        let empty = m.empty(i);
        let active = m.row / 2 == i;
        if active {
            c.round(x - 4, 145, 340, 364, 19, GOLD);
        }
        c.panel("card", x, 149, 332, 356);
        c.round(x + 103, 164, 126, 32, 15, 0x254044);
        c.center(
            x + 166,
            168,
            16,
            CREAM,
            &format!("{}  {}", c.word("seat"), i + 1),
        );
        let name = front::MEMBERS[m.cast[i]];
        let ai = if empty {
            c.word("empty")
        } else if m.slots[i] == 0 {
            c.local_player(m.slots[..i].iter().filter(|&&s| s == 0).count())
        } else {
            c.word(&m.bots[m.slots[i] - 1].name)
        };
        let color = if empty {
            0xa19584
        } else {
            TEAM[m.slots[..i].iter().filter(|&&v| v <= m.bots.len()).count()]
        };
        c.round(x + 96, 207, 140, 140, 70, color);
        c.round(x + 101, 212, 130, 130, 65, 0x2b4549);
        if empty {
            c.center(x + 166, 237, 54, DIM, "+");
        } else {
            c.icon(x + 97, 202, 138, &format!("portrait/{name}"));
        }
        c.zone(
            x + 47,
            192,
            238,
            157,
            Hit::Row(i * 2 + usize::from(!empty), 1),
        );
        arrows(c, m, i * 2, x + 24, 365, 284, &ai);
        if empty {
            c.center(x + 166, 437, 17, 0x886345, &c.word("omit"));
        } else {
            arrows(
                c,
                m,
                i * 2 + 1,
                x + 24,
                426,
                284,
                &format!("{}  ·  {}", c.word("role"), c.word(name)),
            );
        }
    }
    if m.duel {
        duel::card(c, m);
    }
    let time = if m.seconds() == 0 {
        c.word("unlimited")
    } else {
        format!("{} {}", m.seconds(), c.word("seconds"))
    };
    c.words_fit(226, 564, 105, 19, TEAL, &c.word("limit"));
    arrows(c, m, 6, 339, 553, 234, &time);
    let watch = m.duel && m.slots[..2].iter().all(|&s| s > 0);
    button(
        c,
        m,
        7,
        656,
        545,
        384,
        62,
        if watch { "watch_game" } else { "start" },
    );
    let joined = c.pads.active
        && c.pads.connected == [true; 2]
        && m.slots[..m.places()].iter().filter(|&&s| s == 0).count() >= 2;
    footer(
        c,
        if joined {
            "pad_joined"
        } else if m.duel {
            "arena_hint"
        } else {
            "seats_hint"
        },
    );
}
