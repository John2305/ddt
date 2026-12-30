//! Show the action and its counter in one glance, without covering the shot.
pub(in crate::view) mod chambers;
mod letters;
pub(super) mod orchard;
mod temple;
pub(super) mod tower;
use super::*;

pub fn draw(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>) {
    if h.paused || h.ruler || g.selecting() || g.result.is_some() || g.duel {
        return;
    }
    if h.journal {
        return;
    }
    if g.data.expedition.is_some() {
        super::journey::notice(c, g, h, play);
        return;
    }
    if let Some(p) = play {
        if p.latest("clear", "").is_some() {
            return;
        }
        if p.motion.paths.iter().any(|path| {
            crate::lens::flight(path, p.time)
                .is_some_and(|(w, done)| !done && c.lens.project(w).y < 165.)
        }) {
            return;
        }
    }
    let Some((icon, head, body, critical)) = hint(c, g, h, play) else {
        return;
    };
    let pad = 47;
    let limit = if g.retries() { 690 } else { 790 };
    let width = (pad + c.width(&head, 17) + 54 + c.width(&body, 16)).min(limit);
    // Reserve room for the entire counter before giving the cue extra space.
    let avail = width - pad - 46;
    let min_head = c.width(&head, 12);
    let min_body = c.width(&body, 12);
    let stacked = min_head + min_body > avail;
    let lhs = if stacked {
        avail * min_head / (min_head + min_body)
    } else {
        c.width(&head, 17)
            .min((avail - c.width(&body, 15)).max(min_head))
    };
    let height = if stacked { 48 } else { 38 };
    let x = ((W - width) / 2).max(if g.retries() { 301 } else { 0 });
    let y = 104;
    c.round(x, y + 3, width, height, 18, 0x172627);
    c.round(
        x,
        y,
        width,
        height,
        18,
        if critical { 0x873323 } else { 0x19393c },
    );
    let offset = (height - 38) / 2;
    c.round(x + 4, y + offset + 3, 32, 32, 16, 0x12212c);
    c.icon(x + 2, y + offset, 37, &icon);
    c.fill(
        x + pad + lhs + 15,
        y + 9,
        2,
        height - 18,
        if critical { 0xe49c6a } else { 0x508283 },
    );
    for (start, w, size, tint, text) in [
        (x + pad, lhs, 17, 0xffdc71, head),
        (x + pad + lhs + 31, avail - lhs, 16, 0xfff3d7, body),
    ] {
        if stacked && c.width(&text, 14) > w {
            let (a, b) = c.pair(&text, w, 14);
            c.words_fit(start, y + 2, w, 14, tint, a);
            c.words_fit(start, y + 22, w, 14, tint, b);
        } else {
            c.words_fit(start, y + (height - size - 8) / 2, w, size, tint, &text);
        }
    }
}

type Hint = (String, String, String, bool);
fn hint(c: &Canvas, g: &Game, h: &Hud, p: Option<&Playback>) -> Option<Hint> {
    if let Some(gift) = p.and_then(|s| {
        s.recent()
            .find(|e| e.kind() == "pickup" && e.event["source"] != e.event["target"])
    }) && let Some(i) = g.units.iter().position(|u| u.id == gift.target())
    {
        let item = crate::timeline::tag(&gift.event, "item");
        return Some((
            format!("portrait/{}", h.members[i]),
            format!(
                "{}  {}  {}",
                tags::name(c, h, g, i),
                c.word("received"),
                c.word(item)
            ),
            c.word("ghost_delivery"),
            false,
        ));
    }
    match g.map().name.as_str() {
        "gate" | "crown" | "roller" if g.retries() => orchard::hint(c, g, h, p),
        "glob" | "choir" | "clock" | "heart" => tower::hint(c, g, h, p),
        "swarm" | "shell" | "grove" => jungle(c, g, h, p),
        "escort" | "nursery" | "brothers" | "drake" => temple::hint(c, g, h, p),
        "ambush" | "thieves" | "medusa" | "mirror" => letters::hint(c, g, h, p),
        _ if matches!(g.map().surface.as_str(), "kiln" | "harbor") => chambers::hint(c, g, p),
        _ => None,
    }
}
fn jungle(c: &Canvas, g: &Game, h: &Hud, p: Option<&Playback>) -> Option<Hint> {
    let act = g.actor();
    if let Some(s) = p
        && s.latest("interrupt", "").is_some()
    {
        return Some((
            "item/ice".into(),
            c.word("stopped_light"),
            c.word("stop_bonus"),
            false,
        ));
    }
    if let Some((i, u)) = g.units[..g.seats]
        .iter()
        .enumerate()
        .find(|(_, u)| u.cage > 0 && u.alive())
    {
        return Some((
            "status/caged".into(),
            format!("{}   {} {}", tags::name(c, h, g, i), c.word("vine"), u.cage),
            c.word("break_now"),
            true,
        ));
    }
    let mut target = g.current;
    if act.human() {
        target = g
            .units
            .iter()
            .position(|u| u.boss && u.alive() && (u.charging || u.interrupted || u.tired > 0.))
            .or_else(|| g.units.iter().position(|u| u.alive() && u.kind == "spark"))
            .or_else(|| g.units.iter().position(|u| u.alive() && u.boss))
            .or_else(|| {
                g.order().iter().find_map(|id| {
                    g.units
                        .iter()
                        .position(|u| !u.human() && u.alive() && !u.frozen && &u.id == id)
                })
            })?;
    }
    let u = &g.units[target];
    if !u.alive() || u.frozen {
        return None;
    }
    let atk = p.and_then(|s| s.attack.as_ref()).filter(|_| !act.human());
    let skill = atk.map_or(u.next_move.as_str(), |a| &a.skill);
    let mut icon = info::intent_icon(u, skill);
    let title = tags::name(c, h, g, target);
    let mut head = format!("{title}  ·  {}", info::move_name(c, g, u, skill));
    let mut urgent = false;
    let body = match u.kind.as_str() {
        "crawler" => {
            let far = p.is_some_and(|p| {
                !act.human() && p.attack.is_none() && p.cues.iter().any(|c| c.kind() == "walk")
            });
            if far {
                head = format!("{title}  ·  {}", c.word("approaching"));
            }
            c.word("avoid_bite")
        }
        "pitcher" => c.word("avoid_seed"),
        "captain" => {
            if p.and_then(|p| p.swivel(u)).is_some() {
                head = c.word("shell_rear");
                c.word("shell_turn")
            } else if u.weak[1] > 1. && act.human() {
                let dir = if u.facing == Facing::Left {
                    "→"
                } else {
                    "←"
                };
                head = format!(
                    "{}  ·  {}",
                    c.word("next_move"),
                    info::move_name(c, g, u, skill)
                );
                c.word("back_open")
                    .replace("{0}", dir)
                    .replace("{1}", &format!("{:.0}", u.weak[1] * 100.))
                    .replace("{2}", &format!("{:.0}", u.weak[0] * 100.))
            } else {
                c.word(match skill {
                    "jump" => "jump_to",
                    "ram" => "avoid_ram",
                    _ => "avoid_stone",
                })
            }
        }
        "spark" => {
            urgent = true;
            c.word("avoid_burst")
        }
        "old_tree" => {
            if u.tired > 1. && act.human() {
                icon = "status/tired".into();
                head = format!("{title}  ·  {}", c.word("tired_state"));
                c.word("weak_open")
                    .replace("{0}", &format!("{:.0}", u.tired))
            } else if u.charging && (act.human() || skill == "charge_light") {
                urgent = true;
                icon = "item/ice".into();
                head = c.word("light_ready");
                c.word("ice_stop").replace("{0}", &h.key(11))
            } else {
                c.word(match skill {
                    "summon" => "buds",
                    "quake" => "quake_guard",
                    "vine" => "rescue",
                    "charge_light" => "keep_ice",
                    "release" => "light_out",
                    "tired" => "stop_bonus",
                    _ => return None,
                })
            }
        }
        _ => return None,
    };
    Some((icon, head, body, urgent))
}
