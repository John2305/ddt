//! Animate the public counters independently of hurt, travel and attack clips.
use super::*;

pub(super) fn special(u: &Unit, s: Option<&Playback>) -> Option<(&'static str, f32)> {
    let s = s?;
    if !u.alive() {
        return None;
    }
    if u.kind == "clock"
        && let Some(t) = s.latest("chime", "").filter(|age| *age < 32. / 60.)
    {
        return Some(("strike", 24. + t * 60.));
    }
    if u.kind.starts_with("glob")
        && let Some(t) = s.latest("spawn", &u.id).filter(|age| *age < 0.41)
    {
        // The buds leave the parent at 37 and should be planted six ticks later.
        return Some(("spawn", 13. + t * 60.));
    }
    None
}

pub(super) fn pose(
    props: &Props,
    u: &Unit,
    s: Option<&Playback>,
    clip: &str,
    t: f32,
    facing: Facing,
    place: &mut Transform,
    pose: &mut Pose,
) {
    let name = &u.kind;
    let Some(model) = props.kit.library.models.get(name) else {
        return;
    };
    if !u.alive() {
        return;
    }
    if name.starts_with("glob") {
        if clip == "spit" {
            place.scale.x = facing.sign() as f32;
        }
        if clip == "spawn"
            && let Some(s) = s
        {
            let start = xy(s.before.actor().feet());
            let target = place.translation.truncate();
            let k = ((t - 13.) / 6.).clamp(0., 1.);
            let d = (target.x - start.x).signum();
            let p = (start + Vec2::new(d * 0.45, 0.35)).lerp(target, k);
            place.translation = (p + Vec2::Y * (1.05 * k * (1. - k))).extend(0.);
        }
        if clip == "slam"
            && let Some(s) = s
            && let Some(e) = s.cues.iter().find(|e| e.kind() == "damage")
        {
            let reach = (xy(e.at).x - place.translation.x) * 0.83;
            let forward = ((t - 15.) / 20.).clamp(0., 1.) * ((55. - t) / 15.).clamp(0., 1.);
            place.translation.x += reach * forward;
        }
    }
    if name == "clock" && clip != "strike" {
        let n = u.value("dial") as f32;
        let step = if n >= u.value("twelve") as f32 {
            0.
        } else if let Some(age) = s.and_then(|s| s.latest("clock_tick", &u.id)) {
            (n - (1. - age * 8.).max(0.)).max(0.)
        } else {
            n
        };
        let hands = sample(props, name, "dial", step);
        for (i, _) in model
            .parts
            .iter()
            .enumerate()
            .filter(|(_, p)| matches!(p.name.as_str(), "minute" | "hour"))
        {
            pose.replace_part(i + 1, &hands);
        }
    }
    if name == "heart"
        && let Some(i) = model.parts.iter().position(|part| part.name == "available")
    {
        let used = 1. - u.value("damage_left") as f32 / u.value("damage_cap").max(1) as f32;
        pose.replace_part(
            i + 1,
            &sample(props, name, "limit", 90. * used.clamp(0., 1.)),
        );
    }
    if !matches!(clip, "spit" | "gears" | "spikes") {
        return;
    }
    for (i, p) in model.parts.iter().enumerate() {
        if (p.name == "drop" && t >= 26.)
            || (p.name.starts_with("rain_") && t >= 36.)
            || (p.name.starts_with("thorn_")
                && t >= if p.name[6..].parse::<usize>().unwrap_or(0) < 6 {
                    31.
                } else {
                    40.
                })
        {
            pose.stretch(i + 1, Vec3::ZERO);
        }
    }
}
