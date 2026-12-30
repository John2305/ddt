//! The track and lit stair are physical landmarks. No target markers here:
//! the warning layer stays independent of both darkness and hit effects.
use super::*;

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
    let Some(e) = g.data.expedition.as_deref() else {
        return;
    };
    if g.dark() {
        // Amber sparks run towards the tip, preserving the firing direction.
        for l in &e.lights {
            if l.points.len() == 1 {
                let p = xy(l.points[0]).extend(0.69);
                b.emission = 165;
                star(b, p, 0.097 + 0.022 * (clock * 4. + p.x).sin(), 0x8ff3ff);
                b.emission = 0;
                continue;
            }
            let intensity = if g.map().name == "lockhouse" {
                1.
            } else {
                (0.4 + 0.2 * l.rounds as f32).min(1.)
            };
            for (j, pair) in l.points.windows(2).enumerate() {
                let phase = (clock * 1.1 - j as f32 * 0.12).rem_euclid(1.);
                let p = xy(pair[0]).extend(-0.62);
                let q = xy(pair[1]).extend(-0.62);
                b.emission = (intensity * (89. + 75. * phase)) as u8;
                b.taper(p, q, 0.014 * intensity, 0.014 * intensity, 0xffc05b);
                if phase > 0.86 {
                    star(b, p, 0.054 * intensity, 0xffeca6);
                }
            }
            b.emission = 0;
        }
    }
    if g.map().name == "lockhouse" {
        prison(props, cast, b, glow, g, view, play, clock);
    }
    if !e.carrier.is_empty() {
        escape(props, cast, b, glow, g, view, play, clock);
    }
}

fn prison(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    view: &Value,
    play: Option<&Playback>,
    clock: f32,
) {
    let rail = &view["cage"]["track"];
    if let (Some(start), Some(end)) = (points(rail).next(), points(rail).last()) {
        let left = at(start).x;
        let right = at(end).x;
        let y = at(start).y + 3.;
        for j in 0..=((right - left) / 2.).ceil().max(0.) as usize {
            let tr = Transform::from_xyz(left + j as f32 * 2., y, -0.12);
            cast.draw(
                props,
                &format!("track/{j}"),
                "vault_rail",
                tr,
                &default(),
                false,
            );
        }
        for anchor in points(rail) {
            let p = Vec3::new(at(anchor).x, y, -0.12);
            b.block(p + Vec3::Y * 1.09, Vec3::new(0.11, 2.25, 0.14), 0x555068);
            b.oval(p + Vec3::Z * 0.19, Vec3::splat(0.11), 0xe2a354, 10);
        }
        if let Some((i, cage)) = g
            .units
            .iter()
            .enumerate()
            .find(|(_, u)| u.kind == "eclipse" && u.alive() && u.status("phase") == 2)
            && crate::expedition::visible(g, i)
        {
            let hook = xy(cage.feet()) + Vec2::Y * 2.;
            chain(b, Vec2::new(hook.x, y), hook, 0.1);
        }
    }
    for (i, u) in g.units.iter().enumerate().take(g.seats) {
        if u.alive() && u.status("bound") > 0 {
            let tr = Transform::from_translation(xy(u.feet()).extend(-0.06))
                .with_scale(Vec3::new(0.56, 0.50, 1.04));
            let mut cage = sample(props, "eclipse", "bound", clock * 60.);
            if let Some(model) = props.kit.library.models.get("eclipse") {
                for (part, piece) in model.parts.iter().enumerate() {
                    if matches!(piece.name.as_str(), "prize" | "eye_l" | "eye_r") {
                        cage.stretch(part + 1, Vec3::ZERO);
                    }
                }
            }
            cast.draw(props, &format!("bound/{i}"), "eclipse", tr, &cage, true);
        }
    }
    let Some(s) = play else { return };
    for c in &s.cues {
        let t = (s.time - c.end) as f32;
        let p = xy(c.at);
        match c.kind() {
            "cage_drop" if (-0.48..0.).contains(&t) => {
                let f = (t + 0.48) / 0.48;
                let height = 5.4 * (1. - f * f);
                let tr = Transform::from_translation((p + Vec2::Y * height).extend(-0.07))
                    .with_scale(Vec3::new(0.56, 0.5, 1.04));
                let mut cage = sample(props, "eclipse", "cage_drop", f * 32.);
                if let Some(model) = props.kit.library.models.get("eclipse") {
                    for (part, piece) in model.parts.iter().enumerate() {
                        if matches!(piece.name.as_str(), "prize" | "eye_l" | "eye_r") {
                            cage.stretch(part + 1, Vec3::ZERO);
                        }
                    }
                }
                let where_ = tr.translation.truncate();
                glow.reveal(where_, 0.92, f);
                cast.draw(props, "falling_gate", "eclipse", tr, &cage, true);
            }
            "cage_swing" if (-0.4..0.4).contains(&t) => {
                // The iron weight crosses the announced point at the impact
                // tick, while the actual boss remains on its overhead track.
                let a = t * 3.6;
                let pivot = p + Vec2::Y * 5.9;
                let weight = pivot + Vec2::new(a.sin(), -a.cos()) * 5.64;
                chain(b, pivot, weight, 0.23);
                let q = weight.extend(0.26);
                b.oval(q, Vec3::splat(0.28), 0x4c5163, 12);
                b.emission = 68;
                ring(b, q + Vec3::Z * 0.19, 0.21, 0.05, 0., 0xffb752);
                b.emission = 0;
                glow.reveal(weight, 1.1, 0.79);
            }
            "cage_lock" if c.event["lit"] != false && (0. ..0.38).contains(&t) => {
                rays(b, p.extend(0.48) + Vec3::Y, t, 1.41, 0x84fff4);
            }
            "cage_shift" if (-0.23..0.48).contains(&t) => {
                let pos = if t < 0. { xy(c.from()) } else { p };
                let k = (1. - (t / 0.48).abs()).max(0.);
                b.emission = 118;
                b.tag = -5;
                star(b, pos.extend(0.32) + Vec3::Y * 1.04, 0.19 * k, 0xffce68);
                b.tag = 0;
                b.emission = 0;
            }
            "cage_drop" | "cage_swing" | "cage_free" if (0. ..0.41).contains(&t) => {
                dust(b, p, t, 0xa19586, 1.5);
                rays(b, p.extend(0.47), t, 0.87, 0xffb957);
            }
            "down"
                if g.units
                    .iter()
                    .any(|u| u.id == c.target() && u.kind == "eclipse") =>
            {
                let tick = t * 60. - 24.;
                if tick < 0. {
                    continue;
                }
                let place = p + Vec2::Y * 0.25;
                let (take, phase, height) = if tick < 44. {
                    ("drop", tick, 0.)
                } else if tick < 86. {
                    ("lift", tick - 44., 0.)
                } else {
                    ("idle", tick - 86., 0.45)
                };
                let tr = Transform::from_translation((place + Vec2::Y * height).extend(0.49));
                cast.draw(
                    props,
                    "amulet",
                    "amulet",
                    tr,
                    &sample(props, "amulet", take, phase),
                    false,
                );
                glow.reveal(place, 2.48, 1.);
                glow.lamp(place, Vec2::ZERO, Vec3::new(1.4, 0.87, 0.23), 2.32);
                rays(b, place.extend(0.48), (tick - 24.) / 60., 1.35, 0xffd065);
            }
            _ => (),
        }
    }
}

fn chain(b: &mut Batch, a: Vec2, z: Vec2, depth: f32) {
    let d = z - a;
    let n = (d.length() / 0.164).round().clamp(1., 44.) as u32;
    let step = d / n as f32;
    let perp = Vec2::new(-step.y, step.x).normalize_or_zero();
    for i in 0..n {
        let p = (a + step * (i as f32 + 0.5)).extend(depth);
        let long = step.extend(0.) * 0.64;
        let short = perp.extend(0.) * if i % 2 == 0 { 0.049 } else { 0.018 };
        for sign in [-1., 1.] {
            let q = p + short * sign;
            let tint = if sign < 0. { 0x73657d } else { 0xc9ab8d };
            b.taper(q - long, q + long, 0.018, 0.018, tint);
            b.taper(
                q + long * sign,
                p - short * sign + long * sign,
                0.017,
                0.017,
                tint,
            );
        }
    }
}

fn escape(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    view: &Value,
    play: Option<&Playback>,
    clock: f32,
) {
    let holder = g.units[..g.seats]
        .iter()
        .find(|u| u.alive() && u.id == timeline::tag(view, "carrier"))
        .or_else(|| {
            g.units[..g.seats]
                .iter()
                .find(|u| u.status("amulet") > 0 && u.alive())
        });
    let x = value(&view["exit"], 21.);
    let y = g
        .ground
        .surface(x as f64, g.ground.top(), 0.12)
        .unwrap_or(g.map().ground) as f32;
    let exit = Vec2::new(x, y);
    let k = holder.map_or(0., |u| ((u.x as f32 - x + 5.4) / 4.4).clamp(0., 1.));
    let door = Transform::from_translation(exit.extend(-0.62));
    cast.draw(
        props,
        "escape_stair",
        "exit_stair",
        door,
        &sample(props, "exit_stair", "open", k * 50.),
        true,
    );
    glow.reveal(exit + Vec2::Y, 1.03 + k * 1.8, 0.62 + k * 0.38);
    glow.lamp(
        exit + Vec2::Y,
        Vec2::ZERO,
        Vec3::new(0.86, 0.94, 0.39),
        2.4 + k,
    );
    let Some(u) = holder else { return };
    let p = xy(u.feet());
    // Keep the pendant clear of the carrier's nameplate and nearby allies.
    let clear = |side: f32| {
        let q = p + Vec2::X * (side * 1.28);
        g.units[..g.seats]
            .iter()
            .all(|a| !a.alive() || a.id == u.id || xy(a.feet()).distance_squared(q) > 1.)
    };
    let offset = if clear(1.) {
        Vec2::new(1.28, 0.79)
    } else if clear(-1.) {
        Vec2::new(-1.28, 0.79)
    } else {
        Vec2::new(0., 1.95)
    };
    let mut amulet =
        p + offset + Vec2::new(0.10 * (clock * 2.24).sin(), 0.082 * (clock * 4.48).cos());
    if let Some(s) = play
        && let Some(age) = s.latest("amulet", "").filter(|t| *t < 0.54)
        && let Some(origin) = s.recent().find(|c| {
            c.kind() == "down"
                && g.units[..g.seats]
                    .iter()
                    .any(|player| c.target() == player.id)
        })
    {
        let f = age / 0.54;
        amulet = (xy(origin.at) + Vec2::Y * 0.46).lerp(amulet, f) + Vec2::Y * (4. * f * (1. - f));
    }
    let tr = Transform::from_translation(amulet.extend(0.33)).with_scale(Vec3::splat(0.89));
    cast.draw(
        props,
        "amulet",
        "amulet",
        tr,
        &sample(props, "amulet", "idle", clock * 60.),
        false,
    );
    glow.lamp(amulet, Vec2::ZERO, Vec3::new(1.63, 0.88, 0.11), 1.58);
    b.emission = 145;
    for j in 0..6 {
        let phase = clock * 2.1 + j as f32 * TAU / 6.;
        let v = Vec3::new(0.39 * phase.sin(), 0.29 * phase.cos(), 0.12 * phase.cos());
        star(
            b,
            amulet.extend(0.35) + v,
            0.026 + 0.014 * (phase * 2.).sin(),
            0xffdf7d,
        );
    }
    b.emission = 0;
}
