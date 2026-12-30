//! Place health and intent near the matching silhouette. Avoid drawing labels
//! across an actual projectile, its rider or a teammate's preview.
use super::tactics::{chambers, tower};
use super::*;
use crate::lens::flight;
use ddt_core::{Game, Unit};

#[derive(Default)]
pub struct Names {
    chat: [Bubble; 3],
    stage: Option<usize>,
    plates: Vec<Plate>,
}
#[derive(Default)]
struct Bubble {
    last_note: String,
    last_signal: String,
    target: Option<String>,
    words: String,
    icon: String,
    spoken: f32,
    remaining: f64,
}
impl Bubble {
    fn message(&mut self, c: &Canvas, g: &Game, h: &Hud, i: usize, clock: f32) {
        let note = g.notes.get(&i).cloned().unwrap_or_default();
        let signal = g
            .signals
            .get(&i)
            .and_then(|v| v["kind"].as_str())
            .unwrap_or("");
        let target = g
            .signals
            .get(&i)
            .and_then(|v| v["target"].as_str())
            .and_then(|id| g.units.iter().position(|u| u.id == id && u.visible()));
        let local = if h.signal == Some(i) {
            h.toast.as_ref()
        } else {
            None
        };
        let remaining = local.map_or(0., |(_, t)| *t);
        if note.is_empty()
            && signal.is_empty()
            && (!self.last_note.is_empty() || !self.last_signal.is_empty())
            && local.is_none()
            && self.target.is_none()
        {
            self.words.clear();
        }
        if !note.is_empty() && note != self.last_note {
            self.spoken = clock;
            self.words = note.clone();
            self.icon.clear();
            self.target = None;
        }
        if (!signal.is_empty()
            && (signal != self.last_signal
                || target.is_some_and(|j| self.target.as_ref() != Some(&g.units[j].id))))
            || remaining > self.remaining
        {
            let id = local.map_or(signal, |(key, _)| key);
            self.spoken = clock;
            self.words = c.word(id);
            self.target = None;
            if id == "attack"
                && let Some(j) = target
            {
                self.target = Some(g.units[j].id.clone());
                self.words = format!("{} · {}", self.words, name(c, h, g, j));
            }
            self.icon = format!("signal/{id}");
        }
        self.last_note = note;
        self.last_signal = signal.to_owned();
        self.remaining = remaining;
    }
    fn draw(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        clock: f32,
        speaker: &str,
        plates: &mut Vec<Plate>,
    ) {
        if self.words.is_empty() || clock - self.spoken >= 2.5 {
            return;
        }
        let line = format!("{speaker} · {}", self.words);
        let message = line.chars().take(51).collect::<String>();
        let (a, b) = c.pair(&message, 245, 16);
        let lines = [a, b]
            .into_iter()
            .flat_map(|part| {
                let (head, tail) = c.pair(part, 245, 16);
                [head, tail]
            })
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>();
        let pad = if self.icon.is_empty() { 0 } else { 27 };
        let w = lines
            .iter()
            .map(|l| c.width(l, 16))
            .max()
            .unwrap_or_default()
            + 20
            + pad;
        let h = lines.len() as i32 * 21 + 12;
        let p = Plate::reserve(plates, x - w / 2 - 2, y - h - 12, w + 4, h + 8);
        let (x0, y0) = (p.x + 2, p.y + 2);
        c.round(x0 - 2, y0 - 2, w + 4, h + 6, 13, 0x482b29);
        c.round(x0, y0, w, h, 11, 0xfff4d2);
        if y0 + h <= y {
            c.text(
                x.clamp(x0 + 11, x0 + w - 11) - 7,
                y0 + h - 7,
                15,
                0xfff4d2,
                "▼",
            );
        }
        if pad != 0 {
            c.icon(x0 + 5, y0 + 2, 29, &self.icon);
        }
        for (j, s) in lines.iter().enumerate() {
            c.text(x0 + 10 + pad, y0 + 5 + j as i32 * 21, 16, 0x302229, s)
        }
    }
}
pub(super) fn form(u: &Unit) -> &str {
    match u.kind.as_str() {
        "joker_color" | "joker_plain" if u.status("joker_color") > 0 => "joker_color",
        "joker_color" | "joker_plain" => "joker_plain",
        _ if u.status("winch") > 0 => "winch",
        _ if u.status("dazzle_bat") > 0 => "dazzle_bat",
        _ if u.status("wisp") > 0 => "wisp",
        _ if u.status("trench_counter") == 2 => "trench_builder",
        _ if u.status("trench_counter") == 4 => "trench_worm",
        other => other,
    }
}
pub fn name(c: &Canvas, h: &Hud, g: &Game, i: usize) -> String {
    let u = &g.units[i];
    if u.human() {
        return c.word(h.members[i]);
    }
    if matches!(u.kind.as_str(), "flag" | "flag_false") && !super::tactics::orchard::known(g, u) {
        return c.word("pennant");
    }
    if let Some(suit) = u.kind.strip_prefix("suit_")
        && let rank @ 1..=10 = u.status("rank")
    {
        let rank = if rank == 1 {
            "A".to_owned()
        } else {
            rank.to_string()
        };
        return format!("{} {rank}", c.word(&format!("xph_{suit}")));
    }
    if matches!(
        form(u),
        "joker_color"
            | "joker_plain"
            | "trench_builder"
            | "trench_worm"
            | "winch"
            | "dazzle_bat"
            | "wisp"
    ) {
        return c.word(&format!("enemy_{}", form(u)));
    }
    let key = if matches!(u.kind.as_str(), "bat" | "snake")
        && g.data
            .expedition
            .as_deref()
            .is_some_and(|e| e.theme == "letters")
    {
        if u.kind == "bat" {
            "enemy_letter_b".into()
        } else {
            "enemy_letter_s".into()
        }
    } else {
        format!("enemy_{}", u.kind)
    };
    let mut title = g
        .data
        .monsters
        .get(&u.kind)
        .map(|m| c.localized(&key, &m.title))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| c.word(&u.kind));
    if !u.boss
        && !u.passive
        && u.role != "ally"
        && g.units.iter().filter(|b| b.kind == u.kind).nth(1).is_some()
    {
        let n = g.units[..=i].iter().filter(|b| b.kind == u.kind).count();
        if g.data.expedition.is_some() {
            title.push(' ');
        }
        title.push_str(&n.to_string());
    }
    title
}
pub fn statuses(u: &Unit) -> Vec<&'static str> {
    let mut list = Vec::new();
    if let Some(symbol) = chambers::badge(u) {
        list.push(symbol);
    }
    for (yes, key) in [
        (!u.alive() && !u.human(), "down"),
        (u.frozen, "frozen"),
        (u.cage > 0, "caged"),
        (u.shield > 0, "shield"),
        (u.tired > 0. || u.interrupted, "tired"),
        (u.bonus > 0. || u.extra > 0., "buff"),
        (u.alive() && u.status("rage") > 0, "rage"),
    ] {
        if yes {
            list.push(key)
        }
    }
    if u.status("stamina_cap") > 0 || u.status("stamina_debt") > 0 {
        list.push("weakened");
    }
    if u.status("sticky") > 0 || u.status("trapped") > 0 {
        list.push("stuck");
    }
    if u.status("hunter") > 0 && !list.contains(&"buff") {
        list.push("buff");
    }
    if u.status("angle_lock") > 0 {
        list.push("locked");
    }
    if u.status("stamina_tax") > 0 {
        list.push("heavy");
    }
    for key in [
        "stone",
        "stuck",
        "weakened",
        "locked",
        "heavy",
        "thorns",
        "invulnerable",
        "marked",
        "buff",
    ] {
        if u.status(key) > 0 && !list.contains(&key) {
            list.push(key)
        }
    }
    list
}

fn range_from_party(g: &Game, i: usize) -> Option<f64> {
    let u = &g.units[i];
    if g.actor().human() && g.current != i {
        return Some((g.actor().x - u.x).abs());
    }
    g.units[..g.seats]
        .iter()
        .filter(|v| v.alive() && v.id != u.id)
        .map(|v| (u.x - v.x).abs())
        .reduce(f64::min)
}
#[derive(Clone, Copy)]
struct Plate {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
impl Plate {
    fn hits(self, b: Self) -> bool {
        self.x < b.x + b.w + 3
            && b.x < self.x + self.w + 3
            && self.y < b.y + b.h + 4
            && b.y < self.y + self.h + 4
    }
    // Prefer a short horizontal offset over a tall stack of numbers.
    fn reserve(plates: &mut Vec<Plate>, x: i32, y: i32, w: i32, h: i32) -> Self {
        let mut best = Plate { x, y: 149, w, h };
        let mut score = (usize::MAX, i32::MAX);
        // A broad boss title can reach the upper limit of the placement
        // area. Try its two actual edges when there is no space above it.
        let edges = plates
            .iter()
            .filter(|p| p.y < 149 + h + 4)
            .flat_map(|p| [p.x - x - w - 6, p.x + p.w + 6 - x]);
        for dx in [0, -w / 2, w / 2, -w - 6, w + 6, -w - 44, w + 44]
            .into_iter()
            .chain(edges)
        {
            let mut p = Plate {
                x: (x + dx).clamp(5, W - 5 - w),
                y: y.clamp(149, 538 - h),
                w,
                h,
            };
            while let Some(top) = plates.iter().filter(|q| p.hits(**q)).map(|q| q.y).min() {
                if p.y == 149 {
                    break;
                }
                p.y = (top - h - 5).max(149);
            }
            let hits = plates.iter().filter(|q| p.hits(**q)).count();
            let cost = (hits, (p.x - x).abs() + (p.y - y).abs());
            if cost < score {
                best = p;
                score = cost;
            }
            if score == (0, 0) {
                break;
            }
        }
        plates.push(best);
        best
    }
}
impl Names {
    pub fn number(&mut self, x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
        let p = Plate::reserve(&mut self.plates, x, y, w, h);
        (p.x, p.y)
    }
    pub fn draw(&mut self, c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>, clock: f32) {
        self.plates.clear();
        if g.result.is_some() || g.selecting() || h.journal {
            self.chat = Default::default();
            return;
        }
        if self.stage != Some(g.stage) {
            self.chat = Default::default();
            self.stage = Some(g.stage);
        }
        for i in 0..g.seats {
            self.chat[i].message(c, g, h, i, clock)
        }
        if play
            .and_then(|s| s.latest("clear", ""))
            .is_some_and(|t| t > 0.22)
        {
            return;
        }
        let table = !h.ruler
            && g.data
                .expedition
                .as_ref()
                .is_some_and(|e| e.theme == "suits");
        if table {
            // Reserve the same space for floating damage and status labels.
            self.plates.extend([
                Plate {
                    x: 1055,
                    y: 156,
                    w: 210,
                    h: 89,
                },
                Plate {
                    x: 480,
                    y: 481,
                    w: 390,
                    h: 94,
                },
            ]);
        }
        let mut occupied = self.plates.clone();
        let reserved = occupied.len();
        let mut speech = vec![];
        let actor = g.actor();
        if play.is_none() && actor.human() && actor.alive() && !g.selecting() {
            for p in g
                .preview_path(h.facing, h.angle as i32, h.preview_power(g), h.plane)
                .iter()
                .step_by(3)
            {
                let (x, y) = c.pos(*p);
                occupied.push(Plate {
                    x: x - 4,
                    y: y - 4,
                    w: 8,
                    h: 8,
                });
            }
        }
        let airborne: Vec<_> = play
            .into_iter()
            .flat_map(|s| {
                s.motion.paths.iter().filter_map(|p| {
                    let (point, done) = flight(p, s.time)?;
                    (!done).then_some(c.lens.project(point))
                })
            })
            .collect();
        let mut order = (0..g.units.len()).collect::<Vec<_>>();
        order.sort_by_key(|i| (*i != g.current, !g.units[*i].human(), !g.units[*i].boss));
        let mut sides = [0; 2];
        let in_tower = g.map().surface == "tower";
        let chamber = matches!(g.map().surface.as_str(), "kiln" | "harbor");
        for i in order {
            let u = &g.units[i];
            if table
                && ((u.kind.starts_with("joker_") && u.hp <= 1)
                    || play.is_some_and(|s| s.crossing().is_some()))
            {
                // The only remaining target is the nose. During a swap, the
                // plates would cover the lower Joker and reveal the destination.
                continue;
            }
            if !crate::expedition::visible(g, i)
                || crate::expedition::anonymous(g, i)
                || (g.retries() && (u.passive || !u.alive() && u.human()))
            {
                continue;
            }
            let active = i == g.current && !g.selecting() && g.result.is_none();
            if u.kind == "spring"
                && g.units.iter().any(|v| {
                    v.kind == "ice_wall"
                        && (v.x - u.x).abs() < 0.001
                        && (v.alive()
                            || play
                                .is_some_and(|s| s.latest("down", &v.id).is_some_and(|v| v < 0.48)))
                })
            {
                continue;
            }
            let fallen = !u.alive() && matches!(u.kind.as_str(), "elder" | "younger");
            if !u.alive() && !u.human() && !fallen
                || active && play.is_some_and(|s| s.flying() || s.departed())
            {
                continue;
            }
            let p = xy(u.feet());
            let shown = if fallen {
                u.height as f32 - 0.32
            } else if u.kind == "gate" && u.hp < u.hp_max {
                let collapse = play
                    .and_then(|s| s.latest("damage", &u.id))
                    .map_or(1., |t| ((t - 0.09) * 2.4).clamp(0., 1.));
                u.height as f32 * (1. - collapse * 0.5)
            } else {
                u.height as f32 + if u.alive() { 0. } else { 0.28 }
            };
            let head = c.lens.project(p + Vec2::Y * shown);
            let x = head.x.round() as i32;
            let y = head.y.round() as i32;
            let title = if fallen {
                format!("{} · {}", name(c, h, g, i), c.word("down"))
            } else {
                name(c, h, g, i)
            };
            let marked = self
                .chat
                .iter()
                .any(|b| clock - b.spoken < 2.5 && b.target.as_ref() == Some(&u.id));
            let track =
                active || marked || u.human() || u.boss || u.role == "ally" || in_tower || chamber;
            let vertical =
                (0..W).contains(&x) && !((if u.boss { 192 } else { 159 })..552).contains(&y);
            if !(0..W).contains(&x) || vertical && track {
                if track && !h.ruler {
                    let side = usize::from(x > W / 2);
                    let dir = if vertical {
                        if y >= 552 { "↓" } else { "↑" }
                    } else if side == 0 {
                        "←"
                    } else {
                        "→"
                    };
                    let px = if side == 0 { 11 } else { W - 211 };
                    let py = if in_tower || chamber || g.retries() || g.data.expedition.is_some() {
                        168
                    } else {
                        105
                    } + sides[side];
                    let measure = range_from_party(g, i);
                    let (line, details) = if chamber {
                        chambers::edge(c, u, &title, dir, measure, !actor.human())
                    } else {
                        let line = if let Some(d) = measure {
                            let near = if !actor.human() {
                                c.word("nearest")
                            } else {
                                String::new()
                            };
                            format!("{dir} {title}  {near} {d:.1}{}", c.word("distance"))
                        } else {
                            format!("{dir} {title}")
                        };
                        (line, format!("{} / {}", u.hp, u.hp_max))
                    };
                    let skill = if u.frozen || fallen {
                        ""
                    } else if active {
                        super::info::acting_skill(g, u, play)
                    } else {
                        &u.next_move
                    };
                    // Three offscreen teammates can share an edge with a
                    // mechanism. Keep its counter and symbol below the stack.
                    let beside_pan =
                        g.map().name == "harbor_balance" && u.human() && skill.is_empty();
                    let high = if beside_pan {
                        35
                    } else if !skill.is_empty() {
                        87
                    } else if chamber {
                        51
                    } else {
                        59
                    };
                    if py + high >= 538 {
                        continue;
                    }
                    let edge = Plate {
                        x: px,
                        y: py,
                        w: 200,
                        h: high,
                    };
                    self.plates.push(edge);
                    occupied.push(edge);
                    if marked {
                        c.round(px - 3, py - 3, 206, high + 6, 15, 0xff663a);
                    }
                    c.round(px, py, 200, high, 13, 0x182c32);
                    if beside_pan {
                        c.icon(px + 4, py + 1, 33, &super::battle::icon(g, h, i));
                        if marked {
                            c.icon(px + 23, py + 15, 20, "signal/attack");
                        }
                        c.words_fit(px + 45, py, 148, 14, 0xffda8c, &line);
                        c.words_fit(px + 45, py + 17, 148, 13, LIGHT, &details);
                    } else {
                        c.icon(px + 5, py + 6, 46, &super::battle::icon(g, h, i));
                        if marked {
                            c.icon(px + 32, py + 28, 25, "signal/attack");
                        }
                        c.words_fit(px + 57, py + 6, 133, 16, 0xffda8c, &line);
                        c.words_fit(px + 57, py + 30, 133, 14, LIGHT, &details);
                    }
                    if !skill.is_empty() {
                        c.round(px + 6, py + 52, 188, 29, 9, 0x723325);
                        c.icon(px + 12, py + 49, 35, &super::info::intent_icon(u, skill));
                        let next = super::info::move_name(c, g, u, skill);
                        let desc = if in_tower {
                            tower::line(c, g, u, skill, play)
                        } else if skill == "gaze" {
                            c.word("eyes_next")
                        } else {
                            format!("{} · {next}", c.word("next_move"))
                        };
                        c.words_fit(px + 57, py + 55, 133, 16, 0xffe2ab, &desc);
                    }
                    sides[side] += high + 5;
                }
                continue;
            }
            if active && u.human() && u.alive() && u.stamina < 1e-6 && u.free_walk <= 1e-6 {
                let (x, y) = c.pos(u.feet());
                c.label(x, y + 6, &c.word("spent"), 0xffbd55);
            }
            let title = if chamber {
                chambers::label(c, u, title)
            } else {
                title
            };
            let tint = if u.human() {
                TEAM[i]
            } else if chambers::instrument(u) {
                if matches!(u.kind.as_str(), "tide_pan" | "harbor_lamp")
                    && u.status("lit") == 0
                    && u.status("light_pan") == 0
                {
                    0x80959f
                } else {
                    GOLD
                }
            } else if u.role == "ally" {
                0x98ef9a
            } else if u.boss {
                0xff8656
            } else {
                0xed6461
            };
            let text = if fallen || g.duel && !u.alive() {
                title
            } else if u.human() || u.boss || u.role == "ally" || in_tower {
                if u.alive() {
                    if u.cage > 0 {
                        format!("{title} {}   {} {}", u.hp, c.word("vine"), u.cage)
                    } else {
                        format!("{title} {}", u.hp)
                    }
                } else {
                    format!("{title} {}", c.word("ghost"))
                }
            } else {
                title
            };
            let text = if u.human() && u.alive() && g.map().name == "medusa" {
                let dir = if active { h.facing } else { u.facing };
                let facing = if dir == Facing::Left { "←" } else { "→" };
                let hold = if u.status("trapped") > 0 {
                    c.word("caught")
                } else {
                    String::new()
                };
                format!("{facing} {text}{hold}")
            } else {
                text
            };
            let text = if in_tower {
                tower::tag(c, u, text, play)
            } else {
                text
            };
            let text = if g.data.expedition.is_some() && u.boss && u.status("segments") > 1 {
                format!(
                    "{text}  {} {}/{}",
                    c.word("xp_phase"),
                    u.status("phase").max(1),
                    u.status("segments")
                )
            } else {
                text
            };
            let text = if g.data.expedition.is_some() && u.status("mark") > 0 {
                let limit = crate::expedition::view(g)["mark_limit"]
                    .as_i64()
                    .unwrap_or(3);
                format!(
                    "{text}  {} {}/{limit}",
                    c.word("xp_marks"),
                    u.status("mark")
                )
            } else if g.data.expedition.is_some() && u.status("bound") > 0 {
                format!("{text}  {} {}", c.word("caged"), u.status("bound"))
            } else {
                text
            };
            let text = if u.status("dazzle") > 0 {
                format!("{text}  {} ×{}", c.word("dazzle"), u.status("dazzle"))
            } else if u.status("wisp_shield") > 0 {
                format!("{text}  {} {}%", c.word("shield"), u.status("wisp_shield"))
            } else {
                text
            };
            let size = if u.boss || u.human() { 14 } else { 13 };
            let mut w = (c.width(&text, size) + 12).max(if u.boss { 108 } else { 55 });
            if marked {
                w += 28;
            }
            let symbols = statuses(u);
            let intent = if !u.human()
                && u.alive()
                && (u.boss || active || in_tower || chamber || u.next_move.starts_with("trench_"))
                && !u.frozen
            {
                if active {
                    super::info::acting_skill(g, u, play)
                } else {
                    &u.next_move
                }
            } else {
                ""
            };
            let special_intent = if intent.is_empty() {
                None
            } else if in_tower {
                Some(tower::line(c, g, u, intent, play))
            } else if g.retries() {
                Some(super::tactics::orchard::attack(c, g, u, intent, play))
            } else {
                None
            };
            if let Some(desc) = &special_intent {
                w = w.max(c.width(desc, 14) + 37);
            } else if !intent.is_empty() {
                w = w.max(
                    c.width(
                        &format!(
                            "{} · {}",
                            c.word("will_act"),
                            super::info::move_name(c, g, u, intent)
                        ),
                        14,
                    ) + 37,
                );
            }
            w = w.max(symbols.len() as i32 * 23 + 4);
            let ih = if intent.is_empty() { 0 } else { 29 };
            let sh = if symbols.is_empty() { 0 } else { 23 };
            let headroom = if u.cage > 0 {
                41
            } else if active {
                18
            } else {
                8
            };
            let bottom = y - headroom;
            let center = if active && u.human() {
                x - (h.facing.sign() * 16.) as i32
            } else {
                x
            };
            let gauge = if u.kind == "heart" && u.alive() {
                w = w.max(164);
                29
            } else {
                0
            };
            w = w.min(320);
            let height = 27 + ih + sh + gauge;
            let rect = |dx: i32, dy: i32| Plate {
                x: (center + dx - w / 2).clamp(2, W - w - 2),
                y: bottom - height - dy,
                w,
                h: height,
            };
            let mut chosen = rect(0, 0);
            'search: for dy in [0, 15, 31, 49, 66, 87, 111] {
                for dx in [0, -9, 9, -18, 18, -30, 30] {
                    let r = rect(dx, dy);
                    if r.y >= 146 && !occupied.iter().any(|v| r.hits(*v)) {
                        chosen = r;
                        break 'search;
                    }
                }
            }
            if occupied[..reserved].iter().any(|r| chosen.hits(*r)) {
                // A high platform can put the entire label above the normal
                // search area. Slide it to the inside edge and keep its stem.
                if chosen.y < 245 && chosen.x + w >= 1052 {
                    chosen.x = 1048 - w;
                    chosen.y = chosen.y.max(146);
                } else {
                    chosen.y = chosen.y.min(475 - chosen.h);
                }
            }
            if airborne.iter().any(|p| {
                let pad = if play.is_some_and(Playback::flying) {
                    41
                } else {
                    12
                };
                chosen.hits(Plate {
                    x: p.x as i32 - pad,
                    y: p.y as i32 - pad,
                    w: 2 * pad,
                    h: 2 * pad,
                })
            }) {
                continue;
            }
            occupied.push(chosen);
            self.plates.push(chosen);
            let left = chosen.x;
            let mid = left + w / 2;
            let top = chosen.y + ih + sh + gauge;
            if gauge > 0 {
                tower::allowance(c, u, left, chosen.y + ih, w);
            }
            let tip = top + 27;
            if tip + 5 < bottom {
                let tie = x.clamp(left + 6, left + w - 6);
                c.fill(
                    tie,
                    tip,
                    2,
                    bottom - tip,
                    if u.human() { TEAM[i] } else { 0xffdfc5 },
                );
            }
            if active {
                c.round(left - 2, top - 2, w + 4, 31, 10, 0xffca48);
                let arrow = if u.human() {
                    x - (h.facing.sign() * 16.) as i32
                } else {
                    x
                };
                c.text(arrow - 8, bottom - 4, 15, 0x44201b, "▼");
                c.text(arrow - 8, bottom - 6, 15, 0xffde58, "▼");
            }
            if marked {
                c.round(left - 3, top - 3, w + 6, 33, 11, 0xff653c);
            }
            c.round(left, top, w, 27, 8, 0x1b2429);
            if marked {
                c.icon(left + 1, top - 1, 23, "signal/attack");
            }
            c.centered(
                mid + if marked { 11 } else { 0 },
                top + 1,
                w - if marked { 32 } else { 10 },
                size,
                if u.human() { 0xfff4d3 } else { 0xffdfc7 },
                &text,
            );
            c.round(left + 5, top + 19, w - 10, 5, 3, 0x602d35);
            let length =
                ((w - 10) as f32 * u.hp.max(0) as f32 / u.hp_max.max(1) as f32).round() as i32;
            if u.alive() {
                c.round(left + 5, top + 19, length.max(2), 5, 3, tint);
                c.fill(left + 6, top + 19, length - 2, 1, 0xffefc4);
            }
            for (j, key) in symbols.iter().enumerate() {
                let px = mid - (symbols.len() as i32 * 22) / 2 + 22 * j as i32;
                c.round(px, top - 24, 21, 21, 10, 0x192d36);
                c.icon(px - 2, top - 26, 25, &format!("status/{key}"));
            }
            if !intent.is_empty() {
                let copy = if active && u.kind == "mirror" {
                    play.and_then(Playback::imitation).and_then(|shot| {
                        g.units[..g.seats]
                            .iter()
                            .position(|v| v.id == shot.target())
                    })
                } else {
                    None
                };
                let icon = copy.map_or_else(
                    || super::info::intent_icon(u, intent),
                    |i| format!("portrait/{}", h.members[i]),
                );
                let desc = super::info::move_name(c, g, u, intent);
                let line = if let Some(line) = special_intent {
                    line
                } else if intent == "gaze" && !active {
                    c.word("eyes_next")
                } else if active
                    && play.is_some_and(|s| s.attack.as_ref().is_some_and(|a| s.time >= a.hit))
                {
                    format!("{} · {desc}", c.word("now_act"))
                } else {
                    format!("{} · {desc}", c.word("will_act"))
                };
                let width = (c.width(&line, 14) + 37).min(320);
                let px = (mid - width / 2).clamp(2, W - width - 2);
                let py = chosen.y;
                c.round(
                    px,
                    py,
                    width,
                    26,
                    9,
                    if active { 0x9f3426 } else { 0x623524 },
                );
                c.icon(px - 1, py - 1, 28, &icon);
                c.words_fit(px + 28, py + 3, width - 35, 14, 0xffe7ab, &line);
            }
            if u.human() {
                speech.push((i, mid, chosen.y))
            }
        }
        for (i, x, y) in speech {
            let speaker = name(c, h, g, i);
            self.chat[i].draw(c, x, y, clock, &speaker, &mut self.plates);
        }
        if let Some(s) = play
            && s.no_landing()
            && s.latest("land", "").is_some()
        {
            c.label(
                W / 2,
                156,
                &c.word(if s.orchard_interception() {
                    "plane_hit"
                } else {
                    "no_landing"
                }),
                GOLD,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_boss_cannot_be_its_own_range_reference() {
        let _ = crate::tests::duel();
        let (c, _, _) = crate::capture::scene("panel", "jungle", 1).unwrap();
        let mut g = c.mode.as_ref().unwrap().game().clone();
        let i = g.units.iter().position(|u| u.boss).unwrap();
        for j in 0..g.seats {
            g.units[j].x = 2. + j as f64;
        }
        g.units[i].x = 14.;
        g.current = i;
        assert_eq!(range_from_party(&g, i), Some(13. - g.seats as f64));
        g.current = 0;
        assert_eq!(range_from_party(&g, i), Some(12.));
    }
    #[test]
    fn a_volley_clears_a_wide_plate_at_the_top_margin() {
        let mut tags = Names::default();
        let boss = Plate {
            x: 115,
            y: 191,
            w: 275,
            h: 56,
        };
        tags.plates.push(boss);
        tags.number(217, 122, 80, 66);
        let hits = tags.plates[1];
        assert!(!hits.hits(boss));
        assert!(hits.y >= 149 && hits.x > 0 && hits.x + hits.w < W);
    }

    #[test]
    fn melee_and_a_second_hit_clear_both_nameplates() {
        let mut badges = Names::default();
        badges.plates.extend([
            Plate {
                x: 431,
                y: 276,
                w: 128,
                h: 56,
            },
            Plate {
                x: 397,
                y: 242,
                w: 74,
                h: 27,
            },
        ]);
        badges.number(420, 253, 78, 48);
        badges.number(420, 253, 78, 45);
        for i in 2..4 {
            assert!(badges.plates[i].y >= 149);
            assert!(!badges.plates[..i].iter().any(|p| badges.plates[i].hits(*p)));
        }
    }
}
