//! The mechanisms are part of the rigs. Only replace their own tracks so
//! a lamp stays lit and a bell keeps its pitch while recoiling.
use super::*;

pub(super) fn action(u: &Unit, play: Option<&Playback>, clock: f32) -> Option<(&'static str, f32)> {
    let age = |event| play.and_then(|p| p.latest(event, &u.id));
    let looped = clock * 60.;
    match u.kind.as_str() {
        "glaze_jar" => {
            let elapsed = play?
                .recent()
                .find(|cue| cue.event["signal"] == "kiln_glaze")?;
            let t = play?.elapsed(elapsed) * 60.;
            (t < 57.).then_some(("glaze_spout", t))
        }
        "tide_pan" => {
            if let Some(t) = age("ballast_drop").filter(|&t| t < 0.65) {
                Some(("load", t * 60.))
            } else if u.status("light_pan") > 0 {
                Some(("light", looped))
            } else {
                Some(("idle", looped))
            }
        }
        "bell_shell" => age("shell_ring")
            .filter(|&t| t < 0.7)
            .map(|t| ("ring", t * 60.)),
        "harbor_lamp" => {
            let lit = u.status("lit") > 0;
            if let Some(t) = age(if lit { "lamp_lit" } else { "lamp_out" }).filter(|&t| t < 0.53) {
                Some((if lit { "ignite" } else { "fade" }, t * 60.))
            } else {
                Some((if lit { "lit" } else { "idle" }, looped))
            }
        }
        "fog_whale" if u.hp * 2 <= u.hp_max && play.is_none() => Some(("rage", looped)),
        _ => None,
    }
}

pub(super) fn overlay(props: &Props, u: &Unit, pose: &mut Pose, clock: f32) {
    let id = u.kind.as_str();
    let Some(model) = props.kit.library.models.get(id) else {
        return;
    };
    let (clip, time) = match id {
        "wick_cat" | "wick_heron" | "wick_toad" if u.status("wick") == 1 => ("wick", clock * 60.),
        "kiln_maw" => (
            if u.status("stoke") == 1 {
                "hard"
            } else {
                "soft"
            },
            clock * 60.,
        ),
        "tide_pan" => ("ballast", u.status("ballast").clamp(0, 4) as f32),
        "bell_shell" => ("pitch", u.status("pitch").clamp(1, 3) as f32),
        "bisque_elephant" => {
            for (i, part) in model.parts.iter().enumerate() {
                if let Some(n) = part
                    .name
                    .strip_prefix("glaze_")
                    .and_then(|n| n.parse::<i64>().ok())
                    && n > u.status("glaze")
                {
                    pose.stretch(i + 1, Vec3::ZERO);
                }
            }
            return;
        }
        _ => return,
    };
    let state = sample(props, id, clip, time);
    for (i, part) in model.parts.iter().enumerate() {
        let name = part.name.as_str();
        let belongs = match clip {
            "ballast" => name.starts_with("weight_"),
            "pitch" => matches!(name, "peg" | "peg_l" | "peg_r"),
            "wick" => name.starts_with("wick_"),
            _ => matches!(name, "gate" | "pilot" | "blaze_l" | "blaze_mid" | "blaze_r"),
        };
        if belongs {
            pose.replace_part(i + 1, &state);
            if clip == "wick" && matches!(name, "wick_line" | "wick_spark") {
                pose.stretch(i + 1, Vec3::splat(1.27));
            }
        }
    }
}
