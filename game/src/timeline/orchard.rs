//! Pre-roll for passive contacts. A stage can have several simultaneous
//! losses. Only the presentation of an immediate return is held for them.
use super::*;

pub(super) fn fit(g: &Game, cues: &mut [Cue], seen: &mut f64) -> f64 {
    let mut lead = 0_f64;
    let mut changed = false;
    for i in 0..cues.len() {
        let c = &cues[i];
        let kind = |id: &str| {
            g.units
                .iter()
                .find(|u| u.id == id)
                .map(|u| u.kind.as_str())
                .unwrap_or("")
        };
        let frames = match (c.kind(), kind(c.target())) {
            ("jump", "fruit_up" | "fruit_down") => 19.,
            ("walk", "door") => 20.,
            ("push", "thorn_wall") => 15.,
            ("trap", _) => match tag(&c.event, "trap") {
                "flag_false" => 28.,
                "spike" => 12.,
                _ => 0.,
            },
            _ => 0.,
        };
        lead = lead.max(frames / 60. - c.start);
        // A last-chance save includes two teleports on the same tick when a
        // plane is caught. Draw only the second one as a return to safety.
        if c.kind() == "teleport"
            && c.from() != c.at
            && cues[..i]
                .iter()
                .rev()
                .take_while(|q| q.end == c.end)
                .any(|q| q.kind() == "survive" && q.target() == c.target() && q.at == c.from())
        {
            let mut finish = c.end + 0.46;
            for q in &cues[i + 1..] {
                if q.target() == c.target()
                    && matches!(
                        q.kind(),
                        "down" | "walk" | "fall" | "push" | "jump" | "teleport"
                    )
                {
                    finish = finish.min(q.start);
                }
            }
            if finish > c.end + DT {
                cues[i].event["rescue"] = Value::Bool(true);
                cues[i].end = finish;
                *seen = (*seen).max(finish);
                changed = true;
            }
            continue;
        }
        if c.kind() == "revive"
            && c.event["checkpoint"] == true
            && let Some(down) = cues[..i]
                .iter()
                .rev()
                .find(|d| d.kind() == "down" && d.target() == c.target())
            && down.end + 0.78 > c.end
        {
            let at = down.end + 0.78;
            cues[i].start = at;
            cues[i].end = at;
            *seen = (*seen).max(at);
            changed = true;
        }
    }
    if changed {
        cues.sort_by(|a, b| a.end.total_cmp(&b.end));
    }
    lead
}

/// The door has 64 animation frames of travel. Advance the whole world
/// more slowly for that segment, keeping the underlying route and ticks.
pub(super) fn step(s: &Playback, mut dt: f64) -> f64 {
    let mut now = s.time;
    for c in &s.cues[s.next..] {
        if c.end <= now || c.start > now + dt || c.end <= c.start || c.kind() != "walk" {
            continue;
        }
        if !s
            .before
            .units
            .iter()
            .any(|u| u.id == c.target() && u.kind == "door")
        {
            continue;
        }
        let ratio = (c.end - c.start) / (64. / 60.);
        let pre = (c.start - now).max(0.);
        dt -= pre;
        now += pre;
        let span = dt.min((c.end - now) / ratio);
        now += span * ratio;
        dt -= span;
    }
    now + dt - s.time
}
impl Cue {
    pub fn rescue(&self) -> bool {
        self.kind() == "teleport" && self.event["rescue"] == true
    }
    pub fn recall_at(&self, time: f64) -> Point {
        let k = ((time - self.start) / (self.end - self.start)).clamp(0., 1.);
        let t = k * k * (3. - 2. * k);
        let a = self.from();
        [
            a[0] + (self.at[0] - a[0]) * t,
            a[1] + (self.at[1] - a[1]) * t
                + 4. * k * (1. - k) * (0.87 + 0.16 * (self.at[0] - a[0]).abs()).min(2.6),
        ]
    }
}
impl Playback {
    pub fn orchard_interception(&self) -> bool {
        self.motion.plane
            && self.before.retries()
            && self
                .cues
                .iter()
                .any(|c| c.kind() == "land" && c.event["aborted"] == true)
    }
    /// On a vertical interception the plane remains at its last point
    /// while the trap closes the remaining distance.
    pub fn orchard_airborne(&self) -> bool {
        self.motion.plane
            && self.before.retries()
            && self.time >= 0.
            && self.cues[self.next..].iter().any(|c| {
                c.kind() == "trap"
                    && c.target() == self.before.actor().id
                    && matches!(tag(&c.event, "trap"), "fruit_up" | "fruit_down")
            })
    }
}
