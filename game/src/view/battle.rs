//! The deck remains fixed when the camera tracks a shot.
use super::*;
use crate::{geo::blend, lens::flight};
use ddt_core::Game;

const CREAM: u32 = 0xfff1d4;
const SOFT: u32 = 0xbad4cf;
const LINE: u32 = 0x19212a;

#[derive(Default)]
pub(super) struct Interface {
    track: Queue,
    offer: cards::Offer,
}

impl Interface {
    pub fn draw(
        &mut self,
        c: &mut Canvas,
        g: &Game,
        h: &Hud,
        play: Option<&Playback>,
        dt: f32,
        clock: f32,
    ) {
        let trip = g.data.expedition.is_some();
        if trip && h.journal && !h.paused {
            super::expedition::journal(c, g, h, clock);
            return;
        }
        if let Some(t) = h.entry {
            self.track = Queue::default();
            self.offer = cards::Offer::default();
            super::duel::entry(c, g, h, t as f32);
            if h.paused {
                pause(c, g, h);
            }
            return;
        }
        if !h.paused && play.is_some_and(Playback::deck_burst) {
            // Let the last wave of colour and the whole deck fill the screen.
            return;
        }
        if !h.ruler
            && let Some(p) = play
            && let Some((at, _)) = p.finish
            && p.time >= at - 0.32
        {
            // Clear future turns and controls from the final close-up.
            if !p.lost_plane || p.departed() {
                c.round(495, 36, 290, 46, 23, 0x573226);
                c.center(
                    640,
                    43,
                    22,
                    GOLD,
                    &c.word(if p.lost_plane {
                        "out_of_bounds"
                    } else {
                        "finisher"
                    }),
                );
            }
            let w = c.key(1144, 655, &h.key(6));
            c.text(1149 + w, 655, 16, LIGHT, &c.word("skip"));
            c.zone(1128, 620, 150, 94, Hit::Key(KeyCode::KeyP));
            if h.paused {
                pause(c, g, h);
            }
            return;
        }
        if g.selecting() {
            self.track = Queue::default();
            if trip {
                super::expedition::offer(c, g, h, clock);
            } else {
                self.offer.draw(c, g, h, dt);
            }
        } else {
            self.offer = cards::Offer::default();
            if trip && !h.ruler {
                journey::warnings(c, g, play, clock);
            }
            status(c, g, h);
            c.layer = Layer::Queue;
            self.track.draw(c, g, h, dt);
            c.layer = Layer::Map;
            map(c, g, play, clock);
            c.layer = Layer::Wind;
            weather(c, g, h, play, clock);
            if g.retries() && !h.ruler {
                super::tactics::orchard::counter(c, g, play);
            }
            if h.ruler {
                c.layer = Layer::Details;
                info::ruler(c, g, h);
            } else if play.and_then(|s| s.latest("clear", "")).is_none() {
                let zone = c.hot.len();
                let marks = c.marks.len();
                c.layer = Layer::Role;
                if trip {
                    journey::belt(c, g, h, play);
                }
                if !trip || !journey::wave_panel(c, g, h, play) {
                    deck(c, g, h, play, clock);
                }
                if !trip
                    && matches!(
                        g.map().name.as_str(),
                        "ambush" | "thieves" | "medusa" | "mirror"
                    )
                {
                    for m in &mut c.marks[marks..] {
                        m.y -= 25;
                    }
                    for (r, _) in &mut c.hot[zone..] {
                        r[1] -= 25;
                    }
                    c.layer = Layer::Details;
                    type_line(c, g, h);
                }
            }
            if trip && !h.paused && g.result.is_none() {
                c.layer = Layer::Details;
                super::hand::draw(c, g, h, play, clock);
            }
        }
        if h.paused {
            pause(c, g, h);
        } else if let Some(winner) = g.result {
            let text = if g.duel {
                if winner == 2 {
                    c.word("draw")
                } else {
                    format!("{} {}", tags::name(c, h, g, winner), c.word("winner"))
                }
            } else {
                c.word(if winner == 0 { "win" } else { "loss" })
            };
            c.label(W / 2, 280, &format!("{text}   {}", c.word("menu")), GOLD)
        }
    }
}

pub(super) fn tint(g: &Game, i: usize) -> Ink {
    if i < g.seats {
        TEAM[i]
    } else if g.units[i].team == 0 {
        0x87da85
    } else if g.units[i].boss {
        0xff886a
    } else {
        0xec7167
    }
}

pub(super) fn icon(g: &Game, h: &Hud, i: usize) -> String {
    let u = &g.units[i];
    if u.human() {
        if !u.alive() {
            return if g.retries() {
                "portrait/flag"
            } else {
                "status/ghost"
            }
            .into();
        }
        return format!("portrait/{}", h.members[i]);
    }
    let id = match u.kind.as_str() {
        "joker_color" | "joker_plain" => tags::form(u),
        "flag_false" if !super::tactics::orchard::known(g, u) => "flag",
        "totem_lock" => return "status/locked".into(),
        "totem_heavy" => return "status/heavy".into(),
        "spring" => return "box/heal".into(),
        "gate" => return "status/shield".into(),
        "ice_wall" => return "status/frozen".into(),
        _ => &g.data.monsters[&u.kind].model,
    };
    format!("portrait/{id}")
}

fn status(c: &mut Canvas, g: &Game, h: &Hud) {
    c.panel("wood", 10, 9, 277, 75);
    let stage = info::stage(c, g);
    c.words_fit(31, 17, 164, 21, CREAM, &stage);
    let turn = format!("{} {}", c.word("turn"), g.turn);
    c.words_fit(203, 22, 70, 14, 0xffdb87, &turn);
    if g.duel {
        c.round(26, 48, 244, 26, 8, 0x482527);
        c.words_fit(
            36,
            50,
            116,
            16,
            CREAM,
            &c.word("duel_round")
                .replace("{0}", &h.series.round().to_string()),
        );
        for (i, x) in [167, 238].into_iter().enumerate() {
            c.center(x, 48, 18, TEAM[i], &h.series.wins[i].to_string());
        }
        c.center(202, 49, 16, GOLD, ":");
        return;
    }
    if g.data.expedition.is_some() {
        journey::top(c, g);
        return;
    }
    let obj = g.progress();
    let key = obj["goal"].as_str().unwrap_or("boss");
    let label = c
        .words
        .get(&format!("progress_{key}"))
        .cloned()
        .unwrap_or_else(|| c.word("progress_boss"));
    let done = obj["done"].as_i64().unwrap_or(0);
    let total = obj["total"].as_i64().unwrap_or(1).max(1);
    c.round(26, 48, 244, 26, 8, 0x482527);
    let count = format!("{done} / {total}");
    let end = 258 - c.width(&count, 16);
    c.words_fit(37, 50, end - 45, 16, 0xffdc84, &label);
    c.text(end, 50, 16, LIGHT, &count);
}

#[derive(Default)]
struct Queue {
    turn: Option<(usize, u64)>,
    places: Vec<(usize, f32)>,
}
impl Queue {
    const PITCH: f32 = 48.;
    const COUNT: usize = 10;

    fn update(&mut self, g: &Game, dt: f32) {
        let order = g.order();
        let now = (g.stage, g.turn);
        let mut old = std::mem::take(&mut self.places);
        if self.turn.is_some_and(|(s, t)| s != g.stage || t > g.turn) {
            old.clear();
        }
        let fresh = old.is_empty();
        if self.turn != Some(now) && !fresh && old.first().is_some_and(|p| p.0 == g.current) {
            old.remove(0);
        }
        self.turn = Some(now);
        for (j, key) in order.iter().take(Self::COUNT).enumerate() {
            let Some(i) = g.units.iter().position(|u| &u.id == key) else {
                continue;
            };
            let target = j as f32;
            let x = if fresh {
                target
            } else if let Some(k) = old.iter().position(|p| p.0 == i) {
                old.remove(k).1
            } else {
                target + 0.46
            };
            let next = target + (x - target) * (-15. * dt).exp();
            self.places.push((
                i,
                if (next - target).abs() < 0.005 {
                    target
                } else {
                    next
                },
            ));
        }
        self.keep_apart();
    }
    fn keep_apart(&mut self) {
        // A new turn or an item can reorder several future occurrences of
        // the same fighter. Keep the eased positions in the new order even
        // on the first frame, leaving two pixels between 44 px portraits.
        let mut right = (Self::COUNT - 1) as f32 + 6. / Self::PITCH;
        for (j, (_, x)) in self.places.iter_mut().enumerate().rev() {
            let left = j as f32 - 1. / Self::PITCH;
            *x = x.clamp(left, right);
            right = *x - 46. / Self::PITCH;
        }
    }
    fn draw(&mut self, c: &mut Canvas, g: &Game, h: &Hud, dt: f32) {
        self.update(g, dt);
        c.panel("slate", 294, 8, 586, 66);
        c.words_fit(316, 21, 68, 14, SOFT, &c.word("next"));
        c.words_fit(316, 38, 68, 15, CREAM, &c.word("incoming"));
        let next = self.places.iter().position(|&(i, _)| i == g.current);
        for focused in [false, true] {
            for (j, &(i, p)) in self.places.iter().enumerate() {
                if (Some(j) == next) != focused {
                    continue;
                }
                let x = 411 + (p * Self::PITCH).round() as i32;
                let up = if focused { 3 } else { 0 };
                let exposed = crate::expedition::visible(g, i);
                let tint = if exposed { tint(g, i) } else { 0x74859a };
                c.round(
                    x - 22,
                    20 - up,
                    44,
                    44,
                    22,
                    if focused { GOLD } else { tint },
                );
                c.round(
                    x - 20,
                    22 - up,
                    40,
                    40,
                    20,
                    if focused { 0x754223 } else { 0x223339 },
                );
                if !exposed {
                    c.icon(x - 19, 22 - up, 38, "route/hidden");
                    continue;
                }
                if g.retries() && g.units[i].human() && !g.units[i].alive() {
                    c.icon(x - 22, 18 - up, 44, &format!("portrait/{}", h.members[i]));
                    if !self.places[..j].iter().any(|&(k, _)| k == i)
                        && !super::tactics::orchard::exhausted(g)
                    {
                        c.round(x, 39 - up, 25, 25, 12, 0x22474b);
                        c.icon(x + 1, 40 - up, 23, "portrait/flag");
                    }
                } else {
                    c.icon(x - 22, 18 - up, 44, &icon(g, h, i));
                }
                if g.units[i].frozen || g.units[i].cage > 0 {
                    c.icon(
                        x + 3,
                        42 - up,
                        19,
                        if g.units[i].frozen {
                            "status/frozen"
                        } else {
                            "status/caged"
                        },
                    );
                } else if !g.units[i].human() && !g.units[i].boss {
                    let n = g.units[..=i]
                        .iter()
                        .filter(|u| u.kind == g.units[i].kind)
                        .count();
                    if n > 1 || g.units[i + 1..].iter().any(|u| u.kind == g.units[i].kind) {
                        c.round(x + 3, 45 - up, 17, 16, 8, 0x783c30);
                        c.center(x + 11, 44 - up, 12, CREAM, &n.to_string())
                    }
                }
                if focused {
                    c.round(x - 14, 60, 28, 5, 2, GOLD);
                }
            }
        }
    }
}
fn map(c: &mut Canvas, g: &Game, play: Option<&Playback>, clock: f32) {
    let span = g.ground.span() as f32;
    if span <= c.lens.width {
        return;
    }
    let left = 322;
    let w = 530;
    let bottom = 94;
    let x = |v: f32| left + (w as f32 * (v / span).clamp(0., 1.)).round() as i32;
    c.terrain.sample(&g.ground);
    let y = c.terrain.projection(g.ground.top() as f32);
    c.round(left - 8, 73, w + 16, 26, 10, 0x17282e);
    let a = x(c.lens.focus.x - c.lens.width / 2.);
    let b = x(c.lens.focus.x + c.lens.width / 2.);
    c.round(a, 76, b - a, 20, 7, 0x496668);
    c.picture(left, 77, w, 18, "@terrain", 0xffffff, 255);
    c.fill(a, 77, 2, 17, 0xfaf3c4);
    c.fill(b - 2, 77, 2, 17, 0xfaf3c4);
    c.fill(a + 3, 76, b - a - 6, 2, 0xbbceae);
    c.fill(a + 3, 94, b - a - 6, 2, 0x94b598);
    for b in &g.boxes {
        let (px, py) = (x(b.x as f32), y(b.y as f32));
        c.round(px - 5, py - 6, 11, 11, 2, 0x663925);
        c.fill(px - 4, py - 5, 9, 9, 0xffb42d);
        c.fill(px - 1, py - 5, 3, 9, 0xffeba0);
    }
    for j in (0..g.units.len())
        .rev()
        .filter(|&i| i != g.current)
        .chain(std::iter::once(g.current))
    {
        let u = &g.units[j];
        if !crate::expedition::visible(g, j) || !u.alive() && (!u.human() || g.retries()) {
            continue;
        }
        let (px, py) = (x(u.x as f32), y(u.y as f32));
        if g.retries() && u.passive {
            super::tactics::orchard::mini(c, u, px, py, bottom);
            continue;
        }
        let r = if u.boss || u.human() { 6 } else { 4 };
        if j == g.current {
            c.round(px - 8, py - 8, 16, 16, 8, GOLD);
        }
        c.round(px - r, py - r, 2 * r, 2 * r, r, LINE);
        let k = r - 1;
        c.round(
            px - k,
            py - k,
            2 * k,
            2 * k,
            k,
            if u.alive() { tint(g, j) } else { 0xb5eaff },
        );
    }
    if let Some(s) = play {
        for p in &s.motion.paths {
            if let Some((pos, false)) = flight(p, s.time) {
                let (px, py) = (x(pos.x), y(pos.y));
                let r = if (clock * 33.).cos() > 0. { 6 } else { 5 };
                c.round(px - r, py - r, r * 2, r * 2, r, 0xff842e);
                c.round(px - 3, py - 3, 6, 6, 3, 0xfff9d7);
            }
        }
    }
}

fn weather(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>, clock: f32) {
    c.panel("slate", 887, 8, 200, 74);
    let dir = if g.wind < 0. { -1. } else { 1. };
    let strength = (g.wind.abs() / g.r().wind_limit.max(0.01)) as f32;
    let len = 30. + 28. * strength;
    let x = 940. + dir * (len / 2. + 1.15 * (clock * 5.).sin());
    c.round(903, 20, 74, 27, 13, 0x102429);
    let tint = if g.wind < 0. { 0x8ce5ff } else { 0xffce72 };
    if g.wind.abs() >= 0.01 {
        c.line(x, 33., -dir * len, 0., 5, tint);
        for dy in [-7., 7.] {
            c.line(x, 33., -dir * 9., dy, 5, tint);
        }
        for dy in [-6., 6.] {
            c.line(
                x - dir * len * 0.51,
                33. + dy,
                -dir * len * 0.4,
                0.,
                2,
                tint,
            );
        }
    } else {
        c.center(940, 23, 15, SOFT, &c.word("no_wind"));
    }
    c.words_fit(
        982,
        17,
        89,
        20,
        tint,
        &format!("{} {:.1}", c.word("wind"), g.wind.abs()),
    );
    if let Some(next) = g.wind_next() {
        c.center(
            943,
            50,
            14,
            SOFT,
            &format!("{} {:+.1}", c.word("prev"), g.wind_prev),
        );
        c.center(
            1030,
            50,
            14,
            0xa6ffca,
            &format!("{} {:+.1}", c.word("next_shot"), next),
        );
    } else {
        c.center(
            987,
            50,
            15,
            SOFT,
            &format!("{}   {:+.1}", c.word("prev"), g.wind_prev),
        );
    }
    c.panel("wood", 1094, 9, 176, 75);
    let (label, tone) = if h.replay || h.watching || play.is_some() || !g.actor().human() {
        (
            format!(
                "{}  ×{}",
                c.word(if h.replay { "replay" } else { "auto" }),
                h.speed
            ),
            CREAM,
        )
    } else if h.limit == 0 {
        (c.word("unlimited"), CREAM)
    } else {
        (
            format!(
                "{} {} {}",
                c.word("left"),
                h.time.ceil() as i32,
                c.word("seconds")
            ),
            if h.time <= 5. { 0xffb497 } else { CREAM },
        )
    };
    if !h.replay
        && !h.watching
        && play.is_none()
        && g.actor().human()
        && h.limit > 0
        && h.time <= 5.
    {
        c.round(1106, 16, 150, 30, 8, 0x6e261e);
        c.round(1111, 42, 140, 4, 2, 0x3a1219);
        let left = (h.time.max(0.) * 28.).round() as i32;
        c.round(1111, 42, left, 4, 2, 0xffbd60);
        for i in 1..5 {
            c.fill(1111 + i * 28, 42, 2, 4, 0x6e261e);
        }
    }
    c.centered(1182, 17, 148, 20, tone, &label);
    if h.watching || h.replay || play.is_some() {
        c.zone(
            1097,
            9,
            169,
            34,
            Hit::Key(match h.speed {
                1 => KeyCode::Digit2,
                2 => KeyCode::Digit4,
                _ => KeyCode::Digit1,
            }),
        );
    }
    let w = c.key(1108, 47, &h.key(7));
    if w <= 52 {
        c.words_fit(1114 + w, 48, 85 - w, 14, 0xffedac, &c.word("hints"));
    }
    c.zone(1099, 44, 96, 33, Hit::Key(KeyCode::Tab));
    c.zone(1195, 44, 64, 33, Hit::Key(KeyCode::Escape));
    c.key(1202, 47, if h.pad { "Start" } else { "Esc" });
}

fn bar(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, fill: f64, col: Ink) {
    c.round(x - 2, y - 2, w + 4, h + 4, h / 2 + 2, LINE);
    c.round(x, y, w, h, h / 2, 0x3f2929);
    let amount = (w as f64 * fill.clamp(0., 1.)).round() as i32;
    if amount > 0 {
        c.round(x, y, amount, h, h / 2, col);
        c.round(x + 1, y + 1, amount - 2, 3, 2, blend(col, 0xffffff, 0.44));
    }
}

fn portrait_index(g: &Game) -> usize {
    if g.actor().kind == "cart" && !g.actor().alive() {
        return g
            .units
            .iter()
            .position(|v| v.kind == "cart" && v.alive())
            .unwrap_or(g.current);
    }
    g.current
}
fn role(c: &mut Canvas, g: &Game, h: &Hud) {
    let i = portrait_index(g);
    let a = &g.units[i];
    let color = tint(g, i);
    c.round(28, 594, 64, 64, 32, color);
    c.round(31, 597, 58, 58, 29, 0x183239);
    c.icon(26, 588, 68, &icon(g, h, i));
    c.words_fit(99, 591, 110, 19, CREAM, &tags::name(c, h, g, i));
    if a.human() {
        c.words_fit(100, 613, 108, 14, color, &h.operator(c, i));
    }
    c.words_fit(
        101,
        if a.human() { 629 } else { 618 },
        110,
        15,
        0xdbf9e4,
        &format!("{} / {}", a.hp.max(0), a.hp_max),
    );
    bar(
        c,
        102,
        if a.human() { 648 } else { 642 },
        104,
        if a.human() { 8 } else { 10 },
        a.hp as f64 / a.hp_max.max(1) as f64,
        0x53c785,
    );
    if a.human() {
        let pct = if a.alive() {
            a.stamina / a.stamina_max.max(1.)
        } else {
            if g.retries() {
                0.
            } else {
                g.ghost_left / g.r().ghost_range.max(0.01)
            }
        };
        let value = if a.alive() {
            format!(
                "{}  {:.0} / {:.0}",
                c.word("stamina"),
                a.stamina,
                a.stamina_max
            )
        } else if g.retries() {
            super::tactics::orchard::waiting(c, g)
        } else {
            format!(
                "{}  {:.1} {}",
                c.word("ghost"),
                g.ghost_left,
                c.word("distance")
            )
        };
        c.words_fit(
            33,
            660,
            if a.shield > 0 { 111 } else { 173 },
            16,
            CREAM,
            &value,
        );
        if a.alive() && a.free_walk > 1e-5 {
            c.round(30, 648, 61, 17, 8, 0x163736);
            c.center(
                60,
                647,
                12,
                0xafffbf,
                &format!("{} {:.1}", c.word("walk_bonus"), a.free_walk),
            );
        }
        if a.shield > 0 {
            c.icon(147, 658, 24, "status/shield");
            c.text(174, 660, 15, 0xa4edff, &a.shield.to_string());
        }
        bar(
            c,
            34,
            684,
            172,
            12,
            pct,
            if pct < 0.15 { 0xf78348 } else { 0x45cad7 },
        );
    } else {
        c.words_fit(
            33,
            667,
            172,
            17,
            GOLD,
            &c.word(if i != g.current {
                "new_cart"
            } else {
                "current"
            }),
        )
    }
}

fn gauge(c: &mut Canvas, g: &Game, h: &Hud) {
    c.panel("dial", 222, 576, 130, 130);
    let angle = h.angle.to_radians() as f32;
    let dir = h.facing.sign() as f32;
    let dx = dir * 45. * angle.cos();
    let dy = -45. * angle.sin();
    c.line(287., 643., dx, dy, 8, 0x19212a);
    c.line(287., 641., dx, dy, 5, 0xffca4f);
    c.round(282 + dx as i32, 636 + dy as i32, 10, 10, 5, 0xfff4bd);
    c.panel("coin", 280, 634, 14, 14);
    c.center(287, 648, 22, CREAM, &format!("{:.0}°", h.angle));
    let [lo, hi] = g.actor().angle_limits(g.r());
    if !h.plane && (lo, hi) != (g.r().angle[0], g.r().angle[1]) {
        c.center(287, 675, 13, 0xffb579, &format!("{lo}–{hi}°"));
    } else {
        c.center(287, 675, 13, 0xc5dcbf, &c.word("angle"));
    }
}
fn directions(c: &mut Canvas, h: &Hud, x: i32, y: i32) {
    for i in 0..4 {
        let left = x + 40 * i as i32;
        c.panel("key", left, y, 37, 31);
        c.centered(left + 18, y + 4, 31, 16, 0x43251f, &h.key(i));
        c.zone(left, y - 4, 40, 39, Hit::Hold(front::DEFAULTS[i]));
    }
}
// Flares share the rail but must not replace the regular shot marker.
fn rail_values(g: &Game, h: &Hud, play: Option<&Playback>) -> (i32, i32) {
    let last = h.last[g.current];
    if let Some(p) = play.filter(|p| !p.motion.paths.is_empty()) {
        if let Some(power) = p
            .cues
            .iter()
            .find(|e| e.kind() == "flare")
            .and_then(|e| e.event["power"].as_i64())
        {
            return (power as i32, last);
        }
        return (
            if p.time >= 0. { last } else { h.strength(g) },
            h.older[g.current],
        );
    }
    (h.strength(g), last)
}
#[test]
fn a_flare_displays_its_launch_power_and_keeps_the_last_shot_marker() {
    let _ = crate::tests::duel();
    let mut g = Game::new(
        ddt_core::Data::expedition(93, "letters", &[]).unwrap(),
        false,
        1,
        93,
    );
    g.current = 0;
    let mut h = Hud::new(g.r(), 0);
    h.last[0] = 61;
    h.older[0] = 28;
    let mut after = g.clone();
    after.motion.paths = vec![ddt_core::Path {
        delay: 0,
        points: vec![[1., 2.], [1.2, 2.3]],
        impact: false,
    }];
    after.events = vec![
        serde_json::json!({"kind":"flare","tick":0,"source":"p0","at":[1.,2.],"power":42,"points":after.motion.paths[0].points}),
    ];
    let shot = Playback::from_action(g.clone(), &after, 1., true);
    assert_eq!(rail_values(&g, &h, Some(&shot)), (42, 61));
    assert_eq!(rail_values(&g, &h, None), (0, 61));
}
// Separate columns leave room for a three-digit charge, a modified cap,
// the complete volley and the previous shot in every language.
fn rail_caption(
    c: &mut Canvas,
    title: &str,
    val: i32,
    tone: Ink,
    cap: Option<i32>,
    previous: i32,
    salvo: &str,
) {
    let x = 370;
    c.words_fit(
        x,
        594,
        55,
        17,
        if title == "xp_flare" { GOLD } else { CREAM },
        &c.word(title),
    );
    let end = if let Some(limit) = cap {
        c.centered(x + 99, 591, 76, 22, tone, &format!("{val}/{limit}"));
        144
    } else {
        c.centered(x + 86, 587, 50, 27, tone, &val.to_string());
        118
    };
    let right = if previous > 0 {
        let s = format!("{}  {}", c.word("previous_power"), previous);
        c.centered(x + 295, 596, 74, 15, 0xffda8f, &s);
        251
    } else {
        332
    };
    if !salvo.is_empty() {
        c.centered(x + (end + right) / 2, 594, right - end, 16, GOLD, salvo);
    }
}

fn volley_caption(c: &Canvas, per: usize, rounds: usize) -> String {
    c.word("xp_multipliers")
        .replace("{0}", &per.to_string())
        .replace("{1}", &rounds.to_string())
}

#[test]
fn volley_count_clears_three_digit_power_cap_and_previous_marker() {
    let _ = crate::tests::duel();
    let mut c = Canvas::new();
    for lang in Language::ALL {
        c.change_language(lang);
        for (per, rounds, cap) in [(9, 9, None), (17, 12, Some(130))] {
            let salvo = volley_caption(&c, per, rounds);
            c.marks.clear();
            rail_caption(&mut c, "power", 100, CREAM, cap, 100, &salvo);
            let mut labels = c
                .marks
                .iter()
                .filter_map(|m| {
                    let text = m.text.as_deref()?;
                    assert!(!text.contains('…'), "{text}");
                    Some((m.x, m.x + c.width(text, m.h)))
                })
                .collect::<Vec<_>>();
            labels.sort_unstable();
            assert_eq!(labels.len(), 4);
            assert!(labels[0].0 >= 370 && labels[3].1 <= 702);
            assert!(
                labels.windows(2).all(|pair| pair[0].1 + 4 <= pair[1].0),
                "{lang:?} {labels:?}"
            );
        }
    }
}

fn power(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>, clock: f32) {
    let x = 370;
    let w = 332;
    let active = h.charge.is_some();
    let flying = play.is_some_and(|p| !p.motion.paths.is_empty() && p.time >= 0.);
    let (val, previous) = rail_values(g, h, play);
    let cap = h.ceiling(g);
    let heat = val as f32 / cap as f32;
    let tone = if heat < 0.53 {
        blend(0x58e6cc, 0xb8ef5b, heat * 1.8)
    } else {
        blend(0xffda4a, 0xff5227, (heat - 0.53) * 2.12)
    };
    let title = if h.flare {
        "xp_flare"
    } else if h.plane {
        "plane"
    } else {
        "power"
    };
    let salvo = match g.salvo_counts() {
        (per, rounds) if per * rounds > 1 && !h.plane && !h.flare => {
            if g.data.expedition.is_some() {
                volley_caption(c, per, rounds)
            } else {
                format!("{} {}", per * rounds, c.word("rounds"))
            }
        }
        _ => String::new(),
    };
    rail_caption(
        c,
        title,
        val,
        if active { tone } else { CREAM },
        (cap != g.r().power[1]).then_some(cap),
        previous,
        &salvo,
    );
    c.round(x - 4, 624, w + 8, 33, 10, 0x371f22);
    c.round(x - 2, 626, w + 4, 29, 8, 0xcca361);
    c.round(x, 628, w, 25, 6, 0x18282b);
    let length = (w as f32 * heat).round() as i32;
    if length > 0 {
        c.round(x, 628, length, 25, 6, tone);
        c.round(x + 2, 629, length - 4, 5, 2, blend(tone, 0xfffad2, 0.45));
        if length > 10 {
            let flare = 0.5 + 0.5 * (clock * (11. + heat * 23.)).sin();
            c.round(
                x + length - 5,
                626,
                6,
                29,
                3,
                blend(0xffdf88, 0xffffff, flare),
            );
        }
    }
    for i in 1..10 {
        let x = x + w * i / 10;
        c.fill(
            x,
            if i == 5 { 638 } else { 645 },
            2,
            if i == 5 { 15 } else { 8 },
            0x997347,
        );
    }
    for (v, tint, top, height) in [
        (h.older[g.current], 0xb29a78, 635, 19),
        (h.last[g.current], 0xfff2cd, 623, 35),
    ] {
        if v > 0 && v <= cap {
            let px = x + v * w / cap;
            c.fill(px - 2, top, 4, height, 0x422825);
            c.fill(px - 1, top, 2, height, tint);
            c.round(px - 4, top - 2, 8, 5, 2, tint);
        }
    }
    if g.map().name == "kiln_fire"
        && !h.plane
        && g.actor().human()
        && g.actor().count("ice") == 0
        && g.actor().count("heal") == 0
        && let Some(maw) = g.units.iter().find(|u| u.alive() && u.kind == "kiln_maw")
    {
        let (high, limit) = tactics::chambers::heat(maw);
        let split = x + (limit.min(cap) * w / cap);
        let (left, right) = if high { (split, x + w) } else { (x, split) };
        c.fill(left, 650, right - left, 6, 0x112426);
        c.fill(
            left,
            651,
            right - left,
            4,
            if high { 0xff9b41 } else { 0x8cffe5 },
        );
        for edge in [left, right] {
            c.fill(edge - 2, 644, 4, 12, 0xfff7b3);
        }
    }
    if active {
        let edge = x + length.clamp(12, w - 12);
        let dir = if h.returning(g) { -1. } else { 1. };
        if val == cap {
            c.round(edge - 9, 631, 18, 18, 9, 0xfff9c4);
            c.round(edge - 5, 635, 10, 10, 5, 0xa83b20);
        } else {
            for dy in [-6., 6.] {
                c.line(edge as f32 + 4. * dir, 640., -8. * dir, dy, 7, 0x592621);
                c.line(edge as f32 + 4. * dir, 640., -8. * dir, dy, 3, 0xfffbdf);
            }
        }
    }
    let a = g.actor();
    let manual = g.data.expedition.is_some() && !h.replay && !h.watching && play.is_none();
    if manual {
        c.zone(x, 620, w, 39, Hit::Hold(KeyCode::Space));
    }
    if h.invalid > 0. {
        c.words_fit(x, 670, w, 16, 0xffcc7b, &rejection(c, g, h));
    } else if h.replay || h.watching || play.is_some() {
        if let Some(p) = play {
            let s = if p.motion.plane && p.latest("touchdown", "").is_some() {
                c.word("touchdown")
            } else if p.motion.plane && p.latest("land", "").is_some() && p.no_landing() {
                c.word(if p.orchard_interception() {
                    "plane_hit"
                } else {
                    "no_landing"
                })
            } else if !g.duel
                && a.human()
                && !p.motion.plane
                && a.count("heal") == 0
                && let Some(i) = p
                    .recent()
                    .filter(|e| e.kind() == "impact" && e.event["what"] == "body")
                    .find_map(|e| {
                        g.units[..g.seats]
                            .iter()
                            .position(|v| v.id == e.target() && v.id != g.actor().id && v.cage == 0)
                    })
            {
                c.word("blocked_by").replace("{0}", &tags::name(c, h, g, i))
            } else if flying {
                c.word(if h.plane { "on_plane" } else { "in_air" })
            } else {
                c.word("auto")
            };
            let rate = if h.pad { "LB / RB ×" } else { "1 / 2 / 4 ×" };
            c.words_fit(x, 669, 220, 15, CREAM, &format!("{s}   ·   {rate}"));
            let width = c.key(x + 223, 666, &h.key(6));
            c.words_fit(
                x + 229 + width,
                669,
                (w - width - 229).max(36),
                15,
                GOLD,
                &c.word("skip"),
            );
            c.zone(x + 218, 659, 116, 44, Hit::Key(KeyCode::KeyP));
        } else {
            c.words_fit(
                x,
                669,
                w,
                16,
                CREAM,
                &format!(
                    "{}   {}  {}",
                    c.word("auto"),
                    if h.pad {
                        "LB / RB ×   ·   Start"
                    } else {
                        "1 / 2 / 4 ×     ·     Esc"
                    },
                    c.word("pause_action")
                ),
            );
        }
    } else if h.pad {
        let note = if h.flare {
            c.word("xp_flare_aim")
        } else if h.plane {
            c.word("plane_tip").replace("{0}", "RT")
        } else if active {
            c.word("pad_launch")
        } else {
            c.word("pad_rail")
        };
        let space = if active || h.flare || h.plane {
            226
        } else {
            159
        };
        c.centered(x + space / 2, 669, space, 15, CREAM, &note);
        if space == 159 {
            c.round(x + 164, 665, 91, 30, 8, 0x75451b);
            c.centered(
                x + 209,
                669,
                85,
                15,
                GOLD,
                &format!("RT {}", c.word("xp_charge_button")),
            );
        }
        let label = c.word(if active { "pad_cancel_fire" } else { "skip" });
        c.centered(
            x + (if space == 159 { 296 } else { 281 }),
            669,
            if space == 159 { 70 } else { 100 },
            15,
            LIGHT,
            &format!("B {label}"),
        );
        if manual {
            c.zone(x + 162, 661, 94, 40, Hit::Hold(KeyCode::Space));
            if !active {
                c.zone(x + 260, 661, 70, 40, Hit::Key(KeyCode::KeyP));
            }
        }
    } else if manual {
        directions(c, h, x, 665);
        c.round(
            x + 163,
            665,
            112,
            31,
            8,
            if active {
                0xa44927
            } else if h.plane {
                0x1a5767
            } else {
                0x75451b
            },
        );
        c.centered(
            x + 219,
            669,
            104,
            15,
            CREAM,
            &format!("{} {}", h.key(4), c.word("xp_charge_button")),
        );
        c.zone(x + 162, 661, 114, 40, Hit::Hold(KeyCode::Space));
        c.round(x + 280, 665, 52, 31, 8, 0x38241f);
        c.centered(
            x + 306,
            669,
            48,
            14,
            LIGHT,
            &format!("{} {}", h.key(6), c.word("skip")),
        );
        c.zone(x + 278, 661, 57, 40, Hit::Key(KeyCode::KeyP));
    } else if h.flare {
        c.words_fit(x, 669, w, 16, GOLD, &c.word("xp_flare_aim"));
    } else if h.plane {
        c.words_fit(
            x,
            670,
            w,
            16,
            0xafe6fc,
            &c.word(if active { "plane_tip" } else { "plane_ready" })
                .replace("{0}", &h.key(4))
                .replace("{1}", &h.key(5)),
        );
    } else if h.landed > 0. {
        c.words_fit(
            x,
            670,
            w,
            16,
            0xb6f7c0,
            &c.word("plane_landed").replace("{0}", &h.key(4)),
        );
    } else {
        for (i, dx, w, label) in [
            (0, 0, 86, "move"),
            (2, 92, 86, "aim"),
            (4, 184, 148, "fire_hold"),
        ] {
            let key = if i == 4 {
                h.key(i)
            } else {
                format!("{} {}", h.key(i), h.key(i + 1))
            };
            let width = (c.width(&key, 14) + 12).clamp(23, w - 37);
            c.panel("key", x + dx, 668, width, 24);
            c.words_fit(x + dx + 4, 669, width - 6, 14, 0x43251f, &key);
            c.words_fit(
                x + dx + width + 5,
                669,
                w - width - 4,
                15,
                CREAM,
                &c.word(label),
            );
        }
    }
}
fn rejection(c: &Canvas, g: &Game, h: &Hud) -> String {
    let a = g.actor();
    if h.attempt == Some(5) {
        if g.plane_locked() {
            return c.word("no_flight");
        }
        if a.status("trapped") > 0 {
            return c.word("plane_trapped");
        }
        if a.plane_left <= 0 {
            return c.word("plane_spent");
        }
        return c
            .word("plane_wait")
            .replace("{0}", &a.plane_wait.to_string());
    }
    let Some(&id) = h.attempt.and_then(|i| ITEMS.get(i)) else {
        return c.word("item_disabled");
    };
    let name = c.word(id);
    if (matches!(id, "ice" | "heal") && a.count(id) > 0)
        || (id == "damage" && a.count(id) >= g.r().power_limit)
    {
        return c.word("item_limit").replace("{0}", &name);
    }
    if matches!(id, "ice" | "heal" | "damage")
        && let Some(other) = a.items.iter().find(|other| {
            other.as_str() != id && matches!(other.as_str(), "ice" | "heal" | "damage")
        })
    {
        return c
            .word("item_conflict")
            .replace("{0}", &name)
            .replace("{1}", &c.word(other));
    }
    let short = (a.cost(g.r(), id) - a.stamina).ceil() as i32;
    if short > 0 {
        return c
            .word("item_short")
            .replace("{0}", &name)
            .replace("{1}", &short.to_string());
    }
    c.word("item_disabled")
}

pub(super) fn can_pick(g: &Game, id: &str) -> bool {
    let a = g.actor();
    a.human()
        && a.alive()
        && !g.automatic()
        && !g.selecting()
        && g.result.is_none()
        && a.cost(g.r(), id) <= a.stamina
        && !(matches!(id, "ice" | "heal") && a.count(id) > 0)
        && !(id == "damage" && a.count(id) >= g.r().power_limit)
        && !(matches!(id, "ice" | "heal" | "damage")
            && a.items
                .iter()
                .any(|v| v != id && matches!(v.as_str(), "ice" | "heal" | "damage")))
}

fn inventory(c: &mut Canvas, g: &Game, h: &Hud, wait: bool) {
    let a = g.actor();
    for (i, id) in ITEMS.into_iter().chain(["plane"]).enumerate() {
        let x = 722 + i as i32 * 89;
        let plane = i == 5;
        let n = a.count(id);
        let selected = if plane { h.plane } else { n > 0 };
        let focus = h.pad && !wait && h.tool == i;
        if focus {
            c.round(x - 2, 590, 88, 110, 11, 0x89f7e7);
        }
        let available = !wait
            && if plane {
                !g.plane_locked()
                    && a.plane_left > 0
                    && a.plane_wait == 0
                    && a.status("trapped") == 0
            } else {
                can_pick(g, id)
            };
        c.panel(
            if selected {
                "active"
            } else if available {
                "slot"
            } else {
                "disabled"
            },
            x,
            592,
            84,
            106,
        );
        let icon = if plane {
            "box/plane".to_owned()
        } else {
            format!("item/{id}")
        };
        c.picture(
            x + 13,
            594,
            58,
            58,
            &icon,
            if available || selected {
                0xffffff
            } else {
                0x909299
            },
            255,
        );
        let val = if !h.pad {
            h.key(if plane { 5 } else { 8 + i })
        } else if focus {
            "X".into()
        } else if i == control::cycle(h.tool, -1, 6) {
            "LB".into()
        } else if i == control::cycle(h.tool, 1, 6) {
            "RB".into()
        } else {
            String::new()
        };
        if !wait {
            c.zone(
                x,
                592,
                84,
                106,
                Hit::Key(front::DEFAULTS[if plane { 5 } else { 8 + i }]),
            );
        }
        if !wait && !val.is_empty() {
            let width = (c.width(&val, 14) + 10).clamp(
                23,
                if n > 0 {
                    25
                } else if plane {
                    34
                } else {
                    75
                },
            );
            if focus {
                c.round(x + 3, 596, width, 24, 6, 0x8ee5ff);
            } else {
                c.panel("key", x + 3, 596, width, 24);
            }
            c.centered(x + 3 + width / 2, 597, width - 4, 14, 0x43251f, &val);
        }
        if n > 0 {
            c.round(x + 29, 595, 52, 21, 10, GOLD);
            c.centered(
                x + 55,
                596,
                47,
                13,
                0x411e18,
                &format!("{}×{n}", c.word("selected")),
            );
        }
        let tone = if selected {
            GOLD
        } else if available {
            CREAM
        } else {
            0xc3b9b0
        };
        c.centered(x + 42, 648, 73, 16, tone, &c.word(id));
        if plane {
            c.round(x + 55, 595, 28, 21, 10, 0x20212c);
            c.center(x + 69, 595, 14, 0xacf4ff, &format!("×{}", a.plane_left));
            let label = if g.plane_locked() {
                c.word("plane_ban")
            } else if a.status("trapped") > 0 {
                c.word("jaw_lock")
            } else if a.plane_left == 0 {
                c.word("no_more")
            } else if a.plane_wait == 0 {
                c.word("ready")
            } else {
                format!("{} {}", c.word("wait_next"), a.plane_wait)
            };
            c.centered(
                x + 42,
                670,
                77,
                14,
                if available { 0xa4eaff } else { 0xe2b797 },
                &label,
            );
        } else {
            c.centered(
                x + 42,
                670,
                77,
                15,
                if available {
                    0x9cedee
                } else if selected {
                    0xffe0ae
                } else {
                    0xc6aca0
                },
                &format!("{} {:.0}", c.word("stamina"), a.cost(g.r(), id)),
            );
        }
    }
}
// A visual tally only. One gold pip per defeated foe on this floor.
fn type_line(c: &mut Canvas, g: &Game, h: &Hud) {
    let slot = if g.actor().human() {
        g.current
    } else {
        g.units[..g.seats]
            .iter()
            .enumerate()
            .filter(|(_, p)| p.alive())
            .min_by(|(_, p), (_, q)| {
                (p.x - g.actor().x)
                    .abs()
                    .total_cmp(&(q.x - g.actor().x).abs())
            })
            .map_or(0, |(i, _)| i)
    };
    let hero = &g.units[slot];
    let gold = g.units[g.seats..]
        .iter()
        .filter(|u| !u.alive() && u.state != "escaped" && u.team != 0)
        .count();
    c.fill(0, 688, W, 32, 0x140f20);
    c.fill(0, 688, W, 2, 0xa4754d);
    let readouts = [
        (
            34,
            0xe8b780,
            format!(
                ">  {}   {}/{}",
                c.word("depth"),
                g.stage + 1,
                g.data.dungeon.stages.len()
            ),
        ),
        (213, TEAM[slot], format!("@  {}", tags::name(c, h, g, slot))),
        (
            396,
            0xffa29b,
            format!(
                "{}   {} / {}",
                c.word("hp_line"),
                hero.hp.max(0),
                hero.hp_max
            ),
        ),
        (
            634,
            0x8ce4c8,
            format!(
                "{}   {:.0} / {:.0}",
                c.word("strength_line"),
                hero.stamina,
                hero.stamina_max
            ),
        ),
        (
            848,
            0x99ddff,
            format!("{}   {}", c.word("armor_line"), hero.shield),
        ),
        (
            1041,
            0xffd065,
            format!(
                "{}   {}   {}",
                c.word("gold_line"),
                gold,
                c.word("floor_down")
            ),
        ),
    ];
    for (x, ink, text) in readouts {
        c.fill(x - 19, 696, 2, 18, 0x6c4a54);
        c.words_fit(
            x,
            692,
            if x == 396 {
                208
            } else if x == 213 || x == 34 {
                145
            } else {
                180
            },
            18,
            ink,
            &text,
        );
    }
}
fn deck(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>, clock: f32) {
    c.panel("wood", 10, 580, 1260, 131);
    c.panel("slot", 23, 590, 194, 110);
    role(c, g, h);
    if super::hand::dropping(g, h, play) {
        return;
    }
    let a = g.actor();
    if a.human() && a.alive() && !a.frozen && a.cage == 0 && a.status("stone") == 0 {
        c.layer = Layer::Aim;
        gauge(c, g, h);
        power(c, g, h, play, clock);
        c.layer = Layer::Items;
        inventory(c, g, h, play.is_some() || h.replay || h.watching);
    } else {
        let skill = info::acting_skill(g, a, play);
        let announced = play
            .and_then(|s| s.attack.as_ref())
            .map_or(a.next_value, |atk| atk.announced);
        let desc = if portrait_index(g) != g.current {
            c.word("clear_road")
        } else {
            info::description(c, g, a, skill, announced)
        };
        let (title, pic) = if portrait_index(g) != g.current {
            (c.word("new_cart"), "intent/cart_roll".to_owned())
        } else if a.human() && !a.alive() && g.retries() {
            (
                super::tactics::orchard::waiting(c, g),
                "portrait/flag".into(),
            )
        } else if a.human() {
            let status = if a.status("stone") > 0 {
                "stone"
            } else if !a.alive() {
                "ghost"
            } else if a.frozen {
                "frozen"
            } else {
                "caged"
            };
            (
                c.word(if status == "stone" {
                    "as_stone"
                } else {
                    status
                }),
                format!("status/{status}"),
            )
        } else {
            (info::move_name(c, g, a, skill), info::intent_icon(a, skill))
        };
        c.panel("slot", 232, 594, 932, 102);
        c.icon(248, 599, 88, &pic);
        let ghost = g.data.expedition.is_some()
            && a.human()
            && !a.alive()
            && !h.watching
            && !h.replay
            && play.is_none();
        c.words_fit(355, 606, if ghost { 595 } else { 787 }, 22, GOLD, &title);
        if ghost {
            directions(c, h, 972, 602);
        }
        c.words_fit(355, 646, 787, 18, CREAM, &desc);
        c.key(1187, 610, &h.key(6));
        c.zone(1175, 600, 76, 82, Hit::Key(KeyCode::KeyP));
        c.center(1206, 649, 16, LIGHT, &c.word("skip"));
    }
}

fn pause(c: &mut Canvas, g: &Game, h: &Hud) {
    let trip = g.data.expedition.is_some() && !h.replay;
    c.layer = Layer::Overlay;
    c.hot.clear();
    c.dim(142);
    if let Some(i) = c.pads.lost {
        let label = if !c.pads.connected[i] {
            "pad_lost"
        } else if c.pads.ready[i] {
            "pad_ready"
        } else {
            "pad_neutral"
        };
        let text = c.word(label).replace("{0}", &(i + 1).to_string());
        c.round(251, 92, 778, 45, 15, 0x1e3038);
        c.centered(W / 2, 101, 740, 19, GOLD, &text);
    }
    c.panel("slate", 439, 181, 402, 358);
    c.panel("wood", 532, 160, 216, 67);
    c.center(W / 2, 175, 26, CREAM, &c.word("paused"));
    for (i, key) in [
        "resume",
        if h.replay {
            "rewind"
        } else if trip {
            "xp_save_home"
        } else {
            "restart"
        },
        "home",
    ]
    .iter()
    .enumerate()
    {
        let y = 252 + i as i32 * 67;
        c.zone(479, y, 322, 54, Hit::Row(i, 0));
        let active = i == h.pause_row;
        if active {
            c.panel("sun", 479, y, 322, 54);
        }
        c.center(
            W / 2,
            y + 11,
            22,
            if active { 0x3e211b } else { CREAM },
            &c.word(key),
        );
    }
    c.centered(
        W / 2,
        482,
        362,
        16,
        SOFT,
        &c.word(if trip {
            "xp_save_controls"
        } else {
            "pause_hint"
        }),
    );
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::capture;
    use ddt_core::Action;

    #[test]
    fn a_disguised_pickup_never_uses_a_queue_slot_and_reveal_has_a_portrait() {
        crate::tests::duel();
        let (c, _, _) = capture::scene("disguise", "letters", 0).unwrap();
        let mut g = c.mode.as_ref().unwrap().game().clone();
        assert!(!g.units.iter().any(|u| u.kind == "mimic"));
        g.act(&Action::Walk { dx: 3. }).unwrap();
        let i = g.units.iter().position(|u| u.kind == "mimic").unwrap();
        assert_eq!(icon(&g, &c.h, i), "portrait/mimic");
    }
    #[test]
    fn affordability_follows_the_simulation() {
        crate::tests::duel();
        let (c, _, _) = capture::scene("panel", "jungle", 0).unwrap();
        let g = c.mode.as_ref().unwrap().game().clone();
        for first in ITEMS {
            for second in ITEMS {
                for stamina in [0., 34.9, 35., 49.9, 50., 100., 120.] {
                    let mut trial = g.clone();
                    let i = trial.current;
                    trial.units[i].stamina = stamina;
                    let _ = trial.act(&Action::Item { id: first.into() });
                    let expect = can_pick(&trial, second);
                    let ok = trial.act(&Action::Item { id: second.into() }).is_ok();
                    assert_eq!(expect, ok, "{first}/{second} {stamina}");
                }
            }
        }
    }

    #[test]
    fn changing_order_never_stacks_portraits_or_leaves_the_panel() {
        for n in 1..=Queue::COUNT {
            let mut q = Queue::default();
            for j in 0..n {
                q.places.push((j % 3, (n - j) as f32 + 0.46));
            }
            q.keep_apart();
            let mut last = 0;
            for (j, &(id, slot)) in q.places.iter().enumerate() {
                let x = 411 + (slot * Queue::PITCH).round() as i32;
                assert_eq!(id, j % 3);
                assert!((410..=849).contains(&x));
                assert!(x - last >= 46);
                last = x;
            }
        }
    }

    #[test]
    fn order_uses_the_existing_position_when_an_item_changes_priority() {
        crate::tests::duel();
        let (c, _, _) = capture::scene("duel", "jungle", 0).unwrap();
        let mut g = c.mode.as_ref().unwrap().game().clone();
        // The other duellist would normally move just after us.
        g.units[1].due = g.units[0].due + g.r().delay / g.actor().speed * 0.75;
        let mut q = Queue::default();
        q.update(&g, 1. / 60.);
        assert_eq!(q.places.len(), 10);
        assert_eq!(q.places[0], (0, 0.));
        g.act(&Action::Item {
            id: "double".into(),
        })
        .unwrap();
        q.update(&g, 1. / 60.);
        assert_eq!(q.places[0].0, 1);
        assert!(q.places[0].1 > 0. && q.places[0].1 < 1.);
        assert!(q.places[1].1 > 0. && q.places[1].1 < 1.);
        for _ in 0..30 {
            assert!(q.places.windows(2).all(|pair| {
                (pair[1].1 * Queue::PITCH).round() - (pair[0].1 * Queue::PITCH).round() >= 46.
            }));
            q.update(&g, 1. / 60.);
        }
        for (j, (id, p)) in q.places.iter().enumerate() {
            assert_eq!(g.units[*id].id, g.order()[j]);
            assert_eq!(*p, j as f32);
        }
    }
}
