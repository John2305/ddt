//! Passive traps travel on a player's timeline. Use the trigger point
//! for the wind-up and the contact for the loss and the return.
use super::*;
use crate::Playback;
impl Mixer {
    pub(super) fn orchard(&mut self, s: &Playback, pan: impl Fn(f64) -> f32) {
        let g = &s.before;
        let a = g.actor();
        let mut facing = s.attack.as_ref().map(|a| a.facing);
        let mut splat = None;
        for c in &s.cues {
            let v = &c.event;
            let kind = g
                .units
                .iter()
                .find(|u| u.id == c.target())
                .map_or("", |u| u.kind.as_str());
            let crossed = |t: f64| (s.previous < t || !self.was_playing) && s.time >= t;
            let side = pan(c.at[0]);
            let passive = match (c.kind(), kind) {
                ("jump", "fruit_down") => Some(("fruit_down_drop", 19., 0.6)),
                ("jump", "fruit_up") => Some(("fruit_up_rise", 19., 0.71)),
                ("push", "thorn_wall") => Some(("thorn_wall_advance", 15., 0.68)),
                ("walk", "door") => Some(("door_run_away", 20., 0.74)),
                ("trap", _) if v["trap"] == "spike" => Some(("spike_pierce", 12., 0.68)),
                _ => None,
            };
            if let Some((key, frames, gain)) = passive {
                let prep = crossed(c.start - frames / 60.);
                let cast = crossed(c.start);
                if prep {
                    self.once(&format!("{key}_prep"), 0.54, side);
                }
                if cast {
                    self.once(&format!("{key}_cast"), gain, side);
                }
                continue;
            }
            if kind == "roller" && matches!(c.kind(), "walk" | "face") && c.facing.is_some() {
                if facing != c.facing && facing.is_some() && crossed(c.start) {
                    self.once("roller_rebound", 0.73, side);
                    if c.kind() == "walk" {
                        self.play("roller_roll_cast", 0.53, side, 1.11, 0., false, false);
                    }
                }
                facing = c.facing;
                continue;
            }
            if !crossed(c.end) {
                continue;
            }
            match c.kind() {
                "trap" if v["trap"] == "flag_false" => {
                    self.once("flag_false_snap_cast", 0.73, side)
                }
                "trap" if matches!(tag(v, "trap"), "fruit_down" | "fruit_up") => {
                    self.once("fruit_splat", 0.65, side)
                }
                "checkpoint" => self.once("flag_save_point_cast", 0.72, side),
                "life" => self.once("orchard_life", 0.74, side),
                "revive" if v["checkpoint"] == true => self.once("orchard_revive", 0.68, side),
                "reach" => self.once("door_reach", 0.72, side),
                "status" if v["status"] == "plane_lock" && v["value"] == 1 => {
                    self.once("orchard_lock", 0.56, 0.)
                }
                "status" if v["status"] == "stuck" && v["value"] == 2 => {
                    self.once("roller_stuck", 0.79, side)
                }
                "jump" if kind == "roller" => self.once("roller_climb", 0.65, side),
                "explosion" if a.kind == "crown" && splat != Some(c.end) => {
                    let wave =
                        v["shot"].as_u64().unwrap_or_default() / a.shadows.len().max(1) as u64;
                    self.play(
                        "fruit_splat",
                        0.55,
                        0.,
                        [1., 0.91, 1.09, 0.96][wave as usize % 4],
                        0.,
                        false,
                        false,
                    );
                    splat = Some(c.end);
                }
                _ => (),
            }
        }
    }
}
