use super::*;

fn law(name: &str) -> (&'static str, Option<&'static str>) {
    match name {
        "wind" => ("wind", Some("law/reverse_wind")),
        "gravity" => ("gravity", Some("law/half_gravity")),
        "blast" => ("blast", Some("law/double_blast")),
        "exchange" => ("exchange", Some("law/invert_heal")),
        _ => ("normal", None),
    }
}

fn rule(c: &mut Canvas, x: i32, y: i32, code: &str, next: bool) {
    let (key, image) = law(code);
    if let Some(image) = image {
        c.icon(x + 8, y, 24, image);
    } else {
        c.picture(x + 12, y + 1, 15, 22, "cards/back", 0xffffff, 220);
    }
    let tag = word(c, if next { "next" } else { "now" });
    c.words_fit(x + 36, y + 1, 43, 14, if next { SOFT } else { BRASS }, &tag);
    let ink = if code == "exchange" {
        WARN
    } else if next {
        SOFT
    } else {
        BONE
    };
    c.centered(x + 140, y, 118, 16, ink, &word(c, key));
}

fn face(name: &str) -> Option<Card> {
    let (role, suit) = name.split_once('_')?;
    let rank = match role {
        "jack" => 11,
        "queen" => 12,
        "king" => 13,
        _ => return None,
    };
    let suit = SUITS[..4].iter().position(|&s| s == suit)?;
    Some(Card { suit, rank })
}

fn visible(g: &Game, v: &Value) -> Option<usize> {
    let key = v.as_str()?;
    g.units
        .iter()
        .position(|u| u.id == key)
        .filter(|&i| crate::expedition::visible(g, i) && !crate::expedition::anonymous(g, i))
}

fn nose(v: &Value) -> Option<[f64; 2]> {
    let [x, y] = list(&v["nose"]) else {
        return None;
    };
    Some([x.as_f64()?, y.as_f64()?])
}

fn last(v: &Value) -> bool {
    nose(v).is_some()
}

fn colour(g: &Game, v: &Value) -> &'static str {
    if last(v) {
        return "nose";
    }
    let a = visible(g, &v["colored"]);
    let b = visible(g, &v["plain"]);
    if let (Some(a), Some(b)) = (a, b) {
        let dx = g.units[a].x - g.units[b].x;
        if dx.abs() > 0.1 {
            return if dx < 0. { "left" } else { "right" };
        }
    }
    "shared_hp"
}

fn spectrum(c: &mut Canvas, x: i32, y: i32, v: &Value) {
    const COLORS: [Ink; 6] = [0xff6e69, 0xffac58, 0xffdb68, 0x65dfa7, 0x65d5fd, 0xc7a3fc];
    let maximum = number(&v["hp_max"]).max(1);
    let fraction = v["saturation"]
        .as_f64()
        .unwrap_or(number(&v["shared_hp"]) as f64 / maximum as f64)
        .clamp(0., 1.);
    let fill = (192. * fraction).round() as i32;
    c.round(x, y, 192, 6, 3, 0x495967);
    for (i, col) in COLORS.into_iter().enumerate() {
        let offset = 32 * i as i32;
        c.fill(x + offset, y, (fill - offset).clamp(0, 32), 6, col);
    }
    let parts = number(&v["segments"]).clamp(1, 12) as i32;
    for i in 1..parts {
        c.fill(x + 192 * i / parts, y, 2, 6, DEEP);
    }
}

pub(super) fn panel(c: &mut Canvas, g: &Game, v: &Value, expanded: bool, crossing: bool) {
    let (x, y) = if expanded { (102, 164) } else { (1055, 156) };
    super::panel(c, x, y, 210, 89);
    let role = word(c, if crossing { "shared_hp" } else { colour(g, v) });
    let hp = format!("{} / {}", number(&v["shared_hp"]), number(&v["hp_max"]));
    c.words_fit(
        x + 10,
        y + 3,
        89,
        15,
        if last(v) { WARN } else { BRASS },
        &role,
    );
    c.centered(x + 150, y + 4, 101, 14, BONE, &hp);
    spectrum(c, x + 9, y + 26, v);
    if last(v) {
        c.round(x + 11, y + 42, 35, 35, 18, 0x782431);
        c.round(x + 13, y + 43, 31, 30, 15, 0xfa4137);
        c.round(x + 19, y + 48, 9, 7, 4, 0xffcdad);
        let tip = word(c, "aim_nose");
        let (first, second) = c.pair(&tip, 145, 15);
        c.centered(
            x + 126,
            y + if second.is_empty() { 47 } else { 36 },
            145,
            15,
            BONE,
            first,
        );
        c.centered(x + 126, y + 58, 145, 15, BONE, second);
    } else {
        rule(c, x, y + 34, text(&v["rule"]), false);
        rule(c, x, y + 59, text(&v["next_rule"]), true);
    }
    if expanded && !last(v) {
        super::panel(c, x, y + 100, 210, 63);
        let a = face(text(&v["wild"]));
        let b = face(text(&v["next_wild"]));
        let first = if let Some(card) = a {
            word(c, "mask").replace("{0}", &card.name(c))
        } else {
            word(c, "ghost")
        };
        let second = if let Some(card) = b {
            word(c, "next_mask").replace("{0}", &card.name(c))
        } else {
            word(c, "no_mask")
        };
        c.centered(x + 105, y + 106, 191, 15, MINT, &first);
        c.centered(x + 105, y + 132, 191, 14, BONE, &second);
    }
}

/// The target survives the loss of colour on the table itself. The point
/// comes directly from the public nose cue, never from the hidden body.
pub(super) fn target(c: &mut Canvas, g: &Game, v: &Value, clock: f32) {
    let Some(point) = nose(v) else { return };
    if visible(g, &v["colored"]).is_none() {
        return;
    }
    let (x, y) = c.pos(point);
    // The nose has its own hit area, independent of the body's scale.
    let radius = v["nose_radius"]
        .as_f64()
        .filter(|&n| n > 0.)
        .map(|n| c.pos([point[0] + n, point[1]]).0.abs_diff(x).clamp(12, 38) as i32)
        .unwrap_or(15);
    let r = radius + 2 + ((clock * 4.).sin() * 2.).round() as i32;
    if !(r + 4..W - r - 4).contains(&x) || !(155 + r..555 - r).contains(&y) {
        return;
    }
    for i in [-1, 1] {
        for j in [-1, 1] {
            let a = (x + i * r) as f32;
            let b = (y + j * r) as f32;
            for (w, tint) in [(5, 0x541822), (2, 0xff5648)] {
                c.line(a, b, (-i * 9) as f32, 0., w, tint);
                c.line(a, b, 0., (-j * 9) as f32, w, tint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn swapped_jokers_share_the_same_rule_names_and_final_target() {
        assert_eq!(law("exchange").1, Some("law/invert_heal"));
        assert_eq!(law("wind").1, Some("law/reverse_wind"));
        assert_eq!(face("queen_club"), Some(Card { suit: 3, rank: 12 }));
        assert_eq!(face("king_spade"), Some(Card { suit: 0, rank: 13 }));
        assert!(!last(&json!({"nose":null})));
        assert!(!last(&json!({"nose":[]})));
        assert!(!last(&json!({"nose":[2.0,null]})));
        assert!(last(&json!({"nose":[2.0,3.5]})));
        assert_eq!(
            nose(&json!({"nose":[2.0,3.5],"nose_radius":0.7})),
            Some([2., 3.5])
        );
    }
}
