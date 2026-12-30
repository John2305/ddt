use super::*;

pub(super) fn archive(c: &mut Canvas, m: &Menu) {
    header(c, &c.word("replays"));
    let n = m.files.len();
    let start = m.row.saturating_sub(3).min(n.saturating_sub(7));
    c.text(150, 150, 18, TEAL, &c.word("local_replays"));
    c.center(
        1060,
        150,
        17,
        DIM,
        &format!("{} / {}", (m.row + 1).min(n), n),
    );
    if n == 0 {
        c.icon(578, 229, 124, "boost/sight");
        c.center(640, 374, 22, CREAM, &c.word("archive_empty"));
        c.center(640, 418, 17, DIM, &c.word("archive_ends"));
    }
    for (i, recording) in m.files.iter().enumerate().skip(start).take(7) {
        let y = 190 + (i - start) as i32 * 51;
        let active = i == m.row;
        c.round(144, y, 992, 46, 8, if active { 0x804a27 } else { PAGES });
        c.text(166, y + 10, 17, TEAL, &format!("{:02}", i + 1));
        let name = recording.name.trim_end_matches(".json");
        let tint = if active { GOLD } else { LIGHT };
        if let Some((description, detail)) = recording.label(c, m) {
            c.words_fit(231, y + 9, 443, 18, tint, description);
            let value = detail.unwrap_or_else(|| format!("{}   {name}", c.word("legacy_file")));
            c.words_fit(
                685,
                y + 11,
                342,
                16,
                if active { CREAM } else { DIM },
                &value,
            );
        } else {
            c.words_fit(231, y + 8, 759, 19, tint, name);
        }
        c.words_fit(1040, y + 9, 90, 18, CREAM, &c.word("view_replay"));
        c.zone(144, y, 992, 46, Hit::Row(i, 0));
    }
    if n > 7 {
        for (code, y, s) in [(KeyCode::ArrowUp, 190, "↑"), (KeyCode::ArrowDown, 495, "↓")] {
            c.panel("key", 1147, y, 42, 44);
            c.center(1168, y + 6, 19, DARK, s);
            c.zone(1147, y, 42, 44, Hit::Key(code));
        }
    }
    button(c, m, n, 514, 574, 252, 53, "return");
    footer(c, "replay_hint");
}

pub(crate) fn result(c: &mut Canvas, m: &Menu, g: &Game, h: &Hud, report: &Report) {
    let Some(outcome) = g.result else { return };
    if g.data.expedition.is_some() {
        trip::summary(c, m, g, h, report);
        return;
    }
    let series = h.series.scored(outcome);
    let between = g.duel && !series.finished();
    let title = if !g.duel {
        c.word(if outcome == 0 { "win" } else { "loss" })
    } else if outcome == 2 {
        c.word("draw")
    } else {
        format!(
            "{}   {}",
            tags::name(c, h, g, outcome),
            c.word(if between {
                "won_round"
            } else if series.goal > 1 {
                "won_match"
            } else {
                "winner"
            })
        )
    };
    header(c, &title);
    if g.retries() {
        super::super::tactics::orchard::score(c, g);
    }
    let line = if g.duel {
        format!(
            "{}     ·     {}     ·     {}",
            info::stage(c, g),
            c.word(h.series.key()),
            c.word("duel_round")
                .replace("{0}", &h.series.round().to_string())
        )
    } else {
        let n = g.stage + usize::from(outcome == 0);
        let total = g.data.dungeon.stages.len();
        format!(
            "{} · {}     {}   {n} / {total}",
            c.localized(&format!("chapter_{}", m.dungeon()), &g.data.dungeon.title),
            c.word(if g.data.hard { "hard" } else { "normal" }),
            c.word("clear_count")
        )
    };
    let mut overview = format!(
        "{line}      ·      {}",
        c.word("numbered_turn").replace("{0}", &g.turn.to_string())
    );
    if report.new_best {
        overview.push_str(&format!("      ·      {}", c.word("new_best")));
    }
    centered(c, 640, 132, 890, 20, GOLD, &overview);
    for (x, id) in [
        (268, "member"),
        (
            464,
            if g.duel {
                "round_damage"
            } else {
                "damage_total"
            },
        ),
        (628, if g.duel { "round_healing" } else { "healing" }),
        (756, if g.duel { "round_downs" } else { "downs" }),
        (
            978,
            if g.duel {
                "series_points"
            } else {
                "chosen_cards"
            },
        ),
    ] {
        c.centered(
            x,
            184,
            if x == 978 {
                306
            } else if x == 464 {
                155
            } else {
                120
            },
            17,
            TEAL,
            &c.word(id),
        );
    }
    let count = g.seats as i32;
    let row = 255 / count;
    for i in 0..g.seats {
        let y = 217 + i as i32 * row;
        let cy = y + row / 2 - 3;
        c.round(124, y, 1032, row - 7, 11, PAGES);
        c.icon(145, cy - 34, 68, &format!("portrait/{}", h.members[i]));
        c.words_fit(230, cy - 28, 151, 21, TEAM[i], &tags::name(c, h, g, i));
        c.words_fit(230, cy + 4, 151, 15, DIM, &h.operator(c, i));
        let stats = &g.stats[i];
        for (x, n, tint) in [
            (464, stats.damage, GOLD),
            (628, stats.healing, 0x88e5ac),
            (756, stats.downs as i32, CREAM),
        ] {
            c.center(x, cy - 17, 23, tint, &n.to_string());
        }
        if g.duel {
            let score = series.wins[i];
            c.center(978, cy - 35, 29, TEAM[i], &score.to_string());
            for j in 0..series.goal {
                let x = 978 + (2 * j as i32 + 1 - series.goal as i32) * 14;
                c.round(
                    x - 8,
                    cy + 14,
                    16,
                    16,
                    8,
                    if j < score { GOLD } else { 0x46565b },
                );
            }
            continue;
        }
        let chosen = &report.totals.boosts[i];
        if chosen.is_empty() {
            c.center(978, cy - 14, 18, DIM, "—");
        }
        let width = 91.min(328 / chosen.len().max(1) as i32);
        for (j, id) in chosen.iter().enumerate() {
            let x = 978 + (2 * j as i32 + 1 - chosen.len() as i32) * width / 2;
            let label = c.word(id);
            let (a, b) = c.pair(&label, width - 4, 13);
            let side = (if b.is_empty() { 45 } else { 35 }).min(width - 4);
            c.icon(x - side / 2, cy - 34, side, &format!("boost/{id}"));
            if b.is_empty() {
                centered(c, x, cy + 12, width - 4, 14, CREAM, a);
            } else {
                centered(c, x, cy, width - 4, 13, CREAM, a);
                centered(c, x, cy + 16, width - 4, 13, CREAM, b);
            }
        }
    }
    c.round(124, 477, 1032, 66, 10, 0x3b4540);
    c.words_fit(157, 494, 191, 21, GOLD, &c.word("highlight"));
    if let Some(best) = &report.totals.best {
        let name = c.word(h.members[best.before.current]);
        let text = format!(
            "{name}    ·    {}    ·    {}°    ·    {} {}    ·    {} {}",
            c.word("numbered_turn")
                .replace("{0}", &best.before.turn.to_string()),
            best.angle,
            c.word("power"),
            best.power,
            c.word("damage_total"),
            best.value
        );
        c.words_fit(363, 496, 728, 19, CREAM, &text);
    } else {
        c.text(363, 497, 17, DIM, &c.word("no_shot"));
    }
    if report.totals.best.is_some() {
        button(c, m, 0, 154, 573, 296, 56, "replay_best");
    }
    button(
        c,
        m,
        1,
        492,
        573,
        296,
        56,
        if h.replay {
            "rewind"
        } else if between {
            "next_round"
        } else if g.duel && series.goal > 1 {
            "new_match"
        } else {
            "again"
        },
    );
    button(c, m, 2, 830, 573, 296, 56, "home");
    if let Some(left) = report.intermission {
        c.round(376, 667, 528, 40, 20, 0x0c2029);
        let label = c.word("next_wait").replace("{0}", &left.ceil().to_string());
        centered(c, 640, 675, 500, 16, GOLD, &label);
        return;
    }
    footer(
        c,
        if report.saved {
            "saved_replay"
        } else {
            "result_guide"
        },
    );
}
