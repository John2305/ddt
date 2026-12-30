//! A travel chart, the team's draft and a field journal. All three use
//! the same public snapshot as the player, including its masked items.
use super::*;
use ddt_core::Game;
use serde_json::Value;

mod book;
mod offers;
mod route;
pub(crate) use route::stop_icon;

const NIGHT: Ink = 0x101d31;
const SEA: Ink = 0x17364a;
const PAPER: Ink = 0xfff0ce;
const MINT: Ink = 0x90f2dd;
const BRASS: Ink = 0xfdd577;
const ROSE: Ink = 0xff977e;
const FADED: Ink = 0xb6d0d8;
const BROWN: Ink = 0x432923;

fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn id(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn count(v: &Value) -> usize {
    v.as_u64().unwrap_or_default() as usize
}

fn word(c: &Canvas, name: &str) -> String {
    c.word(&format!("xpo_{name}"))
}

fn perk(c: &Canvas, key: &str) -> String {
    c.localized(&format!("xp_perk_{key}"), key)
}

fn tip(c: &Canvas, key: &str) -> String {
    c.localized(&format!("xp_perk_{key}_tip"), "")
}

fn school(c: &Canvas, name: &str) -> String {
    c.localized(&format!("xp_school_{name}"), name)
}

fn shade(name: &str) -> Ink {
    match name {
        "volley" => 0xffd25d,
        "blast" => 0xff7950,
        "guard" => 0x83aeff,
        "dig" => 0xd49d70,
        "frost" => 0x6fe8f6,
        "flight" => 0xca9df7,
        "heal" => 0x77e296,
        _ => BRASS,
    }
}

fn item_icon(key: &str) -> String {
    if key == "plane" {
        "box/plane".into()
    } else {
        format!("item/{key}")
    }
}

fn hazard_icon(c: &Canvas, key: &str) -> String {
    if c.art.get(key).is_some_and(Option::is_none) {
        "route/elite".into()
    } else {
        key.to_owned()
    }
}

fn lines<'a>(c: &Canvas, mut s: &'a str, width: i32, size: i32) -> Vec<&'a str> {
    let mut lines = Vec::new();
    while !s.is_empty() {
        let mut safe = 0;
        let mut cut = s.len();
        let mut prev = ' ';
        let mut used = 0.0;
        for (i, ch) in s.char_indices() {
            // Keep units with their numbers and closing punctuation with
            // the preceding phrase. Long single words can still be split.
            let joined = (prev.is_ascii_alphanumeric() || matches!(prev, '\'' | '’'))
                && (ch.is_ascii_alphanumeric() || matches!(ch, '\'' | '’' | '%' | '°'));
            if !joined && !"，。、！？：,.!?）」』】)]".contains(ch) && !"「『【（([".contains(prev)
            {
                safe = i;
            }
            used += c.advance(ch, size);
            if used > width as f32 && i > 0 {
                cut = if safe > 0 { safe } else { i };
                break;
            }
            prev = ch;
        }
        lines.push(s[..cut].trim_end());
        s = s[cut..].trim_start();
    }
    lines
}

/// Wrap inside a real text box instead of fitting long descriptions onto
/// a single line. A custom dictionary can be longer than the shipped one.
fn paragraph(
    c: &mut Canvas,
    [x, y, w, h]: [i32; 4],
    mut size: i32,
    ink: Ink,
    s: &str,
    centered: bool,
) {
    let (parts, step) = loop {
        let parts = lines(c, s, w, size);
        let step = size * 4 / 3 + 1;
        if parts.len() as i32 * step <= h || size <= 13 {
            break (parts, step);
        }
        size -= 1;
    };
    let keep = (h / step).max(1) as usize;
    let top = if centered {
        y + (h - parts.len().min(keep) as i32 * step) / 2
    } else {
        y
    };
    for (i, line) in parts.iter().take(keep).enumerate() {
        let text = if i + 1 == keep && parts.len() > keep {
            format!("{line}…")
        } else {
            (*line).to_string()
        };
        let at = top + i as i32 * step;
        if centered {
            c.centered(x + w / 2, at, w, size, ink, &text);
        } else {
            c.words_fit(x, at, w, size, ink, &text);
        }
    }
}

fn disc(c: &mut Canvas, x: i32, y: i32, r: i32, color: Ink) {
    c.round(x - r, y - r, 2 * r, 2 * r, r, color);
}

fn band(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, ink: Ink, alpha: u8) {
    let old = c.marks.len();
    c.round(x, y, w, h, r, ink);
    if let Some(m) = c.marks.get_mut(old) {
        m.opacity = alpha;
    }
}

fn header(c: &mut Canvas, v: &Value, h: &Hud, title: &str, is_route: bool) {
    c.layer = Layer::Overlay;
    c.hot.clear();
    c.fill(0, 0, W, H, NIGHT);
    if is_route && v["deck"].is_object() && !array(&v["curses"]).iter().any(|s| s == "blind") {
        c.picture(0, 0, W, H, "cover/suits", 0xffffff, 160);
    } else if is_route {
        c.picture(0, 72, W, 576, "cover/route", 0xffffff, 255);
    } else {
        c.picture(0, 0, W, H, "cover/expedition", 0xffffff, 255);
        c.dim(110);
    }

    band(c, 0, 0, W, 86, 0, NIGHT, 243);
    c.fill(0, 84, W, 2, 0x957550);
    let theme = id(&v["theme"]);
    let name = c.localized(&format!("xp_theme_{theme}"), theme);
    let stop = word(c, "stop")
        .replace("{0}", &(count(&v["position"]) + 1).to_string())
        .replace("{1}", &array(&v["route"]).len().to_string());
    c.words_fit(31, 12, 175, 21, PAPER, &name);
    c.words_fit(31, 44, 175, 17, MINT, &stop);
    c.fill(214, 17, 1, 49, 0x436577);
    let level = word(c, "level").replace("{0}", &count(&v["level"]).to_string());
    let xp = count(&v["xp"]);
    let need = count(&v["need"]).max(1);
    c.words_fit(235, 13, 74, 19, BRASS, &level);
    c.centered(352, 17, 88, 14, FADED, &format!("{xp} / {need}"));
    c.round(235, 49, 157, 8, 4, 0x32495a);
    c.round(235, 49, (157 * xp.min(need) / need) as i32, 8, 4, BRASS);

    c.round(419, 12, 442, 80, 16, 0x101925);
    c.panel("wood", 419, 7, 442, 80);
    c.centered(641, 27, 398, 29, 0x3f201e, title);
    c.centered(640, 24, 398, 29, PAPER, title);

    let party = array(&v["party"]);
    let span = 364 / party.len().clamp(1, 3) as i32;
    for (i, actor) in party.iter().take(3).enumerate() {
        let x = 885 + span * i as i32;
        let hp = count(&actor["hp"]);
        let maximum = count(&actor["hp_max"]).max(1);
        let image = if hp > 0 {
            format!("portrait/{}", h.members[i])
        } else {
            "status/ghost".into()
        };
        c.icon(x, 17, 45, &image);
        c.centered(
            x + 43 + (span - 49) / 2,
            21,
            span - 49,
            16,
            if hp * 3 <= maximum { ROSE } else { PAPER },
            &format!("{hp}/{maximum}"),
        );
        c.round(x + 43, 49, span - 49, 7, 3, 0x365162);
        let fill = (span - 49) * hp.min(maximum) as i32 / maximum as i32;
        c.round(
            x + 43,
            49,
            fill,
            7,
            3,
            if hp * 3 <= maximum { ROSE } else { TEAM[i] },
        );
    }
}

fn caption(c: &mut Canvas, line: &str) {
    let w = (c.width(line, 18) + 66).clamp(340, 1176);
    band(c, 640 - w / 2, 100, w, 41, 19, NIGHT, 225);
    c.centered(640, 107, w - 38, 18, PAPER, line);
}

pub(super) fn journal_button(c: &mut Canvas, h: &Hud, x: i32, y: i32, open: bool) {
    let label = if open {
        c.localized("xp_journal_close", &word(c, "release"))
    } else {
        c.localized("xp_journal_hold", &word(c, "hold"))
    }
    .replace("{0}", &h.key(18));
    c.panel(if open { "active" } else { "slot" }, x, y, 376, 46);
    for page in [x + 18, x + 32] {
        c.round(page, y + 14, 13, 17, 2, PAPER);
        for line in [19, 23] {
            c.fill(page + 3, y + line, 7, 1, BROWN);
        }
    }
    c.fill(x + 39, y + 25, 4, 9, MINT);
    c.centered(x + 206, y + 11, 308, 16, PAPER, &label);
    if !open {
        c.zone(x, y, 376, 46, Hit::Key(KeyCode::KeyI));
    }
}

fn footer(c: &mut Canvas, h: &Hud, hint: &str, journal_pages: Option<usize>) {
    band(c, 0, 648, W, 72, 0, NIGHT, 247);
    c.fill(34, 648, 1212, 2, 0x416173);
    match journal_pages {
        None => {
            c.panel("slot", 34, 662, 164, 46);
            c.key(49, 673, if h.pad { "Start" } else { "Esc" });
            c.centered(136, 672, 94, 17, PAPER, &c.word("pause_action"));
            c.zone(34, 662, 164, 46, Hit::Key(KeyCode::Escape));
            c.centered(525, 672, 614, 17, PAPER, hint);
        }
        Some(n) if n > 1 => {
            if !h.pad {
                c.round(45, 671, 20, 28, 10, MINT);
                c.round(47, 673, 16, 24, 8, NIGHT);
                c.round(53, 676, 4, 8, 2, MINT);
            }
            c.centered(164, 673, 174, 16, MINT, &c.word("xp_page_wheel"));
            c.fill(267, 670, 1, 29, 0x426175);
            c.centered(566, 672, 552, 17, PAPER, hint);
        }
        Some(_) => c.centered(440, 672, 810, 17, PAPER, hint),
    }
    journal_button(c, h, 870, 662, journal_pages.is_some());
}

fn arrows(h: &Hud) -> String {
    format!("{}  {}", h.key(0), h.key(1))
}

pub(super) fn offer(c: &mut Canvas, g: &Game, h: &Hud, clock: f32) {
    let v = crate::expedition::view(g);
    let local =
        !h.watching && !h.replay && h.controllers.get(g.current).is_some_and(String::is_empty);
    let selected = h.card.min(g.options.len().saturating_sub(1));
    let route = v["choice"] == "route";
    let title = if route {
        word(c, "route")
    } else {
        offers::title(c, &v)
    };
    header(c, &v, h, &title, route);
    if route {
        route::draw(c, &v, &g.options, selected, local, clock);
    } else {
        offers::draw(c, &v, &g.options, selected, local, clock);
    }
    let line = if local {
        word(c, "choose").replace("{0}", &arrows(h))
    } else if h.replay {
        c.word("replay_choice")
    } else {
        word(c, "thinking").replace("{0}", &h.operator(c, g.current))
    };
    footer(c, h, &line, None);
}

pub(super) fn pages(g: &Game) -> usize {
    book::page_count(&crate::expedition::view(g))
}

pub(super) fn journal(c: &mut Canvas, g: &Game, h: &Hud, clock: f32) {
    let v = crate::expedition::view(g);
    let n = book::page_count(&v);
    let page = h.journal_page % n;
    let map = page + 1 == n && !array(&v["route"]).is_empty();
    let title = word(c, if map { "route" } else { "journal" });
    header(c, &v, h, &title, map);
    if map {
        route::preview(c, &v, clock);
    } else {
        book::draw(c, g, &v, page);
    }
    let hint = if n > 1 {
        word(c, "turn")
            .replace("{0}", &arrows(h))
            .replace("{1}", &(page + 1).to_string())
            .replace("{2}", &n.to_string())
    } else {
        word(c, "run_only")
    };
    footer(c, h, &hint, Some(n));
}

#[test]
fn expedition_pointer_controls_follow_the_visible_screen() {
    let _ = crate::tests::duel();
    let mut client = Client::load_front();
    let (c, m) = (&mut client.canvas, &mut client.menu);
    m.trip.prepare().unwrap();
    let mut g = Game::new(m.trip.draw(17230).unwrap(), false, 3, 17230);
    let mut h = Hud::new(g.r(), 0);
    h.reset(&g);
    crate::expedition::invalidate();
    offer(c, &g, &h, 0.);
    assert!(matches!(
        c.hit(Vec2::new(100., 685.)),
        Some(Hit::Key(KeyCode::Escape))
    ));
    assert!(matches!(
        c.hit(Vec2::new(1040., 685.)),
        Some(Hit::Key(KeyCode::KeyI))
    ));
    assert!(c.hit(Vec2::new(525., 685.)).is_none());
    h.journal = true;
    journal(c, &g, &h, 0.);
    assert!(c.hot.is_empty());
    h.journal = false;
    g.result = Some(0);
    h.tribute = 3.;
    c.result(m, &g, &h, &Report::default());
    assert!(matches!(
        c.hit(Vec2::new(1130., 665.)),
        Some(Hit::Key(KeyCode::Enter))
    ));
    h.tribute = 0.;
    for (saved, x) in [(false, 640.), (true, 970.)] {
        c.hot.clear();
        let report = Report {
            saved,
            ..Report::default()
        };
        c.result(m, &g, &h, &report);
        assert!(matches!(
            c.hit(Vec2::new(x, 688.)),
            Some(Hit::Key(KeyCode::KeyI))
        ));
        if saved {
            assert!(c.hit(Vec2::new(442., 688.)).is_none());
        }
    }
}
