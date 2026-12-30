use super::*;
mod table;

const MUTED_PATH: Ink = 0x748695;
const VISITED: Ink = 0xfdd577;
const STEP: Ink = 0x90f2dd;

/// A hidden row is a single placeholder, even at a fork. At the actual
/// decision the number of buttons is public, but their IDs are opaque.
struct Stop<'a> {
    node: &'a Value,
    x: i32,
    y: i32,
    visited: bool,
    current: bool,
    option: Option<usize>,
}

fn kind(node: &Value) -> &str {
    match id(&node["kind"]) {
        "battle" | "elite" | "rest" | "event" | "boss" | "escape" | "deal" | "court" => {
            id(&node["kind"])
        }
        _ => "hidden",
    }
}

fn icon(name: &str) -> String {
    format!("route/{}", if name == "rest" { "camp" } else { name })
}

fn modifier(node: &Value) -> &str {
    if kind(node) == "hidden" {
        ""
    } else {
        id(&node["modifier"])
    }
}

pub(crate) fn stop_icon(node: &Value) -> String {
    let modifier = modifier(node);
    let kind = kind(node);
    if matches!(modifier, "spade" | "heart" | "diamond" | "club") {
        return if kind == "court" {
            format!("route/palace_{modifier}")
        } else {
            format!("suit/{modifier}")
        };
    }
    if kind == "deal" {
        return "cards/back".into();
    }
    if modifier == "jokers" {
        return "cards/joker_color".into();
    }
    icon(kind)
}

fn label(c: &Canvas, name: &str) -> String {
    if matches!(name, "court" | "deal") {
        return c.word(&format!("xph_{name}"));
    }
    word(
        c,
        if name == "escape" {
            "escape_node"
        } else {
            name
        },
    )
}

fn row_is_hidden(row: &[Value]) -> bool {
    row.is_empty() || row.iter().all(|n| kind(n) == "hidden")
}

fn chart<'a>(v: &'a Value, options: &[String]) -> Vec<Vec<Stop<'a>>> {
    let here = count(&v["position"]);
    let rows = array(&v["route"]);
    let history = array(&v["history"]);
    let span = rows.len().saturating_sub(1).max(1) as i32;
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let row = array(row);
            let next = i == here + 1;
            let hidden = row_is_hidden(row);
            let size = if next && hidden {
                options.len().max(1)
            } else {
                row.len()
            };
            let x = 81 + 1118 * i as i32 / span;
            let lift = ((i as f32 * 1.53 + 0.6).sin() * 12.).round() as i32;
            let pitch = match size {
                0..=2 => 146,
                3 => 102,
                _ => 244 / (size as i32 - 1),
            };
            (0..size)
                .map(|j| {
                    let node = row.get(if hidden { 0 } else { j }).unwrap_or(&Value::Null);
                    let option = if !next || options.is_empty() {
                        None
                    } else if hidden {
                        Some(j)
                    } else {
                        options.iter().position(|s| s == id(&node["id"]))
                    };
                    let visited = i <= here && history.get(i) == Some(&node["id"]);
                    Stop {
                        node,
                        x,
                        y: 305 + lift + (2 * j as i32 + 1 - size as i32) * pitch / 2,
                        visited,
                        current: i == here && visited,
                        option,
                    }
                })
                .collect()
        })
        .collect()
}

fn connect(c: &mut Canvas, a: &Stop<'_>, b: &Stop<'_>, selected: Option<usize>, clock: f32) {
    // Closed exits are not destinations. Keep future lanes in their suit
    // colour and link only neighbouring ranks on the two narrow crossings.
    if a.current
        && b.option.is_none()
        && !b.visited
        && selected.is_some()
        && kind(b.node) != "hidden"
    {
        return;
    }
    if a.node["dungeon"] == "suits"
        && b.node["dungeon"] == "suits"
        && kind(a.node) == "battle"
        && kind(b.node) == "battle"
        && !a.current
        && !b.visited
        && (a.y - b.y).abs() > 106
    {
        return;
    }
    let x = a.x as f32;
    let y = a.y as f32;
    let dx = (b.x - a.x) as f32;
    let dy = (b.y - a.y) as f32;
    if (a.visited && b.visited) || (a.current && b.option.is_some()) {
        let col = if b.visited { VISITED } else { STEP };
        c.line(x, y, dx, dy, 10, 0x0c2032);
        c.line(x, y, dx, dy, 5, col);
        if !b.visited && b.option == selected {
            let t = (clock * 0.72).rem_euclid(1.);
            let px = (x + dx * t).round() as i32;
            let py = (y + dy * t).round() as i32;
            disc(c, px, py, 6, STEP);
            disc(c, px, py, 3, 0xfffdf2);
        }
    } else {
        let d = dx.hypot(dy);
        let steps = (d / 12.).round().max(2.) as i32;
        for j in 1..steps {
            let t = j as f32 / steps as f32;
            if t * d < 20. || (1. - t) * d < 20. {
                continue;
            }
            let px = (x + t * dx).round() as i32;
            let py = (y + t * dy).round() as i32;
            disc(c, px, py, 2, 0x9dbbca);
        }
    }
}

/// The map stacks possible stops vertically, while the cards run across the
/// screen. Use the option index on both, even with two identical room types.
fn badge(c: &mut Canvas, x: i32, y: i32, index: usize, active: bool) {
    disc(c, x, y + 1, 15, NIGHT);
    disc(c, x, y, 12, if active { BRASS } else { STEP });
    c.center(x, y - 11, 16, NIGHT, &(index + 1).to_string());
}
fn station(
    c: &mut Canvas,
    s: &Stop<'_>,
    selected: Option<usize>,
    local: bool,
    dense: bool,
    clock: f32,
) {
    let (x, y) = (s.x, s.y);
    let name = kind(s.node);
    let choice = s.option.is_some();
    let focus = choice && s.option == selected;
    let unseen = name == "hidden" && !choice;
    let r = if dense {
        22
    } else if focus {
        36
    } else if s.current || choice {
        31
    } else if unseen {
        19
    } else if name == "boss" {
        30
    } else {
        26
    };
    let rim = if s.visited {
        VISITED
    } else if choice {
        STEP
    } else {
        MUTED_PATH
    };
    let center = if focus { 0x155764 } else { 0x152c40 };
    if s.visited || choice {
        disc(c, x, y + 4, r + 7, 0x0d2033);
        disc(c, x, y, r + 6, if focus { PAPER } else { rim });
        disc(c, x, y, r + 4, NIGHT);
    }
    disc(c, x, y, r, rim);
    disc(c, x, y, r - 3, center);
    let size = (r * 5 / 3).max(30);
    c.icon(x - size / 2, y - size / 2, size, &stop_icon(s.node));
    if s.current {
        let bob = ((clock * 2.7).sin() * 3.).round() as i32;
        if dense {
            c.icon(x + 8, y - 28 + bob, 31, "route/current");
        } else {
            c.icon(x - 24, y - r - 39 + bob, 48, "route/current");
        }
    } else if s.visited {
        c.icon(x + 5, y + 2, 36, "route/cleared");
    } else if let Some(i) = s.option {
        badge(c, x + r - 7, y - r + 8, i, focus);
    }
    if !unseen && !dense {
        let title = label(c, name);
        let w = (c.width(&title, 15) + 18).clamp(53, 88);
        let top = y + r + 7;
        c.round(x - w / 2, top, w, 24, 10, if focus { MINT } else { NIGHT });
        c.centered(
            x,
            top + 1,
            w - 8,
            15,
            if focus { NIGHT } else { PAPER },
            &title,
        );
    }
    if local && let Some(index) = s.option {
        let h = if dense { 52 } else { 2 * r + 43 };
        c.zone(x - 43, y - r - 8, 86, h, Hit::Row(index, 0));
    }
}

fn location(c: &Canvas, n: &Value) -> String {
    if kind(n) == "hidden" {
        return String::new();
    }
    let area = id(&n["dungeon"]);
    if area == "suits" {
        return if id(&n["modifier"]) == "jokers" {
            c.word("xph_last_laugh")
        } else {
            String::new()
        };
    }
    let name = id(&n["name"]);
    let theme = c.localized(&format!("xp_theme_{area}"), "");
    let room = c.localized(
        &format!("map_{name}"),
        &c.localized(&format!("xpo_{name}"), ""),
    );
    match (theme.is_empty(), room.is_empty()) {
        (false, false) => format!("{theme}  ·  {room}"),
        (true, false) => room,
        (false, true) => theme,
        _ => String::new(),
    }
}

fn detail(c: &mut Canvas, n: &Value, index: usize, x: i32, w: i32, active: bool, local: bool) {
    let name = kind(n);
    let y = if active { 468 } else { 475 };
    let wide = w > 400;
    let left = x + if wide { 125 } else { 22 };
    let text_width = w - (left - x) - 21;
    if local {
        c.zone(x, 463, w, 171, Hit::Row(index, 0));
    }
    c.round(x, y + 5, w, 157, 18, NIGHT);
    if active {
        c.round(x - 4, y - 4, w + 8, 163, 20, MINT);
    }
    c.panel(if active { "card" } else { "slate" }, x, y, w, 155);
    let body = if active { BROWN } else { PAPER };
    if wide {
        disc(
            c,
            x + 67,
            y + 77,
            46,
            if active { 0xc48a42 } else { 0x456564 },
        );
        disc(c, x + 67, y + 77, 43, SEA);
        c.icon(x + 22, y + 32, 90, &stop_icon(n));
        badge(c, x + 97, y + 45, index, active);
    } else {
        badge(c, x + 9, y + 13, index, active);
    }
    let modifier = modifier(n);
    let mut label = label(c, name);
    if !modifier.is_empty() && modifier != "jokers" {
        let extra = c.localized(
            &format!("xpo_mod_{modifier}"),
            &c.localized(&format!("xph_{modifier}"), ""),
        );
        if !extra.is_empty() {
            label = format!("{label}   ·   {extra}");
        }
    }
    if name == "hidden" {
        label = word(c, "blind_lane").replace("{0}", &(index + 1).to_string());
    }
    if active {
        label = format!("›  {label}");
    }
    let title = location(c, n);
    c.words_fit(
        left,
        y + 16,
        text_width,
        22,
        if active { 0x7c3d21 } else { MINT },
        &label,
    );
    if !title.is_empty() {
        c.words_fit(left, y + 49, text_width, 18, body, &title);
    }
    let top = if title.is_empty() { 57 } else { 79 };
    let hint = if modifier == "jokers" {
        c.word("xp_lane_jokers")
    } else if matches!(name, "court" | "deal") {
        c.word(&format!("xph_{name}_tip"))
    } else if name == "elite" && n["dungeon"] == "suits" {
        c.word("xp_lane_ace")
    } else if matches!(modifier, "spade" | "heart" | "diamond" | "club") {
        c.word(&format!("xp_lane_{modifier}"))
    } else {
        word(c, &format!("{name}_tip"))
    };
    paragraph(
        c,
        [left, y + top, text_width, 140 - top],
        17,
        body,
        &hint,
        false,
    );
}

fn paint(c: &mut Canvas, points: &[Vec<Stop<'_>>], focus: Option<usize>, local: bool, clock: f32) {
    for pair in points.windows(2) {
        for a in &pair[0] {
            for b in &pair[1] {
                connect(c, a, b, focus, clock);
            }
        }
    }
    for column in points {
        for stop in column {
            station(c, stop, focus, local, column.len() > 3, clock);
        }
    }
}

pub(super) fn preview(c: &mut Canvas, v: &Value, clock: f32) {
    if v["deck"].is_object() && !array(&v["curses"]).iter().any(|s| s == "blind") {
        table::draw(c, v, &[], None, false, clock);
        return;
    }
    let line = word(c, "preview");
    caption(c, &line);
    paint(c, &chart(v, &[]), None, false, clock);
    band(c, 107, 472, 1066, 62, 21, NIGHT, 231);
    for (i, name) in ["battle", "elite", "rest", "event", "boss", "hidden"]
        .into_iter()
        .enumerate()
    {
        let x = 130 + 173 * i as i32;
        c.icon(x, 478, 50, &icon(name));
        c.words_fit(x + 55, 489, 106, 18, PAPER, &label(c, name));
    }
    offers::schools(c, v, 554, 1186, "");
}

pub(super) fn draw(
    c: &mut Canvas,
    v: &Value,
    options: &[String],
    selected: usize,
    local: bool,
    clock: f32,
) {
    let points = chart(v, options);
    let next = count(&v["position"]) + 1;
    let Some(row) = points.get(next) else { return };
    let concealed = row.first().is_some_and(|p| kind(p.node) == "hidden");
    if v["deck"].is_object() && !concealed && !array(&v["curses"]).iter().any(|s| s == "blind") {
        table::draw(c, v, options, local.then_some(selected), local, clock);
        return;
    }
    let message = if concealed {
        "blind"
    } else if options.len() == 1 {
        "onward"
    } else {
        "fork"
    };
    let line = word(c, message).replace("{0}", &(next + 1).to_string());
    caption(c, &line);
    let focus = local.then_some(selected);
    paint(c, &points, focus, local, clock);
    let page_at = selected / 5 * 5;
    let shown = options.len().saturating_sub(page_at).min(5) as i32;
    let span = 573.min(1212 / shown.max(1));
    for j in 0..shown {
        let i = page_at + j as usize;
        let x = (W - shown * span) / 2 + j * span;
        let n = row
            .iter()
            .find(|s| s.option == Some(i))
            .map_or(&Value::Null, |s| s.node);
        detail(c, n, i, x + 11, span - 22, focus == Some(i), local);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn blind_forks_only_expand_when_they_are_playable() {
        let v = json!({
            "position": 0, "history": ["start"],
            "route": [
                [{"id": "start", "kind": "battle"}],
                [{"id": "", "kind": "hidden"}],
                [{"id": "", "kind": "hidden"}]
            ]
        });
        let r = chart(&v, &["a".into(), "b".into()]);
        assert!(r[0][0].current);
        assert_eq!(r[1].len(), 2);
        assert_eq!(r[1][1].option, Some(1));
        assert!(r[1].iter().all(|s| kind(s.node) == "hidden"));
        assert_eq!(r[2].len(), 1);
        assert_eq!(r[2][0].option, None);
    }

    #[test]
    fn concealed_rooms_cannot_reveal_their_suit_or_law() {
        let hidden = json!({"kind":"hidden","modifier":"spade","dungeon":"suits"});
        assert_eq!(modifier(&hidden), "");
        assert_eq!(stop_icon(&hidden), "route/hidden");
        let boss = json!({"kind":"boss","modifier":"jokers","dungeon":"suits"});
        assert_eq!(stop_icon(&boss), "cards/joker_color");
        let _ = crate::tests::duel();
        let mut c = Canvas::new();
        for language in Language::ALL {
            c.change_language(language);
            c.marks.clear();
            detail(&mut c, &hidden, 0, 100, 540, false, false);
            let tip = word(&c, "hidden_tip");
            assert!(
                c.marks
                    .iter()
                    .any(|m| m.text.as_deref() == Some(tip.as_str()))
            );
            c.marks.clear();
            detail(&mut c, &boss, 0, 100, 540, true, false);
            for line in c.marks.iter().filter_map(|m| m.text.as_deref()) {
                assert!(!line.contains(['{', '}', '_', '…']), "{language:?} {line}");
            }
        }
    }

    #[test]
    fn hot_regions_follow_public_option_order_not_lane_order() {
        let v = json!({
            "position": 0, "history": ["start"],
            "route": [
                [{"id": "start", "kind": "battle"}],
                [{"id": "a", "kind": "battle"}, {"id": "b", "kind": "elite"}]
            ]
        });
        let r = chart(&v, &["b".into(), "a".into()]);
        assert_eq!(r[1][1].option, Some(0));
        assert_eq!(r[1][0].option, Some(1));
        let _ = crate::tests::duel();
        let mut c = Canvas::new();
        draw(&mut c, &v, &["b".into(), "a".into()], 1, true, 0.);
        for number in ["1", "2"] {
            assert_eq!(
                c.marks
                    .iter()
                    .filter(|m| m.text.as_deref() == Some(number))
                    .count(),
                2
            );
        }
    }
}
