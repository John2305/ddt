//! Choose a theme, share a seed, or resume a saved route.
use super::*;

fn multiplier(t: &front::Trip) -> String {
    let score = 10 + t.points();
    format!("×{}.{:01}", score / 10, score % 10)
}

pub(super) fn depart(c: &mut Canvas, m: &Menu, clock: f32) {
    let t = &m.trip;
    let id = t.theme();
    header(c, &c.word("expedition"));
    let cover = match id {
        "letters" => "exp_letters",
        "mixed" => "expedition",
        "suits" => "suits",
        _ => id,
    };
    c.panel("wood", 87, 144, 646, 379);
    c.picture(106, 162, 608, 342, &format!("cover/{cover}"), 0xffffff, 255);
    let y = 169 + (clock.sin() * 2.).round() as i32;
    c.round(121, y, 179, 36, 17, 0x10212a);
    c.icon(122, y - 3, 42, "route/current");
    c.centered(
        227,
        y + 5,
        122,
        18,
        GOLD,
        &format!("{}   /   {}", t.index + 1, t.themes.len()),
    );
    c.round(121, 415, 578, 74, 12, 0x10212a);
    let text = c.word(&format!("xp_theme_{id}_tip"));
    let (a, b) = c.pair(&text, 539, 19);
    c.words_fit(141, if b.is_empty() { 439 } else { 425 }, 539, 19, CREAM, a);
    if !b.is_empty() {
        c.words_fit(141, 453, 539, 19, CREAM, b);
    }
    for (x, d, arr) in [(119, -1, "‹"), (654, 1, "›")] {
        c.round(x, 286, 46, 73, 12, PAGES);
        c.center(x + 23, 286, 46, GOLD, arr);
        c.zone(x, 282, 46, 82, Hit::Row(0, d));
    }
    let count = t.themes.len() as i32;
    for i in 0..count {
        let x = 410 + (2 * i - count + 1) * 15;
        let active = i as usize == t.index;
        let w = if active { 22 } else { 11 };
        c.round(
            x - w / 2,
            530,
            w,
            9,
            5,
            if active { GOLD } else { 0x507275 },
        );
    }
    let hint = c.word("xp_rules");
    let (a, b) = c.pair(&hint, 609, 17);
    c.words_fit(106, 564, 609, 17, TEAL, a);
    c.words_fit(106, 589, 609, 17, TEAL, b);
    let x = 768;
    let w = 414;
    c.text(x, 139, 17, TEAL, &c.word("xp_destination"));
    arrows(c, m, 0, x, 169, w, &c.word(&format!("xp_theme_{id}")));
    c.text(x, 233, 17, TEAL, &c.word("xp_seed"));
    let seed = t
        .seed()
        .map_or_else(|| c.word("xp_random"), |n| n.to_string());
    arrows(c, m, 1, x, 262, w, &seed);
    if m.row == 1 {
        c.words_fit(x, 311, w, 15, GOLD, &c.word("xp_type"));
    } else {
        c.words_fit(x, 311, w, 15, DIM, &c.word("xp_share"));
    }
    let highlight = if m.row == 2 { GOLD } else { 0x467272 };
    c.round(x, 349, w, 69, 12, highlight);
    c.round(
        x + 2,
        351,
        w - 4,
        65,
        10,
        if m.row == 2 { 0x603622 } else { PAGES },
    );
    c.icon(x + 10, 355, 55, "route/elite");
    c.words_fit(x + 74, 357, w - 184, 19, CREAM, &c.word("xp_curses"));
    c.words_fit(
        x + 74,
        383,
        w - 164,
        15,
        TEAL,
        &format!(
            "{} / {}   ·   {} {}",
            t.chosen.len(),
            t.curses.len(),
            t.points(),
            c.word("xp_points")
        ),
    );
    c.centered(x + w - 59, 366, 93, 25, GOLD, &multiplier(t));
    c.zone(x, 349, w, 69, Hit::Row(2, 0));
    button(c, m, 3, x, 445, w, 61, "build_team");
    if t.saves.is_empty() {
        c.icon(x + 3, 540, 53, "route/camp");
        let msg = c.word("xp_save_tip");
        let (a, b) = c.pair(&msg, w - 72, 17);
        c.words_fit(x + 65, 541, w - 72, 17, DIM, a);
        c.words_fit(x + 65, 567, w - 72, 17, DIM, b);
    } else {
        let seed = t.saves[t.bookmark]
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.rsplit('-').next())
            .unwrap_or("?");
        c.words_fit(
            x,
            522,
            w - 10,
            16,
            TEAL,
            &format!("{}  {seed}", c.word("xp_seed")),
        );
        for (dir, at, label) in [(-1, x, "‹"), (1, x + w - 42, "›")] {
            c.round(at, 553, 42, 53, 10, PAGES);
            c.center(at + 21, 555, 30, GOLD, label);
            c.zone(at, 553, 42, 53, Hit::Row(4, dir));
        }
        button(c, m, 4, x + 51, 553, w - 102, 53, "xp_continue");
        if t.saves.len() > 1 {
            c.center(
                x + w / 2,
                610,
                14,
                DIM,
                &format!("{} / {}", t.bookmark + 1, t.saves.len()),
            );
        }
    }
    footer(c, "xp_nav");
}

pub(super) fn curses(c: &mut Canvas, m: &Menu) {
    let t = &m.trip;
    let n = t.curses.len();
    let rows = n.div_ceil(3).max(1);
    let step = (330 / rows as i32).min(54);
    header(c, &c.word("xp_curses"));
    c.words_fit(
        884,
        96,
        307,
        19,
        GOLD,
        &format!(
            "{}  {}   ·   {} {}",
            t.points(),
            c.word("xp_points"),
            c.word("xp_score"),
            multiplier(t)
        ),
    );
    for (i, (id, points)) in t.curses.iter().enumerate() {
        let x = 97 + (i / rows) as i32 * 368;
        let y = 146 + (i % rows) as i32 * step;
        let picked = t.chosen.contains(id);
        let active = m.row == i;
        if active {
            c.round(x - 3, y - 3, 355, step, 9, GOLD);
        }
        c.round(
            x,
            y,
            349,
            step - 6,
            8,
            if picked {
                0x683135
            } else if active {
                0x673d26
            } else {
                PAGES
            },
        );
        c.round(
            x + 11,
            y + step / 2 - 13,
            20,
            20,
            5,
            if picked { 0xffc05e } else { 0x47636c },
        );
        if picked {
            c.center(x + 21, y + step / 2 - 18, 19, DARK, "×");
        }
        let side = (step - 11).min(39);
        let icon = if id == "heavy" {
            "status/heavy".to_owned()
        } else {
            format!("curse/{id}")
        };
        c.icon(x + 37, y + (step - 6 - side) / 2, side, &icon);
        c.words_fit(
            x + 44 + side,
            y + step / 2 - 16,
            239 - side,
            18,
            if active { GOLD } else { CREAM },
            &c.word(&format!("xp_curse_{id}")),
        );
        c.center(
            x + 310,
            y + step / 2 - 16,
            17,
            if picked { GOLD } else { TEAL },
            &format!("+{points}"),
        );
        c.zone(x, y, 349, step - 5, Hit::Row(i, 0));
    }
    c.round(95, 485, 1085, 70, 10, PAGES);
    let tip = if let Some((id, _)) = t.curses.get(m.row) {
        c.word(&format!("xp_curse_{id}_tip"))
    } else {
        c.word("xp_pick_tip")
    };
    let (a, b) = c.pair(&tip, 1020, 19);
    c.centered(
        640,
        if b.is_empty() { 505 } else { 492 },
        1020,
        19,
        CREAM,
        a,
    );
    if !b.is_empty() {
        c.centered(640, 521, 1020, 19, CREAM, b);
    }
    button(c, m, n, 474, 573, 332, 53, "xp_ready");
    c.panel("key", 953, 580, 205, 40);
    c.centered(1055, 588, 190, 16, DARK, &c.word("xp_clear_curses"));
    c.zone(953, 580, 205, 40, Hit::Key(KeyCode::Backspace));
    footer(c, "xp_pick_nav");
}

/// A complete run on one page. The expanded inventory remains available
/// after defeat, so a player can still inspect a build from a replay.
pub(super) fn summary(c: &mut Canvas, m: &Menu, g: &Game, h: &Hud, report: &Report) {
    let Some(e) = g.data.expedition.as_deref() else {
        return;
    };
    let v = crate::expedition::view(g);
    let won = g.result == Some(0);
    header(
        c,
        &c.word(if won { "xp_victory_run" } else { "xp_lost_run" }),
    );
    let title = c.word(&format!("xp_theme_{}", e.theme));
    let stops = v["route"].as_array().map_or(0, Vec::len);
    let progress = c
        .word("xp_route_total")
        .replace("{0}", &(e.position + 1).to_string())
        .replace("{1}", &stops.to_string());
    let score = g.expedition_score();
    let turn = c.word("numbered_turn").replace("{0}", &g.turn.to_string());
    let risk = c
        .word("xp_risk_count")
        .replace("{0}", &e.curses.len().to_string());
    let points = v["points"]
        .as_u64()
        .unwrap_or_else(|| e.curses.len() as u64 * 2);
    c.round(94, 148, 347, 125, 12, 0x10232c);
    c.panel("coin", 105, 159, 99, 100);
    c.icon(
        117,
        170,
        75,
        if won { "route/boss" } else { "route/current" },
    );
    c.words_fit(214, 157, 207, 16, TEAL, &c.word("xp_total"));
    c.words_fit(214, 178, 207, 33, GOLD, &score.to_string());
    c.words_fit(
        214,
        230,
        207,
        16,
        CREAM,
        &format!("{risk}   ·   ×{}.{:01}", 1 + points / 10, points % 10),
    );
    c.round(452, 148, 730, 125, 12, PAGES);
    c.words_fit(
        475,
        158,
        466,
        18,
        CREAM,
        &format!("{title}   ·   {progress}   ·   {turn}"),
    );
    c.words_fit(
        943,
        160,
        223,
        16,
        TEAL,
        &format!("{}  {}", c.word("xp_seed"), h.seed),
    );
    let total = stops.max(1) as i32;
    let pitch = 680 / total;
    let side = (pitch - 4).clamp(14, 58);
    c.round(477 + pitch / 2, 227, 680 - pitch, 4, 2, 0x3e5960);
    c.round(
        477 + pitch / 2,
        227,
        pitch * e.position as i32,
        4,
        2,
        0xd7ab62,
    );
    for i in 0..stops {
        let x = 477 + pitch * i as i32 + pitch / 2;
        let stop = e.history.get(i).and_then(|id| {
            v["route"][i]
                .as_array()?
                .iter()
                .find(|n| n["id"] == id.as_str())
        });
        if i <= e.position {
            let icon = stop
                .map(super::super::expedition::stop_icon)
                .unwrap_or_else(|| "route/current".into());
            let edge = if i == e.position && !won {
                0xed8262
            } else {
                0xfad487
            };
            c.round(x - side / 2, 229 - side / 2, side, side, side / 2, edge);
            c.round(
                x - side / 2 + 3,
                232 - side / 2,
                side - 6,
                side - 6,
                side / 2,
                0x163440,
            );
            c.icon(x - side / 2, 229 - side / 2, side, &icon);
        } else {
            c.round(x - 7, 222, 14, 14, 7, 0x45626c);
        }
    }
    for (x, w, key) in [
        (212, 194, "member"),
        (387, 150, "damage_total"),
        (520, 99, "healing"),
        (624, 88, "downs"),
    ] {
        c.centered(x, 286, w, 16, TEAL, &c.word(key));
    }
    let step = 204 / g.seats.max(1) as i32;
    for i in 0..g.seats {
        let cy = 317 + step * i as i32 + step / 2;
        c.round(94, cy - step / 2, 576, step - 6, 11, PAGES);
        c.icon(102, cy - 30, 54, &format!("portrait/{}", h.members[i]));
        c.words_fit(165, cy - 27, 149, 19, TEAM[i], &tags::name(c, h, g, i));
        c.words_fit(165, cy, 149, 14, DIM, &h.operator(c, i));
        let row = &g.stats[i];
        for (x, value, tint) in [
            (387, row.damage, GOLD),
            (520, row.healing, 0x88e5ac),
            (624, row.downs as i32, CREAM),
        ] {
            c.centered(x, cy - 19, 103, 22, tint, &value.to_string());
        }
    }
    let level = c.word("xp_team_level").replace("{0}", &e.level.to_string());
    c.words_fit(
        697,
        286,
        456,
        16,
        TEAL,
        &format!(
            "{level}     ·     {} ×{}     ·     {} ×{}",
            c.word("xpo_card"),
            e.cards.len(),
            c.word("xp_relics"),
            e.relics.len()
        ),
    );
    c.round(684, 317, 498, 199, 11, PAGES);
    for (i, name) in e.schools.iter().take(4).enumerate() {
        let x = 748 + i as i32 * 123;
        c.icon(x - 25, 320, 50, &format!("school/{name}"));
        let n = e.school_counts.get(name).copied().unwrap_or_default();
        c.centered(
            x,
            369,
            114,
            15,
            if n >= 3 { GOLD } else { CREAM },
            &format!("{} ×{n}", c.word(&format!("xp_school_{name}"))),
        );
        for pip in 0..3 {
            c.round(
                x - 37 + pip * 26,
                397,
                22,
                6,
                3,
                if pip < n as i32 { GOLD } else { 0x375056 },
            );
        }
    }
    let stride = (472 / e.relics.len().max(1) as i32).min(112);
    if e.relics.is_empty() {
        c.center(933, 445, 17, DIM, &c.word("xp_no_relic"));
    }
    for (i, id) in e.relics.iter().enumerate() {
        let x = 933 + (2 * i as i32 + 1 - e.relics.len() as i32) * stride / 2;
        let size = (stride - 5).clamp(12, 54);
        c.icon(x - size / 2, 438 - size / 2, size, &format!("relic/{id}"));
        if stride > 53 {
            let name = c.word(&format!("xp_perk_{id}"));
            let (a, b) = c.pair(&name, stride - 6, 14);
            c.centered(
                x,
                if b.is_empty() { 480 } else { 469 },
                stride - 6,
                15,
                CREAM,
                a,
            );
            if !b.is_empty() {
                c.centered(x, 490, stride - 6, 15, CREAM, b);
            }
        }
    }
    if let Some(best) = &report.totals.best {
        let owner = tags::name(c, h, g, best.before.current);
        c.centered(
            640,
            531,
            1040,
            18,
            GOLD,
            &format!(
                "{}    ·    {owner}    ·    {}°    ·    {} {}    ·    {} {}",
                c.word("highlight"),
                best.angle,
                c.word("power"),
                best.power,
                c.word("damage_total"),
                best.value
            ),
        );
        button(c, m, 0, 143, 577, 311, 54, "replay_best");
    }
    button(
        c,
        m,
        1,
        480,
        577,
        320,
        54,
        if h.replay { "rewind" } else { "xp_start_over" },
    );
    button(c, m, 2, 826, 577, 311, 54, "home");
    if report.saved {
        c.round(119, 670, 646, 36, 17, 0x0c2029);
        c.centered(442, 676, 620, 16, CREAM, &c.word("saved_replay"));
    }
    super::super::expedition::journal_button(
        c,
        h,
        if report.saved { 785 } else { 452 },
        666,
        false,
    );
}
