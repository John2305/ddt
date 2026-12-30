use super::*;
const CREAM: Ink = 0xffedcd;

pub(super) fn entry(c: &mut Canvas, g: &Game, h: &Hud, t: f32) {
    let start = (1. - t / 0.47).max(0.);
    let end = ((t - 1.84) / 0.34).max(0.);
    let shift = ((start * start + end * end) * 247.) as i32;
    let y = 85 - shift;
    let title = info::stage(c, g);
    let format = c
        .word("duel_round")
        .replace("{0}", &h.series.round().to_string());
    let stamp = format!("{}    ·    {format}", c.word(h.series.key()));
    c.panel("wood", 425, y, 430, 100);
    c.center(640, y + 16, 42, 0x3b2113, &title);
    c.center(640, y + 13, 42, CREAM, &title);
    c.round(506, y + 82, 268, 41, 19, 0xbd8554);
    c.round(508, y + 84, 264, 37, 18, INK);
    c.center(640, y + 88, 19, GOLD, &stamp);
    let y = if g.map().name == "bowl" { 552 } else { 507 } + shift;
    let score = h.series.wins;
    c.panel("slate", 310, y, 660, 97);
    for i in 0..2 {
        let (x, name_x, point) = if i == 0 {
            (368, 469, 586)
        } else {
            (912, 811, 694)
        };
        let tint = TEAM[i];
        c.round(x - 37, y + 12, 74, 74, 37, tint);
        c.round(x - 33, y + 16, 66, 66, 33, INK);
        c.icon(x - 34, y + 14, 68, &format!("portrait/{}", h.members[i]));
        c.centered(name_x, y + 30, 130, 23, CREAM, &tags::name(c, h, g, i));
        c.center(point, y + 19, 38, tint, &score[i].to_string());
    }
    c.center(640, y + 31, 23, GOLD, "VS");
    if !g.map().hint.is_empty() {
        let text = &info::stage_hint(c, g);
        let w = (c.width(text, 17) + 58).min(1160);
        c.round(640 - w / 2, y + 110, w, 42, 21, 0x12232b);
        c.words_fit(640 - w / 2 + 29, y + 118, w - 54, 17, CREAM, text);
    }
    let w = c.key(1149, 657, &h.bindings.key(6));
    c.text(1155 + w, 657, 16, LIGHT, &c.word("skip"));
    c.zone(1140, 647, 126, 52, Hit::Key(KeyCode::KeyP));
}
