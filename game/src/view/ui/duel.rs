use super::*;

pub(super) fn card(c: &mut Canvas, m: &Menu) {
    let Some(arena) = m.arenas.get(m.arena) else {
        return;
    };
    if m.row == 4 || m.row == 5 {
        c.round(834, 145, 340, 364, 19, GOLD);
    }
    c.panel("card", 838, 149, 332, 356);
    let title = if m.arena == 0 {
        c.word("random_arena")
    } else {
        c.localized(&format!("map_{}", arena.id), &arena.title)
    };
    let hint = if m.arena == 0 {
        c.word("random_tip")
    } else {
        c.localized(&format!("tip_{}", arena.id), &arena.hint)
    };
    let (sky, ground, rim) = match arena.id.as_str() {
        "isles" => (0x3c659f, 0x7798be, 0xe1f6ff),
        "steps" => (0x45656b, 0xd98644, 0xffdd88),
        "pillars" => (0x463869, 0xae7e9d, 0xe5ac77),
        "bowl" => (0x9a5361, 0xe0874b, 0xffcb80),
        _ => {
            if m.arena == 0 {
                (0x357b84, 0xa96840, 0xbbea79)
            } else {
                (0xd68872, 0x834632, 0xbbea79)
            }
        }
    };
    c.round(866, 174, 276, 111, 10, sky);
    if m.arena == 0 {
        for (i, (x, y, n, tilt)) in [(944, 224, 1, -8), (1004, 230, 3, 8), (1064, 224, 4, -8)]
            .into_iter()
            .enumerate()
        {
            let ink = [TEAM[0], GOLD, TEAM[2]][i];
            c.round(x - 22, y - 20, 44, 44, 10, INK);
            c.round(x - 22, y - 24, 44, 44, 10, ink);
            for (dx, dy) in [(-10, -10), (10, 10), (10, -10), (-10, 10), (0, 0)]
                .into_iter()
                .take(n & !1)
                .chain((n % 2 == 1).then_some((0, 0)))
            {
                c.round(x + dx - 4, y + dy - 6, 8, 8, 4, INK);
            }
            c.fill(x + tilt - 6, y + 29, 12, 2, ink);
        }
    } else {
        if arena.id != "steps" {
            c.round(937, 182, 25, 25, 13, 0xffe49b);
        }
        if arena.id == "pillars" {
            c.round(946, 179, 23, 23, 11, sky);
            for (x, y) in [(973, 200), (1054, 187), (1081, 201), (1020, 184)] {
                c.round(x, y, 4, 4, 2, 0xffecc0);
            }
        } else {
            c.round(943, 199, 51, 6, 3, 0xf2e7c8);
            c.round(1050, 193, 65, 6, 3, 0xf2e7c8);
            c.round(1062, 190, 25, 7, 3, 0xf2e7c8);
        }
        for (i, &(surface, base, stone)) in arena.profile.iter().enumerate() {
            let (top, base, stone) = (surface as i32, base as i32, stone as i32);
            if top <= base {
                continue;
            }
            let x = 866 + i as i32 * 3;
            c.fill(x, 283 - top, 3, top - base, ground);
            if stone > 0 {
                c.fill(x, 283 - stone, 3, stone, 0x383943);
            }
            c.fill(
                x,
                283 - top,
                3,
                3,
                if stone == top { 0xa2aac1 } else { rim },
            );
            if i == 17 || i == 74 {
                c.round(x - 6, 267 - top, 13, 13, 6, INK);
                c.round(x - 4, 269 - top, 9, 9, 5, TEAM[usize::from(i == 74)]);
            }
        }
    }
    let (l, r) = c.pair(&hint, 281, 15);
    for (i, line) in [l, r].iter().enumerate() {
        centered(c, 1004, 298 + i as i32 * 23, 286, 15, DARK, line);
    }
    arrows(c, m, 4, 862, 365, 284, &title);
    arrows(
        c,
        m,
        5,
        862,
        426,
        284,
        &c.word(front::Series::new(m.goal).key()),
    );
}
