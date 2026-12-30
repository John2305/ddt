//! The controls page follows the last input. Switching to keys restores the
//! ordinary binding editor with its saved assignments unchanged.
use super::*;

pub(super) fn diagram(c: &mut Canvas) {
    header(c, &c.word("controls"));
    for (x, rows) in [
        (
            82,
            [
                ("L ← →", "manual_move"),
                ("L ↑ ↓", "pad_fine"),
                ("R", "aim"),
                ("↑ ↓", "pad_one_degree"),
                ("RT", "fire"),
                ("B", "skip"),
                ("Start", "pause_action"),
            ],
        ),
        (
            873,
            [
                ("LB / RB", "pad_tool"),
                ("X", "pad_apply"),
                ("LT", "manual_read"),
                ("Y", "xp_flare"),
                ("A", "pad_play"),
                ("LT + X", "xp_paint"),
                ("View", "xp_journal_short"),
            ],
        ),
    ] {
        for (i, (button, key)) in rows.into_iter().enumerate() {
            let y = 138 + i as i32 * 50;
            c.round(x, y, 325, 46, 10, PAGES);
            keycap(c, x + 7, y + 6, 86, button, 0xffe2a3);
            c.words_fit(x + 103, y + 9, 213, 18, CREAM, &c.word(key));
        }
    }
    gamepad(c);
    for (i, (button, key)) in [("L3", "xp_accel"), ("LB / RB", "pad_pace")]
        .into_iter()
        .enumerate()
    {
        let x = 430 + i as i32 * 206;
        keycap(c, x, 436, 76, button, TEAL);
        c.centered(x + 136, 441, 110, 16, CREAM, &c.word(key));
    }
    c.round(82, 498, 1116, 76, 15, 0x0e272d);
    c.centered(
        640,
        503,
        1030,
        16,
        TEAL,
        &format!("R3    {}", c.word("pad_signal")),
    );
    for (i, (button, key, ink)) in [
        ("A", "help", 0x85e3a5),
        ("X", "attack", 0x8ccaff),
        ("Y", "box", 0xffdb73),
        ("B", "wait", 0xff9a8c),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 99 + i as i32 * 274;
        keycap(c, x, 532, 36, button, ink);
        c.words_fit(x + 46, 536, 218, 16, CREAM, &c.word(key));
    }
    c.panel("sun", 517, 590, 246, 51);
    c.center(640, 600, 21, DARK, &c.word("return"));
    c.zone(517, 590, 246, 51, Hit::Key(KeyCode::Escape));
    footer(c, "pad_guide");
}

fn keycap(c: &mut Canvas, x: i32, y: i32, w: i32, label: &str, ink: Ink) {
    c.round(x, y + 3, w, 33, 8, 0x091b20);
    c.round(x, y, w, 32, 8, ink);
    c.centered(x + w / 2, y + 4, w - 6, 17, 0x202630, label);
}

fn gamepad(c: &mut Canvas) {
    // Rounded shells and thumb wells in the same ink as the equipment tray.
    for (x, trigger, bumper) in [(501, "LT", "LB"), (713, "RT", "RB")] {
        keycap(c, x, 134, 66, trigger, 0xffcd78);
        c.round(x - 10, 173, 86, 50, 18, 0x0c2029);
        c.center(x + 33, 173, 16, CREAM, bumper);
    }
    for (offset, ink) in [(10, 0x091c25), (5, 0x8b653d), (0, 0xffdf9a)] {
        c.round(458, 197 + offset, 364, 169, 69, ink);
        for x in [451, 699] {
            c.round(x, 211 + offset, 130, 190, 65, ink);
        }
    }
    c.round(465, 206, 350, 151, 64, 0x234451);
    for x in [462, 710] {
        c.round(x, 226, 108, 162, 54, 0x234451);
    }
    for (x, y, key) in [(527, 262, "L"), (683, 312, "R")] {
        c.round(x - 36, y - 36, 72, 72, 36, 0xcea865);
        c.round(x - 33, y - 33, 66, 66, 33, 0x0d222a);
        c.round(x - 25, y - 26, 50, 50, 25, 0x466574);
        c.round(x - 22, y - 23, 44, 44, 22, 0x294350);
        c.center(x, y - 15, 20, TEAL, key);
    }
    c.round(592, 283, 20, 60, 6, 0x102330);
    c.round(572, 303, 60, 20, 6, 0x102330);
    c.round(595, 283, 14, 54, 5, 0xaac7c9);
    c.round(575, 303, 54, 14, 5, 0xaac7c9);
    for (x, key) in [(612, "View"), (668, "Start")] {
        c.round(x - 26, 232, 52, 30, 12, 0x102330);
        c.center(x, 236, 14, CREAM, key);
    }
    for (x, y, button, ink) in [
        (753, 304, "A", 0x85e3a5),
        (789, 268, "B", 0xff9a8c),
        (717, 268, "X", 0x8ccaff),
        (753, 232, "Y", 0xffdb73),
    ] {
        c.round(x - 21, y - 19, 42, 43, 21, 0x112732);
        c.round(x - 18, y - 18, 36, 36, 18, ink);
        c.center(x, y - 14, 18, 0x182932, button);
    }
}
