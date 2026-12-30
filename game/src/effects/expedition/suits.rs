//! The felt, court and projectiles share one colour budget. Hazard markers
//! are drawn later, in the HUD, and never lose their warning colour.
use super::*;
use crate::timeline::{DECK_BURST, INK_FLIGHT};

fn restoration(g: &Game, play: Option<&Playback>) -> Option<(Vec2, f32)> {
    let s = play?;
    if g.map().name != "last_laugh" {
        return None;
    }
    let cue = s.cues[..s.next]
        .iter()
        .rev()
        .find(|c| c.kind() == "joker_last" && c.event["burst"] == true)?;
    Some((xy(cue.at), s.elapsed(cue)))
}

pub(super) fn bleach(g: &Game, play: Option<&Playback>, glow: &mut Glow) -> f32 {
    if g.map().name != "last_laugh" {
        return 0.;
    }
    if let Some((origin, t)) = restoration(g, play) {
        // The table reuses the dungeon reveal texture. The nose is the
        // first point to regain colour and the corners return last.
        if t < 0.72 {
            glow.reveal(origin, 0.12 + t * 55., 1.);
        }
        return (1. - (t - 0.53).max(0.) / 0.19).max(0.);
    }
    let view = crate::expedition::view(g);
    let saturation = play
        .and_then(|s| {
            s.cues[..s.next].iter().rev().find_map(|c| match c.kind() {
                "joker_splash" | "joker_last" => c.event.get("saturation").map(|v| value(v, 1.)),
                // Reversed damage can heal the shared bar without a splash.
                "heal" if c.event["shared"] == true => {
                    let hp = c.event["hp"].as_f64()?;
                    let top = view["jokers"]["hp_max"].as_f64()?;
                    Some(((hp - 1.) / (top - 1.).max(1.)) as f32)
                }
                _ => None,
            })
        })
        .unwrap_or_else(|| value(&view["jokers"]["saturation"], 1.));
    1. - saturation.clamp(0., 1.)
}

pub(super) fn draw(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    view: &Value,
    play: Option<&Playback>,
    clock: f32,
) {
    if view["theme"] != "suits" && view["dungeon"] != "suits" {
        return;
    }
    let bulb = Vec2::new(g.ground.span() as f32 / 2., g.map().ground as f32 + 4.48);
    glow.lamp(bulb, Vec2::new(0.28, 0.), Vec3::new(0.69, 0.48, 0.18), 6.72);
    b.emission = 80;
    for j in 0..12u32 {
        let phase = (hash(j) + clock * 0.15).fract();
        let x = (hash(j * 31) - 0.5) * 4. + (phase * TAU).sin() * 0.25;
        let p = bulb + Vec2::new(x, -phase * 3.9);
        let r = 0.014 + 0.013 * (phase * TAU).sin();
        b.oval(p.extend(-2.1), Vec3::splat(r), 0xffdf91, 6);
    }
    b.emission = 0;
    let nose = play
        .and_then(|s| {
            s.cues[..s.next]
                .iter()
                .rev()
                .find(|c| c.kind() == "joker_last" && c.event["burst"] == false)
                .map(|c| xy(c.at))
        })
        .or_else(|| {
            view["jokers"]["nose"]
                .is_array()
                .then(|| at(&view["jokers"]["nose"]))
        });
    if let Some(p) = nose
        && restoration(g, play).is_none()
    {
        let tr = Transform::from_translation(p.extend(0.59)).with_scale(Vec3::splat(1.965));
        cast.draw(props, "last_nose", "red_nose", tr, &default(), false);
        b.tag = -5;
        b.emission = 170;
        star(
            b,
            p.extend(0.805) + Vec3::new(-0.066, 0.077, 0.),
            0.051 + 0.012 * (clock * 5.).sin(),
            0xffefd4,
        );
        b.emission = 0;
        b.tag = 0;
    }
    let Some(s) = play else { return };
    for (i, c) in s.cues.iter().enumerate() {
        let time = (s.time - c.end) as f32;
        match c.kind() {
            "fragment" if matches!(timeline::tag(&c.event, "ammo"), "heart_toss" | "queen_fan") => {
                // Some short-range throws share a single simulation tick.
                // Keep the authored hit at exactly that tick and stagger
                // their launches instead of offsetting the damage.
                let index = value(&c.event["index"], 0.);
                let duration = (0.46 - 0.052 * index).max(0.18);
                if !(-duration..0.).contains(&time) {
                    continue;
                }
                let Some(path) = c.event["points"].as_array().filter(|v| v.len() >= 2) else {
                    continue;
                };
                let f = 1. + time / duration;
                let t = f * (path.len() - 1) as f32;
                let n = (t as usize).min(path.len() - 2);
                let p = at(&path[n]).lerp(at(&path[n + 1]), t - n as f32);
                if c.event["ammo"] == "queen_fan" {
                    let tr = Transform::from_translation(p.extend(0.34))
                        .with_rotation(Quat::from_rotation_z(f * 5.2 + index))
                        .with_scale(Vec3::splat(0.61));
                    cast.draw(
                        props,
                        &format!("queen_fan/{i}"),
                        "card_face",
                        tr,
                        &default(),
                        false,
                    );
                } else {
                    heart(b, p.extend(0.33), 1.);
                }
            }
            "joker_juggle" if c.start <= s.time && time < 0. => {
                let k = ((s.time - c.start) / (c.end - c.start).max(DT)) as f32;
                let p = (xy(c.from()) + Vec2::Y * 1.48).lerp(xy(c.at), k)
                    + Vec2::Y * k * (1. - k) * 5.3;
                let q = p.extend(0.24);
                b.oval(q, Vec3::splat(0.148), 0xe0e1e8, 10);
                b.tilted(
                    q + Vec3::Z * 0.06,
                    Vec3::new(0.139, 0.048, 0.10),
                    Quat::from_rotation_z(7.4 * k),
                    0x30343d,
                    8,
                );
            }
            _ => (),
        }
    }
    for (i, c) in s.recent().enumerate() {
        let age = s.elapsed(c);
        let p = xy(c.at);
        match c.kind() {
            "pip_drop" if i < 128 && age < 1.14 => {
                let seed = (s.next - i) as u32 * 17;
                let side = if seed % 2 == 0 { 1. } else { -1. };
                let speed = side * (0.72 + hash(seed + 2) * 1.56);
                let start = p + Vec2::new((hash(seed) - 0.5) * 0.29, 0.065 + 0.42 * hash(seed + 1));
                let (pos, contacts) = chip(
                    &g.ground,
                    start,
                    Vec2::new(speed, 1.24 + hash(seed + 4)),
                    age,
                    0.052,
                );
                let tr = Transform::from_translation(pos.extend(0.48))
                    .with_scale(Vec3::splat((1. - (age - 0.84).max(0.) / 0.31).max(0.01)));
                let clip = if contacts > 0 { "roll" } else { "drop" };
                let tick = if contacts > 0 {
                    (pos.x - start.x) * 72.8
                } else {
                    age * 60.
                };
                cast.draw(
                    props,
                    &format!("pip/{}", s.next - i),
                    "card_pip",
                    tr,
                    &sample(props, "card_pip", clip, tick),
                    true,
                );
            }
            "card_collapse" if age < 0.91 => {
                // The simulation appends unsupported paper to the next dig.
                // Sample that range only, keeping the original blast separate.
                let start = c.event["start"].as_u64().unwrap_or(0) as usize;
                let count = c.event["count"].as_u64().unwrap_or(0) as usize;
                let cells = s.cues[s.next - i..]
                    .iter()
                    .find(|d| d.kind() == "dig" && d.event["reason"] != "bridge_break")
                    .and_then(|d| {
                        let all = d.event["cells"].as_array()?;
                        // Some older waves rescaled the tile index as a
                        // timestamp. Detached paper always forms the suffix.
                        let first = if start.checked_add(count) == Some(all.len()) {
                            start
                        } else {
                            all.len().checked_sub(count)?
                        };
                        all.get(first..)
                    })
                    .unwrap_or_default();
                let n = cells.len().div_ceil(80).clamp(1, 24);
                for j in 0..n {
                    let origin = cells
                        .get((j * 2 + 1) * cells.len() / (2 * n))
                        .map(|v| (at(v) + Vec2::splat(0.5)) * g.ground.cell as f32)
                        .unwrap_or(p);
                    let angle = hash((j + s.next - i) as u32) * TAU;
                    let shift =
                        Vec2::new(angle.cos() * 1.52, 0.47 + angle.sin() * 0.89 - 6.2 * age) * age;
                    let tr = Transform::from_translation((origin + shift).extend(1.16))
                        .with_rotation(
                            Quat::from_rotation_z(angle + 4.1 * age)
                                * Quat::from_rotation_y(1.47 * angle + 7. * age),
                        )
                        .with_scale(Vec3::splat(0.78 * (1. - age)));
                    let model = if j % 2 == 0 { "card_face" } else { "card_back" };
                    cast.draw(
                        props,
                        &format!("fall_card/{}/{j}", s.next - i),
                        model,
                        tr,
                        &default(),
                        false,
                    );
                }
            }
            "paper_fall" if age < 0.37 => dust(b, p, age, 0xfce7bc, 1.17),
            "heart_mend" if age < 0.54 => {
                let mid = p + Vec2::Y * (0.89 + 0.78 * age);
                heart(b, mid.extend(0.41), 1. - age / 0.56);
                glow.lamp(p, Vec2::ZERO, Vec3::new(0.58, 0.78, 0.17), 1.13);
            }
            "king_order" if age < 0.41 => {
                for id in points(&c.event["units"]) {
                    if let Some(unit) = g.units.iter().find(|u| id.as_str() == Some(u.id.as_str()))
                    {
                        let end = xy(unit.feet()) + Vec2::Y * unit.height as f32;
                        let from = p + Vec2::Y * 1.6;
                        let amount = (age / 0.41).sqrt();
                        lash(
                            b,
                            from.lerp(end, amount * 0.77).extend(-0.21),
                            from.lerp(end, amount).extend(-0.21),
                            0.021,
                            0xffd06f,
                        );
                    }
                }
            }
            "joker_juggle" if age < 0.27 => rays(b, p.extend(0.47), age, 0.48, 0xe2e5ed),
            "court_flip" | "joker_swap" if age < 0.38 => {
                rays(b, p.extend(0.51) + Vec3::Y * 0.72, age, 1.34, 0xf7cc62);
                if c.kind() == "joker_swap" {
                    let q = at(&c.event["to"]) + Vec2::Y * 0.72;
                    rays(b, q.extend(0.51), age, 1.34, 0xb6d6f9);
                }
            }
            "joker_splash" if age < INK_FLIGHT + 0.06 => {
                // A hit on a borrowed face is reported at that face, yet
                // pigment always leaves the colour holder. A phase change
                // may have already exchanged their coordinates this tick.
                let id = timeline::tag(&c.event, "source");
                let swap = s.cues[s.next - i..s.next].iter().find(|other| {
                    other.kind() == "joker_swap" && timeline::tag(&other.event, "source") == id
                });
                let source = swap
                    .map(|e| xy(e.from()))
                    .or_else(|| g.units.iter().find(|u| u.id == id).map(|u| xy(u.feet())))
                    .unwrap_or(p);
                let target = swap.map(|e| at(&e.event["to"])).or_else(|| {
                    g.units
                        .iter()
                        .find(|u| u.id == c.target())
                        .map(|u| xy(u.feet()))
                });
                let Some(target) = target else { continue };
                let p = source + Vec2::Y * 0.86;
                let q = target + Vec2::Y * 0.87;
                b.tag = -5;
                b.emission = 158;
                for (j, tint) in [0xff6058, 0x62dded, 0xffd047, 0xbb87ff, 0x60e598]
                    .into_iter()
                    .enumerate()
                {
                    let k = ((age - j as f32 * 0.012) / INK_FLIGHT).clamp(0., 1.);
                    let path =
                        |f: f32| p.lerp(q, f) + Vec2::Y * f * (1. - f) * (2.6 + j as f32 * 0.54);
                    let pos = path(k);
                    b.oval(pos.extend(0.52), Vec3::splat(0.107), tint, 9);
                    if k > 0.02 && k < 1. {
                        b.rod(
                            path((k - 0.08).max(0.)).extend(0.51),
                            pos.extend(0.51),
                            0.042,
                            tint,
                        );
                    }
                    let lost =
                        p + Vec2::new((hash(j as u32 * 31) - 0.5) * 1.54, 0.76 - 1.45 * k) * k;
                    b.oval(
                        lost.extend(0.48),
                        Vec3::splat(0.083 * (1. - 0.98 * k)),
                        tint,
                        7,
                    );
                }
                b.emission = 0;
                b.tag = 0;
            }
            _ => (),
        }
    }
    if let Some((p, t)) = restoration(g, play).filter(|(_, t)| *t < DECK_BURST) {
        rays(b, p.extend(0.38), t, 2.36, 0xff5051);
        for n in 0..54u32 {
            let z = 0.74 + hash(31 * n) * 0.21;
            // Aim the fan back over the table even if the nose was at an edge.
            let middle = g.ground.span() as f32 * 0.5;
            let side = (hash(7 * n) - 0.5) * 19. + (middle - p.x) * 0.78;
            let shift = Vec2::new(side, (5.1 + 6.38 * hash(n + 23)) - 6.75 * t) * t;
            let tr = Transform::from_translation((p + shift).extend(z))
                .with_rotation(
                    Quat::from_rotation_z(side * t + n as f32)
                        * Quat::from_rotation_y((t * 8.1 + n as f32) * 1.37),
                )
                .with_scale(Vec3::splat(
                    ((DECK_BURST - t) / 0.42).clamp(0.01, 1.) * 1.02,
                ));
            let model = if n % 2 == 0 { "card_face" } else { "card_back" };
            cast.draw(
                props,
                &format!("full_deck/{n}"),
                model,
                tr,
                &default(),
                false,
            );
        }
    }
}

fn heart(b: &mut Batch, p: Vec3, size: f32) {
    b.emission = 100;
    for side in [-1., 1.] {
        let shoulder = p + Vec3::new(0.064 * side, 0.041, 0.) * size;
        b.oval(shoulder, Vec3::splat(0.082 * size), 0xfb335f, 9);
        b.taper(
            shoulder,
            p - Vec3::Y * (0.14 * size),
            0.081 * size,
            0.002,
            0xfb335f,
        );
    }
    b.oval(
        p + Vec3::new(-0.064, 0.078, 0.067) * size,
        Vec3::splat(0.018 * size),
        0xffede2,
        6,
    );
    b.emission = 0;
}
