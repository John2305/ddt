use super::*;

mod faces;
use faces::Face;
pub(super) use faces::{find_label, mystery_icon, throw_tip};

const PER_PAGE: usize = 8;

pub(super) fn title(c: &Canvas, v: &Value) -> String {
    match id(&v["choice"]) {
        "event" => perk(c, id(&v["encounter"]["id"])),
        "rest" => word(c, "camp"),
        "upgrade" => word(c, "toolbox"),
        "relic" => word(c, "pick_relic"),
        "toll" => word(c, "toll"),
        "elite" => word(c, "duel"),
        "use" => find_label(c, &v["mystery"]),
        _ => word(c, "pick_card"),
    }
}

fn prompt(c: &Canvas, v: &Value) -> String {
    match id(&v["choice"]) {
        "event" => tip(c, id(&v["encounter"]["id"])),
        "rest" => word(c, "camp_hint"),
        "upgrade" => word(c, "toolbox_hint"),
        "relic" => word(c, "relic_hint"),
        "toll" => word(c, "toll_hint"),
        "elite" => word(c, "duel_hint"),
        "use" if v["mystery"]["identified"] == true => {
            let key = id(&v["mystery"]["card"]);
            word(c, "identified").replace("{0}", &perk(c, key))
        }
        "use" => word(c, "mystery_hint"),
        _ => word(c, "set_hint"),
    }
}

fn medallion(c: &mut Canvas, x: i32, y: i32, face: &Face, r: i32) {
    c.panel("coin", x - r, y - r, 2 * r, 2 * r);
    disc(c, x, y, r - 6, face.tint);
    disc(c, x, y, r - 9, SEA);
    c.icon(x - r, y - r, 2 * r, &face.icon);
    if let Some(swatch) = face.swatch {
        disc(c, x + r * 2 / 3, y + r * 2 / 3, r / 4 + 2, BROWN);
        disc(c, x + r * 2 / 3, y + r * 2 / 3, r / 4, swatch);
    }
}

fn border(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, focus: bool) {
    c.round(x + 1, y + 7, w, h, 19, 0x10192a);
    if focus {
        c.round(x - 5, y - 5, w + 10, h + 10, 21, BRASS);
        c.round(x - 2, y - 2, w + 4, h + 4, 19, PAPER);
    }
    c.panel("card", x, y, w, h);
}

fn card(
    c: &mut Canvas,
    face: &Face,
    rect: [i32; 4],
    index: usize,
    focus: bool,
    local: bool,
    clock: f32,
) {
    let [x, y, w, h] = rect;
    let compact = h < 220;
    if local {
        let lift = if compact { 7 } else { 11 };
        c.zone(x - 4, y - lift, w + 8, h + lift + 4, Hit::Row(index, 0));
    }
    let y = if focus {
        y - if compact { 4 } else { 8 }
    } else {
        y
    };
    border(c, x, y, w, h, focus);
    if compact {
        let name = if focus {
            format!("›  {}", face.name)
        } else {
            face.name.clone()
        };
        if w < 315 {
            medallion(c, x + 49, y + 46, face, 29);
            c.words_fit(x + 88, y + 30, w - 107, 19, BROWN, &name);
            paragraph(
                c,
                [x + 21, y + 78, w - 42, h - 94],
                16,
                0x5e3828,
                &face.tip,
                false,
            );
        } else {
            medallion(c, x + 63, y + h / 2, face, 41);
            c.words_fit(x + 119, y + 18, w - 144, 21, BROWN, &name);
            paragraph(
                c,
                [x + 119, y + 55, w - 144, h - 69],
                17,
                0x5e3828,
                &face.tip,
                false,
            );
        }
        return;
    }

    let mid = x + w / 2;
    let bob = if focus {
        ((clock * 2.9).sin() * 3.).round() as i32
    } else {
        0
    };
    medallion(c, mid, y + 85 + bob, face, 58);
    let length = (w / 2 - 107).max(15);
    for side in [-1, 1] {
        let px = mid + side * 81;
        c.round(px.min(px + side * length), y + 83, length, 2, 1, 0xbc8746);
        disc(c, px, y + 84, 4, 0xae6d36);
        if focus {
            disc(c, px, y + 84, 2, BRASS);
        }
    }
    c.centered(mid, y + 151, w - 44, 25, BROWN, &face.name);
    let label_w = (c.width(&face.tag, 16) + 38).clamp(120, w - 42);
    c.round(mid - label_w / 2, y + 197, label_w, 31, 15, NIGHT);
    c.centered(mid, y + 201, label_w - 16, 16, face.tint, &face.tag);
    paragraph(
        c,
        [x + 25, y + 234, w - 50, 95],
        18,
        0x503223,
        &face.tip,
        true,
    );
    if focus {
        for side in [-1, 1] {
            c.center(
                mid + side * (w / 2 - 27),
                y + 14,
                24,
                0x975421,
                if side < 0 { "›" } else { "‹" },
            );
        }
        c.panel("seal", mid - 16, y + h - 23, 32, 32);
    }
}

/// A public school tally appears on every prompt so an event or a costly
/// re-draw never forces the party to remember which set is one card short.
pub(super) fn schools(c: &mut Canvas, v: &Value, y: i32, width: i32, preview: &str) {
    let schools = array(&v["schools"]);
    let span = width / schools.len().clamp(1, 4) as i32;
    c.panel("slate", 47, y, width, 81);
    for (i, value) in schools.iter().take(4).enumerate() {
        let name = id(value);
        let x = 47 + span * i as i32 + 16;
        let n = count(&v["school_counts"][name]);
        if i > 0 {
            c.fill(x - 16, y + 18, 1, 45, 0x436167);
        }
        let tint = shade(name);
        c.icon(x, y + 12, 55, &format!("school/{name}"));
        let total = if n > 3 {
            format!("×{n}")
        } else {
            format!("{n}/3")
        };
        c.words_fit(x + 61, y + 12, span - 144, 18, PAPER, &school(c, name));
        c.centered(x + span - 62, y + 14, 50, 17, tint, &total);
        let pip = (span - 108) / 3;
        for j in 0..3 {
            let left = x + 61 + j * (pip + 4);
            let lead = preview == name && j as usize == n;
            let color = if (j as usize) < n {
                tint
            } else if lead {
                PAPER
            } else {
                0x435a62
            };
            c.round(left, y + 48, pip, 10, 5, color);
            if lead {
                c.round(left + 2, y + 50, pip - 4, 6, 3, 0x203b3a);
            }
        }
    }
}

fn redraw(c: &mut Canvas, v: &Value, index: usize, active: bool, local: bool) {
    if local {
        c.zone(977, 554, 256, 81, Hit::Row(index, 0));
    }
    c.panel(if active { "sun" } else { "slot" }, 977, 554, 256, 81);
    let amount = v["rerolls"].as_u64();
    let name = if let Some(n) = amount {
        word(c, "redraw_left").replace("{0}", &n.to_string())
    } else {
        word(c, "redraw")
    };
    let col = if active { BROWN } else { BRASS };
    c.centered(1105, 562, 225, 21, col, &name);
    c.centered(
        1105,
        597,
        225,
        15,
        if active { BROWN } else { PAPER },
        &word(c, "redraw_tip"),
    );
}

pub(super) fn draw(
    c: &mut Canvas,
    v: &Value,
    options: &[String],
    selected: usize,
    local: bool,
    clock: f32,
) {
    let refresh = options.iter().position(|s| s == "redraw");
    let choices: Vec<_> = options
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != refresh)
        .collect();
    let pages = choices.len().div_ceil(PER_PAGE).max(1);
    let page = choices
        .iter()
        .position(|(i, _)| *i == selected)
        .unwrap_or(0)
        / PER_PAGE;
    let mut line = prompt(c, v);
    if pages > 1 {
        line = format!("{}    ·    {} / {pages}", line, page + 1);
    }
    caption(c, &line);
    let shown = &choices[page * PER_PAGE..choices.len().min((page + 1) * PER_PAGE)];
    let dense = shown.len() > 3;
    let columns = if dense {
        shown.len().div_ceil(2)
    } else {
        shown.len()
    }
    .max(1);
    let width = if dense { 1194 } else { 1128 };
    let span = (width / columns as i32).min(if dense { 493 } else { 423 });
    let height = if dense { 176 } else { 351 };
    let mut preview = String::new();
    for (j, &(index, key)) in shown.iter().enumerate() {
        let row = j / columns;
        let count = (shown.len() - row * columns).min(columns) as i32;
        let x = (W - span * count) / 2 + (j % columns) as i32 * span;
        let y = if dense { 160 + 191 * row as i32 } else { 175 };
        let focus = local && selected == index;
        let face = Face::for_choice(c, v, key);
        if focus {
            preview.clone_from(&face.school);
        }
        let margin = if dense { 8 } else { 14 };
        card(
            c,
            &face,
            [x + margin, y, span - margin * 2, height],
            index,
            focus,
            local,
            clock,
        );
    }
    schools(
        c,
        v,
        554,
        if refresh.is_some() { 914 } else { 1186 },
        &preview,
    );
    if let Some(i) = refresh {
        redraw(c, v, i, local && selected == i, local);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn prompts_fit_and_only_local_choices_are_clickable() {
        let _ = crate::tests::duel();
        let mut c = Canvas::new();
        let v = json!({
            "choice": "upgrade", "schools": ["guard", "frost", "blast", "volley"],
            "school_counts": {"guard":3, "frost":1, "blast":2}, "rerolls":2
        });
        let mut options: Vec<_> = ["double", "fork", "damage", "ice", "heal", "plane", "double"]
            .map(str::to_owned)
            .to_vec();
        options.push("redraw".to_owned());
        for lang in Language::ALL {
            c.change_language(lang);
            for n in 1..=options.len() {
                c.hot.clear();
                c.marks.clear();
                draw(&mut c, &v, &options[..n], n - 1, true, 0.);
                assert_eq!(c.hot.len(), n);
                for (i, &([x, y, w, h], hit)) in c.hot.iter().enumerate() {
                    assert!(matches!(hit, Hit::Row(j, 0) if i == j));
                    assert!(x >= 0 && x + w <= W && y >= 142 && y + h <= 646);
                    for &([a, b, u, v], _) in &c.hot[..i] {
                        assert!(x >= a + u || a >= x + w || y >= b + v || b >= y + h);
                    }
                }
                for mark in &c.marks {
                    let Some(line) = mark.text.as_deref() else {
                        continue;
                    };
                    assert!(!line.contains(['{', '}', '_', '…']), "{lang:?} {line}");
                    assert!(mark.x >= 0 && mark.x + c.width(line, mark.h) <= W);
                }
            }
        }
        c.hot.clear();
        draw(&mut c, &v, &options, 0, false, 0.);
        assert!(c.hot.is_empty());
    }
}
