//! Wind, fire, allied objectives and the two guardians.
use super::{motifs::*, *};
use ddt_core::Unit;

pub(super) fn draw(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    play: Option<&Playback>,
    clock: f32,
) {
    if !matches!(
        g.map().name.as_str(),
        "escort" | "nursery" | "brothers" | "drake"
    ) {
        return;
    }
    for u in &g.units[g.seats..] {
        if !u.alive() {
            continue;
        }
        let at = xy(u.feet());
        let p = at.extend(0.32);
        match u.kind.as_str() {
            "cart" | "sprout" => {
                let cart = u.kind == "cart";
                mark(b, at, if cart { 0.78 } else { 0.5 }, clock, 0x75ffbe);
                if cart {
                    glow.lamp(
                        at + Vec2::new(0., 0.82),
                        Vec2::ZERO,
                        Vec3::new(0.9, 0.24, 0.06) * (0.75 + 0.21 * (clock * 13.).sin()),
                        0.86,
                    );
                    if play.is_some_and(|s| s.moving(&u.id).is_some()) {
                        for i in 0..9 {
                            let t = (clock * 2.86 + i as f32 / 9.).fract();
                            let pos = p + Vec3::new(
                                -0.3 - t * 0.81,
                                0.044 + t * (0.06 + 0.33 * hash(i)),
                                0.,
                            );
                            b.oval(pos, Vec3::splat(0.067 * (1. - t)), 0xeeb66b, 7)
                        }
                    }
                }
            }
            "spring" => {
                if !g
                    .units
                    .iter()
                    .any(|w| w.kind == "ice_wall" && w.x == u.x && w.alive())
                {
                    for j in 0..5 {
                        let t = (clock * 0.78 + j as f32 / 5.).fract();
                        let dx = (hash(j * 29 + 6) - 0.5) * 0.59;
                        b.emission = 125;
                        b.oval(
                            p + Vec3::new(dx, 0.16 + 0.35 * (t * TAU * 0.5).sin(), -0.25),
                            Vec3::splat(0.032 * (1. - t * 0.5)),
                            0x92ffff,
                            5,
                        );
                        b.emission = 0;
                    }
                }
            }
            "drake" => {
                let ready = u.status("inhaling") > 0;
                if ready {
                    glow.lamp(
                        at + Vec2::new(-0.62, 0.82),
                        Vec2::ZERO,
                        Vec3::new(1.91, 0.38, 0.05) * (0.88 + 0.29 * (clock * 10.).sin()),
                        1.74,
                    );
                    for &point in &u.shadows {
                        let end = xy(point) + Vec2::Y * 0.23;
                        let mouth = at + Vec2::new(-u.width as f32 * 0.5, 1.35);
                        let n = (mouth.distance(end) * 2.6).max(3.) as u32;
                        for j in 0..n {
                            let t = (j as f32 + (clock * 2.).fract()) / n as f32;
                            b.emission = 136;
                            b.rod(
                                mouth.lerp(end, t).extend(0.12),
                                mouth.lerp(end, (t + 0.28 / n as f32).min(1.)).extend(0.12),
                                0.017,
                                0xff7737,
                            );
                            b.emission = 0;
                        }
                    }
                }
                if u.tired > 1. || u.status("panting") > 0 {
                    for i in 0..3 {
                        let k = clock * 4. + i as f32 * TAU / 3.;
                        star(
                            b,
                            p + Vec3::new(-1.28 + k.cos() * 0.45, 1.41 + k.sin() * 0.16, 0.64),
                            0.092,
                            0xffe948,
                        );
                    }
                } else if !ready && g.actor().human() {
                    let t = (clock * 0.93).fract();
                    star(
                        b,
                        p + Vec3::new(-0.6 + 0.3 * t, u.height as f32 + 0.04, 0.37),
                        0.13 * (t * TAU * 0.5).sin(),
                        0x96fbff,
                    );
                }
            }
            "totem_heavy" | "totem_lock" => {
                let locked = u.kind == "totem_lock";
                let tone = if locked { 0xe099ff } else { 0xff9864 };
                let t = (clock * 0.95).fract();
                mark(b, at, 0.38, clock, tone);
                let v = if locked { t } else { 1. - t };
                ring(
                    b,
                    p + Vec3::Y * (0.12 + v * 0.92),
                    0.28,
                    (t * TAU * 0.5).sin() * 0.053,
                    FRAC_PI_2,
                    tone,
                );
            }
            _ => (),
        }
    }
    let Some(s) = play else { return };
    for e in s.recent() {
        let t = s.elapsed(e);
        let at = xy(e.at);
        let p = at.extend(0.44);
        let u = g.units.iter().find(|u| u.id == e.target());
        match e.kind() {
            "heal"
                if u.is_some_and(|v| v.role == "ally")
                    && e.event["value"].as_i64().unwrap_or(0) > 0
                    && t < 0.86 =>
            {
                let high = u.unwrap().height as f32;
                for i in 0..14 {
                    let v = (t * 1.67 - hash(i + 8) * 0.45).clamp(0., 1.);
                    let a = TAU * (v + i as f32 / 14.);
                    star(
                        b,
                        p + Vec3::new(a.cos() * 0.53, v * (high + 0.49), a.sin() * 0.41),
                        0.082 * (v * TAU * 0.5).sin(),
                        if i % 2 == 0 { 0x8aff86 } else { 0xffffb7 },
                    );
                }
            }
            "damage" if u.is_some_and(|v| v.kind == "gate") => {
                rays(b, p + Vec3::Y * 1.1, t, 1.52, 0xffc23e);
                if t < 0.54 {
                    for i in 0..11 {
                        let dx = (hash(i * 19 + 5) - 0.62) * 2.7 * t;
                        let y = 0.64 + 1.71 * hash(i + 5) + t * 1.43 - 9.0 * t * t;
                        b.tilted(
                            p + Vec3::new(dx, y.max(0.07), 0.),
                            Vec3::new(0.074, 0.107, 0.066) * (1. - t / 0.55),
                            Quat::from_rotation_z(t * 20.),
                            0xc4936c,
                            6,
                        );
                    }
                }
            }
            "down" if u.is_some_and(|v| v.kind == "cart") => {
                let age = t - 13. / 60.;
                if (0. ..0.75).contains(&age) {
                    let pose = sample(props, "blast_fire", "burst", age * 60.);
                    cast.draw(
                        props,
                        "wagon_fire",
                        "blast_fire",
                        Transform::from_translation(p + Vec3::Y * 0.36)
                            .with_scale(Vec3::splat(1.46)),
                        &pose,
                        false,
                    );
                    glow.lamp(
                        at + Vec2::Y * 0.46,
                        Vec2::ZERO,
                        rgb(0xff6523) * (1. - age / 0.75) * 2.61,
                        1.9,
                    );
                }
            }
            "down" if u.is_some_and(|v| v.kind == "ice_wall") => {
                rays(b, p + Vec3::Y * 0.82, t, 1.14, 0x79f2ff)
            }
            "fire" if !g.actor().human() => rays(b, p, t, 0.56, 0xffc66c),
            "breath" => fire(props, b, glow, s, e, t),
            _ => (),
        }
    }
    let Some(a) = &s.attack else { return };
    let t = (s.time - a.hit) as f32;
    let actor = g.actor();
    let from = xy(actor.feet());
    let source = from.extend(0.41) + Vec3::Y * actor.height as f32 * 0.67;
    match a.skill.as_str() {
        "revive" | "totem_heavy" | "totem_lock" => {
            let revive = a.skill == "revive";
            if let Some(e) = s
                .cues
                .iter()
                .find(|c| matches!(c.kind(), "revive" | "spawn" | "heal"))
            {
                let pos = xy(e.at);
                let col = if revive {
                    0x76faae
                } else if a.skill == "totem_lock" {
                    0xcc83fc
                } else {
                    0xffb162
                };
                let end = pos.extend(0.47) + Vec3::Y * 0.61;
                if (-0.55..0.46).contains(&t) {
                    let heave = (t + 0.55) / 1.01;
                    let seg = |v: f32| source.lerp(end, v) + Vec3::Y * (v * (1. - v) * 4. * 1.04);
                    b.emission = 152;
                    for j in 0..25 {
                        let v = j as f32 / 25.;
                        let k = ((t + 0.55) / 0.55).clamp(0., 1.);
                        if v < k {
                            lash(b, seg(v), seg((v + 0.04).min(k)), (1. - heave) * 0.072, col);
                        }
                    }
                    b.emission = 0;
                    mark(b, pos, 0.69, clock, col);
                    rays(b, end, t, 1.22, col);
                }
                if (0. ..0.82).contains(&t) {
                    let r = t / 0.82;
                    ring(
                        b,
                        pos.extend(0.) + Vec3::Y * (0.08 + r * 1.55),
                        0.68 - r * 0.33,
                        (1. - r) * 0.072,
                        FRAC_PI_2,
                        col,
                    );
                    glow.lamp(
                        pos + Vec2::Y * 0.8,
                        Vec2::ZERO,
                        rgb(col) * (1. - r) * 1.33,
                        1.84,
                    );
                }
            }
        }
        "gnaw" | "cling" => {
            if let Some(hit) = s.cues.iter().find(|c| c.kind() == "damage") {
                let p = xy(hit.at);
                if (-0.4..0.).contains(&t) {
                    mark(b, p, 0.5, clock, 0xff7432)
                }
                let contact = (p + Vec2::Y * 0.29).extend(0.42);
                rays(b, contact, t, 0.62, 0xff6c2f);
                if a.skill == "gnaw" && (0. ..0.57).contains(&t) {
                    for i in 0..8 {
                        let age = t / 0.57;
                        let dx = (hash(i + 2) - 0.6) * age * 1.55;
                        let dy = (0.7 + hash(i + 61) * 0.67) * age * 3.4 * (1. - age);
                        b.tilted(
                            contact + Vec3::new(dx, dy, 0.),
                            Vec3::new(0.119, 0.055, 0.023) * (1. - age * age),
                            Quat::from_rotation_z(dx * 13. + i as f32),
                            if i % 2 == 0 { 0x96cc3e } else { 0xc5e95a },
                            6,
                        );
                    }
                }
            }
        }
        "gust" if (-0.26..0.98).contains(&t) => {
            let fade = ((0.98 - t) * 3.).clamp(0., 1.);
            let progress = ((t + 0.26) / 0.28).clamp(0., 1.);
            b.emission = 97;
            for i in 0..42 {
                let w = hash(i * 91 + 1);
                let v = (hash(i + 13) + (t + 0.26) * (0.82 + 0.49 * w)).fract();
                let f = (v * TAU * 0.5).sin() * fade;
                let side = if i % 2 == 0 { 0.68 } else { -0.28 };
                let p = Vec3::new(
                    21. - 19.75 * v * progress,
                    3.07 + hash(i * 17 + 5) * 1.87,
                    side,
                );
                let d = Vec3::new(-1., -0.037, 0.) * (0.38 + 1.21 * w) * progress;
                lash(
                    b,
                    p,
                    p + d,
                    0.041 * f,
                    if i % 3 == 0 { 0xa1f7ff } else { 0xd6ffff },
                );
                if i % 4 == 1 && f > 0.2 {
                    b.tilted(
                        p + d,
                        Vec3::new(0.091, 0.026, 0.029) * f,
                        Quat::from_rotation_z(v * 18.),
                        0xe6bd6a,
                        5,
                    );
                }
            }
            b.emission = 0;
        }
        "inhale" if t < 0.31 => {
            let k = ((t + 0.9) / 0.9).clamp(0., 1.);
            for i in 0..26 {
                let r = (hash(i * 5 + 3) + k * 1.75).fract();
                let v = Vec3::new(-1., hash(i + 4) - 0.43, 0.19);
                let p = source + Vec3::new(-1.78, 0.19, 0.23) + v * (1. - r) * 2.42;
                lash(
                    b,
                    p,
                    p - v * 0.26,
                    0.032 * (r * TAU * 0.5).sin() * (1. - t.max(0.) / 0.31),
                    0xff9f57,
                );
            }
        }
        _ => (),
    }
}

// Follow the actual animated mouth. Keep the endpoint at the first cover hit
// computed for each seat, even on frames where that wall has already broken.
fn muzzle(props: &Props, dragon: &Unit, t: f32) -> Option<Vec3> {
    let m = props.kit.library.models.get("drake")?;
    let mut i = m.parts.iter().position(|p| p.name == "flame")?;
    let pose = sample(props, "drake", "fire", 25. + t * 60.);
    let mut p = Vec3::ZERO;
    loop {
        p = pose.part(m, i)?.transform_point(p);
        if let Some(j) = m.parts[i].parent {
            i = j
        } else {
            break;
        }
    }
    let place = crate::scene::turn("drake", dragon.facing);
    Some(xy(dragon.feet()).extend(0.) + place.transform_point(pose.root().transform_point(p)))
}
fn fire(props: &Props, b: &mut Batch, glow: &mut Glow, s: &Playback, c: &Cue, t: f32) {
    if t > 0.68 {
        return;
    }
    let start = muzzle(props, s.before.actor(), t).unwrap_or(xy(c.from()).extend(0.51));
    let end = xy(c.at).extend(0.29);
    let fade = ((0.68 - t) / 0.34).clamp(0., 1.);
    let col = if c.event["blocked"] == "ice_wall" {
        0x8bfcff
    } else {
        0xffc543
    };
    glow.lamp(xy(c.at), Vec2::ZERO, rgb(0xff6f22) * fade * 2.1, 1.49);
    rays(b, end, t, 1., col);
    let delta = end - start;
    let length = delta.length();
    let advance = delta.truncate().normalize_or_zero();
    let side = Vec3::new(-advance.y, advance.x, 0.);
    if length < 0.001 || fade <= 0.001 {
        return;
    }
    // A continuous tongue with an amber sheath, luminous core and curling
    // wisps. Sample in world space so a short wall hit has the same texture.
    b.emission = 150;
    let n = (length * 12.).ceil().max(8.) as u32;
    let section = |s: f32| {
        let v = s * length;
        let a = v * 5. - t * 43.;
        let ripple =
            a.sin() * 0.43 + (a * 1.72 + 1.3).sin() * 0.28 + (v * 2.1 - t * 21.).sin() * 0.48;
        let dx = (s * 5.).min(1.) * ((1. - s) * 6.).min(1.);
        let center = start.lerp(end, s) + side * (0.069 * dx * ripple);
        let radius = (0.13 + 0.14 * s + 0.059 * ripple) * fade;
        let heat = ((a * 1.31).cos() * 0.5 + 0.5).clamp(0., 1.);
        let outer = blend(0xf04016, 0xff8513, heat);
        let inner = blend(0xffac18, 0xffdc53, heat);
        let mut points = [(Vec3::ZERO, 0u32); 7];
        for (j, offset) in [-1., -0.74, -0.32, 0., 0.32, 0.74, 1.]
            .into_iter()
            .enumerate()
        {
            let z = 1. - f32::abs(offset);
            let r = radius * offset * (1. + 0.29 * offset * (v * 9.3 - t * 57.).sin());
            points[j] = (
                center + side * r + Vec3::Z * z * 0.13,
                match j {
                    0 | 6 => outer,
                    1 | 5 => inner,
                    2 | 4 => 0xffea77,
                    _ => 0xfff8c7,
                },
            );
        }
        points
    };
    let mut last = section(0.);
    for i in 1..=n {
        let row = section(i as f32 / n as f32);
        for j in 0..6 {
            let [a, b0, c, d] = [last[j], row[j], row[j + 1], last[j + 1]];
            b.gradient([a.0, b0.0, c.0, d.0], [Vec3::Z; 4], [a.1, b0.1, c.1, d.1]);
        }
        last = row;
    }
    for i in 0..(length * 2.1) as u32 {
        let k = (hash(i * 7 + 9) + t * (1.29 + hash(i + 2) * 0.42)).fract();
        let strength = (k * TAU * 0.5).sin() * fade;
        let tail = start.lerp(end, k);
        let wing = side * if i % 2 == 0 { 1. } else { -1. };
        let drift = wing * (0.17 + hash(i + 15) * 0.36) * strength;
        let d = advance.extend(0.) * 0.56 * strength;
        let v = tail + drift + Vec3::Z * 0.09;
        lash(b, tail - d * 0.5, v, 0.095 * strength, 0xff7c10);
        star(b, v + d * 0.27, 0.04 * strength, 0xffe679);
    }
    b.emission = 0;
}
