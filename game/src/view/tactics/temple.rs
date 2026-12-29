//! Context for allied health, phase changes and protection from fire.
use super::*;

pub(super) fn hint(c: &Canvas, g: &Game, h: &Hud, p: Option<&Playback>) -> Option<Hint> {
    let who = g.actor();
    let live = |id: &str| g.units.iter().find(|u| u.alive() && u.kind == id);
    let skill = info::acting_skill(g, who, p);
    let say = |icon: &str, head: &str, body: &str, urgent| {
        Some((icon.to_owned(), c.word(head), c.word(body), urgent))
    };
    let attack = |body: &str, urgent| {
        Some((
            info::intent_icon(who, skill),
            format!(
                "{} · {}",
                tags::name(c, h, g, g.current),
                info::move_name(c, g, who, skill)
            ),
            c.word(body),
            urgent,
        ))
    };
    match g.map().name.as_str() {
        "escort" => {
            if who.kind == "slinger" {
                return attack("stop_sling", true);
            }
            if who.kind == "mudling" {
                if skill == "push" {
                    return say("intent/mudling_push", "mud_shove", "keep_distance", true);
                }
                return attack("mud_cart", true);
            }
            if let Some(s) = p
                && s.recent()
                    .any(|e| e.kind() == "explosion" && e.event["ammo"] == "cart")
            {
                let next = if live("gate").is_some() {
                    "breach_again"
                } else {
                    "breach_done"
                };
                return say("intent/cart_roll", "breach_gate", next, false);
            }
            if let Some(u) = live("cart") {
                let hurt = u.hp < u.hp_max;
                let head = format!(
                    "{}  {}/{}   ·   {} {}/{}",
                    c.word("wagon"),
                    u.hp,
                    u.hp_max,
                    c.word("lost_carts"),
                    g.goal("broken"),
                    g.map().limit
                );
                let body = if hurt {
                    c.word("repair").replace("{0}", &h.bindings.key(12))
                } else {
                    c.word("clear_road")
                };
                return Some((
                    if hurt {
                        "item/heal"
                    } else {
                        "intent/cart_roll"
                    }
                    .into(),
                    head,
                    body,
                    hurt,
                ));
            }
        }
        "nursery" => {
            if who.kind == "mudling" {
                return attack("mud_tree", true);
            }
            if who.kind == "beetle" {
                return if let Some(s) = p
                    && s.attack.is_none()
                    && s.moving(&who.id).is_none()
                    && s.time >= 0.
                    && g.units[..g.seats]
                        .iter()
                        .any(|u| u.alive() && who.rect().gap(u.feet()) < u.width / 2. + 0.12)
                {
                    say("intent/beetle_bite", "intercept", "hold_line", false)
                } else {
                    attack("beetle_tree", false)
                };
            }
            if let Some(u) = live("sprout") {
                let left = u.status("heal_left");
                let head = format!(
                    "{}   {} / {}",
                    c.word("drink"),
                    left,
                    u.status("heal_limit")
                );
                let body = if left > 0 {
                    c.word("water").replace("{0}", &h.bindings.key(12))
                } else {
                    c.word("saturated")
                };
                return Some((
                    if left > 0 {
                        "item/heal"
                    } else {
                        "portrait/sprout"
                    }
                    .into(),
                    head,
                    body,
                    false,
                ));
            }
        }
        "brothers" => {
            if live("elder").is_none() || live("younger").is_none() || skill == "revive" {
                let bro = if live("elder").is_some() {
                    "elder"
                } else {
                    "younger"
                };
                let icon = format!("intent/{bro}_revive");
                return if p.is_some_and(|s| s.latest("revive", "").is_some()) {
                    say(&icon, "revived", "twins_balance", false)
                } else {
                    say(&icon, "twin_warning", "stop_revive", true)
                };
            }
            match skill {
                "boulder" => return attack("elder_rock", false),
                "pebbles" => return attack("triple_rocks", true),
                "totem_heavy" => return attack("heavy_counter", true),
                "totem_lock" => return attack("lock_counter", true),
                _ => (),
            }
            if live("totem_lock").is_some() && live("totem_heavy").is_some() {
                return say("status/locked", "both_totems", "break_totems", true);
            }
            if live("totem_lock").is_some() {
                return say("status/locked", "angle_bound", "lock_counter", true);
            }
            if live("totem_heavy").is_some() {
                return say("status/heavy", "heavy_tax", "heavy_counter", true);
            }
            return say("intent/elder_revive", "twin_link", "twins_balance", false);
        }
        "drake" => {
            let dragon = live("drake")?;
            let first = if who.kind == "drake" {
                skill
            } else {
                dragon.next_move.as_str()
            };
            if let Some(s) = p
                && s.latest("breath", "").is_some()
            {
                let uncovered = s
                    .cues
                    .iter()
                    .any(|e| e.kind() == "breath" && e.event["blocked"] == "");
                return if uncovered {
                    say("intent/drake_fire", "flames_open", "breath_recover", true)
                } else {
                    say("status/frozen", "all_covered", "breath_recover", false)
                };
            }
            if dragon.status("inhaling") > 0 || first == "breathe" {
                return if dragon.shadows.is_empty() && live("ice_wall").is_some() {
                    say("status/frozen", "cover_wall", "stay_covered", false)
                } else if dragon.shadows.is_empty() && first == "breathe" {
                    say("status/shield", "cover_earth", "stay_covered", false)
                } else {
                    Some((
                        "item/ice".into(),
                        c.word("fire_soon"),
                        c.word("fire_help").replace("{0}", &h.bindings.key(11)),
                        true,
                    ))
                };
            }
            if dragon.tired > 1. || first == "pant" && who.kind == "drake" {
                return say("status/tired", "panting", "shoot_drake", false);
            }
            return match first {
                "gust" => say("intent/drake_wind", "gust_soon", "gust_help", true),
                "inhale" => say("intent/drake_inhale", "belly", "dragon_top", false),
                _ => say("intent/drake_rest", "dragon_rest", "dragon_top", false),
            };
        }
        _ => (),
    }
    None
}
