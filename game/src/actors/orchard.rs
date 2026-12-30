//! The traps are passive. Their motion belongs to the player action that
//! touched them, or to the sweep at the end of a round.
use super::*;

pub(super) fn take(
    g: &Game,
    u: &Unit,
    p: Option<&Playback>,
    clock: f32,
) -> Option<(&'static str, f32)> {
    if u.human() {
        if u.alive() && p.and_then(|s| s.moving(&u.id)).is_some_and(|v| v.rescue()) {
            return Some(("fall", clock * 60.));
        }
        if u.alive()
            && p.and_then(|s| s.latest("revive", &u.id))
                .is_some_and(|k| k < 0.56)
        {
            return Some(("idle", clock * 60.));
        }
        return None;
    }
    if u.kind == "roller" && u.alive() {
        if let Some(s) = p
            && let Some(a) = &s.attack
            && g.actor().id == u.id
        {
            let t = ((s.time - a.begin) * 60.) as f32;
            if a.clip == "stuck" {
                return Some(("stuck", t));
            }
            if a.clip == "escape"
                && let Some(jump) = s
                    .cues
                    .iter()
                    .find(|e| e.kind() == "jump" && e.target() == u.id)
            {
                let k = if s.time < jump.start {
                    t
                } else if s.time <= jump.end {
                    24. + 18. * ((s.time - jump.start) / (jump.end - jump.start)) as f32
                } else {
                    42. + (s.time - jump.end) as f32 * 60.
                };
                return Some(("escape", k.min(56.)));
            }
            if a.skill == "roll" {
                if s.time < a.hit {
                    return Some(("roll", t));
                }
                if u.status("stuck") > 0 {
                    return Some(("stuck", s.latest("fall", &u.id).unwrap_or_default() * 60.));
                }
                if let Some(first) = s
                    .cues
                    .iter()
                    .find(|e| e.target() == u.id && matches!(e.kind(), "walk" | "fall"))
                {
                    let dx = (u.x - first.from()[0]) as f32 * a.facing.sign() as f32;
                    let tick = (dx * TILE * 48. / 201.06).rem_euclid(48.);
                    if s.time < a.finish - 0.21 {
                        return Some(("walk", tick));
                    }
                    let relax = ((s.time - a.finish + 0.21) / 0.26).clamp(0., 1.) as f32;
                    let rest = if tick < 24. { 0. } else { 48. };
                    return Some((
                        "roll",
                        18. + tick + (rest - tick) * relax + 18. * relax.powi(3),
                    ));
                }
            }
        }
        if u.status("stuck") > 0 {
            return Some(("stuck", clock * 60.));
        }
    }
    if !u.passive {
        return None;
    }
    if let Some(s) = p {
        for c in &s.cues {
            let t = ((s.time - c.start) * 60.) as f32;
            let progress =
                || ((s.time - c.start) / (c.end - c.start).max(0.0001)).clamp(0., 1.) as f32;
            if c.target() == u.id {
                match (u.kind.as_str(), c.kind()) {
                    ("door", "walk") if t >= -20. => {
                        let k = if t < 0. {
                            20. + t
                        } else if s.time < c.end {
                            20. + 64. * progress()
                        } else {
                            84. + (s.time - c.end) as f32 * 60.
                        };
                        return Some(("run", k.min(107.)));
                    }
                    ("thorn_wall", "push") if (-15.0..27.).contains(&t) => {
                        return Some(("advance", 15. + t));
                    }
                    ("fruit_up" | "fruit_down", "jump") if t >= -19. && s.time < c.end + 0.20 => {
                        let k = if t < 0. {
                            19. + t
                        } else if s.time < c.end {
                            19. + 11. * progress()
                        } else {
                            30. + (s.time - c.end) as f32 * 60.
                        };
                        return Some((if u.kind == "fruit_up" { "rise" } else { "drop" }, k));
                    }
                    _ => (),
                }
            }
            if c.event["source"] == u.id {
                match (u.kind.as_str(), c.kind()) {
                    ("spike", "reveal" | "trap") if (-12.0..23.).contains(&t) => {
                        return Some(("stab", t + 12.));
                    }
                    ("flag_false", "trap") if (-28.0..24.).contains(&t) => {
                        return Some(("bite", t + 28.));
                    }
                    _ => (),
                }
            }
        }
    }
    if !u.alive() {
        return None;
    }
    Some((
        "idle",
        if matches!(u.kind.as_str(), "flag" | "flag_false") {
            clock * (48. + (g.wind.abs() as f32 * 9.).min(44.))
        } else {
            clock * 60. + u.x as f32 * 3.
        },
    ))
}

pub(super) fn place(
    g: &Game,
    u: &Unit,
    p: Option<&Playback>,
    clip: &str,
    t: f32,
    transform: &mut Transform,
) {
    match u.kind.as_str() {
        "flag" | "flag_false" => {
            if g.wind < 0. {
                transform.scale.x = -1.;
            }
            transform.scale.x *= 1.19;
            // Let a player pass visibly in front of the post.
            transform.translation.z = if clip == "bite" { 0.13 } else { -0.44 };
            if u.status("covered") > 0 {
                transform.scale.y *= 0.29;
            }
        }
        "door" => transform.translation.z = -0.49,
        "thorn_wall" => transform.translation.z = 0.15,
        "fruit_up" => transform.translation.z = if clip == "rise" { 0.21 } else { -0.27 },
        "spike" => transform.translation.z = 0.19,
        "roller" => {
            if let Some(s) = p
                && let Some(a) = &s.attack
                && a.skill == "roll"
            {
                transform.scale.x = a.facing.sign() as f32;
            } else {
                transform.scale.x = u.facing.sign() as f32;
            }
            if clip == "escape" && (24.0..42.).contains(&t) {
                transform.translation.y -= 0.26 * ((t - 24.) / 18. * std::f32::consts::PI).sin();
            }
        }
        "player" => {
            if let Some(age) = p
                .and_then(|s| s.latest("revive", &u.id))
                .filter(|age| *age < 0.48)
            {
                let k = age / 0.48;
                transform.scale *=
                    0.16 + 0.84 * (k * 4.).min(1.) + 0.18 * (k * std::f32::consts::PI).sin();
            }
            if !u.alive()
                && let Some(t) = p.and_then(|s| s.latest("down", &u.id))
            {
                if p.is_some_and(|s| s.orchard_interception() && s.before.actor().id == u.id) {
                    let floor = g.ground.surface(u.x, u.y, u.width).unwrap_or(0.);
                    let distance = (u.y - floor).max(0.) as f32;
                    let fall = (0.5 * g.r().gravity as f32 * t * t).min(distance);
                    transform.translation.y -= fall;
                    transform.rotation = Quat::from_rotation_z(
                        -0.57
                            * u.facing.sign() as f32
                            * (t * 4.).min(1.)
                            * (1. - fall / distance.max(0.01)),
                    ) * transform.rotation;
                }
                if g.actor().kind == "crown" {
                    let lift = (std::f32::consts::PI * (t / 0.46).min(1.)).sin().max(0.);
                    transform.translation.y += 0.42 * lift;
                    transform.rotation =
                        Quat::from_rotation_z(-0.53 * u.facing.sign() as f32 * lift)
                            * transform.rotation;
                    transform.scale *= (1. - (t - 0.54) / 0.22).clamp(0.04, 1.);
                } else {
                    transform.scale *= (1. - (t - 0.41) / 0.24).clamp(0.04, 1.);
                }
            }
        }
        _ => (),
    }
}

// Keep the pushed players in front of the shell. Move along the view
// axis only after ground fitting, leaving their contact points intact.
pub(super) fn separate(g: &Game, u: &Unit, place: &mut Transform) {
    let dz = if u.kind == "roller" {
        -0.49
    } else if u.human()
        && let Some(shell) = g.units.iter().find(|v| v.kind == "roller" && v.alive())
    {
        let x = ((1.88 - (u.x - shell.x).abs()) / 0.83).clamp(0., 1.) as f32;
        0.79 * x * x * (3. - 2. * x)
    } else {
        return;
    };
    place.translation += Vec3::new(0., crate::lens::PITCH.tan(), 1.) * dz;
}
