use super::*;
use crate::actors::motion_id;
use ddt_core::{Game, Unit};

pub fn stage(c: &Canvas, g: &Game) -> String {
    if g.data.expedition.is_some() {
        return journey::stage(c, g);
    }
    let title = if !g.map().title.is_empty() {
        c.localized(&format!("map_{}", g.map().name), &g.map().title)
    } else if g.duel {
        c.word("duel")
    } else {
        c.word(&g.map().name)
    };
    if g.duel {
        title
    } else {
        let n = (g.stage + 1).to_string();
        let key = if g.data.hard {
            "stage_hard"
        } else {
            "stage_normal"
        };
        c.word(key).replace("{0}", &n).replace("{1}", &title)
    }
}
pub(super) fn stage_hint(c: &Canvas, g: &Game) -> String {
    let room = g.map();
    let Some(text) = c.words.get(&format!("tip_{}", room.name)) else {
        return room.hint.clone();
    };
    let mut hint = text.to_owned();
    if g.data.hard && !g.duel {
        for change in &g.data.dungeon.hard {
            if room.hint.contains(&change.hint) {
                hint.push(' ');
                hint.push_str(&c.localized(
                    &format!("extra_{}_{}", change.kind, change.action),
                    &change.hint,
                ));
            }
        }
    }
    hint
}
pub(super) fn acting_skill<'a>(g: &Game, u: &'a Unit, p: Option<&'a Playback>) -> &'a str {
    if let Some(s) = p {
        if let Some(a) = &s.attack {
            if matches!(
                u.kind.as_str(),
                "beetle"
                    | "mudling"
                    | "hob"
                    | "snake"
                    | "bat"
                    | "mimic"
                    | "nymph"
                    | "leprechaun"
                    | "orc"
                    | "warden"
            ) && s.time < a.begin
                && a.skill != "flee"
            {
                return "approaching";
            }
            if u.kind == "mirror" && a.clip == "rock" {
                return "mirror_stone";
            }
            if u.kind == "mudling" && a.clip == "push" {
                return "push";
            }
            return &a.skill;
        }
        if matches!(
            u.kind.as_str(),
            "mudling"
                | "beetle"
                | "crawler"
                | "spark"
                | "hob"
                | "snake"
                | "bat"
                | "mimic"
                | "nymph"
                | "leprechaun"
                | "orc"
                | "warden"
        ) && u.next_move != "flee"
            && s.cues.iter().any(|e| matches!(e.kind(), "walk" | "float"))
        {
            return "approaching";
        }
    }
    if u.kind == "beetle" && u.next_move == "gnaw" {
        // Entering the turn is not a bite. Only the timed attack can
        // announce a hit when there is still ground or a player in the way.
        if p.is_some()
            || g.units
                .iter()
                .find(|v| v.kind == "sprout" && v.alive())
                .is_some_and(|tree| {
                    let dx = tree.x - u.x;
                    let range = g.data.monsters[&u.kind]
                        .moves
                        .iter()
                        .find(|m| m.id == "gnaw")
                        .map_or(0., |m| m.range);
                    dx.abs() > (tree.width + u.width) * 0.5 + range
                        || g.units[..g.seats].iter().any(|v| {
                            v.alive()
                                && (v.y - u.y).abs() < u.height
                                && (v.x - u.x) * dx >= 0.
                                && (v.x - u.x).abs() < dx.abs()
                        })
                })
        {
            return "approaching";
        }
    }
    &u.next_move
}
pub fn move_name(c: &Canvas, g: &Game, u: &Unit, skill: &str) -> String {
    if skill == "gaze" {
        return c.word("open_eyes");
    }
    if skill.is_empty() {
        return c.word("current");
    }
    g.data
        .monsters
        .get(&u.kind)
        .and_then(|m| {
            m.moves
                .iter()
                .find(|a| a.id == skill && !a.title.is_empty())
        })
        .map_or_else(
            || c.word(skill),
            |a| c.localized(&format!("skill_{}_{skill}", u.kind), &a.title),
        )
}
pub fn intent_icon(u: &Unit, id: &str) -> String {
    let id = if id == "approaching" {
        u.next_move.as_str()
    } else {
        id
    };
    format!("intent/{}_{}", u.kind, motion_id(&u.kind, id))
}
pub fn description(c: &Canvas, g: &Game, u: &Unit, skill: &str, announced: i32) -> String {
    if u.human() {
        if !u.alive() {
            return c.word(if super::tactics::orchard::exhausted(g) {
                "no_return"
            } else if g.retries() {
                "respawn_rule"
            } else {
                "ghost_tip"
            });
        }
        if u.status("stone") > 0 {
            return c.word("stone_skip");
        }
        if u.cage > 0 {
            return format!("{} {}  {}", c.word("caged"), u.cage, c.word("cage_tip"));
        }
        if u.frozen {
            return c.word("frozen_tip");
        }
        let mut fields = vec![];
        if let Some(value) = u.counters.get("return").filter(|v| **v > 0) {
            fields.push(format!("{} +{value}", c.word("xp_perk_return_stamp")));
        }
        if u.status("bound") > 0 {
            fields.push(format!("{} {}", c.word("caged"), u.status("bound")));
        }
        for k in tags::statuses(u) {
            fields.push(c.word(match k {
                "tired" => "tired_state",
                "stone" => "as_stone",
                _ => k,
            }));
        }
        fields.extend(u.boosts.iter().map(|id| c.word(id)));
        return if fields.is_empty() {
            c.word("team_tip")
        } else {
            fields.join(" · ")
        };
    }
    if let Some(key) = match u.kind.as_str() {
        "glaze_jar" => Some("kiln_jar"),
        "tide_pan" => Some("harbor_balance_tip"),
        "bell_shell" => Some("harbor_shell"),
        "harbor_lamp" => Some("harbor_lamp"),
        _ => None,
    } {
        return c.word(key);
    }
    if g.retries() && u.passive {
        if matches!(u.kind.as_str(), "flag" | "flag_false") && !super::tactics::orchard::known(g, u)
        {
            return c.word("wind_test");
        }
        if let Some(m) = g.data.monsters[&u.kind].moves.first() {
            return c.localized(&format!("desc_{}_{}", u.kind, m.id), &m.description);
        }
    }
    if !u.alive() && matches!(u.kind.as_str(), "elder" | "younger") {
        return c.word("stop_revive");
    }
    if g.data.expedition.is_some() {
        if skill.starts_with("trench_")
            && let Some(text) = c.words.get(&format!("move_{skill}"))
        {
            if skill == "trench_stop" {
                return c
                    .word("xp_stones")
                    .replace("{0}", &u.status("trench_wait").to_string());
            }
            return text.clone();
        }
        let kind = tags::form(u);
        let ace = usize::from(kind.starts_with("suit_") && u.status("rank") == 1);
        if let Some(note) = c.words.get(&format!("note_{kind}_{ace}"))
            && (kind.starts_with("suit_")
                || kind.starts_with("joker_")
                || kind.starts_with("trench_")
                || kind.starts_with("jack_")
                || kind.starts_with("queen_")
                || kind.starts_with("king_")
                || matches!(kind, "club_leaf" | "winch" | "dazzle_bat" | "wisp"))
        {
            return note.clone();
        }
    }
    let def = &g.data.monsters[&u.kind];
    if let Some(m) = def
        .moves
        .iter()
        .find(|m| m.id == skill && !m.description.is_empty())
    {
        if announced > 0 && matches!(skill, "boulder" | "pebbles") {
            return c
                .word(&format!("move_{skill}"))
                .replace("{0}", &announced.to_string());
        }
        return c.localized(&format!("desc_{}_{}", u.kind, m.id), &m.description);
    }
    if let Some(v) = c.words.get(&format!("move_{skill}")) {
        return v.clone();
    }
    if let Some((idx, v)) = def
        .traits
        .iter()
        .enumerate()
        .find(|(_, m)| !m.description.is_empty())
    {
        return c.localized(&format!("note_{}_{idx}", u.kind), &v.description);
    }
    match u.kind.as_str() {
        "sprout" => return c.word("tree_help"),
        "gate" => return c.word("gate_help"),
        "ice_wall" => return c.word("wall_help"),
        _ => (),
    }
    if u.passive {
        c.word("move_plain")
    } else {
        c.word("basic_attack")
    }
}
pub fn ruler(c: &mut Canvas, g: &Game, h: &Hud) {
    let span = g.ground.span() as i32;
    let ids: Vec<_> = g
        .units
        .iter()
        .enumerate()
        .filter(|(i, _)| crate::expedition::visible(g, *i))
        .filter(|(_, u)| u.human() || u.alive() || matches!(u.kind.as_str(), "elder" | "younger"))
        .collect();
    let columns = if ids.len() > 10 { 2 } else { 1 };
    let count = ids.len().div_ceil(columns).max(1);
    let w = (W - 26) / columns as i32;
    let width = w - 343;
    // Only grow the rows with a long explanation. The rest of the ruler
    // remains visible even on a crowded orchard map.
    let lines = ids
        .iter()
        .map(|(_, u)| description(c, g, u, &u.next_move, u.next_value))
        .collect::<Vec<_>>();
    let mut heights = vec![31.min(246 / count as i32); count];
    for (j, desc) in lines.iter().enumerate() {
        if c.width(desc, 13) > width {
            heights[j % count] = 39;
        }
    }
    let top = H - heights.iter().sum::<i32>() - 29;
    let y = top - 27;
    let mut markers = vec![];
    let above = std::mem::replace(&mut c.layer, Layer::Grid);
    for i in 0..=span {
        // Screen-space projection of a vertical line is straight. Measure the
        // tick at its exact intersection with the baseline, also while zooming.
        let center = c
            .lens
            .project(bevy::prelude::Vec2::new(i as f32, c.lens.focus.y));
        let high = c
            .lens
            .project(bevy::prelude::Vec2::new(i as f32, c.lens.focus.y + 2.8));
        let slope = (high.x - center.x) / (high.y - center.y);
        let along = |v: i32| center.x + (v as f32 - center.y) * slope;
        let top = 151;
        let bottom = y - 6;
        let a = along(top);
        let b = along(bottom);
        let x = b.round() as i32;
        if !(8..W - 8).contains(&x) {
            continue;
        }
        let len = c.marks.len();
        c.line(a, top as f32, b - a, (bottom - top) as f32, 1, 0xfff7cf);
        if c.marks.len() > len {
            c.marks[len].opacity = 112;
        }
        markers.push((i, x));
    }
    c.layer = above;
    c.round(8, y - 6, W - 16, 34, 9, INK);
    for (i, x) in markers {
        c.fill(x, y - 6, 2, if i % 5 == 0 { 11 } else { 7 }, GOLD);
        c.center(
            x,
            y + 2,
            14,
            if i % 5 == 0 { GOLD } else { LIGHT },
            &i.to_string(),
        );
    }
    let hint = if g.data.expedition.is_some() {
        journey::hint(c, g, h)
    } else if g.map().hint.is_empty() {
        c.word("guide_duel")
    } else {
        stage_hint(c, g)
    };
    let summary = format!("{}   ·   {hint}", stage(c, g));
    let (first, second) = c.pair(&summary, W - 380, 16);
    let height = if second.is_empty() { 40 } else { 52 };
    c.round(14, 107, W - 28, height, 11, INK);
    let origin_id = if crate::expedition::visible(g, g.current) {
        g.current
    } else {
        g.units[..g.seats].iter().position(Unit::alive).unwrap_or(0)
    };
    let who = tags::name(c, h, g, origin_id);
    c.round(21, 111, 290, 32, 9, 0x594124);
    c.words_fit(
        33,
        115,
        268,
        16,
        GOLD,
        &c.word("ruler_origin").replace("{0}", &who),
    );
    if second.is_empty() {
        c.words_fit(328, 113, W - 361, 18, LIGHT, first);
    } else {
        c.words_fit(328, 109, W - 361, 16, LIGHT, first);
        c.words_fit(328, 131, W - 361, 16, LIGHT, second);
    }
    if g.data.expedition.is_some() {
        let v = crate::expedition::view(g);
        if v["strata"]["deep"] == true && !v["hand"].is_object() && y > 250 {
            c.round(14, 165, W - 28, 35, 9, INK);
            c.words_fit(27, 172, 149, 15, GOLD, &c.word("xp_ruler_trench"));
            for (j, size) in ["small", "mid", "large"].iter().enumerate() {
                c.centered(
                    350 + 355 * j as i32,
                    172,
                    343,
                    15,
                    LIGHT,
                    &c.word(&format!("xp_trench_{size}")),
                );
            }
        }
    }
    c.panel("slate", 8, top, W - 16, H - top - 5);
    for (j, (i, u)) in ids.iter().enumerate() {
        let x = 16 + (j / count) as i32 * w;
        let base = top + 12 + heights[..j % count].iter().sum::<i32>();
        let row = heights[j % count];
        let y = base + (row - 29) / 2;
        let sz = 15.min(row - 4).max(11);
        let origin = *i == origin_id;
        if origin {
            c.round(x + 3, base, w - 6, row, 5, 0x594124);
            c.fill(x + 3, base + 2, 3, row - 4, GOLD);
        } else if j % 2 == 0 {
            c.round(x + 3, base, w - 6, row, 5, 0x304343);
        }
        let ink = battle::tint(g, *i);
        c.icon(x + 5, y, 29, &battle::icon(g, h, *i));
        let title = tags::name(c, h, g, *i);
        c.words_fit(x + 40, y + 4, 111, sz, ink, &title);
        let hp = tactics::chambers::counter(c, u)
            .unwrap_or_else(|| format!("{} / {}", u.hp.max(0), u.hp_max));
        c.words_fit(x + 163, y + 4, 81, sz, LIGHT, &hp);
        let dx = u.x - g.units[origin_id].x;
        let dir = if dx < -0.05 {
            "←"
        } else if dx > 0.05 {
            "→"
        } else {
            ""
        };
        let d = dx.abs();
        let distance = if origin {
            c.word("ruler_zero")
        } else {
            format!("{dir}{d:.1}{}", c.word("distance"))
        };
        c.words_fit(
            x + 249,
            y + 4,
            68,
            sz,
            if origin { GOLD } else { 0xd2cbb3 },
            &distance,
        );
        if row >= 39 && c.width(&lines[j], 13) > width {
            let (a, b) = c.pair(&lines[j], width, 13);
            c.words_fit(x + 325, base, width, 14, 0xd9e8df, a);
            c.words_fit(x + 325, base + 18, width, 14, 0xd9e8df, b);
        } else {
            c.words_fit(x + 325, y + 4, width, sz, 0xd9e8df, &lines[j]);
        }
    }
}
pub fn error(c: &mut Canvas, e: &str) {
    c.dim(202);
    let mut lines = vec![];
    for line in e.lines() {
        let mut word = String::new();
        let mut width = 0;
        for letter in line.chars() {
            let d = c.width(&letter.to_string(), 19);
            if d + width > 927 {
                lines.push(std::mem::take(&mut word));
                width = 0;
            }
            word.push(letter);
            width += d;
        }
        lines.push(word);
    }
    if lines.len() > 10 {
        let rest = lines.split_off(lines.len() - 5);
        lines.truncate(4);
        lines.push("…".into());
        lines.extend(rest);
    }
    let height = (lines.len() as i32).max(1) * 28 + 46;
    let panel = height + 194;
    let top = (H - panel) / 2 + 12;
    c.panel("slate", 92, top, 1096, panel);
    c.panel("wood", 387, top - 28, 506, 76);
    let settings = e.starts_with("ddt.local.json");
    let replay =
        !settings && (e.contains("replays/") || e.contains("replays\\") || e.contains(".json  "));
    let title = if settings {
        "error_settings"
    } else if replay {
        "error_replay"
    } else {
        "error_title"
    };
    c.centered(W / 2, top - 9, 458, 27, 0xfff1cf, &c.word(title));
    c.round(141, top + 78, 998, height, 12, 0x102328);
    let mut y = top + 99;
    for line in lines {
        c.text(176, y, 19, LIGHT, &line);
        y += 28;
    }
    let hint = if settings {
        "settings_readonly"
    } else if replay {
        "replay_check"
    } else if e.contains("unknown field") {
        "unknown_field"
    } else {
        "error_hint"
    };
    c.centered(W / 2, top + panel - 91, 980, 19, 0xffda89, &c.word(hint));
    c.center(
        W / 2,
        top + panel - 54,
        17,
        0xcde2d0,
        &c.word(if settings || replay {
            "dismiss_error"
        } else {
            "dismiss"
        }),
    );
}

#[test]
fn guardians_show_damage_for_the_actual_party() {
    let _ = crate::tests::duel();
    let (client, _, _) = crate::capture::scene("foe", "temple", 2).unwrap();
    let g = client.mode.as_ref().unwrap().game();
    for kind in ["elder", "younger"] {
        let u = g.units.iter().find(|u| u.kind == kind).unwrap();
        let value = u.next_value;
        let desc = description(&client.canvas, g, u, &u.next_move, value);
        assert!(
            value > 0 && desc.contains(&value.to_string()),
            "{kind} {value} {desc}"
        );
    }
}

#[test]
fn beetle_announces_only_a_live_bite() {
    let _ = crate::tests::duel();
    let (client, _, _) = crate::capture::scene("gnaw", "temple", 1).unwrap();
    let mut g = client.mode.as_ref().unwrap().game().clone();
    let i = g.units.iter().position(|u| u.kind == "beetle").unwrap();
    let tree = g.units.iter().find(|u| u.kind == "sprout").unwrap().x;
    g.units[i].next_move = "gnaw".into();
    g.units[i].x = tree - 5.;
    assert_eq!(acting_skill(&g, &g.units[i], None), "approaching");
    g.units[i].x = tree - 0.2;
    assert_eq!(acting_skill(&g, &g.units[i], None), "gnaw");
    g.units[0].x = tree - 0.1;
    g.units[0].y = g.units[i].y;
    assert_eq!(acting_skill(&g, &g.units[i], None), "approaching");
}
