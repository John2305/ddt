//! Read the scale, score and lit area from the public turn.
use super::{tactics::Board, *};

const VOLLEY: &[&str] = &["double", "damage"];

pub(super) fn decide(b: &Board) -> Option<Action> {
    let units = &b.t.monsters;
    if b.find("tide_pan").is_some() {
        if b.knows("balance")
            && let Some(pan) = units.iter().find(|u| u.status("light_pan") > 0)
        {
            return Some(b.hit(pan, &[]));
        }
        let guard = units.iter().find(|u| u.alive() && u.role == "monster")?;
        return Some(b.hit(guard, VOLLEY));
    }
    if let Some(baton) = b.find("baton") {
        let next = baton.status("next_pitch");
        if b.knows("melody")
            && let Some(bell) = units.iter().find(|u| u.status("pitch") == next)
        {
            return Some(b.hit(bell, &[]));
        }
        return Some(b.hit(baton, VOLLEY));
    }
    let whale = b.find("fog_whale")?;
    if b.knows("lamplight")
        && b.me.status("lamplight") == 0
        && let Some(lamp) = units.iter().find(|u| u.status("lit") > 0)
    {
        let reach = lamp.value("reach") as f64 / 1000.;
        let dx = lamp.x - b.me.x;
        let gap = (reach - 0.2 - b.t.you as f64 * 0.95).max(0.);
        if let Some(step) = b.walk(dx - dx.signum() * gap) {
            return Some(step);
        }
    }
    Some(b.hit(whale, VOLLEY))
}
