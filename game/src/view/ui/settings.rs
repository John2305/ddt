use super::*;
pub(super) fn page(c: &mut Canvas, m: &Menu) {
    header(c, &c.word("settings"));
    let p = &m.prefs;
    let code = |v| if v { "enabled" } else { "disabled" };
    for i in 0..10 {
        let x = 102 + (i / 5) as i32 * 562;
        let y = 178 + (i % 5) as i32 * 76;
        let active = i == m.row;
        if i == 9 {
            button(c, m, i, x + 8, y - 3, 493, 54, "controls");
            continue;
        }
        if active {
            c.round(x - 8, y - 8, 531, 62, 10, 0x3e534b);
        }
        c.text(
            x + 9,
            y + 9,
            19,
            if active { GOLD } else { CREAM },
            &c.word(front::OPTIONS[i]),
        );
        if i < 3 {
            let value = p.volume[i];
            let left = x + 180;
            let w = 200;
            c.round(left - 6, y + 13, w + 12, 19, 9, PAGES);
            c.round(
                left,
                y + 17,
                w * value / 100,
                11,
                5,
                if active { GOLD } else { 0x54cbbd },
            );
            c.panel("coin", left + w * value / 100 - 12, y + 10, 25, 25);
            c.center(
                x + 474,
                y + 9,
                18,
                if active { GOLD } else { CREAM },
                &format!("{value}%"),
            );
            c.zone(left - 15, y - 4, w + 30, 54, Hit::Slider(i, left, w));
            for (x, dir, glyph) in [(left - 46, -1, "−"), (left + w + 47, 1, "+")] {
                c.center(x, y + 6, 22, TEAL, glyph);
                c.zone(x - 20, y, 40, 46, Hit::Row(i, dir));
            }
        } else {
            let id = match i {
                3 => code(p.full),
                4 => ["low", "normal", "high"][p.quality as usize],
                5 => code(p.shake),
                6 => ["slow", "normal", "fast"][p.pace],
                7 => code(p.friendly_ice),
                _ => "zh",
            };
            if i == 8 {
                c.round(x + 182, y, 309, 46, 10, PAGES);
                c.center(x + 336, y + 10, 18, DIM, &c.word(id));
            } else {
                arrows(c, m, i, x + 182, y, 309, &c.word(id));
            }
        }
    }
    button(c, m, 10, 498, 569, 284, 55, "return");
    footer(c, "settings_hint");
}

pub(super) fn bindings(c: &mut Canvas, m: &Menu) {
    header(c, &c.word("controls"));
    for (i, label) in front::COMMANDS.iter().enumerate() {
        let x = 115 + (i / 9) as i32 * 553;
        let y = 149 + (i % 9) as i32 * 45;
        let active = i == m.row;
        c.round(x, y, 485, 39, 8, if active { 0x6b4526 } else { PAGES });
        c.text(
            x + 23,
            y + 7,
            17,
            if active { GOLD } else { CREAM },
            &c.word(label),
        );
        let key = m.prefs.keys.key(i);
        c.panel("key", x + 365, y + 3, 89, 33);
        c.center(x + 409, y + 7, 16, DARK, &key);
        c.zone(x, y, 485, 39, Hit::Row(i, 0));
    }
    button(c, m, 17, 675, 509, 473, 40, "defaults");
    button(c, m, 18, 515, 576, 250, 53, "return");
    footer(c, "remap_hint");
    if let Some(i) = m.binding {
        c.hot.clear();
        c.dim(202);
        c.panel("card", 324, 231, 632, 258);
        c.center(640, 264, 21, DARK, &c.word("press_key"));
        c.center(640, 313, 32, 0x793b1f, &c.word(front::COMMANDS[i]));
        c.center(
            640,
            378,
            17,
            0x713625,
            &c.word(if m.bad_key { "bad_key" } else { "swap_note" }),
        );
        c.panel("slot", 550, 425, 180, 39);
        c.center(640, 432, 16, CREAM, &c.word("cancel"));
        c.zone(550, 425, 180, 39, Hit::Key(KeyCode::Escape));
    }
}

pub(super) fn guide(c: &mut Canvas, m: &Menu) {
    header(c, &c.word("manual"));
    let b = &m.prefs.keys;
    let labels = [
        (0, 1, "manual_move", "manual_move_tip", "portrait/post"),
        (2, 3, "manual_aim", "manual_aim_tip", "boost/sight"),
        (4, 4, "manual_fire", "manual_fire_tip", "item/double"),
        (8, 12, "manual_items", "manual_items_tip", "item/damage"),
        (5, 5, "plane", "manual_fly_tip", "box/plane"),
        (7, 7, "manual_read", "manual_read_tip", "portrait/old_tree"),
    ];
    for (i, (a, b2, id, text, pic)) in labels.iter().enumerate() {
        let x = 88 + (i % 3) as i32 * 374;
        let y = 148 + (i / 3) as i32 * 185;
        c.panel("card", x, y, 356, 169);
        c.icon(x + 20, y + 20, 78, pic);
        c.text(
            x + 119,
            y + 21,
            20,
            DARK,
            &format!("{}   {}", i + 1, c.word(id)),
        );
        let keys = (*a..=*b2)
            .map(|j| b.key(j))
            .collect::<Vec<_>>()
            .join(if i == 3 { "   " } else { "  /  " });
        c.round(x + 118, y + 59, 183, 34, 8, 0x21383a);
        centered(c, x + 209, y + 64, 168, 16, GOLD, &keys);
        let line = c.word(text);
        for (j, chars) in line
            .chars()
            .collect::<Vec<_>>()
            .chunks(20)
            .take(2)
            .enumerate()
        {
            c.text(
                x + 23,
                y + 106 + j as i32 * 22,
                15,
                0x643b28,
                &chars.iter().collect::<String>(),
            );
        }
    }
    let chat = (13..17)
        .map(|i| format!("{}  {}", b.key(i), c.word(front::COMMANDS[i])))
        .collect::<Vec<_>>()
        .join("      ");
    centered(
        c,
        640,
        525,
        1070,
        17,
        CREAM,
        &format!("{}     {chat}", c.word("signals")),
    );
    button(c, m, 0, 514, 575, 252, 52, "return");
    footer(c, "manual_footer");
}
