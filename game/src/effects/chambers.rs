//! Persistent state is drawn from the game under the playback cursor.
//! Flashes and transfers are short responses to an actual impact.
use super::*;
use ddt_core::Unit;

const GOLD: u32 = 0xffc34d;
const FOAM: u32 = 0x98f9ff;
const BLUE: u32 = 0x397bd6;

fn floor(g: &Game, x: f32) -> Vec3 {
    let y = g
        .ground
        .surface(f64::from(x), g.ground.top(), 0.04)
        .unwrap_or(0.);
    Vec3::new(x, y as f32 + 0.045, 0.08)
}

fn mid(u: &Unit) -> Vec3 {
    (xy(u.feet()) + Vec2::Y * (0.55 * u.height as f32)).extend(0.46)
}

fn light(b: &mut Batch, glow: &mut Glow, g: &Game, u: &Unit, clock: f32) {
    let center = u.x as f32;
    let span = u.value("reach") as f32 / 1000.;
    let top = mid(u) + Vec3::Y * 0.45;
    glow.lamp(
        top.truncate(),
        Vec2::new(0.11, 0.06),
        Vec3::new(1.45, 0.81, 0.27),
        2.26,
    );
    b.emission = 186;
    for i in 0..=54 {
        let x = center + (i as f32 / 27. - 1.) * span;
        let p = floor(g, x);
        if i == 0 || i == 54 {
            b.rod(p, p + Vec3::Y * 1.18, 0.027, GOLD);
            b.oval(p + Vec3::Y * 1.22, Vec3::splat(0.083), 0xffef9a, 9);
            motifs::ring(b, p, 0.16, 0.04, 1.36, GOLD);
        } else {
            b.rod(p - Vec3::X * 0.054, p + Vec3::X * 0.054, 0.024, 0xffd86c);
            if i % 4 == 0 {
                let t = (clock * 0.58 + hash(i)).fract();
                motifs::star(b, p + Vec3::Y * (0.12 + t), 0.061 * (1. - t), 0xffed9a);
            }
        }
    }
    b.emission = 0;
}

fn pans(b: &mut Batch, g: &Game) {
    let mut pair = g.units.iter().filter(|u| u.kind == "tide_pan");
    let (Some(a), Some(z)) = (pair.next(), pair.next()) else {
        return;
    };
    let point = |u: &Unit| Vec3::new(u.x as f32, u.y as f32 + 1.49, -0.52);
    let (l, r) = (point(a), point(z));
    let pivot = (l + r) * 0.5 + Vec3::Y * 0.92;
    let ends = |u: &Unit| {
        Vec3::new(
            u.x as f32,
            pivot.y + (2. - u.status("ballast") as f32) * 0.25,
            -0.52,
        )
    };
    let (p, q) = (ends(a), ends(z));
    b.rod(p, q, 0.053, 0x764321);
    b.rod(p + Vec3::Y * 0.038, q + Vec3::Y * 0.038, 0.027, 0xf7ca72);
    for (top, lower) in [(p, l), (q, r)] {
        b.rod(top, lower - Vec3::Y * 1.02, 0.031, 0xe6c076);
        b.oval(top, Vec3::splat(0.09), GOLD, 9);
    }
    let pin = (p + q) * 0.5;
    b.oval(pin, Vec3::splat(0.17), 0x483539, 10);
    b.oval(pin + Vec3::Z * 0.11, Vec3::splat(0.09), GOLD, 10);
}

fn transfer(b: &mut Batch, from: Vec3, to: Vec3, t: f32, color: u32) {
    for j in 0..10 {
        let k = (t - j as f32 * 0.015) / 0.44;
        if !(0.0..=1.).contains(&k) {
            continue;
        }
        let center = from.lerp(to, k) + Vec3::Y * (4. * k * (1. - k) * 1.16);
        let r = 0.098 - j as f32 * 0.008;
        b.oval(center, Vec3::splat(r), color, 8);
        if j == 0 {
            motifs::star(b, center, 0.18, 0xfff2ad);
        }
    }
}

pub(super) fn draw(b: &mut Batch, glow: &mut Glow, g: &Game, play: Option<&Playback>, clock: f32) {
    let find = |kind: &str| g.units.iter().find(|u| u.kind == kind);
    if g.map().name == "harbor_balance" {
        pans(b, g);
    }
    for u in g.units.iter().filter(|u| u.alive()) {
        let at = xy(u.feet());
        if u.kind == "harbor_lamp" && u.status("lit") == 1 {
            light(b, glow, g, u, clock);
        }
        let pulse = 0.5 + 0.5 * (clock * 5.).sin();
        let mut aim = match u.kind.as_str() {
            "bell_shell" => {
                find("baton").is_some_and(|baton| baton.status("next_pitch") == u.status("pitch"))
            }
            "glaze_jar" => find("bisque_elephant").is_some_and(|e| e.status("glaze") == 0),
            "bisque_elephant" => u.status("glaze") > 0,
            _ => u.status("wick") == 1 || u.status("light_pan") == 1,
        };
        if u.kind == "kiln_maw" {
            let high = u.status("stoke") == 1;
            let flame = if high {
                Vec3::new(1.42, 0.42, 0.095)
            } else {
                Vec3::new(0.65, 0.32, 0.04)
            };
            glow.lamp(
                at + Vec2::Y * 1.06,
                Vec2::ZERO,
                flame * (0.75 + pulse * 0.3),
                if high { 2.35 } else { 1.42 },
            );
        }
        if u.status("wick") == 1 {
            // Frame the lit ceramic in gold even when its small seam faces
            // away from the camera. The dark lamps keep their painted trim.
            let c = (at + Vec2::Y * (u.height as f32 * 0.48 - 0.09)).extend(-0.67);
            let radius = u.width.max(u.height) as f32 * 0.52 + pulse * 0.04;
            b.emission = 165;
            motifs::ring(b, c, radius, 0.041, 0., 0xffaa24);
            motifs::ring(b, c, radius + 0.04, 0.016, 0., 0xffec8a);
            for k in 0..3 {
                let a = clock * 1.72 + k as f32 * TAU / 3.;
                let p = c + Vec3::new(a.cos(), a.sin(), 0.) * (radius + 0.04);
                motifs::star(b, p, 0.09 + 0.044 * pulse, 0xfff1ae);
            }
            b.emission = 0;
            glow.lamp(
                at + Vec2::Y * 1.05,
                Vec2::ZERO,
                Vec3::new(1.44, 0.72, 0.14),
                1.66,
            );
        }
        if play.is_some_and(|p| p.latest("clear", "").is_some()) {
            aim = false;
        }
        if aim {
            let glaze = matches!(u.kind.as_str(), "glaze_jar" | "bisque_elephant");
            let color = if glaze { 0x60ebff } else { GOLD };
            b.emission = 181;
            motifs::ring(
                b,
                at.extend(0.) + Vec3::Y * 0.06,
                u.width as f32 * 0.55 + 0.1 * pulse,
                0.042,
                1.35,
                color,
            );
            for sign in [-1., 1.] {
                let mark = mid(u) + Vec3::X * (u.width as f32 * 0.56 + 0.22 - 0.1 * pulse) * sign;
                for d in [-1., 1.] {
                    b.rod(
                        mark,
                        mark + Vec3::new(sign * 0.094, 0.103 * d, 0.),
                        0.027,
                        color,
                    );
                }
            }
            b.emission = 0;
        }
    }
    let Some(s) = play else { return };
    if let Some(attack) = &s.attack {
        wave(b, g, s, &attack.skill, (s.time - attack.hit) as f32);
    }
    b.emission = 178;
    for e in s.recent() {
        let t = s.elapsed(e);
        let at = xy(e.at).extend(0.7) + Vec3::Y * 0.62;
        match timeline::tag(&e.event, "signal") {
            "kiln_glaze" => {
                if let Some(jar) = find("glaze_jar") {
                    for k in 0..3 {
                        transfer(b, mid(jar), at + Vec3::Y * 0.36, t - 0.08 * k as f32, FOAM);
                    }
                }
            }
            "kiln_wick" => {
                if let Some(other) = s
                    .recent()
                    .find(|e| e.event["status"] == "wick" && e.event["value"] == 0)
                {
                    transfer(b, xy(other.at).extend(0.65) + Vec3::Y * 0.9, at, t, GOLD);
                }
                motifs::rays(b, at, t, 1.4, GOLD);
            }
            "kiln_stoke" => motifs::rays(b, at, t, 1.75, 0xff7a2f),
            "kiln_spend" => motifs::rays(b, at, t, 0.91, FOAM),
            "kiln_miss" | "kiln_dim" | "kiln_empty" if t < 0.4 => {
                motifs::ring(
                    b,
                    at,
                    0.48 + t * 0.7,
                    0.061 * (1. - t * 2.5),
                    0.12,
                    0xf47861,
                );
            }
            _ => (),
        }
        match e.kind() {
            "ballast_even" => {
                for guard in g
                    .units
                    .iter()
                    .filter(|u| matches!(u.kind.as_str(), "brass_crab" | "balloon_ray"))
                {
                    splash(b, mid(guard), t, FOAM);
                }
            }
            "ballast_drop" if t < 0.26 => {
                b.oval(
                    at + Vec3::Y * (1. - t / 0.26).powi(2),
                    Vec3::splat(0.125),
                    GOLD,
                    12,
                );
            }
            "lamp_lit" => motifs::rays(b, at + Vec3::Y * 0.76, t, 1.42, GOLD),
            "shell_phrase" => motifs::rays(b, at, t, 1.8, 0xffda88),
            "shell_ring" if t < 0.64 => {
                let ok = e.event["ok"] == true;
                let col = if ok { FOAM } else { 0xfb705a };
                // A brief strike gives way to the flying note. A lingering
                // circle would compete with the arrows on the next shell.
                let span = if ok { 0.17 } else { 0.54 };
                if t < span {
                    motifs::ring(b, at, 0.2 + t * 1.55, 0.045 * (1. - t / span), 0.02, col);
                }
                if ok && let Some(conductor) = find("baton") {
                    transfer(b, at, mid(conductor), t, col);
                }
            }
            _ => (),
        }
    }
    b.emission = 0;
}

fn splash(b: &mut Batch, at: Vec3, t: f32, tone: u32) {
    if !(0.0..0.58).contains(&t) {
        return;
    }
    for j in 0..15 {
        let v = Vec3::new(
            (hash(j + 3) - 0.5) * 5.,
            1.3 + hash(j + 22) * 3.2 - 7.4 * t,
            hash(j + 4) - 0.5,
        );
        let size = (1. - t / 0.58) * (0.038 + hash(j + 22) * 0.08);
        b.oval(at + v * t, Vec3::new(0.76, 1.26, 0.76) * size, tone, 7);
    }
}

fn wave(b: &mut Batch, g: &Game, s: &Playback, skill: &str, t: f32) {
    if !(-0.31..0.54).contains(&t) {
        return;
    }
    let (color, mist) = match skill {
        "kiln_draft" => (0xff9548, false),
        "downbeat" => (0xffef9a, false),
        "mist_breath" => (0xe2ecff, true),
        "tail_wave" => (FOAM, false),
        _ => return,
    };
    b.emission = 108;
    let origin = mid(g.actor());
    if t < 0. {
        motifs::ring(b, origin, 0.33 - t * 2., 0.037, 0.42, color);
    }
    for u in &g.units[..g.seats] {
        // The beacon swaps after the breath. Use damage targets, not the
        // new pool, for the dissipating mist.
        if t < 0. {
            if !u.alive() || mist && u.status("mist") == 0 {
                continue;
            }
        } else if !s
            .recent()
            .any(|e| e.kind() == "damage" && e.target() == u.id)
        {
            continue;
        }
        let foot = xy(u.feet()).extend(0.43);
        if t < 0. {
            let k = 1. + t / 0.31;
            let v = origin.lerp(foot, k) + Vec3::Y * 0.29;
            motifs::ring(b, v, 0.14 + 0.26 * k, 0.03, 0.39, color);
            continue;
        }
        let fade = 1. - t / 0.54;
        match skill {
            "kiln_draft" => {
                for j in 0..5 {
                    let x = j as f32 * 0.22 - 0.44;
                    let flame = 0.6 + 0.44 * (x * 3.9 + t * 7.).cos();
                    b.taper(
                        foot + Vec3::X * x,
                        foot + Vec3::new(x - 0.13, flame * fade, 0.18),
                        0.125 * fade,
                        0.004,
                        if j % 2 == 0 { 0xff7933 } else { 0xffce4e },
                    );
                }
            }
            "downbeat" => {
                for j in 0..3 {
                    let phase = t * 2.6 - j as f32 * 0.16;
                    motifs::ring(
                        b,
                        foot + Vec3::Y * (0.8 - j as f32 * 0.3),
                        phase,
                        0.041 * fade,
                        1.32,
                        color,
                    );
                }
            }
            "mist_breath" => {
                for j in 0..8 {
                    let drift = Vec3::new(
                        (hash(j + 12) - 0.5) * 1.53 - t,
                        0.16 + hash(j + 37) * 0.64 + t,
                        0.1,
                    );
                    b.oval(foot + drift, Vec3::new(0.29, 0.14, 0.15) * fade, color, 9);
                }
            }
            "tail_wave" => splash(b, foot, t, color),
            _ => (),
        }
    }
    b.emission = 0;
}

pub(super) fn shot(kind: &str) -> Option<(&'static str, u32, u32)> {
    Some(match kind {
        "wick_cat" => ("oil_drop", 0xffef84, 0xc86a19),
        "wick_heron" => ("tile_beak", 0x7ce4cb, 0x304f5a),
        "wick_toad" => ("wick_pop", 0xffdc65, 0xff6932),
        "bisque_elephant" => ("clay_ball", 0xf9b787, 0xab5436),
        "spoon_finch" => ("tea_seed", 0xe6f674, 0x996432),
        "kiln_maw" => ("kiln_coal", 0xffdc65, 0xff4627),
        "bellows_badger" => ("coal_puff", 0xff9256, 0x662d32),
        "brass_crab" => ("clamp_spray", FOAM, BLUE),
        "balloon_ray" => ("bubble_arc", 0xc3ffff, 0x54b5e6),
        "whistler" => ("whistle", 0xfff9ab, 0x71ddd4),
        "ink_puff" => ("ink_splash", 0xc78fff, 0x482663),
        _ => return None,
    })
}

pub(super) fn projectile(
    b: &mut Batch,
    p: Vec2,
    angle: f32,
    age: f32,
    kind: &str,
    tone: u32,
    edge: u32,
) -> bool {
    let at = p.extend(0.4);
    let d = Vec3::new(angle.cos(), angle.sin(), 0.);
    let moon = Quat::from_rotation_z(angle);
    match kind {
        "wick_heron" => {
            for i in 0..3 {
                let z = Quat::from_rotation_z(age * 10.);
                let r = at + z * Vec3::Y * (i as f32 - 1.) * 0.072;
                b.tilted(
                    r,
                    Vec3::new(0.24, 0.06, 0.094),
                    z,
                    if i == 1 { tone } else { edge },
                    7,
                );
            }
        }
        "wick_cat" | "ink_puff" => {
            b.oval(at, Vec3::splat(0.156), edge, 12);
            b.taper(at, at - d * 0.39, 0.141, 0.006, edge);
            b.oval(
                at + Vec3::new(0.048, 0.05, 0.133),
                Vec3::splat(0.04),
                tone,
                7,
            );
        }
        "brass_crab" => {
            for sign in [-1., 1.] {
                let v = at + moon * Vec3::Y * sign * 0.086;
                b.taper(v, v - d * 0.63, 0.069, 0.002, tone);
                b.oval(v, Vec3::splat(0.071), tone, 8);
            }
        }
        "balloon_ray" | "whistler" => {
            for j in 0..3 {
                let r = if kind == "whistler" {
                    0.12 + j as f32 * 0.043
                } else {
                    0.19 - j as f32 * 0.036
                };
                let p = at - d * j as f32 * 0.24;
                motifs::ring(
                    b,
                    p,
                    r,
                    0.024,
                    if kind == "whistler" { 0.94 } else { 0. },
                    tone,
                );
                b.oval(
                    p + Vec3::new(-0.04, r * 0.6, 0.02),
                    Vec3::splat(0.035),
                    tone,
                    6,
                );
            }
        }
        "wick_toad" => {
            b.emission = 220;
            motifs::star(b, at, 0.23, tone);
            b.oval(at, Vec3::splat(0.105), edge, 9);
        }
        "spoon_finch" => b.tilted(at, Vec3::new(0.153, 0.1, 0.095), moon, edge, 8),
        "kiln_maw" | "bellows_badger" | "bisque_elephant" => {
            let r = if kind == "kiln_maw" { 0.215 } else { 0.161 };
            b.oval(at, Vec3::splat(r), edge, 8);
            for j in 0..5 {
                let v = Vec2::from_angle(j as f32 * 1.257 + age * 9.);
                b.oval(
                    at + (v * r * 0.72).extend(r * 0.61),
                    Vec3::splat(0.054),
                    tone,
                    6,
                );
            }
        }
        _ => return false,
    }
    b.emission = 0;
    true
}

pub(super) fn impact(
    b: &mut Batch,
    glow: &mut Glow,
    at: Vec2,
    t: f32,
    tone: u32,
    edge: u32,
    kind: &str,
) {
    if t > 0.6 {
        return;
    }
    let flash = 1. - (t / 0.26).min(1.);
    let p = at.extend(0.58);
    glow.lamp(at, Vec2::ZERO, rgb(tone) * 1.46 * flash, 1.55);
    b.emission = 98;
    motifs::ring(b, p, 0.1 + t * 1.76, 0.082 * (1. - t / 0.6), 0.1, tone);
    if matches!(kind, "brass_crab" | "balloon_ray" | "ink_puff" | "wick_cat") {
        splash(b, p, t, if kind == "ink_puff" { edge } else { tone });
    } else if matches!(kind, "wick_heron" | "bisque_elephant" | "spoon_finch") {
        dust(b, at, t, edge, 1.08);
        for j in 0..5 {
            let dx = (hash(45 + j) - 0.5) * 3.3;
            let off = Vec3::new(dx, 2.8 - 6.5 * t, 0.1) * t;
            b.tilted(
                p + off,
                Vec3::new(0.14, 0.043, 0.04) * (1. - t / 0.6),
                Quat::from_rotation_z(t * dx * 8.),
                tone,
                6,
            );
        }
    } else {
        motifs::rays(b, p, t, 1.12, tone);
        b.oval(p, Vec3::splat(0.44 * flash + 0.002), edge, 12);
    }
    b.emission = 0;
}
