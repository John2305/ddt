//! Use intent values resolved for this party and difficulty. The leading
//! attack remains labelled through contact, even when the next plan changed.
use super::*;
use ddt_core::Unit;

pub(in crate::view) fn line(
    c: &Canvas,
    g: &Game,
    u: &Unit,
    skill: &str,
    p: Option<&Playback>,
) -> String {
    let hit = p.and_then(|s| {
        s.attack
            .as_ref()
            .filter(|a| g.actor().id == u.id && skill == a.skill)
    });
    let (power, n) = hit.map_or((u.next_value, u.next_count), |a| (a.announced, a.count));
    let label = info::move_name(c, g, u, skill);
    let mut val = match skill {
        "chant" => format!("+{power}%"),
        "harden" => format!("+{power}"),
        "approaching" if u.kind == "warden" => {
            return format!("{} · {} {power}", label, c.word("hammer"));
        }
        "approaching" => return label,
        _ if n > 1 => format!("{power} × {n}"),
        _ if power > 0 => power.to_string(),
        _ => String::new(),
    };
    if skill == "split" {
        val = c
            .word("offspring")
            .replace("{0}", &n.to_string())
            .replace("{1}", &power.to_string());
    }
    format!("{label}  {val}")
}
pub(in crate::view) fn tag(c: &Canvas, u: &Unit, mut text: String, p: Option<&Playback>) -> String {
    let bonus = u.status("attack_pct");
    if bonus > 0 {
        text.push_str(&format!("  +{bonus}%"));
    }
    if u.kind == "clock" {
        let value = if p
            .and_then(|s| s.latest("chime", ""))
            .is_some_and(|t| t > 0.55)
        {
            0
        } else {
            u.value("dial")
        };
        text.push_str(&format!("   {}/{}", value, u.value("twelve")));
    }
    if u.shield > 0 {
        text.push_str(&format!("  {} {}", c.word("shield"), u.shield));
    }
    if u.status("slime") > 0 {
        text.push_str(&format!(
            "   {} −{}%",
            c.word("next_shot"),
            u.status("slime")
        ));
    }
    text
}
pub(in crate::view) fn allowance(c: &mut Canvas, u: &Unit, x: i32, y: i32, w: i32) {
    let left = u.value("damage_left");
    let cap = u.value("damage_cap").max(1);
    c.round(x, y, w, 27, 8, 0x162331);
    let exhausted = left <= 0;
    let label = if exhausted {
        c.word("heart_full")
    } else {
        format!("{}  {left} / {cap}", c.word("heart_left"))
    };
    let color = if exhausted { 0xffb272 } else { 0x9df4ff };
    c.center(x + w / 2, y, 14, color, &label);
    c.round(x + 5, y + 19, w - 10, 5, 2, 0x3e475f);
    if left > 0 {
        c.round(
            x + 5,
            y + 19,
            ((w - 10) as i64 * left / cap).max(2) as i32,
            5,
            2,
            0x4fdceb,
        );
    }
}
pub(super) fn hint(c: &Canvas, g: &Game, h: &Hud, p: Option<&Playback>) -> Option<Hint> {
    let actor = g.actor();
    let here = |i| tags::name(c, h, g, i);
    let show = |icon: &str, label: String, msg: &str, warn: bool| {
        Some((icon.to_owned(), label, c.word(msg), warn))
    };
    let live = || g.units.iter().filter(|u| u.alive() && !u.human());
    let boss = live().find(|u| u.boss);
    match g.map().name.as_str() {
        "glob" => {
            if let Some(s) = p
                && s.latest("spawn", "").is_some()
                && let Some(u) = live().find(|u| s.latest("spawn", &u.id).is_some())
            {
                return show(
                    "intent/glob_split",
                    format!("{} {}", c.word("split_done"), u.hp),
                    "split_response",
                    true,
                );
            }
            if let Some(u) = live().find(|u| u.next_move == "press" && !u.frozen) {
                return show(
                    &info::intent_icon(u, "press"),
                    line(c, g, u, "press", p),
                    "gel_press",
                    true,
                );
            }
            if let Some(u) = live().find(|u| u.next_move == "split") {
                return show(
                    &info::intent_icon(u, "split"),
                    line(c, g, u, "split", p),
                    "split_ready",
                    true,
                );
            }
            if let Some((i, u)) = g.units[..g.seats]
                .iter()
                .enumerate()
                .find(|(_, u)| u.alive() && u.status("slime") > 0)
            {
                return show(
                    "intent/glob_spit",
                    format!(
                        "{}   {} −{}%",
                        here(i),
                        c.word("next_shot"),
                        u.status("slime")
                    ),
                    "glue_response",
                    true,
                );
            }
            let u = if !actor.human() {
                actor
            } else {
                live().max_by_key(|u| u.hp)?
            };
            let skill = "spit";
            let body = if u.kind != "glob_small" && u.hp * 5 < 3 * u.hp_max {
                "wait_split"
            } else {
                "gel_spit"
            };
            show(
                &info::intent_icon(u, skill),
                line(c, g, u, skill, p),
                body,
                false,
            )
        }
        "choir" => {
            let n = live().filter(|u| u.kind == "chanter").count();
            let guard = live().find(|u| u.kind == "warden");
            let pct = live().next()?.status("attack_pct");
            if n == 0 {
                return show(
                    "intent/warden_smash",
                    c.word("song_gone"),
                    "evade_hammer",
                    false,
                );
            }
            let head = format!(
                "{} +{}%   {} × {n}",
                c.word("enemy_power"),
                pct,
                c.word("choristers")
            );
            let threat = guard.is_some_and(|u| u.next_value > 400);
            show(
                "intent/chanter_chant",
                head,
                if threat {
                    "chant_alarm"
                } else {
                    "chant_counter"
                },
                threat,
            )
        }
        "clock" => {
            let u = boss?;
            if let Some(bell) = p.and_then(|s| s.recent().find(|e| e.kind() == "chime")) {
                let (cause, end) = match bell.event["action"].as_str() {
                    Some("item") => (
                        c.word(actor.items.last().map_or("item", String::as_str)),
                        "clock_cut",
                    ),
                    Some("plane") => (c.word("plane"), "clock_cut"),
                    _ => (c.word("clock_fire"), "clock_shot"),
                };
                return show(
                    "intent/clock_strike",
                    format!(
                        "{cause}  ·  {} +{}%",
                        c.word("clock_bell"),
                        u.status("attack_pct")
                    ),
                    end,
                    true,
                );
            }
            let value = u.value("dial");
            let cap = u.value("twelve");
            let risk = value + 1 >= cap;
            let in_zone = g.units[..g.seats].iter().any(|v| {
                v.alive()
                    && u.shadows
                        .iter()
                        .any(|q| (q[0] - v.x).abs() <= u.status("reach") as f64 * 0.001)
            });
            let lead = format!("{}  {value}/{cap}", c.word("dial"));
            let skill = if actor.id == u.id {
                info::acting_skill(g, u, p)
            } else {
                &u.next_move
            };
            let tip = if risk {
                "clock_last"
            } else if actor.kind == "clock" || in_zone && value > 0 {
                if skill == "gears" {
                    "dodge_gears"
                } else {
                    "dodge_weight"
                }
            } else {
                "clock_count"
            };
            show(&info::intent_icon(u, skill), lead, tip, risk || in_zone)
        }
        "heart" => {
            let u = boss?;
            let mark = u.value("barrage_target");
            if let Some(q) = u.shadows.first()
                && mark > 0
                && mark <= g.seats as i64
            {
                let i = mark as usize - 1;
                let radius = u.value("barrage_radius") as f64 * 0.001;
                let seen = g.units[..g.seats]
                    .iter()
                    .any(|v| v.alive() && (v.x - q[0]).abs() + 1e-8 < radius);
                let head = format!(
                    "{}  {}  × {}",
                    here(i),
                    c.word("spike_lock"),
                    u.value("barrage_count")
                );
                return show(
                    "intent/heart_spikes",
                    head,
                    if seen { "spike_away" } else { "spike_safe" },
                    seen,
                );
            }
            let left = u.value("damage_left");
            let head = format!(
                "{} {}    {} {}",
                c.word("heart_left"),
                left,
                c.word("each_hit"),
                u.value("reflect")
            );
            show(
                "intent/heart_pulse",
                head,
                if left == 0 {
                    "heart_wait"
                } else if u.shield > 0 {
                    "heart_armor"
                } else if u.next_move == "heartbeat" {
                    "heart_pulse"
                } else {
                    "heart_solo"
                },
                left == 0,
            )
        }
        _ => None,
    }
}
