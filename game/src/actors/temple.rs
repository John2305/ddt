//! Staged poses driven by impact times, including forced collisions between turns.
use super::*;

pub(super) fn down(name: &str) -> &'static str {
    match name {
        "totem_heavy" | "totem_lock" | "ice_wall" => "break",
        _ => "down",
    }
}
pub(super) fn stays(name: &str) -> bool {
    matches!(name, "younger" | "elder")
}

// The three throws are separated by full flights in the simulation. Preserve
// each snap and ease the middle of the recovery according to the time left.
pub(super) fn triple(s: &Playback, tick: f32) -> f32 {
    let mut launches = s.cues.iter().filter(|e| e.kind() == "fire").map(|e| e.end);
    let Some(mut last) = launches.next() else {
        return tick;
    };
    if s.time < last {
        return tick;
    }
    let mut frame = 21.;
    for next in launches {
        if s.time < next {
            let span = ((next - last) * 60.) as f32;
            let age = ((s.time - last) * 60.) as f32;
            let edge = 3.0f32.min(span / 3.);
            let middle = (age - edge).max(0.) / (span - 2. * edge).max(0.001);
            return frame
                + if age < edge {
                    age / edge * 3.
                } else if span - age < edge {
                    9. - (span - age) / edge * 3.
                } else {
                    3. + middle * 3.
                };
        }
        last = next;
        frame += 9.;
    }
    // A partial volley ends when no target remains.
    39. + ((s.time - last) * 60.) as f32
}
pub(super) fn prop<'a>(
    name: &str,
    g: &Game,
    u: &Unit,
    play: Option<&'a Playback>,
    clock: f32,
) -> Option<(&'static str, f32)> {
    let idle = clock * 60.;
    let t = |k, id: &str| play.and_then(|s| s.latest(k, id)).map(|v| v * 60.);
    if !u.alive() {
        if stays(name) {
            return Some(("down", t("down", &u.id).unwrap_or(52.)));
        }
        return None;
    }
    match name {
        "elder" | "younger" => t("revive", &u.id)
            .filter(|v| *v < 56.)
            .map(|age| ("recover", age)),
        "gate" if u.hp < u.hp_max => Some(
            if let Some(age) = t("damage", &u.id).filter(|age| *age < 38.) {
                ("crack", age)
            } else {
                ("damaged", idle)
            },
        ),
        "sprout" => {
            let ratio = u.hp as f32 / u.hp_max.max(1) as f32;
            let stage = if ratio >= 1. {
                4
            } else {
                (ratio * 4.) as usize
            };
            Some((
                ["idle", "stage_2", "stage_3", "stage_4", "stage_5"][stage],
                idle,
            ))
        }
        "spring" => {
            let wall = g
                .units
                .iter()
                .rev()
                .find(|w| w.kind == "ice_wall" && (w.x - u.x).abs() < 0.001)?;
            if wall.alive() || t("down", &wall.id).is_some_and(|age| age < 28.) {
                Some(
                    if let Some(age) = t("spawn", &wall.id).filter(|v| *v < 26.) {
                        ("freeze", age)
                    } else {
                        ("frozen", idle)
                    },
                )
            } else {
                None
            }
        }
        "totem_heavy" | "totem_lock" | "ice_wall" => {
            let delay = if name == "ice_wall" { 5. } else { 0. };
            let age = t("spawn", &u.id)? - delay;
            (age < 34.).then_some(("enter", age.max(0.)))
        }
        _ => None,
    }
}

// Scale the stem between its pivot and the collision top. Compensate all
// child parts so the leaves and flower stay round through all five stages.
pub(super) fn grow(pose: &mut Pose, props: &Props, u: &Unit, play: Option<&Playback>) {
    let Some(m) = props.kit.library.models.get("sprout") else {
        return;
    };
    let Some(i) = m.parts.iter().position(|v| v.name == "stem") else {
        return;
    };
    let Some(stem) = pose.part(m, i) else { return };
    let height = u.height as f32 * TILE - m.parts[i].joint.y;
    let mut vertical = height / (m.parts[i].size[1] as f32 - m.parts[i].pivot.y);
    for (j, p) in m
        .parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.parent == Some(i))
    {
        if let Some(child) = pose.part(m, j) {
            let high = (p.size[1] as f32 - p.pivot.y) * child.scale.y;
            if child.scale.y > 0.02 && p.joint.y > 0. {
                vertical = vertical.min((height - high) / p.joint.y);
            }
        }
    }
    vertical = vertical.max(0.1);
    pose.stretch(i + 1, Vec3::new(1.16, vertical / stem.scale.y, 1.16));
    for (j, _) in m
        .parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.parent == Some(i))
    {
        pose.stretch(j + 1, Vec3::new(1., 1. / vertical, 1.));
    }
    if let Some(age) = play
        .and_then(|p| p.latest("damage", &u.id))
        .filter(|v| *v < 0.4)
    {
        let hurt = sample(props, "sprout", "hurt", age * 60.);
        let base = sample(props, "sprout", "hurt", 0.);
        pose.add_delta(&hurt, &base, 1.);
    }
}
