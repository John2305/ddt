//! The telegraphs use rule endpoints, including rays stopped by walls.
use super::motifs::{lash, mark, rays, ring, star};
use super::*;
use timeline::tag;
const GOLD: u32 = 0xffbe3f;

fn victim(g: &Game, id: &str) -> Option<Vec2> {
    g.units
        .iter()
        .find(|u| u.id == id)
        .map(|u| xy(u.feet()) + Vec2::Y * u.height as f32 * 0.5)
}

// A stolen boost is a five-point star. A stamina token keeps its lightning
// silhouette on the way out, on the thief and on the way back.
fn token(b: &mut Batch, at: Vec3, r: f32, stamina: bool) {
    let old = b.emission;
    b.emission = 0;
    b.oval(at, Vec3::new(r, r, 0.034), 0x1b1930, 16);
    let color = if stamina { 0x4ce6ff } else { 0xffbc38 };
    b.emission = 90;
    ring(b, at + Vec3::Z * 0.034, r * 0.92, r * 0.10, 0., color);
    let front = at + Vec3::Z * 0.05;
    if stamina {
        let p = |x: f32, y: f32| front + Vec3::new(x * r, y * r, 0.);
        for part in [
            [
                p(-0.51, -0.09),
                p(0.18, -0.09),
                p(0.48, 0.73),
                p(-0.06, 0.73),
            ],
            [
                p(-0.39, -0.81),
                p(0.57, 0.16),
                p(-0.12, 0.16),
                p(-0.39, -0.81),
            ],
        ] {
            b.quad(part, Vec3::Z, color);
        }
    } else {
        let tip = |i: i32| {
            let t = FRAC_PI_2 + i as f32 * TAU / 10.;
            front + Vec3::new(t.cos(), t.sin(), 0.) * r * if i % 2 == 0 { 0.84 } else { 0.38 }
        };
        for j in 0..5 {
            let i = 2 * j;
            b.quad([front, tip(i - 1), tip(i), tip(i + 1)], Vec3::Z, color);
        }
    }
    b.emission = old;
}

fn jaws(b: &mut Batch, p: Vec3, t: f32) {
    if !(0. ..0.29).contains(&t) {
        return;
    }
    let shrink = (1. - ((t - 0.15) / 0.14).max(0.)).sqrt();
    let gap = (0.15 + 0.19 * (1. - t / 0.13).max(0.)) * shrink;
    let center = p + Vec3::Z * 0.25;
    let prev = b.emission;
    b.emission = 46;
    for sign in [-1., 1.] {
        let tooth = |k: f32| {
            center + Vec3::new(0.115 * k * shrink, (gap - 0.01 * k * k * shrink) * sign, 0.)
        };
        for j in -2i32..=2 {
            let k = j as f32;
            let a = tooth(k - 0.5 * sign);
            let z = tooth(k + 0.5 * sign);
            b.rod(a, z, 0.038 * shrink, 0xe93856);
            let point =
                tooth(k) - Vec3::Y * sign * shrink * if j.abs() == 2 { 0.181 } else { 0.108 };
            b.quad([a, point, point, z], Vec3::Z, 0xffefc3);
        }
    }
    b.emission = prev;
}

fn glance(b: &mut Batch, start: Vec3, end: Vec3, t: f32) {
    // Stop clear of the turned hero. No flash or impact stars on a miss.
    let dir = (start - end).normalize_or_zero();
    let edge = end + dir * (start.distance(end) * 0.52).min(0.77);
    let k = (1. - t / 0.62).sqrt();
    let mint = 0x52edb0;
    let old = b.emission;
    b.emission = 80;
    b.rod(start, edge, 0.027 * k, mint);
    let tangent = Vec3::new(-dir.y, dir.x, 0.);
    for j in -7..7 {
        let curve = |i: i32| {
            let d = i as f32 / 7.;
            edge + (tangent * 0.38 * d - dir * 0.16 * d * d) * k
        };
        b.rod(curve(j), curve(j + 1), 0.034 * k, mint);
    }
    let turn = Vec3::new(dir.x * 0.32, 1., 0.).normalize();
    b.rod(edge, edge + turn * (0.43 + 0.66 * t), 0.018 * k, 0x9effcf);
    b.emission = old;
}

pub(super) fn draw(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    p: Option<&Playback>,
    clock: f32,
) {
    if !matches!(
        g.map().name.as_str(),
        "ambush" | "medusa" | "mirror" | "thieves"
    ) {
        return;
    }
    let time = clock * 3.6;
    if g.map().name == "ambush" {
        for pickup in g.boxes.iter().filter(|b| b.kind == "heal" && b.rotating) {
            let p = Vec3::new(pickup.x as f32, pickup.y as f32, 0.28);
            // One glint traces the turning arm of the badge, once in six seconds.
            let phase = FRAC_PI_2 - clock * TAU / 6.;
            b.emission = 112;
            for k in 0..6 {
                let a = phase + k as f32 * 0.15;
                let dot = p + Vec3::new(a.cos(), a.sin(), 0.) * 0.27;
                if k == 0 {
                    star(b, dot, 0.081, 0xffefb7)
                } else {
                    b.oval(dot, Vec3::splat(0.027 - 0.003 * k as f32), 0x71f99c, 6)
                }
            }
            b.emission = 0;
        }
    }
    if let Some(&x) = g.map().params.get("stairs_x") {
        // These steps sit behind the playable surface. Only the marker is a goal.
        for j in 0..4 {
            let height = 0.17 * (j + 1) as f32;
            let center = Vec3::new(
                x as f32 + 0.22 * j as f32 - 0.36,
                g.map().ground as f32 - 0.17 + height * 0.5,
                -1.24,
            );
            b.block(center, Vec3::new(0.22, height, 0.39), 0x5d4960);
            b.emission = 34;
            b.block(
                center + Vec3::Y * height * 0.5,
                Vec3::new(0.24, 0.06, 0.41),
                0xaac880,
            );
            b.emission = 0;
        }
    }
    for u in g.units.iter().filter(|u| u.alive()) {
        let foot = xy(u.feet());
        let at = foot.extend(0.32);
        if u.kind == "flytrap" {
            for h in &g.units[..g.seats] {
                if h.status("trapped") == 0 || u.status(&format!("holds_{}", h.id)) == 0 {
                    continue;
                }
                // Keep the hold visible even if a crater opens under the player.
                let end = xy(h.feet()).extend(0.35);
                let start = at + Vec3::Y * 0.34;
                let vine =
                    |t: f32| start.lerp(end, t) + Vec3::Y * (0.11 * (t * 6.3 + time).sin() + 0.18);
                for i in 0..12 {
                    b.rod(
                        vine(i as f32 / 12.),
                        vine((i + 1) as f32 / 12.),
                        0.043,
                        if i % 2 == 0 { 0x73c343 } else { 0x478935 },
                    );
                }
                for i in 0..2 {
                    let k = i as f32;
                    ring(
                        b,
                        end + Vec3::Y * (0.16 + 0.13 * k) - Vec3::Z * 0.36,
                        0.42,
                        0.048,
                        1.4 + k * 0.35,
                        0xb7da46,
                    );
                }
            }
        }
        if u.status("stone") > 0 {
            for i in 0..10 {
                let seed = (i + 1) * 11;
                let f = hash(seed);
                let p = Vec3::new((f - 0.5) * 0.92, 0.035 + hash(seed * 7) * 0.053, 0.022);
                b.tilted(
                    at + p,
                    Vec3::new(0.10, 0.11 + hash(seed * 3) * 0.09, 0.09),
                    Quat::from_rotation_z(f),
                    0x9f9cab,
                    5,
                );
            }
        }
        if u.kind == "medusa"
            && u.status("eyes_next") > 0
            && !p.is_some_and(|s| s.recent().any(|c| c.kind() == "gaze"))
        {
            let origin = (foot + Vec2::Y * 0.9).extend(0.31);
            for &a in &u.shadows {
                let end = xy(a).extend(0.29) + Vec3::Y * 0.24;
                let steps = ((end - origin).length() * 4.).ceil() as i32;
                b.emission = 164;
                for j in 0..steps {
                    let t = (j as f32 + (-clock * 1.45).rem_euclid(1.)) / steps as f32;
                    let v = (t + 0.48 / steps as f32).min(1.);
                    b.rod(origin.lerp(end, t), origin.lerp(end, v), 0.016, 0xff5267);
                }
                b.emission = 0;
            }
        }
        if u.status("victim") > 0 && u.status("fleeing") > 0 {
            let loot = at + Vec3::new(0.22, u.height as f32 * 0.39 + 0.032 * time.sin(), 0.10);
            token(b, loot, 0.18, u.kind == "leprechaun");
        }
    }
    let Some(s) = p else { return };
    let a = g.actor();
    if let Some(attack) = &s.attack {
        let age = (s.time - attack.hit) as f32;
        let prep = ((s.time - attack.begin) / (attack.hit - attack.begin).max(0.001)) as f32;
        let origin = xy(a.feet()) + Vec2::Y * a.height as f32 * 0.54;
        let colour = match a.kind.as_str() {
            "bat" | "mimic" => 0xff6385,
            "medusa" | "snake" | "flytrap" => 0x98ef51,
            "mirror" => 0xf2a9ff,
            _ => GOLD,
        };
        if (0. ..=1.).contains(&prep) {
            glow.lamp(origin, Vec2::ZERO, rgb(colour) * prep * 0.52, 1.35);
            let raised = origin.extend(0.36);
            if a.kind == "mirror" || a.kind == "medusa" {
                b.emission = 188;
                ring(
                    b,
                    raised,
                    0.96 - 0.65 * prep,
                    0.016 + 0.02 * prep,
                    0.15,
                    colour,
                );
                for j in 0..6 {
                    let phase = j as f32 * TAU / 6. + time;
                    star(
                        b,
                        raised + Vec3::new(phase.cos(), phase.sin(), 0.) * (0.96 - 0.65 * prep),
                        0.06 + 0.055 * prep,
                        colour,
                    );
                }
                b.emission = 0;
            } else if let Some(c) = s
                .cues
                .iter()
                .find(|e| matches!(e.kind(), "steal" | "damage"))
                && let Some(target) = victim(g, c.target())
            {
                let dir = (target - origin).normalize_or_zero();
                let loc = (origin + dir * 0.34).extend(0.34);
                star(b, loc, 0.19 * prep, colour);
                if matches!(attack.clip.as_str(), "smash" | "bite") {
                    let (radius, stroke) = if attack.clip == "smash" {
                        (0.63, 0.049)
                    } else {
                        (0.41, 0.032)
                    };
                    let pivot = origin.extend(0.31);
                    let arc = |t: f32| {
                        let x = if dir.x < 0. { -1. } else { 1. };
                        let a = (1. - t) * 1.91;
                        pivot + Vec3::new(x * a.cos(), a.sin(), 0.) * radius
                    };
                    for i in 0..7 {
                        let t = prep - i as f32 * 0.04;
                        if t > 0.04 {
                            b.rod(
                                arc(t),
                                arc(t - 0.04),
                                stroke * (1. - i as f32 * 0.1),
                                colour,
                            );
                        }
                    }
                }
            }
        }
        if (0. ..0.28).contains(&age) && matches!(attack.clip.as_str(), "bite" | "smash") {
            for c in s.cues.iter().filter(|c| c.kind() == "damage") {
                let p = xy(c.at).extend(0.39) + Vec3::Y * 0.24;
                rays(b, p, age, 0.58, colour);
                if attack.clip == "bite" {
                    if a.kind == "mimic" {
                        jaws(b, p, age);
                        continue;
                    }
                    for k in [-1., 0., 1.] {
                        let d = Vec3::new(0.1, 0.18, 0.);
                        let q = p + Vec3::X * k * 0.12;
                        lash(b, q + d, q - d, 0.035 * (1. - age / 0.28), colour);
                    }
                } else {
                    dust(b, xy(c.at), age, 0xcc9856, 1.25);
                }
            }
        }
    }
    for (i, c) in s.recent().enumerate() {
        let age = s.elapsed(c);
        let location = xy(c.at);
        let point = location.extend(0.31);
        match c.kind() {
            "gaze" if age < 0.62 => {
                if tag(&c.event, "blocked") == "back" {
                    glance(b, xy(c.from()).extend(0.35), point, age);
                    continue;
                }
                let tint = match tag(&c.event, "blocked") {
                    "ground" => 0xffb852,
                    _ => 0xf44077,
                };
                let origin = xy(c.from()).extend(0.35);
                b.emission = 165;
                lash(b, origin, point, 0.11 * (1. - age / 0.62), tint);
                star(b, origin, 0.21, tint);
                rays(b, point, age, 0.57, tint);
                b.emission = 0;
                glow.lamp(location, Vec2::ZERO, rgb(tint) * (1. - age / 0.62), 1.34);
            }
            "spawn" if c.event["unit"] == "snake" => {
                mark(b, location, 0.55, age * 4., 0xbcff71);
                rays(b, point, age, 0.82, 0x71f168);
            }
            "reveal" if tag(&c.event, "reason") != "" && age < 0.55 => {
                let opened = point - Vec3::Y * g.r().box_size as f32 * 0.5;
                if age < 0.32 {
                    let pose = sample(props, "box_heal", "break", age * 60.);
                    cast.draw(
                        props,
                        &format!("shell-open{i}"),
                        "box_heal",
                        Transform::from_translation(opened - Vec3::Z * 0.35),
                        &pose,
                        false,
                    );
                }
                rays(b, point, age, 0.94, 0xff2061);
                if let Some(v) = victim(g, c.target()) {
                    let q = v.extend(0.4);
                    let lift = Vec3::X * (point.distance(q) * 0.24).min(0.56);
                    for j in 0..11 {
                        let arch = |i: i32| {
                            let t = i as f32 / 11.;
                            point.lerp(q, t) + lift * (t * (1. - t) * 4.)
                        };
                        b.rod(
                            arch(j),
                            arch(j + 1),
                            (1. - age / 0.55) * (0.071 - j as f32 * 0.0028),
                            0xfb3759,
                        );
                    }
                    rays(b, v.extend(0.41), age, 0.65, 0xff5737);
                    jaws(b, v.extend(0.4), age);
                }
            }
            "escape" if age < 0.7 => {
                rays(b, point, age, 0.74, GOLD);
                for j in 0..3 {
                    let t = (age * 1.5 - j as f32 * 0.1).clamp(0., 1.);
                    let p = point + Vec3::new(t * 0.6, 0.24 + t * 0.6, 0.);
                    ring(b, p, 0.4 * (1. - t), 0.06 * (1. - t), 0.13, GOLD);
                }
            }
            "steal" | "recover" if age < 0.84 => {
                let steal = c.kind() == "steal";
                let destination = if steal {
                    tag(&c.event, "source")
                } else {
                    c.target()
                };
                let Some(target) = victim(g, destination) else {
                    continue;
                };
                let start = point + Vec3::Y * 0.36;
                let end = target.extend(0.34);
                let t = (age / 0.72).min(1.);
                let trail = |t: f32| start.lerp(end, t) + Vec3::Y * 4.7 * t * (1. - t);
                let tone = if tag(&c.event, "loot") == "stamina" {
                    0x80ffea
                } else {
                    GOLD
                };
                b.emission = 165;
                for j in 0..16 {
                    let dt = j as f32 / 16.;
                    let u = (t - dt * 0.25).max(0.);
                    star(b, trail(u), 0.107 * (1. - dt), tone);
                }
                token(
                    b,
                    trail(t) + Vec3::Z * 0.12,
                    0.221,
                    tag(&c.event, "loot") == "stamina",
                );
                rays(b, start, age, 0.76, tone);
                rays(b, end, age - 0.6, 0.65, tone);
                if steal {
                    ring(
                        b,
                        end,
                        0.48,
                        0.049 * (1. - age / 0.84),
                        time * 0.22,
                        0xba80ff,
                    );
                }
                b.emission = 0;
            }
            _ => {}
        }
    }
}
