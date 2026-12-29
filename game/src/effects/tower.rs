//! Warnings, casts and reactions specific to the tower.
use super::*;
use motifs::{lash, rays, ring, star};

pub(super) fn weight(b: &mut Batch, p: Vec2, from: Vec2) {
    let at = p.extend(0.34);
    let n = (from.distance(p) / 0.16).ceil() as usize;
    for i in 0..n {
        let q = from.lerp(p, i as f32 / n as f32).extend(0.31);
        b.oval(
            q,
            Vec3::splat(0.083),
            if i % 2 == 0 { 0x96522d } else { 0xf4bd58 },
            7,
        );
    }
    b.oval(at, Vec3::splat(0.36), 0x864438, 16);
    b.oval(at + Vec3::Z * 0.059, Vec3::splat(0.343), 0xf0af45, 16);
    ring(b, at + Vec3::Z * 0.37, 0.21, 0.031, 0., 0xffef88);
    star(b, at + Vec3::Z * 0.41, 0.15, 0xfff3bd);
}
pub(super) fn burst(b: &mut Batch, glow: &mut Glow, e: &Cue, t: f32) {
    let p = xy(e.at);
    let kind = timeline::tag(&e.event, "ammo");
    let (col, strength) = match kind {
        "barrage" => (0xff3872, 0.51),
        "spit" => (0x29cbf3, 0.8),
        "gears" => (0xffbf31, 1.05),
        _ => (0xe5832d, 1.32),
    };
    let f = 1. - t / 0.43;
    if f <= 0. {
        return;
    }
    glow.lamp(p, Vec2::ZERO, rgb(col) * f * 1.43, strength + 0.4);
    let at = p.extend(0.27);
    if kind != "barrage" {
        rays(b, at, t, strength, col);
    }
    if kind == "pendulum" || kind == "gears" {
        dust(b, p, t, 0xba8354, strength);
    }
    b.emission = 139;
    ring(
        b,
        at + Vec3::Y * 0.066,
        (1. - f * f) * strength,
        0.071 * f,
        FRAC_PI_2,
        col,
    );
    for j in 0..if kind == "barrage" { 4 } else { 11 } {
        let slope = hash(j + 71) * 2.2 - 1.1;
        let q = at
            + Vec3::new(
                slope * (1. - f) * strength,
                (f - f * f) * (hash(14 + j) + 1.3) * strength,
                0.16,
            );
        if kind == "spit" {
            b.oval(q, Vec3::splat(f * (0.023 + hash(j + 35) * 0.11)), col, 7);
        } else {
            star(b, q, 0.091 * f, col);
        }
    }
    b.emission = 0;
}
pub(super) fn draw(b: &mut Batch, glow: &mut Glow, g: &Game, s: Option<&Playback>, clock: f32) {
    b.emission = 111;
    for u in g.units.iter().filter(|u| u.alive()) {
        let p = xy(u.feet()).extend(0.12);
        if u.status("slime") > 0 {
            for i in 0..5 {
                let k = (clock * 0.72 + hash(i)).fract();
                let q = p + Vec3::new((i as f32 - 2.) * 0.135, 0.47 - 0.42 * k, 0.26);
                b.oval(q, Vec3::new(0.05, 0.095, 0.03) * (1. - k * k), 0x39dcec, 7);
            }
        }
        if u.status("attack_pct") > 0 {
            for i in 0..4 {
                let k = (clock * 0.77 + i as f32 * 0.25).fract();
                let q = p + Vec3::new(
                    (k * 10.).sin() * (0.18 + u.width as f32 * 0.49),
                    u.height as f32 * k,
                    0.1,
                );
                star(b, q, 0.073 * (k * 3.14).sin(), 0xffc34a);
            }
        }
        if u.kind == "heart" {
            glow.lamp(
                p.truncate() + Vec2::Y * 0.79,
                Vec2::ZERO,
                Vec3::new(0.46, 0.031, 0.12) * (1.17 + 0.37 * (clock * 5.).sin()),
                1.64,
            );
        }
    }
    b.emission = 0;
    let Some(s) = s else { return };
    let actor = g.actor();
    let root = xy(actor.feet()).extend(0.17);
    if let Some(a) = &s.attack {
        let elapsed = (s.time - a.hit) as f32;
        let charge = ((s.time - a.begin) / (a.hit - a.begin).max(0.01)).clamp(0., 1.) as f32;
        let at = root + Vec3::Y * actor.height as f32 * 0.61;
        let tint = match a.skill.as_str() {
            "chant" | "gears" | "pendulum" | "slam" => 0xffc349,
            "heartbeat" | "barrage" => 0xff4576,
            _ => 0x6bedff,
        };
        if elapsed < 0. && charge > 0. {
            b.emission = 127;
            for j in 0..7 {
                let phi = charge * 2. + TAU * j as f32 / 7.;
                let pos = at
                    + Vec3::new(phi.cos(), phi.sin(), 0.13)
                        * (0.37 + actor.height as f32 * 0.59 + 0.45 * (1. - charge));
                star(b, pos, charge * 0.087, tint);
            }
            b.emission = 0;
        }
        if (0. ..0.72).contains(&elapsed) {
            let f = elapsed / 0.72;
            b.emission = 138;
            if a.skill == "chant" {
                for u in g.units.iter().filter(|u| !u.human() && u.alive()) {
                    let q = xy(u.feet()).extend(0.39) + Vec3::Y * (0.03 + f * u.height as f32);
                    ring(
                        b,
                        q,
                        0.24 + u.width as f32 * 0.56,
                        0.074 * (1. - f),
                        FRAC_PI_2,
                        tint,
                    );
                    let t = f.min(0.47) / 0.47;
                    star(
                        b,
                        at.lerp(q, t) + Vec3::Y * (3.4 * t * (1. - t)),
                        0.16 * (1. - f),
                        0xffe86d,
                    );
                }
            }
            if a.skill == "heartbeat" {
                ring(b, at, 0.46 + f * 2.6, 0.103 * (1. - f), 0., tint);
                ring(
                    b,
                    root + Vec3::Y * 0.02,
                    0.36 + f * 9.,
                    0.128 * (1. - f),
                    FRAC_PI_2,
                    tint,
                );
            }
            if a.skill == "split" {
                rays(b, at, elapsed, 1.47, tint);
            }
            b.emission = 0;
        }
    }
    for e in s.recent() {
        let t = s.elapsed(e);
        if t > 0.71 {
            continue;
        }
        let f = t / 0.71;
        let at = xy(e.at).extend(0.43);
        b.emission = 145;
        match e.kind() {
            "damage"
                if actor.human()
                    && g.units
                        .iter()
                        .any(|u| u.kind == "heart" && u.id == e.event["source"]) =>
            {
                let heart = g.units.iter().find(|u| u.kind == "heart").unwrap();
                let origin = xy(heart.feet()).extend(0.43) + Vec3::Y * 0.74;
                let q = at + Vec3::Y * 0.21;
                if f < 0.31 {
                    lash(b, origin, q, 0.065 * (1. - f / 0.31), 0xff307b);
                }
                rays(b, q, t, 0.83, 0xff3983);
            }
            "damage" if !actor.human() && s.motion.paths.is_empty() => {
                let col = if actor.kind == "heart" {
                    0xf33e71
                } else if actor.kind == "warden" {
                    0xffbb38
                } else {
                    0x39dfeb
                };
                rays(b, at + Vec3::Y * 0.3, t, 0.95, col);
                if actor.kind != "heart" {
                    dust(b, at.truncate(), t, 0xab7972, 1.15);
                }
            }
            "status" if e.event["status"] == "attack_pct" && e.event["value"] == 0 => {
                for j in 0..9 {
                    let q = at
                        + Vec3::new(
                            (hash(j) - 0.5) * (1. + f),
                            0.1 + (1. - f) * (0.4 + hash(j + 3)),
                            0.12,
                        );
                    star(b, q, 0.092 * (1. - f), 0xbfd9ff);
                }
            }
            "chime" => {
                for delay in [0., 0.25] {
                    if f >= delay {
                        let k = (f - delay) / (1. - delay);
                        ring(
                            b,
                            at + Vec3::Y * 1.34,
                            0.81 + k * 2.29,
                            0.088 * (1. - k),
                            0.,
                            0xffb933,
                        );
                    }
                }
                rays(b, at + Vec3::Y * 1.42, t, 1.47, 0xffd55c);
            }
            "clock_tick" if e.event["ring"] != true => {
                star(b, at + Vec3::Y * 1.88, 0.18 * (1. - f), 0xffef8c);
            }
            _ => (),
        }
        b.emission = 0;
    }
    if s.ascent().is_some_and(|t| t > 0.) {
        // Pass the moulding, keystones and masonry under the next landing.
        let p = Vec3::new(12., g.map().ground as f32 + 10.65, 0.);
        b.block(p, Vec3::new(42., 2.9, 2.3), 0x3a344d);
        for y in [-1.41, -1.13, 1.26, 1.47] {
            b.block(p + Vec3::Y * y, Vec3::new(42., 0.12, 2.62), 0xb38855);
        }
        for i in -9..=9 {
            let x = i as f32 * 2.1;
            let q = p + Vec3::new(x, 0., 1.16);
            b.block(q, Vec3::new(1.99, 2.13, 0.22), 0x4f4967);
            ring(b, q + Vec3::Z * 0.13, 0.63, 0.035, 0., 0xddaa57);
            star(b, q + Vec3::Z * 0.14, 0.4, 0xffcf6f);
        }
    }
}
