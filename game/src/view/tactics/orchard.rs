//! The course is shared by the party. Do not give away either kind of
//! concealed trap in the overview or the ruler.
use super::*;
use crate::timeline::tag;
use ddt_core::Unit;

pub(in crate::view) fn known(g: &Game, u: &Unit) -> bool {
    u.status("active") > 0
        || u.status("covered") > 0
        || g.units.iter().any(|v| v.kind == "flag_false" && !v.alive())
}
pub(in crate::view) fn exhausted(g: &Game) -> bool {
    g.retries() && g.goal("lives") >= g.map().limit
}
pub(in crate::view) fn waiting(c: &Canvas, g: &Game) -> String {
    c.word(if exhausted(g) {
        "lives_empty"
    } else {
        "at_flag"
    })
}
fn plate(c: &mut Canvas, g: &Game, x: i32, y: i32, flash: f32) {
    let used = g.goal("lives");
    let cap = g.map().limit.max(1);
    let left = (cap - used).max(0);
    let warning = left <= 2;
    let bg = if warning { 0x752330 } else { 0x352631 };
    c.round(x, y + 4, 277, 67, 15, 0x271c1d);
    c.round(x, y, 277, 67, 15, if warning { 0xff6846 } else { 0xe4a35a });
    c.round(
        x + 3,
        y + 3,
        271,
        61,
        12,
        crate::geo::blend(bg, 0xbc392b, flash),
    );
    let count = c.word("deaths").replace("{0}", &used.to_string());
    c.center(
        x + 90,
        y + 4 - (flash * 3.) as i32,
        28 + (flash * 3.) as i32,
        0xffe9ab,
        &count,
    );
    c.fill(x + 174, y + 10, 2, 30, 0xb67f46);
    c.center(
        x + 223,
        y + 13,
        17,
        if warning { 0xffcb87 } else { 0xabf5d6 },
        &c.word("lives_left").replace("{0}", &left.to_string()),
    );
    let span = (243 / cap as i32).max(1);
    for i in 0..cap as i32 {
        let px = x + (277 - span * cap as i32) / 2 + i * span;
        let live = i < left as i32;
        c.round(
            px,
            y + 47,
            span - 3,
            10,
            4,
            if live {
                if warning { 0xff594e } else { 0xed5370 }
            } else {
                0x71505a
            },
        );
        if live {
            c.round(px + 2, y + 48, span - 7, 3, 1, 0xffb195);
        } else {
            c.fill(px + span / 2 - 2, y + 49, 2, 6, 0x472e3b);
        }
    }
}
pub(in crate::view) fn counter(c: &mut Canvas, g: &Game, p: Option<&Playback>) {
    let kick = p
        .and_then(|s| s.latest("life", ""))
        .map_or(0., |t| (1. - t * 2.).clamp(0., 1.));
    plate(c, g, 10, 92, kick)
}
pub(in crate::view) fn score(c: &mut Canvas, g: &Game) {
    plate(c, g, 901, 43, 0.);
}
pub(in crate::view) fn mini(c: &mut Canvas, u: &Unit, x: i32, y: i32, base: i32) {
    match u.kind.as_str() {
        "door" => {
            c.round(x - 5, base - 16, 11, 17, 3, 0xffdc78);
            c.fill(x - 3, base - 13, 7, 14, 0x5b3333);
            c.fill(x + 1, base - 7, 2, 2, 0xffecad);
        }
        "flag" | "flag_false" if u.status("covered") == 0 => {
            c.fill(x - 1, base - 16, 2, 17, 0xe0cea4);
            c.fill(
                x + 1,
                base - 16,
                8,
                6,
                if u.status("active") > 0 {
                    0x6de598
                } else {
                    0xffb577
                },
            );
        }
        "thorn_wall" => {
            c.fill(x - 2, base - 16, 5, 18, 0xff6182);
        }
        "spike" => {
            for dx in [-3, 0, 3] {
                c.fill(x + dx, base - 5, 2, 6, 0xff6f82);
            }
        }
        "fruit_up" | "fruit_down" => c.round(
            x - 3,
            y - 3,
            7,
            7,
            3,
            if u.kind == "fruit_up" {
                0xabe538
            } else {
                0xff8540
            },
        ),
        _ => (),
    }
}
pub(in crate::view) fn attack(
    c: &Canvas,
    g: &Game,
    u: &Unit,
    skill: &str,
    p: Option<&Playback>,
) -> String {
    let label = info::move_name(c, g, u, skill);
    let (value, n) = p
        .and_then(|s| s.attack.as_ref())
        .filter(|a| a.skill == skill && g.actor().id == u.id)
        .map_or((u.next_value, u.next_count), |a| (a.announced, a.count));
    match skill {
        "fruit_up" | "fruit_down" => format!(
            "{} {label}  {value} × {n}",
            if skill == "fruit_up" { "↑" } else { "↓" }
        ),
        "roll" => format!(
            "{} {label}  {value}",
            if u.facing.sign() > 0. { "→" } else { "←" }
        ),
        "struggle" if u.status("stuck") > 0 => format!("{label}  × {}", u.status("stuck")),
        _ => label,
    }
}
pub(super) fn hint(c: &Canvas, g: &Game, h: &Hud, p: Option<&Playback>) -> Option<Hint> {
    let a = g.actor();
    let display = |pic: &str, title: String, s: &str, red: bool| {
        Some((pic.to_owned(), title, c.word(s), red))
    };
    if exhausted(g) {
        return display("portrait/flag", c.word("lives_empty"), "no_return", true);
    }
    let unit = |kind: &str| g.units.iter().find(|u| u.kind == kind && u.alive());
    let name = |id: &str| {
        g.units[..g.seats]
            .iter()
            .position(|v| v.id == id)
            .map_or_else(String::new, |i| tags::name(c, h, g, i))
    };
    if let Some(s) = p {
        let event = s.recent().find(|e| {
            matches!(
                e.kind(),
                "checkpoint" | "trap" | "revive" | "reach" | "survive"
            )
        });
        if let Some(e) = event {
            let who = name(e.target());
            match e.kind() {
                "trap" => {
                    let kind = tag(&e.event, "trap");
                    let count = s
                        .recent()
                        .filter(|c| c.end == e.end && c.kind() == "life")
                        .count();
                    if kind == "thorn_wall" && count > 1 {
                        return display(
                            "intent/thorn_wall_advance",
                            c.word("wall_team").replace("{0}", &count.to_string()),
                            "thorn_rule",
                            true,
                        );
                    }
                    let key = match kind {
                        "thorn_wall" => "thorn_rule",
                        "fruit_up" => "windfall_rule",
                        "fruit_down" => "hanging_rule",
                        "flag_false" => "false_rule",
                        _ => "spike_rule",
                    };
                    let label = g
                        .data
                        .monsters
                        .get(kind)
                        .map(|m| c.localized(&format!("enemy_{kind}"), &m.title))
                        .unwrap_or_default();
                    return display(
                        &format!("portrait/{kind}"),
                        format!("{who}  ·  {label}"),
                        key,
                        true,
                    );
                }
                "checkpoint" => {
                    return display(
                        "portrait/flag",
                        format!("{}   {}", name(tag(&e.event, "source")), c.word("flag_lit")),
                        "flag_saved",
                        false,
                    );
                }
                "revive" if e.event["checkpoint"] == true => {
                    return display(
                        "portrait/flag",
                        format!("{who}  ·  {}", c.word("back_full")),
                        "respawn_rule",
                        false,
                    );
                }
                "survive" => {
                    return display(
                        "boost/stubborn",
                        format!("{who}  ·  {}", c.word("held_on")),
                        if s.cues
                            .iter()
                            .any(|v| v.rescue() && v.target() == e.target())
                        {
                            "safety_return"
                        } else {
                            "no_life_taken"
                        },
                        false,
                    );
                }
                "reach" => {
                    return display("portrait/door", c.word("door_arrival"), "door_done", false);
                }
                _ => (),
            }
        }
    }
    match g.map().name.as_str() {
        "gate" => {
            let door = unit("door")?;
            let dx = (door.x - a.x).max(0.);
            let dist = format!("{dx:.1}{}", c.word("distance"));
            if door.status("ran") > 0
                || p.is_some_and(|s| {
                    s.cues.iter().any(|e| {
                        e.target() == door.id && e.kind() == "walk" && s.time > e.start - 0.24
                    })
                })
            {
                return display(
                    "intent/door_run",
                    format!("{}  {dist}", c.word("door_escaped")),
                    "door_chase",
                    false,
                );
            }
            if let Some(w) = unit("thorn_wall")
                && let Some(edge) = w.shadows.first()
                && (a.x - a.width / 2. < edge[0] + 0.08
                    || p.is_some_and(|s| {
                        s.cues.iter().any(|e| {
                            e.target() == w.id && e.kind() == "push" && s.time > e.start - 0.18
                        })
                    }))
            {
                return display(
                    "intent/thorn_wall_advance",
                    c.word("wall_warn"),
                    "thorn_rule",
                    true,
                );
            }
            let ahead = g
                .units
                .iter()
                .filter(|u| {
                    u.visible()
                        && u.passive
                        && u.alive()
                        && u.x >= a.x - 0.08
                        && u.x - a.x <= 3.55
                        && u.status("active") == 0
                        && u.kind != "thorn_wall"
                })
                .min_by(|u, v| u.x.total_cmp(&v.x));
            let (pic, tip, alarm) = match ahead.map(|u| u.kind.as_str()) {
                Some("fruit_down") => ("intent/fruit_down_drop", "hanging_rule", true),
                Some("fruit_up") => ("intent/fruit_up_rise", "windfall_rule", h.plane),
                Some("spike") => ("intent/spike_stab", "spike_rule", true),
                Some("flag_false") if known(g, ahead?) => {
                    ("intent/flag_false_bite", "false_rule", true)
                }
                Some("flag" | "flag_false") => ("portrait/flag", "wind_test", false),
                _ => ("portrait/door", "door_help", false),
            };
            display(
                pic,
                format!("{} {dist}", c.word("door_distance")),
                tip,
                alarm,
            )
        }
        "crown" => {
            let u = unit("crown")?;
            if !g.units[..g.seats].iter().any(|u| u.alive()) {
                return display("portrait/flag", c.word("at_flag"), "respawn_rule", false);
            }
            let up = g.plane_locked();
            let r = u.status("reach") as f64 / 1000.;
            let in_lane = |v: &Unit| u.shadows.iter().any(|q| (v.x - q[0]).abs() <= r + 1e-8);
            let danger = if a.human() {
                in_lane(a)
            } else {
                g.units[..g.seats].iter().any(|v| v.alive() && in_lane(v))
            };
            let skill = if up { "fruit_up" } else { "fruit_down" };
            let label = c.word(if up { "rise_locked" } else { "crown_rain" });
            let changed = p.is_some_and(|s| a.kind == "crown" && s.latest("shadow", "").is_some());
            display(
                &info::intent_icon(u, skill),
                if changed {
                    format!("{}  {label}", c.word("next_rain"))
                } else {
                    label
                },
                if danger {
                    if up { "no_flight" } else { "rain_warn" }
                } else {
                    "rain_safe"
                },
                danger,
            )
        }
        "roller" => {
            let u = unit("roller")?;
            let n = u.status("stuck");
            if n > 0 {
                return display(
                    "intent/roller_stuck",
                    c.word("roller_soft").replace("{0}", &n.to_string()),
                    if n == 1 {
                        "roller_last"
                    } else {
                        "roller_twice"
                    },
                    false,
                );
            }
            if p.is_some_and(|s| {
                s.cues
                    .iter()
                    .any(|e| e.target() == u.id && e.kind() == "jump" && s.time > e.start - 0.15)
            }) {
                return display(
                    "intent/roller_escape",
                    c.word("climb_out"),
                    "roller_refill",
                    true,
                );
            }
            let open = u
                .shadows
                .last()
                .is_some_and(|p| p[1] < g.map().ground - 0.8);
            let threatened = a.human() && u.shadows.iter().any(|p| (p[0] - a.x).abs() < 0.015);
            let dir = if u.facing.sign() > 0. { "→" } else { "←" };
            display(
                "intent/roller_roll",
                format!("{dir}  {}", c.word("roller_shell")),
                if open {
                    "roller_open"
                } else if threatened {
                    "roller_hit"
                } else {
                    "roller_dig"
                },
                threatened,
            )
        }
        _ => None,
    }
}
