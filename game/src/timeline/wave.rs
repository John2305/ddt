//! Group the public warning, movement and attack cues inside one enemy turn.
//! Rule ticks stay untouched. The same mapping is used during replay.
use super::*;

pub(super) fn arrange(cues: &mut [Cue], motion: &mut Motion, seen: f64) -> bool {
    let Some(wave) = cues.iter().find(|c| c.kind() == "wave_start") else {
        return false;
    };
    let mut arrivals = Vec::new();
    for attacker in wave.event["attackers"].as_array().into_iter().flatten() {
        let id = tag(attacker, "id").to_owned();
        let skill = tag(attacker, "move").to_owned();
        let p = point(&attacker["at"]);
        let d = attacker["shadows"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| {
                let q = point(v);
                (p[0] - q[0]).hypot(p[1] - q[1])
            })
            .fold(f64::INFINITY, f64::min);
        arrivals.push((d, skill, id));
    }
    arrivals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut offsets = std::collections::BTreeMap::new();
    let mut same = std::collections::BTreeMap::new();
    for (_, skill, id) in arrivals {
        let n = same.entry(skill).or_insert(0);
        offsets.insert(id, (*n as f64 * 0.1).min(0.5));
        *n += 1;
    }
    let span = (seen - 0.4).max(0.1);
    let progress = |t: f64| ((t - 0.4) / span).clamp(0., 1.);
    let mut routes = std::collections::BTreeMap::new();
    for c in cues.iter() {
        if matches!(c.kind(), "walk" | "jump" | "float") {
            let last = routes.entry(c.target().to_owned()).or_insert(0.4_f64);
            *last = last.max(c.end);
        }
    }
    for c in cues.iter_mut() {
        let source = tag(&c.event, "source");
        let offset = *offsets
            .get(source)
            .or_else(|| offsets.get(c.target()))
            .unwrap_or(&0.);
        let who = c.target();
        let walking = matches!(c.kind(), "walk" | "jump" | "float") && offsets.contains_key(who);
        let old = c.end;
        let (start, end) = if c.kind() == "wave_start" {
            (0., 0.)
        } else if c.kind() == "wave_end" {
            (2.4, 2.4)
        } else if walking {
            let duration = (routes[who] - 0.4).max(DT);
            let t = |v: f64| 0.4 + 0.78 * ((v - 0.4) / duration).clamp(0., 1.);
            (t(c.start), t(old))
        } else if c.kind() == "face" {
            (0.4, 0.4)
        } else if matches!(c.kind(), "move" | "fire" | "takeoff") {
            let release = 1.21 + offset + 0.14 * progress(old);
            if c.kind() == "fire"
                && let Some(path) = motion
                    .paths
                    .get_mut(c.event["shot"].as_u64().unwrap_or(0) as usize)
            {
                // Resample the visual path, preserving both endpoints.
                let source = std::mem::take(&mut path.points);
                let duration = (source.len() as f64 * DT).min(2.34 - release);
                let n = ((duration / DT).ceil() as usize).max(2);
                path.delay = (release / DT).round() as usize;
                if !source.is_empty() {
                    path.points = (0..n)
                        .map(|i| source[i * (source.len() - 1) / (n - 1)])
                        .collect();
                }
            }
            (release, release)
        } else if c.kind() == "shadow" && old < 0.4 {
            (0., 0.)
        } else {
            // Keep all HP and terrain mutations in their original causal order.
            let t = |v: f64| 1.88 + 0.51 * progress(v);
            (t(c.start), t(old))
        };
        c.start = start;
        c.end = end;
    }
    cues.sort_by(|a, b| a.end.total_cmp(&b.end));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn cue(event: Value, t: f64) -> Cue {
        Cue {
            start: t,
            end: t,
            event,
            at: [0., 0.],
            facing: None,
        }
    }

    #[test]
    fn same_attack_staggers_nearest_first_without_reordering_damage() {
        let mut cues = vec![
            cue(
                json!({"kind":"wave_start","attackers":[
                {"id":"far","move":"stone","at":[20.,1.],"shadows":[[1.,1.]]},
                {"id":"near","move":"stone","at":[3.,1.],"shadows":[[1.,1.]]},
                {"id":"bow","move":"arrow","at":[7.,1.],"shadows":[[3.,1.]]}]}),
                0.,
            ),
            cue(json!({"kind":"walk","target":"near"}), 0.86),
            cue(json!({"kind":"move","target":"far"}), 1.2),
            cue(json!({"kind":"move","target":"near"}), 1.2),
            cue(json!({"kind":"move","target":"bow"}), 1.2),
            cue(json!({"kind":"damage","source":"far","target":"p"}), 1.3),
            cue(json!({"kind":"damage","source":"near","target":"p"}), 1.5),
            cue(json!({"kind":"wave_end"}), 2.4),
        ];
        assert!(arrange(&mut cues, &mut Motion::default(), 2.4));
        let action = |id: &str| {
            cues.iter()
                .find(|c| c.kind() == "move" && c.target() == id)
                .unwrap()
                .end
        };
        assert!((action("far") - action("near") - 0.1).abs() < 0.001);
        assert_eq!(action("bow"), action("near"));
        assert!(cues[1].end <= 1.2);
        assert_eq!(cues[5].event["source"], "far");
        assert_eq!(cues[6].event["source"], "near");
        assert_eq!(cues[7].end, 2.4);
    }

    #[test]
    fn an_ordinary_monster_turn_keeps_its_original_timing() {
        let mut cues = [cue(json!({"kind":"move","target":"boss"}), 0.71)];
        assert!(!arrange(&mut cues, &mut Motion::default(), 0.71));
        assert_eq!(cues[0].end, 0.71);
    }
}
