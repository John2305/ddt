//! Expedition overlays only consume public positions and rules.
use super::*;
use crate::expedition::{view, visible};
use serde_json::Value;
const NIGHT: Ink = 0x102533;
const SEA: Ink = 0x214454;
const PAPER: Ink = 0xffedcd;
const MINT: Ink = 0x90efd5;
const RED: Ink = 0xff6960;

fn vstr(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn choice(v: &Value) -> &'static str {
    match v["kind"].as_str() {
        Some("boss") => "xp_boss",
        Some("escape") => "xp_escape",
        Some("elite") => "xp_elite",
        _ => "xp_fight",
    }
}
pub(super) fn stage(c: &Canvas, g: &Game) -> String {
    let v = view(g);
    let n = 1 + v["position"].as_u64().unwrap_or(0);
    if v["theme"] == "suits" {
        let suit = modifier(c, &v);
        let title = match vstr(&v["kind"]) {
            "court" => c.word("xph_court"),
            "boss" => c.word("xph_last_laugh"),
            _ => c.word(choice(&v)),
        };
        return format!("{n} · {suit} {title}");
    }
    let title = c.localized(
        &format!("map_{}", g.map().name),
        &c.localized(&format!("xpo_{}", g.map().name), &c.word(choice(&v))),
    );
    format!("{n} · {title}")
}
fn modifier(c: &Canvas, v: &Value) -> String {
    let name = vstr(&v["modifier"]);
    if name.is_empty() || name == "jokers" {
        return String::new();
    }
    c.localized(
        &format!("xp_modifier_{name}"),
        &c.localized(&format!("xph_{name}"), ""),
    )
}
fn variant(c: &Canvas, v: &Value) -> Option<(String, String)> {
    let rule = &v["boss_rule"];
    let id = rule["id"].as_str()?;
    let key = format!("xp_{id}");
    let caption = c.words.get(&key)?.clone();
    let mut line = c.word(&format!("{key}_tip"));
    if rule["practice"] == true {
        line = c.localized(&format!("{key}_practice"), &line)
    }
    Some((
        caption,
        line.replace("{0}", &rule["percent"].to_string())
            .replace("{1}", &rule["stride"].to_string())
            .replace(
                "{2}",
                &rule["restore_after"].as_u64().unwrap_or(3).to_string(),
            ),
    ))
}
fn flare_guide(v: &Value) -> &'static str {
    if v["flared"] == true {
        "xp_after_flare"
    } else if v["can_flare"] != true {
        "xp_out_of_light"
    } else if !v["cage"].is_null() {
        "xp_lock_guide"
    } else {
        "xp_dark_guide"
    }
}

#[test]
fn flare_guidance_follows_the_current_shot() {
    let mut v = serde_json::json!({"can_flare":true,"flared":false});
    assert_eq!(flare_guide(&v), "xp_dark_guide");
    v["cage"] = serde_json::json!({"lit":false});
    assert_eq!(flare_guide(&v), "xp_lock_guide");
    v["can_flare"] = false.into();
    v["flared"] = true.into();
    assert_eq!(flare_guide(&v), "xp_after_flare");
    v["flared"] = false.into();
    assert_eq!(flare_guide(&v), "xp_out_of_light");
}

pub(super) fn hint(c: &Canvas, g: &Game, h: &Hud) -> String {
    let v = view(g);
    if h.flare {
        return c.word("xp_flare_aim");
    }
    if h.plane {
        return c
            .word("plane_ready")
            .replace("{0}", &h.bindings.key(4))
            .replace("{1}", &h.bindings.key(5));
    }
    let mut key = if v["kind"] == "escape" {
        "xp_escape_guide"
    } else if !v["cage"].is_null() || g.dark() {
        flare_guide(&v)
    } else if v["strata"]["deep"] == true || g.map().params.get("deep") == Some(&1.) {
        "xp_trench_guide"
    } else if g.stage == 0 {
        "xp_select_boost"
    } else {
        "xp_guide"
    };
    if v["cage"].is_null() && g.dark() && g.actor().status("trapped") > 0 {
        key = "xp_guide";
    }
    let keycap = h.bindings.key(if key == "xp_guide" { 18 } else { 17 });
    let normal = c.word(key).replace("{0}", &keycap);
    if let Some((heading, body)) = variant(c, &v) {
        return format!("{heading}  ·  {body}");
    }
    if key == "xp_guide" && !h.watching && !h.replay {
        return c.word("xp_mouse_aim");
    }
    normal
}

pub(super) fn top(c: &mut Canvas, g: &Game) {
    let v = view(g);
    let xp = v["xp"].as_i64().unwrap_or_default();
    let need = v["need"].as_i64().unwrap_or(100).max(1);
    let level = c
        .word("xp_team_level")
        .replace("{0}", &v["level"].to_string());
    c.round(24, 47, 246, 28, 9, 0x452927);
    c.words_fit(34, 49, 112, 15, PAPER, &level);
    c.centered(205, 49, 109, 14, MINT, &format!("XP {xp}/{need}"));
    c.round(30, 70, 232, 4, 2, 0x273336);
    c.round(30, 70, (232 * xp / need).clamp(0, 232) as i32, 4, 2, MINT);
}

fn ring(c: &mut Canvas, p: Point, diameter: f32, clock: f32, color: Ink) {
    let (x, y) = c.pos(p);
    if x < -180 || x > W + 180 || !(100..586).contains(&y) {
        return;
    }
    let rx = (c.scale as f32 * diameter * 0.5).clamp(19., 170.);
    let ry = rx * 0.155;
    let mut at = clock * 1.1;
    let each = std::f32::consts::TAU / 18.;
    for j in 0..18 {
        let next = at + each * 0.8;
        c.line(
            x as f32 + rx * at.cos(),
            y as f32 + ry * at.sin(),
            rx * (next.cos() - at.cos()),
            ry * (next.sin() - at.sin()),
            3,
            if j % 6 == 0 { PAPER } else { color },
        );
        at += each;
    }
    for side in [-1., 1.] {
        let px = x as f32 + rx * side;
        c.line(px + side * 9., y as f32 - 6., -side * 8., 6., 4, color);
        c.line(px + side * 9., y as f32 + 6., -side * 8., -6., 4, color);
    }
}
fn warning_diameter(g: &Game, v: &Value) -> f64 {
    if !v["cage"].is_null() {
        g.data
            .monsters
            .get("eclipse")
            .and_then(|m| {
                let u = g.units.iter().find(|u| u.kind == "eclipse")?;
                m.moves.iter().find(|a| a.id == u.next_move)
            })
            .map_or(2.8, |m| m.radius * 2.)
    } else {
        1.35
    }
}

fn inside_warning(g: &Game, v: &Value) -> bool {
    if g.current >= g.seats
        || !g.actor().alive()
        || g.automatic()
        || g.actor().status("trapped") > 0
        || g.actor().cage > 0
        || g.fallback_discard().is_some()
    {
        return false;
    }
    let player = g.actor().rect();
    let radius = warning_diameter(g, v) * 0.5;
    arr(&v["threats"])
        .iter()
        .any(|p| player.gap(timeline::point(p)) <= radius)
        || arr(&v["boss_rule"]["zones"]).iter().any(|z| {
            z["center"].is_array()
                && z["radius"]
                    .as_f64()
                    .is_some_and(|r| player.gap(timeline::point(&z["center"])) <= r)
        })
}

pub(super) fn warnings(c: &mut Canvas, g: &Game, play: Option<&Playback>, clock: f32) {
    let v = view(g);
    let wave = play.and_then(|s| s.cues.iter().find(|e| e.kind() == "wave_start"));
    let mut shown = Vec::new();
    let marks = wave.map_or(&v["threats"], |e| &e.event["targets"]);
    let previous = c.layer;
    c.layer = Layer::World;
    if wave.is_none() || play.is_some_and(|p| p.time < 2.3) {
        let size = warning_diameter(g, &v);
        for item in arr(marks) {
            let p = timeline::point(item);
            if shown
                .iter()
                .any(|x: &Point| (p[0] - x[0]).abs() < 0.18 && (p[1] - x[1]).abs() < 0.1)
            {
                continue;
            }
            shown.push(p);
            ring(c, p, size as f32, clock, 0xff354f);
        }
    }
    if let Some(w) = wave
        && play.is_some_and(|s| s.time < 0.48)
    {
        for a in arr(&w.event["attackers"]) {
            if let Some((i, u)) = g.units.iter().enumerate().find(|(_, u)| a["id"] == u.id)
                && visible(g, i)
            {
                ring(
                    c,
                    u.feet(),
                    u.width.max(0.72) as f32 * 1.3,
                    clock * 2.,
                    GOLD,
                )
            }
        }
    }
    rule_forecast(c, g, &v, clock);
    let storm = &v["burdens"]["calamity"];
    for p in arr(&storm["targets"]) {
        let radius = storm["radius"].as_f64().unwrap_or(1.3);
        ring(c, timeline::point(p), 2. * radius as f32, -clock, 0xff9934);
    }
    c.layer = previous;
}
// A floor attack remains attached to its original height. The affected
// players can still move out of it before the enemy acts.
fn rule_forecast(c: &mut Canvas, g: &Game, v: &Value, clock: f32) {
    for zone in arr(&v["boss_rule"]["zones"]) {
        if let Some(radius) = zone["radius"].as_f64()
            && zone["center"].is_array()
        {
            let p = timeline::point(&zone["center"]);
            ring(c, p, 2. * radius as f32, clock, RED);
            // The attack uses distance in both axes, including an airborne player.
            let pt = |c: &Canvas, angle: f64| {
                c.pos([p[0] + radius * angle.cos(), p[1] + radius * angle.sin()])
            };
            for i in 0..32 {
                let a = i as f64 * std::f64::consts::TAU / 32.;
                let (x, y) = pt(c, a);
                let (u, t) = pt(c, a + 0.13);
                if (98..565).contains(&y) {
                    c.line(x as f32, y as f32, (u - x) as f32, (t - y) as f32, 2, RED);
                }
            }
        } else if let Some(split) = zone["split"].as_f64() {
            let dir = if zone["upper"] == true { -1 } else { 1 };
            let (x0, y0) = c.pos([0., split]);
            let (x1, y1) = c.pos([g.ground.span(), split]);
            let shift = ((clock * 1.7).sin() * 3.) as i32;
            for x in (24..W - 24).step_by(49) {
                let y = y0 + (y1 - y0) * (x - x0) / (x1 - x0).max(1);
                if !(151..510).contains(&y) {
                    continue;
                }
                c.fill(x - 20, y, 40, 2, RED);
                for side in [-1, 1] {
                    c.line(
                        (x + 7 * side) as f32,
                        (y + dir * (9 + shift)) as f32,
                        (-7 * side) as f32,
                        (dir * 7) as f32,
                        3,
                        RED,
                    );
                }
            }
            let title = c.word(vstr(&zone["move"]));
            let y = (y0 + dir * 36).clamp(165, 489);
            c.round(20, y, 168, 31, 10, 0x7d2130);
            c.centered(104, y + 4, 155, 16, PAPER, &title);
        }
        for seat in arr(&zone["seats"]).iter().filter_map(Value::as_u64) {
            if let Some(unit) = g
                .units
                .get(seat as usize)
                .filter(|u| u.human() && u.alive())
            {
                ring(c, unit.feet(), 1.36, clock, RED);
            }
        }
    }
    if let Some((_, u)) = g.units.iter().enumerate().find(|(i, u)| {
        u.alive() && u.status("hoist") > 0 && visible(g, *i) && !crate::expedition::anonymous(g, *i)
    }) {
        let (px, py) = c.pos(u.feet());
        let x = if px < 650 {
            (px + 72).clamp(8, 1060)
        } else {
            (px - 275).clamp(8, 1060)
        };
        let y = (py - 125).clamp(162, 442);
        let level = u.status("hoist").clamp(1, 5) as usize;
        let moves = [
            "hoist_pin",
            "hoist_pair",
            "hoist_arc",
            "hoist_sweep",
            "hoist_storm",
        ];
        c.round(x, y, 211, 74, 11, NIGHT);
        for j in 1..=5 {
            let dx = x - 31 + 40 * j as i32;
            c.round(
                dx,
                y + 7,
                33,
                34,
                6,
                if j == level { 0xb23227 } else { SEA },
            );
            c.centered(
                dx + 17,
                y + 11,
                30,
                17,
                if j == level { GOLD } else { PAPER },
                &j.to_string(),
            );
        }
        c.centered(x + 105, y + 46, 198, 16, GOLD, &c.word(moves[level - 1]));
    }
}

// A fallen guard must not remain the objective. Only consider visible,
// identified cards, just as the nameplates do.
fn court_focus(g: &Game) -> Option<&str> {
    ["jack_", "queen_", "king_"].into_iter().find_map(|prefix| {
        g.units.iter().enumerate().skip(g.seats).find_map(|(i, u)| {
            (u.alive()
                && u.kind.starts_with(prefix)
                && visible(g, i)
                && !crate::expedition::anonymous(g, i))
            .then_some(u.kind.as_str())
        })
    })
}

pub(super) fn notice(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>) {
    if play.is_some_and(|s| {
        s.latest("clear", "").is_some()
            || s.motion.paths.iter().any(|path| {
                crate::lens::flight(path, s.time)
                    .is_some_and(|(p, done)| !done && c.lens.project(p).y < 163.)
            })
    }) {
        return;
    }
    let v = view(g);
    let mut heading = c.word(&format!("xp_theme_{}", vstr(&v["dungeon"])));
    let mut desc = c.word(&format!("xp_theme_{}_tip", vstr(&v["dungeon"])));
    let mut color = MINT;
    let rule = &v["biome"];
    let extra = modifier(c, &v);
    if !extra.is_empty() {
        heading = format!("{heading} · {extra}")
    }
    if rule["rule"] == "rebirth" {
        heading = format!("{heading}  {}/{}", rule["remaining"], rule["seeds"]);
    }
    if v["theme"] == "suits" {
        let id = match vstr(&v["kind"]) {
            "court" => "court",
            "elite" => "ace",
            "boss" => "jokers",
            _ => vstr(&v["modifier"]),
        };
        if id == "court" {
            if let Some(kind) = court_focus(g) {
                heading = c.word(&format!("enemy_{kind}"));
                desc = c.localized(&format!("note_{kind}_0"), &desc);
            }
        } else {
            desc = c.localized(&format!("xp_lane_{id}"), &desc);
        }
        if v["jokers"]["nose"].is_array() {
            heading = c.word("xph_nose");
            desc = c.word("desc_joker_color_joker_last");
            color = RED;
        } else if play.is_some_and(|p| p.crossing().is_some()) {
            heading = c.word("skill_joker_color_joker_swap");
            desc = c.word("desc_joker_color_joker_swap");
            color = GOLD;
        } else if id == "jokers" {
            heading = c.word("xph_shared_hp");
        }
    } else if !v["carrier"].as_str().is_none_or(str::is_empty) {
        heading = c.word("xp_escape");
        desc = c.word("xp_escape_guide");
    } else if !v["cage"].is_null() {
        heading = c.word(if v["cage"]["lit"] == true {
            "xp_cage_lit"
        } else {
            "enemy_eclipse"
        });
        desc = c.word(flare_guide(&v)).replace("{0}", &h.bindings.key(17));
        color = GOLD;
    } else if let Some((head, body)) = variant(c, &v) {
        heading = head;
        desc = body;
        color = GOLD;
    } else if g.dark() {
        desc = c.word(flare_guide(&v)).replace("{0}", &h.bindings.key(17));
    } else if v["strata"]["deep"] == true || g.stage == 0 {
        desc = hint(c, g, h);
    }
    // Show the escape cue while walking is still possible. The lower panel
    // reports the wave itself. Only its final receipt needs a second line.
    if play.is_none()
        && !h.flare
        && !h.plane
        && h.charge.is_none()
        && !v["jokers"]["nose"].is_array()
        && inside_warning(g, &v)
    {
        heading = c.word("xp_targeted");
        color = RED;
    }
    if let Some(p) = play.filter(|s| s.cues.iter().any(|c| c.kind() == "wave_start")) {
        if p.time < 2.4
            || !p
                .cues
                .iter()
                .any(|e| e.kind() == "wave_end" && e.event["totals"].is_array())
        {
            return;
        }
        heading = c.word("xp_wave");
    }
    if let Some(p) = play {
        if let Some(cue) = p.recent().find(|cue| cue.kind() == "pickup")
            && let Some(src) = g.units[..g.seats]
                .iter()
                .position(|u| cue.event["source"] == u.id && !u.alive())
            && let Some(dst) = g.units[..g.seats].iter().position(|u| cue.target() == u.id)
        {
            heading = c.word("ghost");
            desc = c
                .word("xp_ghost_support")
                .replace("{0}", &tags::name(c, h, g, src))
                .replace("{1}", &tags::name(c, h, g, dst));
            color = GOLD;
        }
        if p.time >= 2.4
            && let Some(end) = p.cues.iter().find(|e| e.kind() == "wave_end")
        {
            let mut sums = [0_i64; 3];
            for row in arr(&end.event["totals"]) {
                if g.units[..g.seats].iter().any(|u| row["id"] == u.id) {
                    for (i, k) in ["damage", "blocked", "heal"].iter().enumerate() {
                        sums[i] += row[*k].as_i64().unwrap_or(0);
                    }
                }
            }
            if !end.event["totals"].is_null() {
                desc = c
                    .word("xp_wave_receipt")
                    .replace("{0}", &sums[0].to_string())
                    .replace("{1}", &sums[1].to_string())
                    .replace("{2}", &sums[2].to_string());
                color = MINT;
            }
        }
    }
    let hw = (c.width(&heading, 16) + 30).clamp(90, 250);
    let width = (hw + c.width(&desc, 15) + 35).clamp(334, 830);
    let x = (W - width) / 2;
    let (a, b) = c.pair(&desc, width - hw - 22, 15);
    let tall = !b.is_empty();
    let ht = if tall { 48 } else { 34 };
    c.round(x, 103, width, ht, 13, NIGHT);
    c.centered(
        x + hw / 2,
        103 + (ht - 22) / 2,
        hw - 13,
        16,
        color,
        &heading,
    );
    c.round(x + hw, 110, 2, ht - 14, 1, 0x528580);
    c.words_fit(
        x + hw + 11,
        if tall { 105 } else { 110 },
        width - hw - 22,
        15,
        PAPER,
        a,
    );
    if tall {
        c.words_fit(x + hw + 11, 126, width - hw - 22, 15, PAPER, b);
    }
}
pub(super) fn belt(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>) {
    let Some(e) = g.data.expedition.as_deref() else {
        return;
    };
    let y = 537;
    let old = c.layer;
    c.layer = Layer::Details;
    c.round(15, y, 459, 39, 12, NIGHT);
    let mut x = 25;
    for id in &e.schools {
        c.icon(x, y + 2, 35, &format!("school/{id}"));
        let picked = e.school_counts.get(id).copied().unwrap_or(0);
        for j in 0..3 {
            c.round(
                x + 40,
                y + 25 - j * 8,
                10,
                6,
                2,
                if picked > j as usize { GOLD } else { 0x365d63 },
            );
        }
        x += 62;
    }
    for id in e.relics.iter().rev().take(4).rev() {
        c.icon(x, y + 1, 37, &format!("relic/{id}"));
        x += 39;
    }
    if e.relics.len() > 4 {
        c.words_fit(x, y + 8, 39, 14, GOLD, &format!("+{}", e.relics.len() - 4));
    }
    let v = view(g);
    if g.dark() && v["rule"] == "darkness" {
        let ready = v["can_flare"] == true;
        // The central shelf is occupied by cards even under the shadow curse.
        let (x, y) = if e.theme == "suits" {
            (882, 491)
        } else {
            (488, y)
        };
        c.round(x, y, 217, 39, 11, if h.flare { 0x8a511e } else { NIGHT });
        let w = c.key(x + 9, y + 6, &h.bindings.key(17));
        let mut title = c.word("xp_flare");
        if !ready && g.actor().human() {
            let state = if v["flared"] == true {
                "xp_flare_used"
            } else {
                "xp_flare_spent"
            };
            title = format!("{} · {}", title, c.word(state));
        }
        c.words_fit(
            x + 18 + w,
            y + 8,
            188 - w,
            16,
            if ready || h.flare { GOLD } else { MUTED },
            &title,
        );
        if ready && !h.watching && !h.replay && play.is_none() && g.fallback_discard().is_none() {
            c.zone(x, y, 217, 39, Hit::Key(KeyCode::KeyL));
        }
    }
    if v["strata"]["deep"] == true && !v["hand"].is_object() {
        let base = if g.dark() { 712 } else { 488 };
        let width = 872 - base;
        let fragments = c
            .word("xp_scraps")
            .replace("{0}", &v["strata"]["fragments"].to_string())
            .replace("{1}", &v["strata"]["required"].to_string());
        c.round(base, y, width, 39, 11, NIGHT);
        if let Some(p) = arr(&v["ditch"]["pedestals"])
            .iter()
            .filter(|p| p["spent"] != true)
            .max_by_key(|p| p["removed_pct"].as_u64().unwrap_or(0))
        {
            let body = c
                .word("xp_pedestal")
                .replace("{0}", &p["removed_pct"].to_string());
            c.centered(base + width / 2, y + 1, width - 12, 13, MINT, &fragments);
            c.centered(base + width / 2, y + 19, width - 12, 13, GOLD, &body);
        } else {
            c.centered(base + width / 2, y + 8, width - 12, 15, MINT, &fragments);
        }
    }
    for (x, key, name, on) in [
        (882, 18, "xp_journal_short", h.journal),
        (1063, 19, "xp_accel", h.fast),
    ] {
        let wide = if key == 18 { 173 } else { 202 };
        c.round(x, y, wide, 39, 12, if on { 0x75451b } else { NIGHT });
        let w = c.key(x + 11, y + 6, &h.bindings.key(key));
        c.words_fit(
            x + 21 + w,
            y + 8,
            wide - w - 29,
            16,
            if on { GOLD } else { PAPER },
            &c.word(name),
        );
        c.zone(x, y, wide, 39, Hit::Key(front::DEFAULTS[key]));
    }
    c.layer = old;
}
pub(super) fn wave_panel(c: &mut Canvas, g: &Game, h: &Hud, play: Option<&Playback>) -> bool {
    let wave = play.and_then(|p| p.cues.iter().find(|e| e.kind() == "wave_start"));
    if wave.is_none() && visible(g, g.current) {
        return false;
    }
    c.panel("wood", 10, 580, 1260, 131);
    c.panel("slot", 25, 592, 1229, 105);
    let phase = play.map_or(0., |p| p.time);
    let ix = if phase < 0.4 {
        0
    } else if phase < 1.2 {
        1
    } else if phase < 2.4 {
        2
    } else {
        3
    };
    c.icon(
        44,
        602,
        77,
        if wave.is_some() {
            "route/battle"
        } else {
            "route/hidden"
        },
    );
    c.words_fit(
        140,
        605,
        233,
        21,
        GOLD,
        &c.word(if wave.is_some() {
            "xp_wave"
        } else {
            "xp_danger"
        }),
    );
    if let Some(w) = wave {
        let attackers = arr(&w.event["attackers"]);
        c.words_fit(
            140,
            641,
            240,
            16,
            PAPER,
            &c.word("xp_wave_count")
                .replace("{0}", &attackers.len().to_string()),
        );
        for (j, a) in attackers.iter().take(8).enumerate() {
            let x = 412 + 57 * j as i32;
            let unit = g
                .units
                .iter()
                .position(|u| a["id"] == u.id)
                .filter(|&i| visible(g, i));
            let key = unit.map_or_else(|| "route/hidden".into(), |i| battle::icon(g, h, i));
            c.round(x, 602, 52, 52, 26, if ix == 2 { 0x943624 } else { SEA });
            c.icon(x, 602, 52, &key);
        }
        c.round(411, 665, 461, 7, 3, SEA);
        c.round(
            411,
            665,
            (461. * (phase / 2.95).clamp(0., 1.)) as i32,
            7,
            3,
            GOLD,
        );
        c.centered(
            1014,
            627,
            214,
            20,
            MINT,
            &c.word(["xp_prompt", "xp_move", "xp_strike", "xp_after"][ix]),
        );
    }
    c.key(1177, 627, &h.bindings.key(6));
    c.zone(1168, 600, 75, 84, Hit::Key(KeyCode::KeyP));
    true
}
