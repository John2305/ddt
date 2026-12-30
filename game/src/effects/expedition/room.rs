//! Visible consequences of room rules. Only visible units get attachments.
use super::*;

pub(super) fn unit(b: &mut Batch, u: &Unit, play: Option<&Playback>, clock: f32) {
    let p = xy(u.feet()).extend(0.);
    let width = u.width as f32;
    let height = u.height as f32;
    if u.status("vine") > 0 {
        let t = play
            .and_then(|s| s.latest("vine_bind", &u.id))
            .unwrap_or(1.);
        let growth = (t * 3.6).clamp(0., 1.);
        let stem = |f: f32| {
            let a = (f * 2.15 + 0.26) * TAU;
            p + Vec3::new(
                0.49 * width * a.cos(),
                0.071 + f * height * 0.36,
                0.374 * a.sin(),
            )
        };
        for n in 0..27 {
            let f = n as f32 / 27.;
            if f >= growth {
                break;
            }
            let q = stem(f);
            b.rod(q, stem(((n + 1) as f32 / 27.).min(growth)), 0.041, 0x52984e);
            if n % 4 == 1 {
                leaf(b, q, 0.69 * (n as f32 + clock * 3.).sin(), 1.);
            }
        }
    }
    if u.status("frost_crack") > 0 {
        b.emission = 114;
        let joint = p + Vec3::new(-0.09 * width, 0.32 * height, 0.46);
        for (x, y) in [(-0.34, -0.22), (0.34, -0.13), (0.17, 0.28), (-0.11, 0.15)] {
            let offset = Vec3::new(width * x, height * y, 0.);
            let bend = joint + offset * 0.57 + Vec3::new(-offset.y, offset.x, 0.) * 0.19;
            b.rod(joint, bend, 0.023, 0x92ecff);
            b.taper(bend, joint + offset, 0.023, 0.004, 0xd4fffc);
        }
        b.emission = 0;
    }
    let plates = u.status("plates").clamp(0, 24);
    if plates > 0 {
        b.gloss = 131;
        let count = if u.status("apprentice") > 0 {
            2
        } else {
            12.max(plates)
        };
        for n in 0..plates {
            let f = (n as f32 + 0.5) / count as f32;
            let a = TAU * f + clock * 0.57;
            let q = p + Vec3::new(
                (0.17 + width * 0.49) * a.cos(),
                0.33 * height + (a * 3.).sin() * 0.046,
                (width * 0.34 + 0.185) * a.sin(),
            );
            let r = Quat::from_rotation_y(FRAC_PI_2 - a);
            b.tilted(q, Vec3::new(0.136, 0.195, 0.059), r, 0x3f5268, 6);
            b.tilted(
                q + r * Vec3::Z * 0.035,
                Vec3::new(0.111, 0.169, 0.05),
                r,
                0x94bfcb,
                6,
            );
            b.oval(q + r * Vec3::Z * 0.075, Vec3::splat(0.036), 0xffcf72, 6);
        }
        b.gloss = 0;
    }
    if u.status("fuse") > 0 {
        let tip = p + Vec3::new(width * 0.41, height + 0.092, 0.16);
        b.rod(tip - Vec3::new(0.138, 0.23, 0.), tip, 0.031, 0x875336);
        star(b, tip, 0.09 + 0.03 * (clock * 27.).sin(), 0xffb93b);
    }
}

fn leaf(b: &mut Batch, p: Vec3, angle: f32, scale: f32) {
    let r = Quat::from_rotation_z(angle);
    let d = r * Vec3::Y * scale;
    b.tilted(
        p + 0.11 * d,
        Vec3::new(0.061, 0.134, 0.037) * scale,
        r,
        0x90ca4d,
        7,
    );
    b.taper(
        p + Vec3::Z * 0.041,
        p + 0.18 * d + Vec3::Z * 0.041,
        0.012,
        0.002,
        0xd7ef74,
    );
}

fn shell(b: &mut Batch, p: Vec2, clock: f32) {
    let q = p.extend(0.33) + Vec3::Y * 0.122;
    b.oval(q, Vec3::splat(0.141), 0x424860, 10);
    b.oval(q, Vec3::new(0.15, 0.064, 0.15), 0xe69a4a, 10);
    let tip = q + Vec3::new(0.101, 0.244, 0.);
    b.rod(q + Vec3::Y * 0.103, tip, 0.019, 0xa77941);
    b.emission = 174;
    star(b, tip, 0.101 + 0.023 * (clock * 19.).sin(), 0xff932e);
    b.emission = 0;
}

pub(super) fn draw(
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    view: &Value,
    play: Option<&Playback>,
    clock: f32,
) {
    let dropped = &view["boss_rule"]["shell"];
    let fired = play.is_some_and(|s| {
        s.cues[..s.next]
            .iter()
            .any(|c| c.kind() == "fragment" && c.event["ammo"] == "fuse")
    });
    if dropped.is_array() && !fired {
        shell(b, at(dropped), clock);
    }
    let Some(s) = play else { return };
    let locate = |id: &str| {
        g.units
            .iter()
            .enumerate()
            .find(|(i, u)| u.id == id && crate::expedition::visible(g, *i))
            .map(|(_, u)| xy(u.feet()) + Vec2::Y * (u.height as f32 * 0.49))
    };
    for c in s.recent() {
        let t = s.elapsed(c);
        let p = xy(c.at);
        match c.kind() {
            "shell_drop" if !dropped.is_array() && !fired => shell(b, p, clock),
            "fragment"
                if t < 0.32
                    && !matches!(timeline::tag(&c.event, "ammo"), "queen_fan" | "heart_toss") =>
            {
                // The simulation resolves both fragments on the impact tick.
                // Trace the recorded path as an afterglow at that same tick.
                let Some(path) = c.event["points"].as_array().filter(|a| a.len() > 1) else {
                    continue;
                };
                let tint = if c.event["ammo"] == "fuse" {
                    0xff814c
                } else {
                    0x50eaff
                };
                let f = 1. - t / 0.32;
                let last = path.len() - 1;
                let step = last.div_ceil(18);
                b.emission = 134;
                for n in (0..last).step_by(step) {
                    let from = at(&path[n]);
                    let to = at(&path[(n + step).min(last)]);
                    lash(b, from.extend(0.48), to.extend(0.48), 0.049 * f, tint);
                }
                b.emission = 0;
                star(b, at(&path[last]).extend(0.47), 0.16 * f, tint);
            }
            "vine_bridge" if t < 0.95 => {
                let to = at(&c.event["to"]);
                let length = (to.x - p.x).abs();
                let count = (length * 6.).ceil().clamp(3., 72.) as usize;
                let growth = (t / 0.44).min(1.);
                let edge = |f: f32| {
                    Vec3::new(
                        p.x + f * (to.x - p.x),
                        to.y - 0.08 + 0.076 * (length * f * 6.24).cos(),
                        1.053,
                    )
                };
                for j in 0..count {
                    let f = j as f32 / count as f32;
                    if f >= growth {
                        break;
                    }
                    let fade = (1. - (t - 0.69).max(0.) / 0.26).max(0.01);
                    b.rod(
                        edge(f),
                        edge(((j + 1) as f32 / count as f32).min(growth)),
                        0.057 * fade,
                        0x53924a,
                    );
                    if j % 2 == 0 {
                        leaf(b, edge(f), 0.63 * (j as f32).cos(), fade);
                    }
                }
            }
            "bell" if t < 0.64 => {
                let tint = if value(&c.event["stamina"], 0.) > 0. {
                    0x9affb1
                } else {
                    0xffbc67
                };
                let q = p + Vec2::Y * (1.09 + 0.83 * t);
                for delay in [0., 0.17] {
                    let f = (t - delay) / 0.46;
                    if (0. ..1.).contains(&f) {
                        ring(
                            b,
                            q.extend(0.),
                            0.16 + f * 0.6,
                            0.047 * (1. - f),
                            1.24,
                            tint,
                        );
                    }
                }
            }
            "rebirth" if t < 0.89 => {
                let f = t / 0.89;
                for j in 0..12 {
                    let a = j as f32 * 2.4 + 4. * f;
                    let q = p.extend(0.)
                        + Vec3::new(0.56 * a.sin(), f * (1.13 + hash(j)), 0.47 * a.cos());
                    leaf(b, q, a.sin(), 1. - f);
                }
                glow.lamp(
                    p,
                    Vec2::Y * 0.47,
                    Vec3::new(0.41, 1.38, 0.69) * (1. - f),
                    2.19,
                );
            }
            "guard" if t < 0.34 => {
                if let (Some(from), Some(to)) = (
                    locate(c.target()),
                    locate(timeline::tag(&c.event, "source")),
                ) {
                    let k = t / 0.34;
                    lash(
                        b,
                        from.lerp(to, k).extend(0.46),
                        to.extend(0.46),
                        0.081 * (1. - k),
                        0x64c8ff,
                    );
                    star(b, to.extend(0.49), 0.185 * (1. - k), 0xfbd471);
                }
            }
            "boss_break" | "mark_burst" | "frost_shatter" if t < 0.42 => {
                let Some(mid) = locate(c.target()) else {
                    continue;
                };
                let (color, r) = match c.kind() {
                    "boss_break" => (0xffa951, 1.63),
                    "mark_burst" => (0xed6be2, 0.87),
                    _ => (0x67e4ff, 1.14),
                };
                rays(b, mid.extend(0.52), t, r, color);
                glow.lamp(mid, Vec2::ZERO, rgb(color) * (1. - t / 0.42), r);
            }
            _ => (),
        }
    }
}
