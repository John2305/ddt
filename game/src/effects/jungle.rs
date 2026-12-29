//! The raised shell, living roots and seed pods stay attached to world points.
use super::motifs::*;
use super::*;

pub(super) fn draw(b: &mut Batch, glow: &mut Glow, g: &Game, play: Option<&Playback>, clock: f32) {
    if g.duel || !matches!(g.map().name.as_str(), "swarm" | "shell" | "grove") {
        return;
    }
    let a = g.actor();
    let cast = play.and_then(|p| p.attack.as_ref());
    for u in g.units[..g.seats]
        .iter()
        .filter(|u| u.alive() && u.cage > 0)
    {
        let p = xy(u.feet()).extend(0.48);
        let k = (play.and_then(|s| s.latest("cage", &u.id)).unwrap_or(1.) * 4.5).clamp(0., 1.);
        b.emission = 133;
        let pulse = 0.5 + 0.5 * (clock * 5.).sin();
        for side in [-1., 1.] {
            let mut last = p + Vec3::X * 0.61 * side;
            for j in 1..=15 {
                let a = j as f32 / 15. * k * std::f32::consts::FRAC_PI_2;
                let q = p + Vec3::new(0.61 * side * a.cos(), 0.94 * a.sin(), -0.08 * a.sin());
                b.rod(last, q, 0.024, 0xbbed47);
                last = q;
            }
        }
        if k > 0.8 {
            let lock = p + Vec3::Y * 0.725;
            ring(b, lock, 0.078, 0.032, 0., 0xffcd43);
            b.oval(
                lock - Vec3::Y * 0.107,
                Vec3::new(0.138, 0.104, 0.059),
                0xffbd17,
                8,
            );
            b.oval(
                lock + Vec3::new(0., -0.108, 0.061),
                Vec3::new(0.027, 0.054, 0.018),
                0x473023,
                5,
            );
        }
        glow.lamp(
            p.truncate() + Vec2::Y * 0.48,
            Vec2::ZERO,
            Vec3::new(0.28, 0.75, 0.04) * (0.55 + 0.3 * pulse),
            0.94,
        );
        b.emission = 0;
    }
    if let Some(s) = play
        && let Some(jump) = s
            .cues
            .iter()
            .find(|v| v.kind() == "jump" && s.time >= v.start && s.time < v.end)
    {
        mark(b, xy(jump.at), a.width as f32 * 0.55, clock, 0xff271b);
    }
    for u in g
        .units
        .iter()
        .skip(g.seats)
        .filter(|u| u.alive() && !u.frozen)
    {
        let feet = xy(u.feet());
        match u.kind.as_str() {
            "captain" => {
                // Mark the exposed spot on the rear of the shell.
                let rear = play
                    .and_then(|s| s.swivel(u))
                    .map_or(-u.facing.sign() as f32, |(was, k)| {
                        -was.sign() as f32 * (1. - 2. * k)
                    });
                let p = feet.extend(0.62) + Vec3::new(rear * u.width as f32 * 0.45, 0.59, 0.);
                let k = 0.5 + 0.5 * (clock * 6.).sin();
                if a.human() && rear.abs() > 0.67 {
                    b.emission = 146;
                    ring(b, p, 0.204 + k * 0.041, 0.033, 0., 0xff8a32);
                    ring(b, p, 0.168, 0.024, 0., 0xffef96);
                    let tip = p + Vec3::X * rear * (0.32 + 0.11 * k);
                    for j in [-1., 1.] {
                        b.rod(
                            tip,
                            tip + Vec3::new(0.12 * rear, j * 0.102, 0.),
                            0.026,
                            0xffffb5,
                        );
                    }
                    b.emission = 0;
                    glow.lamp(p.truncate(), Vec2::ZERO, Vec3::new(0.58, 0.25, 0.01), 0.54);
                }
            }
            "spark" => {
                let k = (clock * 3.3).fract();
                let p = feet.extend(0.18) + Vec3::Y * 0.49;
                b.emission = 190;
                star(b, p + Vec3::Y * k * 0.18, 0.12 * (1. - k), 0xffbb22);
                glow.lamp(
                    feet + Vec2::Y * 0.34,
                    Vec2::ZERO,
                    Vec3::new(0.83, 0.22, 0.04) * (1. - k),
                    0.74,
                );
                b.emission = 0;
            }
            "old_tree" => {
                let p = feet.extend(0.76) + Vec3::Y * 1.21;
                let prep = if a.id == u.id {
                    cast.filter(|v| v.skill == "charge_light")
                        .map(|v| 1. + (play.unwrap().time - v.hit) as f32 / 1.3)
                } else {
                    None
                };
                if u.charging || prep.is_some() {
                    let amt = prep.unwrap_or(1.).clamp(0., 1.);
                    gather(b, glow, p, amt, clock)
                }
                if u.tired > 1. || u.interrupted {
                    b.emission = 148;
                    for j in 0..4 {
                        let a = clock * 3.3 + j as f32 * TAU / 4.;
                        let s = p + Vec3::new(a.cos() * 0.67, 0.24 + a.sin() * 0.13, a.sin() * 0.2);
                        star(b, s, 0.104, 0xffe584);
                    }
                    b.emission = 0;
                }
            }
            _ => (),
        }
    }
    let Some(s) = play else { return };
    for c in s.recent() {
        let t = s.elapsed(c);
        let p = xy(c.at).extend(0.48);
        match c.kind() {
            "jump" => dust(b, p.truncate(), t, 0x914e36, 1.52),
            "interrupt" => rays(b, p + Vec3::Y * 1.16, t, 1.62, 0x84edff),
            "release" => rays(b, p + Vec3::Y * 0.22, t, 0.83, 0x9ce774),
            "spawn" | "cage" => rays(b, p + Vec3::Y * 0.21, t, 0.74, 0xd3fb72),
            "explosion" if timeline::tag(&c.event, "ammo") == "toss" => {
                rays(b, p, t, 0.86, 0xbfe344);
            }
            "damage"
                if g.units
                    .iter()
                    .any(|u| u.id == c.target() && u.kind == "captain") =>
            {
                let contact = xy(timeline::point(&c.event["impact"]));
                if let Some(u) = g.units.iter().find(|u| u.id == c.target()) {
                    let front = contact.y >= p.y + u.height as f32
                        || (contact.x - p.x) * c.facing.unwrap_or(u.facing).sign() as f32 >= 0.;
                    let p = contact.extend(0.77);
                    if front && t < 0.39 {
                        b.emission = 156;
                        ring(b, p, 0.18 + 0.9 * t, 0.084 * (1. - t / 0.39), 0., 0xc3f6ff);
                        b.emission = 0;
                    }
                    rays(
                        b,
                        p,
                        t,
                        if front { 0.59 } else { 1.3 },
                        if front { 0xb3ddec } else { 0xffab48 },
                    );
                }
            }
            _ => (),
        }
    }
    let Some(atk) = cast else { return };
    let t = (s.time - atk.hit) as f32;
    let p = xy(a.feet()).extend(0.4);
    let look = atk.facing.sign() as f32;
    b.emission = 159;
    match atk.skill.as_str() {
        "burst" | "toss" | "stone" => {
            if let Some(c) = s.cues.iter().find(|c| c.kind() == "explosion")
                && s.time < c.end
            {
                let col = if atk.skill == "burst" {
                    0xff5c28
                } else {
                    0xff3927
                };
                let r = c.event["radius"].as_f64().unwrap_or(0.8) as f32;
                let mut pos = xy(c.at);
                if let Some(surface) = g.ground.surface(pos.x as f64, g.ground.top(), 0.08) {
                    pos.y = surface as f32;
                }
                mark(b, pos, r, clock, col);
            }
            if (0. ..0.28).contains(&t) && atk.skill != "burst" {
                let origin = p + Vec3::Y * a.height as f32;
                rays(
                    b,
                    origin,
                    t,
                    0.49,
                    if atk.skill == "toss" {
                        0x86d03a
                    } else {
                        0xdea077
                    },
                );
            }
        }
        "bite" | "ram" => {
            let Some(c) = s.cues.iter().find(|c| c.kind() == "damage") else {
                b.emission = 0;
                return;
            };
            let at = xy(c.at).extend(0.53) + Vec3::Y * 0.22;
            let ram = atk.skill == "ram";
            if (-0.29..0.075).contains(&t) {
                let k = (1. + t / 0.29).clamp(0., 1.);
                if ram {
                    for j in 0..5 {
                        let tip =
                            p + Vec3::new(look * (0.37 + k * 0.36), 0.12 + 0.17 * j as f32, 0.14);
                        lash(
                            b,
                            tip - Vec3::X * look * (0.5 + k * 1.22),
                            tip,
                            0.022,
                            0xffb451,
                        )
                    }
                } else {
                    for side in [-1., 1.] {
                        let tip = at + Vec3::Y * side * (1. - k) * 0.34;
                        let end = tip + Vec3::Y * side * 0.21;
                        for j in -1..=1 {
                            let dx = Vec3::X * j as f32 * 0.13;
                            b.quad(
                                [
                                    tip + dx,
                                    tip + dx,
                                    end + dx + Vec3::X * 0.061,
                                    end + dx - Vec3::X * 0.061,
                                ],
                                Vec3::Z,
                                0xffedaa,
                            )
                        }
                    }
                }
            }
            rays(b, at, t, if ram { 1.3 } else { 0.68 }, 0xff764d);
        }
        "vine" | "summon" => {
            let vine = atk.skill == "vine";
            if (-0.6..0.24).contains(&t) {
                for (j, c) in s
                    .cues
                    .iter()
                    .filter(|v| v.kind() == if vine { "cage" } else { "spawn" })
                    .enumerate()
                {
                    let from = p + Vec3::new(
                        if vine { 0. } else { j as f32 * 0.44 - 0.44 },
                        if vine { 0.21 } else { 1.96 },
                        0.,
                    );
                    let to = xy(c.at).extend(0.29) + Vec3::Y * 0.15;
                    let k = ((t + 0.6) / 0.6).clamp(0., 1.);
                    let start = if vine {
                        (t / 0.24).clamp(0., 1.)
                    } else {
                        (k - 0.16).max(0.)
                    };
                    let curve = |v: f32| {
                        from.lerp(to, v)
                            + Vec3::Y
                                * if vine {
                                    (v * 34. + clock * 3.6).sin() * 0.075 + 0.08
                                } else {
                                    7. * v * (1. - v)
                                }
                    };
                    if t < 0. {
                        mark(
                            b,
                            xy(c.at),
                            0.62,
                            clock,
                            if vine { 0xff8d2b } else { 0xff542c },
                        );
                    }
                    if !vine && t >= 0. {
                        continue;
                    }
                    let mut a = curve(start);
                    let len = if vine { 54 } else { 11 };
                    for n in 1..=len {
                        let z = curve(start + (k - start) * n as f32 / len as f32);
                        b.rod(
                            a,
                            z,
                            if vine { 0.049 } else { 0.031 },
                            if vine { 0x58973a } else { 0xffdc64 },
                        );
                        if vine && n % 4 == 1 {
                            b.tilted(
                                z + Vec3::Y * 0.047,
                                Vec3::new(0.068, 0.138, 0.04),
                                Quat::from_rotation_z(0.68),
                                0xa6ce35,
                                7,
                            );
                        }
                        a = z;
                    }
                    if !vine {
                        b.oval(a, Vec3::splat(0.136), 0xff5a26, 9);
                        star(b, a + Vec3::Z * 0.132, 0.124, 0xffefa2);
                    }
                }
            }
        }
        "release" if a.kind == "old_tree" => {
            let from = p + Vec3::Y * 1.21;
            for c in s.cues.iter().filter(|v| v.kind() == "damage") {
                let at = xy(c.at).extend(0.32) + Vec3::Y * 0.22;
                if (-0.29..0.32).contains(&t) {
                    let k = (1. + t / 0.29).clamp(0., 1.);
                    let end = from.lerp(at, k);
                    let width = if t < 0. {
                        0.026
                    } else {
                        (1. - t / 0.32) * 0.19
                    };
                    lash(b, from, end, width, 0xffad29);
                    glow.lamp(end.truncate(), Vec2::ZERO, Vec3::new(1.7, 0.73, 0.13), 1.43);
                }
                rays(b, at, t, 1.44, 0xffc435)
            }
        }
        _ => (),
    }
    b.emission = 0;
}
fn gather(b: &mut Batch, glow: &mut Glow, p: Vec3, amt: f32, clock: f32) {
    if amt < 0.04 {
        return;
    }
    b.emission = 241;
    let pulse = 0.5 + 0.5 * (clock * 6.).sin();
    let r = amt * (0.32 + 0.03 * pulse);
    b.oval(p, Vec3::splat(r), 0xffd049, 14);
    star(b, p + Vec3::Z * r, r * 1.57, 0xfffed3);
    glow.lamp(
        p.truncate(),
        Vec2::ZERO,
        Vec3::new(1.39, 0.79, 0.17) * amt,
        2.15,
    );
    for j in 0..19 {
        let k = hash(j + 3);
        let a = k * TAU + clock * (0.4 + 0.3 * k);
        let d = (clock * 0.83 + k * 10.).fract();
        let v = Vec3::new(a.sin(), a.cos(), 0.);
        let z = p + v * (r + d * 1.1);
        b.rod(z, z + v * (0.18 * d), 0.028 * amt, 0xffec9d);
    }
    ring(b, p, 0.98 + 0.14 * pulse, 0.019 * amt, 0., 0xffcd5a);
    b.emission = 0;
}
