use super::*;

const PAGE: usize = 8;

#[derive(Clone, Copy)]
enum Kind {
    Card,
    Relic,
    Upgrade,
    Discovery,
    Curse,
    Wager,
}

/// Inventory order follows the public records. A bottle is recorded even
/// if the party threw it away and consequently gained no card.
fn entries(v: &Value) -> impl Iterator<Item = (Kind, &Value)> {
    // The extra hazard is shown on the wager card before the captain
    // commits. It only belongs in the team's inventory after acceptance.
    let hazard = &v["elite_curse"];
    let wager = (v["wager"] == true
        && v["kind"] == "elite"
        && !id(hazard).is_empty()
        && !array(&v["curses"]).contains(hazard))
    .then_some((Kind::Wager, hazard));
    let permanent = [
        (Kind::Card, "cards"),
        (Kind::Relic, "relics"),
        (Kind::Upgrade, "upgrades"),
        (Kind::Discovery, "journal"),
        (Kind::Curse, "curses"),
    ]
    .into_iter()
    .flat_map(move |(kind, key)| {
        array(&v[key]).iter().filter_map(move |item| {
            if matches!(kind, Kind::Discovery) && item["identified"] != true {
                None
            } else {
                Some((kind, item))
            }
        })
    });
    wager.into_iter().chain(permanent)
}

pub(super) fn page_count(v: &Value) -> usize {
    let map = usize::from(!array(&v["route"]).is_empty());
    (entries(v).count().div_ceil(PAGE) + map).max(1)
}

struct Entry {
    name: String,
    note: String,
    tag: String,
    icon: String,
    tint: Ink,
}

fn describe(c: &Canvas, g: &Game, kind: Kind, value: &Value) -> Entry {
    let key = id(value);
    match kind {
        Kind::Card => {
            // This ID is already in the team's inventory. Never perform
            // catalogue lookups on a draft, flask or scroll appearance.
            let meta = g
                .data
                .expedition
                .as_deref()
                .and_then(|run| run.catalog.card(key));
            let class = meta.map_or("", |card| card.school.as_str());
            let major = meta.is_some_and(|card| card.major);
            let label = if major { "major" } else { "card" };
            Entry {
                name: perk(c, key),
                note: tip(c, key),
                tag: if class.is_empty() {
                    word(c, label)
                } else {
                    format!("{}  ·  {}", school(c, class), word(c, label))
                },
                icon: if class.is_empty() {
                    "status/buff".into()
                } else {
                    format!("school/{class}")
                },
                tint: if major { BRASS } else { shade(class) },
            }
        }
        Kind::Relic => Entry {
            name: perk(c, key),
            note: tip(c, key),
            tag: word(c, "relic"),
            icon: format!("relic/{key}"),
            tint: BRASS,
        },
        Kind::Upgrade => Entry {
            name: c.word(key),
            note: word(c, &format!("upgrade_{key}")),
            tag: word(c, "upgrade"),
            icon: item_icon(key),
            tint: MINT,
        },
        Kind::Discovery => {
            let card = id(&value["card"]);
            let label = offers::find_label(c, value);
            let note = word(c, "discovery_tip")
                .replace("{0}", &tip(c, card))
                .replace("{1}", &offers::throw_tip(c, value));
            Entry {
                name: format!("{label}  ·  {}", perk(c, card)),
                note,
                tag: word(c, "known"),
                icon: offers::mystery_icon(value),
                tint: 0xd2b6ff,
            }
        }
        Kind::Curse | Kind::Wager => Entry {
            name: c.localized(&format!("xp_curse_{key}"), key),
            note: c.localized(&format!("xp_curse_{key}_tip"), ""),
            tag: word(
                c,
                if matches!(kind, Kind::Wager) {
                    "wager"
                } else {
                    "curse"
                },
            ),
            icon: if key == "heavy" {
                "status/heavy".into()
            } else {
                hazard_icon(c, &format!("curse/{key}"))
            },
            tint: ROSE,
        },
    }
}

fn row(c: &mut Canvas, data: &Entry, [x, y, w, h]: [i32; 4]) {
    c.panel("slate", x, y, w, h);
    let radius = (h / 3).min(43);
    let cx = x + radius + 16;
    let cy = y + h / 2;
    disc(c, cx, cy, radius, data.tint);
    disc(c, cx, cy, radius - 2, NIGHT);
    c.icon(cx - radius, cy - radius, 2 * radius, &data.icon);
    let left = cx + radius + 14;
    let right = x + w - 20;
    let label_w = (c.width(&data.tag, 14) + 22).clamp(70, 172);
    c.round(right - label_w, y + 13, label_w, 24, 10, NIGHT);
    c.centered(
        right - label_w / 2,
        y + 15,
        label_w - 10,
        14,
        data.tint,
        &data.tag,
    );
    c.words_fit(
        left,
        y + 10,
        right - left - label_w - 9,
        20,
        PAPER,
        &data.name,
    );
    paragraph(
        c,
        [left, y + 41, right - left, h - 50],
        17,
        0xd5e5e6,
        &data.note,
        false,
    );
}

pub(super) fn draw(c: &mut Canvas, g: &Game, v: &Value, page: usize) {
    offers::schools(c, v, 99, 1186, "");
    let visible: Vec<_> = entries(v).skip(page * PAGE).take(PAGE).collect();
    if visible.is_empty() {
        c.panel("slate", 278, 248, 724, 278);
        c.icon(577, 259, 126, "route/current");
        c.centered(640, 388, 650, 23, BRASS, &word(c, "empty"));
        c.centered(640, 438, 650, 17, PAPER, &word(c, "set_hint"));
        return;
    }
    let cols = if visible.len() <= 4 { 1 } else { 2 };
    let rows = visible.len().div_ceil(cols) as i32;
    let w = if cols == 1 { 841 } else { 586 };
    let h = if rows == 4 { 107 } else { 136 };
    let x = (W - (w + 14) * cols as i32 + 14) / 2;
    let y = 415 - ((h + 6) * rows - 6) / 2;
    for (i, (kind, item)) in visible.into_iter().enumerate() {
        let entry = describe(c, g, kind, item);
        row(
            c,
            &entry,
            [
                x + (i % cols) as i32 * (w + 14),
                y + (i / cols) as i32 * (h + 6),
                w,
                h,
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_extra_hazard_appears_only_for_an_accepted_wager() {
        let mut view = json!({
            "kind":"elite", "elite_curse":"storm", "wager":false,
            "curses":["hefty"], "relics":["coil"]
        });
        assert_eq!(entries(&view).count(), 2);
        view["wager"] = json!(true);
        assert_eq!(entries(&view).count(), 3);
        assert!(matches!(entries(&view).next(), Some((Kind::Wager, id)) if id == "storm"));
        view["kind"] = json!("rest");
        assert_eq!(entries(&view).count(), 2);
        view["relics"] = json!([]);
        assert_eq!(entries(&view).count(), 1);
    }

    #[test]
    fn every_category_counts_and_unidentified_items_stay_out() {
        assert_eq!(page_count(&Value::Null), 1);
        let mut inventory = json!({
            "cards":["one", "two", "three", "major"],
            "relics":["coil"],
            "upgrades":["double"],
            "journal":[{"identified":true},{"identified":false}],
            "curses":["dim"]
        });
        assert_eq!(page_count(&inventory), 1);
        assert_eq!(entries(&inventory).count(), 8);
        inventory["journal"][1]["identified"] = json!(true);
        assert_eq!(page_count(&inventory), 2);
        inventory["route"] = json!([[{"kind":"hidden"}]]);
        assert_eq!(page_count(&inventory), 3);
    }
}
