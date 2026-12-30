//! Sample every attacker at the release time of its own move. A whole wave
//! shares one playback clock, including projectiles fired by different units.
use super::*;
use crate::timeline::{Cue, INK_FLIGHT, JOKER_CROSS, point};

fn owned(c: &Cue, u: &Unit) -> bool {
    c.target() == u.id || tag(&c.event, "source") == u.id
}

pub(super) fn specialist(props: &Props, u: &Unit) -> Option<&'static str> {
    let rig = if u.status("bridge") > 0 {
        "trench_builder"
    } else if u.status("tunnel") > 0 {
        "trench_worm"
    } else {
        return None;
    };
    props.kit.library.models.contains_key(rig).then_some(rig)
}

/// The rule event atomically trades both titles and locations. Reconstruct
/// the crossing only in the render transform. A skip still lands at the
/// authoritative position even when the stand has already collapsed.
pub(super) fn crossing(play: Option<&Playback>, u: &Unit) -> Option<(Vec3, &'static str)> {
    if !u.kind.starts_with("joker_") {
        return None;
    }
    let (cue, age) = play?.crossing()?;
    if !owned(cue, u) {
        return None;
    }
    let donor = tag(&cue.event, "source") == u.id;
    let from = if donor {
        xy(cue.from())
    } else {
        xy(point(&cue.event["to"]))
    };
    let t = ((age - INK_FLIGHT) / JOKER_CROSS).clamp(0., 1.);
    let arc = 4. * t * (1. - t);
    let top = if donor { -0.64 } else { 1.52 };
    let pos = from.lerp(xy(u.feet()), t * t * (3. - 2. * t)) + Vec2::Y * arc * top;
    let colored = donor == (age < INK_FLIGHT);
    Some((
        pos.extend(arc * if donor { 0.39 } else { 1.14 }),
        if colored {
            "joker_color"
        } else {
            "joker_plain"
        },
    ))
}

pub(super) fn joker_model<'a>(g: &'a Game, u: &Unit) -> &'a str {
    let pair = crate::expedition::view(g);
    let colored = pair["jokers"]["colored"].as_str().map_or_else(
        || {
            u.status("joker_color") > 0
                || (u.kind == "joker_color" && !g.units.iter().any(|x| x.status("joker_color") > 0))
        },
        |id| id == u.id,
    );
    if colored {
        return "joker_color";
    }
    if let (suit @ 1..=4, rank @ 11..=13) = (u.status("joker_suit"), u.status("joker_rank")) {
        let family = ["jack", "queen", "king"][(rank - 11) as usize];
        let suit = ["spade", "heart", "diamond", "club"][(suit - 1) as usize];
        if let Some(form) = g.data.monsters.get(&format!("{family}_{suit}")) {
            return &form.model;
        }
    }
    "joker_plain"
}

pub(super) fn action<'a>(
    props: &Props,
    u: &Unit,
    name: &str,
    play: Option<&'a Playback>,
    clock: f32,
) -> Option<(&'a str, f32)> {
    if u.frozen || u.status("stone") > 0 {
        return None;
    }
    let clips = props.kit.clips.get(name)?;
    if let Some(s) = play {
        if u.human() {
            return s
                .cues
                .iter()
                .find(|c| c.kind() == "flare" && owned(c, u))
                .and_then(|c| {
                    let t = (s.time - c.end) as f32 * 60.;
                    (0. ..26.).contains(&t).then_some(("shoot", t))
                });
        }
        // A shift belongs to the player action that triggered it. It need
        // not have a corresponding monster turn or a move event.
        for c in s.cues.iter().rev() {
            let key = match c.kind() {
                "cage_shift" | "cage_drop" | "cage_swing" | "cage_open" if name == "eclipse" => {
                    c.kind()
                }
                "cage_lock" if name == "eclipse" && c.event["lit"] != false => "cage_lock",
                "bridge_board" if name == "trench_builder" && owned(c, u) => "bridge_board",
                "worm_mound" | "worm_break" | "worm_emerge"
                    if name == "trench_worm" && owned(c, u) =>
                {
                    c.kind()
                }
                "trench_stone" if tag(&c.event, "source") == u.id => "trench_stone",
                "court_flip" | "joker_swap" if owned(c, u) => c.kind(),
                "joker_wild" if name == "joker_plain" && owned(c, u) => "joker_wild",
                "joker_last" if matches!(name, "joker_plain" | "joker_color") => {
                    if c.event["burst"] == true {
                        "down"
                    } else {
                        "joker_last"
                    }
                }
                "spawn" if c.target() == u.id => "spawn",
                _ => continue,
            };
            let Some(track) = clips.find(key) else {
                continue;
            };
            if key == "joker_swap" {
                if s.time < c.end {
                    continue;
                }
                let at = (s.elapsed(c) - INK_FLIGHT) / JOKER_CROSS;
                if (0. ..1.).contains(&at) {
                    return Some((key, at * (track.length - 1.).max(0.)));
                }
                continue;
            }
            let release = if key == "trench_stone" {
                c.start
            } else {
                c.end
            };
            let frame = if key == "joker_wild" && c.event["broken"] == true {
                57.
            } else {
                track.release.unwrap_or(0.)
            };
            let t = (s.time - release) as f32 * 60. + frame;
            if (0. ..track.length).contains(&t) {
                return Some((key, t));
            }
        }
        if name.starts_with("joker_") && (u.status("joker_nose") > 0 || u.hp == 1) {
            return Some(("joker_last", 55.));
        }
        if s.latest("damage", &u.id).is_some_and(|age| age < 0.32) {
            return None;
        }
        for c in s
            .cues
            .iter()
            .rev()
            .filter(|c| c.kind() == "move" && owned(c, u))
        {
            let skill = tag(&c.event, "move");
            if name == "eclipse" || skill.starts_with("trench_") {
                continue;
            }
            let key = motion_id(&u.kind, skill);
            let Some(track) = clips.find(key) else {
                continue;
            };
            let hit = s.cues.iter().find(|e| {
                e.end >= c.end
                    && tag(&e.event, "source") == u.id
                    && (matches!(
                        e.kind(),
                        "damage"
                            | "fire"
                            | "heal"
                            | "shield"
                            | "push"
                            | "steal"
                            | "gaze"
                            | "cage"
                            | "explosion"
                            | "spawn"
                            | "breath"
                            | "fragment"
                    ) || e.kind() == skill)
            });
            if hit.is_none() && s.moving(&u.id).is_some() {
                continue;
            }
            let end = hit.map_or(c.end, |e| {
                if e.kind() == "fragment" && matches!(skill, "heart_toss" | "queen_fan") {
                    e.end - 0.46
                } else if skill == "joker_juggle" {
                    e.start
                } else {
                    e.end
                }
            });
            let release = if key == "club_swing" {
                16.
            } else {
                track.release.unwrap_or(0.)
            };
            let t = ((s.time - end) * 60.) as f32 + release;
            if (0. ..track.length).contains(&t) {
                return Some((key, t));
            }
        }
    }
    if name == "eclipse" && u.status("phase") >= 3 {
        return Some(("open", clock * 60.));
    }
    if name.starts_with("joker_") && (u.status("joker_nose") > 0 || u.hp == 1) {
        return Some(("joker_last", 55.));
    }
    None
}

pub(super) fn equip(
    props: &mut Props,
    cast: &mut Cast,
    g: &Game,
    u: &Unit,
    name: &str,
    pose: &mut Pose,
    place: &mut Transform,
    facing: Facing,
    play: Option<&Playback>,
    clock: f32,
) {
    if u.human() {
        if u.alive() {
            let pins = crate::theme::schools(g);
            let body = place.mul_transform(pose.root());
            for (i, school) in pins.iter().enumerate() {
                let key = format!("badge_{school}");
                if !props.kit.library.models.contains_key(&key) {
                    continue;
                }
                let (x, y, scale) = if pins.len() == 1 {
                    (-8., 13., 0.76)
                } else {
                    (
                        -14. + 6.5 * (i % 2) as f32,
                        15.6 - 5.8 * (i / 2) as f32,
                        0.53,
                    )
                };
                let pin = Vec3::new(facing.sign() as f32 * x, y, 13.8) / TILE;
                let at = body.translation + pose.root().rotation * pin;
                let tr = Transform::from_translation(at)
                    .with_rotation(pose.root().rotation)
                    .with_scale(Vec3::splat(scale));
                cast.draw(
                    props,
                    &format!("pin/{}/{i}", u.id),
                    &key,
                    tr,
                    &sample(props, &key, "idle", clock * 60. + i as f32 * 17.),
                    false,
                );
            }
        }
        return;
    }
    let Some(model) = props.kit.library.models.get(name) else {
        return;
    };
    // The in-place swap clip pinches the coat to zero. During a real
    // crossing both silhouettes must stay readable at opposite heights.
    if name.starts_with("joker_")
        && let Some((_, age)) = play.and_then(Playback::crossing)
        && age >= INK_FLIGHT
        && let Some(i) = model.parts.iter().position(|p| p.name == "coat")
    {
        let t = ((age - INK_FLIGHT) / JOKER_CROSS).clamp(0., 1.);
        let arc = 4. * t * (1. - t);
        pose.fill(i + 1, true);
        pose.stretch(i + 1, Vec3::new(1., 1. - 0.24 * arc, 1.));
        pose.shift(i + 1, Vec3::Y * (-11. * arc));
    }
    if name == "trench_builder" {
        let lifting = play.and_then(|s| {
            s.cues[s.next..]
                .iter()
                .find(|c| c.kind() == "bridge_board" && owned(c, u))
                .map(|c| (c, 44. - (c.end - s.time) as f32 * 60.))
                .filter(|(_, tick)| *tick >= 14.)
        });
        // The next board leaves the rack at frame 14 and becomes a
        // walkable deck only at frame 44, when the rule consumes it.
        let remaining = lifting
            .and_then(|(c, _)| c.event["left"].as_i64())
            .unwrap_or_else(|| u.status("boards") - i64::from(lifting.is_some()));
        for (i, part) in model.parts.iter().enumerate() {
            if let Some(n) = part
                .name
                .strip_prefix("board_")
                .and_then(|s| s.parse::<i64>().ok())
                && n <= 3 - remaining
            {
                pose.stretch(i + 1, Vec3::ZERO);
            }
            if part.name == "plank"
                && let Some((c, tick)) = lifting
                && let Some(hand) = pose.part(model, i)
            {
                let left = xy(c.from());
                let right = xy(crate::timeline::point(&c.event["to"]));
                let span = right.x - left.x;
                if span <= 0. {
                    continue;
                }
                let body = place.mul_transform(pose.root());
                if body.scale.abs().min_element() < 0.001 {
                    continue;
                }
                let anchor = Vec3::new(left.x + span * 0.5, right.y, 0.);
                let local = body.rotation.inverse() * (anchor - body.translation) / body.scale;
                let f = ((tick - 33.) / 11.).clamp(0., 1.);
                let f = f * f * (3. - 2. * f);
                pose.shift(i + 1, (local - hand.translation) * TILE * f);
                let extension = span * TILE / (28. * body.scale.x.abs().max(0.01));
                pose.stretch(i + 1, Vec3::new(1. + f * (extension - 1.), 1., 1.));
            }
        }
    }
    if name.starts_with("joker_") && (u.status("joker_nose") > 0 || u.hp <= 1) {
        for (i, part) in model.parts.iter().enumerate() {
            if matches!(part.name.as_str(), "nose" | "last") {
                pose.stretch(i + 1, Vec3::ZERO);
            }
        }
    }
    if name == "eclipse" {
        if u.status("lit") != 0 && u.alive() {
            for (i, part) in model.parts.iter().enumerate() {
                if part.name.starts_with("pin_") {
                    pose.stretch(i + 1, Vec3::ONE);
                }
            }
        }
        if u.status("phase") == 2 && u.status("lit") == 0 && u.alive() {
            // Rotate around the top shackle, keeping the hook against its rail.
            let rot = Quat::from_rotation_z(0.07 * (clock * 2.9).sin());
            place.rotation *= rot;
            place.translation += (Vec3::Y - rot * Vec3::Y) * 2.;
        }
    }
    if name.starts_with("suit_") {
        let ace = u.status("rank") == 1;
        let n = u.status("pips");
        if ace {
            let spec = &g.data.monsters[&u.kind];
            place.scale *= (u.height / spec.height.max(0.01)) as f32;
        }
        for (i, part) in model.parts.iter().enumerate() {
            if let Some(pip) = part.name.strip_prefix("pip_") {
                if pip == "ace" && ace && n > 0 {
                    pose.stretch(i + 1, Vec3::ONE);
                } else if pip.parse::<i64>().is_ok_and(|k| ace || k > n) {
                    pose.stretch(i + 1, Vec3::ZERO);
                }
            }
        }
    }
    let court =
        name.starts_with("jack_") || name.starts_with("queen_") || name.starts_with("king_");
    if court {
        // The top profile looks to +X. Flipping the card already reverses
        // the eye, so reflect only the original facing.
        if u.status("one_eye") > 0 {
            let sign = if u.status("flipped") > 0 { -1. } else { 1. };
            place.scale.x *= facing.sign() as f32 * sign;
        }
        let turning = play.is_some_and(|s| {
            s.cues.iter().any(|e| {
                e.kind() == "court_flip" && owned(e, u) && (s.time - e.end).abs() < 23. / 60.
            })
        });
        if !turning
            && u.status("flipped") > 0
            && let Some(i) = model.parts.iter().position(|part| part.name == "card")
        {
            pose.turn(i + 1, Vec3::Z * 180.);
        }
    }
}
