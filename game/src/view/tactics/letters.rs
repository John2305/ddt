//! When the relevant information is a reaction, prioritise its outcome over
//! predicting the next action. Derive return shots from the real volley.
use super::*;
use crate::timeline::tag;

fn reply(c: &Canvas, g: &Game, h: &Hud, p: &Playback) -> Option<String> {
    let fire = p.imitation()?;
    let to = g.units.iter().position(|u| u.id == fire.target())?;
    let burst = p
        .cues
        .iter()
        .filter(|e| e.kind() == "fire" && e.end == fire.end);
    let count = burst.clone().count();
    let angle = burst
        .map(|e| e.event["angle"].as_f64().unwrap_or_default())
        .sum::<f64>()
        / count.max(1) as f64;
    let ammo = match tag(&fire.event, "ammo") {
        "heal" => "heal",
        "ice" => "ice",
        _ if count > 1 => "fork",
        _ => "normal_shot",
    };
    Some(format!(
        "{} {} · {}  {:.0}°",
        c.word("echo_aim"),
        tags::name(c, h, g, to),
        c.word(ammo),
        angle
    ))
}
pub(super) fn hint(c: &Canvas, g: &Game, h: &Hud, p: Option<&Playback>) -> Option<Hint> {
    let a = g.actor();
    let make = |icon: &str, head: &str, body: &str, warn: bool| {
        Some((icon.to_owned(), c.word(head), c.word(body), warn))
    };
    let boss = g.units.iter().find(|u| u.boss && u.alive());
    let here = |id: &str| {
        g.units
            .iter()
            .position(|u| u.id == id)
            .map(|i| tags::name(c, h, g, i))
            .unwrap_or_default()
    };
    if let Some(p) = p {
        for e in p.recent() {
            match e.kind() {
                "reveal" if e.event["spec"]["model"] == "mimic" => {
                    let (what, desc) = match tag(&e.event, "reason") {
                        "shot" => ("box_disarmed", "box_open"),
                        "last" => ("box_alone", "box_open"),
                        "plane" => ("box_air", "first_shot"),
                        _ => ("box_touch", "first_shot"),
                    };
                    return make("intent/mimic_bite", what, desc, what != "box_disarmed");
                }
                "steal" | "recover" => {
                    let back = e.kind() == "recover";
                    let item = tag(&e.event, "loot");
                    let l = item == "stamina";
                    let action = c.word(if back { "got_back" } else { "was_robbed" });
                    let head = format!("{}  {action} {}", here(e.target()), c.word(item));
                    let icon = if l { "leprechaun" } else { "nymph" };
                    let body = if back {
                        "loot_found"
                    } else if l {
                        "stamina_stolen"
                    } else {
                        "boost_stolen"
                    };
                    return Some((format!("intent/{icon}_steal"), head, c.word(body), !back));
                }
                "status"
                    if e.event["status"] == "trapped"
                        && e.event["value"] == 0
                        && g.units[..g.seats]
                            .iter()
                            .any(|u| u.id == e.target() && u.alive()) =>
                {
                    return Some((
                        "intent/flytrap_bite".into(),
                        format!("{} · {}", here(e.target()), c.word("freed_jaws")),
                        c.word("free_now"),
                        false,
                    ));
                }
                "escape" => {
                    let icon = info::intent_icon(a, "flee");
                    return Some((
                        icon,
                        format!("{} · {}", here(&a.id), c.word("gone")),
                        c.word("gone_hint"),
                        true,
                    ));
                }
                "gaze" => {
                    let each = p
                        .recent()
                        .filter(|r| r.kind() == "gaze")
                        .map(|r| {
                            let key = match tag(&r.event, "blocked") {
                                "ground" => "behind_wall",
                                "back" => "look_away",
                                _ => "as_stone",
                            };
                            format!("{} · {}", here(r.target()), c.word(key))
                        })
                        .collect::<Vec<_>>();
                    return Some((
                        "intent/medusa_gaze".into(),
                        c.word("open_eyes"),
                        each.join("     "),
                        true,
                    ));
                }
                _ => {}
            }
        }
    }
    if let Some(u) = boss {
        match u.kind.as_str() {
            "medusa" => {
                if u.status("eyes_next") > 0
                    || u.next_move == "gaze"
                    || a.kind == "medusa"
                        && p.is_some_and(|s| {
                            s.attack.as_ref().is_some_and(|atk| atk.clip == "gaze")
                        })
                {
                    let head = if u.shadows.is_empty() {
                        "gaze_safe"
                    } else {
                        "eyes_next"
                    };
                    return make(
                        "intent/medusa_gaze",
                        head,
                        "avoid_gaze",
                        !u.shadows.is_empty(),
                    );
                }
                if let Some(v) = g.units[..g.seats].iter().find(|u| u.status("stone") > 0) {
                    return Some((
                        "status/stone".into(),
                        format!("{} · {}", here(&v.id), c.word("as_stone")),
                        c.word("stone_skip"),
                        true,
                    ));
                }
                if a.kind == "flytrap" || a.human() && a.status("trapped") > 0 {
                    let locked = if a.human() {
                        true
                    } else {
                        !a.shadows.is_empty()
                    };
                    return make(
                        "intent/flytrap_bite",
                        if locked { "jaw_hold" } else { "jaw_near" },
                        "kill_trap",
                        locked,
                    );
                }
                if a.kind == "snake" {
                    return make("intent/snake_bite", "snake_rear", "avoid_bite", false);
                }
                return match u.next_move.as_str() {
                    "call_snake" => {
                        make("intent/medusa_summon", "calls_snake", "snake_away", false)
                    }
                    "spit_stone" => make("intent/medusa_stone", "closed_eyes", "avoid_spit", false),
                    _ => None,
                };
            }
            "mirror" => {
                let action = p
                    .and_then(|s| s.attack.as_ref())
                    .map_or(u.next_move.as_str(), |atk| &atk.skill);
                if action == "collapse" {
                    if let Some(s) =
                        p.filter(|s| a.kind == "mirror" && s.latest("explosion", "").is_some())
                    {
                        let hit = s
                            .recent()
                            .filter(|e| {
                                e.kind() == "damage" && e.event["value"].as_i64().unwrap_or(0) > 0
                            })
                            .filter_map(|e| {
                                g.units[..g.seats].iter().position(|v| v.id == e.target())
                            })
                            .map(|i| tags::name(c, h, g, i))
                            .fold(Vec::new(), |mut r, x| {
                                if !r.contains(&x) {
                                    r.push(x)
                                }
                                r
                            });
                        let body = if hit.is_empty() {
                            c.word("all_clear")
                        } else {
                            format!("{} {}", c.word("brick_hit"), hit.join("、"))
                        };
                        return Some((
                            "intent/mirror_collapse".into(),
                            c.word("brick_warning"),
                            body,
                            !hit.is_empty(),
                        ));
                    }
                    let n = if u.shadows.is_empty() {
                        p.map_or(0, |s| s.motion.paths.len())
                    } else {
                        u.shadows.len()
                    };
                    let head = format!("{}  × {n}", c.word("brick_warning"));
                    return Some((
                        "intent/mirror_collapse".into(),
                        head,
                        c.word("avoid_ceiling"),
                        true,
                    ));
                }
                if a.kind == "mirror"
                    && let Some(s) = p
                {
                    if s.cues.iter().any(|e| {
                        e.kind() == "fire"
                            && e.event["ammo"] == "mirror_stone"
                            && e.end <= s.time.max(0.)
                    }) && reply(c, g, h, s).is_none()
                    {
                        return make("intent/mirror_rock", "mirror_stone", "avoid_stone", true);
                    }
                    if let Some(text) = reply(c, g, h, s) {
                        let dual = action == "copy_two";
                        let body = if dual { "double_echo" } else { "return_heal" };
                        return Some((info::intent_icon(u, action), text, c.word(body), dual));
                    }
                }
                let pair = u.next_move == "copy_two";
                let warning = if !u.shadows.is_empty() {
                    "avoid_ceiling"
                } else if u.status("mirror_harmless") > 0 {
                    "no_repeat"
                } else if pair {
                    "double_echo"
                } else {
                    "return_heal"
                };
                return Some((
                    info::intent_icon(u, &u.next_move),
                    info::move_name(c, g, u, &u.next_move),
                    c.word(warning),
                    pair || !u.shadows.is_empty(),
                ));
            }
            _ => {}
        }
    }
    if g.map().name == "ambush" && g.boxes.iter().any(|v| !v.rotating) {
        return make("box/heal", "check_box", "first_shot", false);
    }
    if g.map().name == "thieves"
        && let Some(u) = g
            .units
            .iter()
            .find(|u| u.alive() && u.status("fleeing") > 0)
    {
        let target = if a.status("fleeing") > 0 && a.alive() {
            a
        } else {
            u
        };
        let head = format!("{}  {}  →", here(&target.id), c.word("stairs_right"));
        return Some((
            info::intent_icon(target, "flee"),
            head,
            c.word("intercept_loot"),
            true,
        ));
    }
    let u = if a.human() {
        g.order().iter().find_map(|id| {
            g.units
                .iter()
                .find(|u| u.alive() && !u.human() && !u.frozen && &u.id == id)
        })?
    } else {
        a
    };
    let desc = match u.kind.as_str() {
        "bat" => "bat_range",
        "hob" | "orc" => "swing_range",
        "mimic" | "snake" => "avoid_bite",
        "nymph" => "stop_nymph",
        "leprechaun" => "stop_leprechaun",
        _ => return None,
    };
    let skill = if a.human() {
        u.next_move.as_str()
    } else {
        info::acting_skill(g, u, p)
    };
    let head = format!("{} · {}", here(&u.id), info::move_name(c, g, u, skill));
    Some((info::intent_icon(u, skill), head, c.word(desc), false))
}
