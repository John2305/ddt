use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if !matches!(phase, Phase::Act) {
        return;
    }
    let count = m.count.min(g.seats);
    let distance = if g.seats == 1 {
        g.map().params.get("solo_summon_distance").copied().unwrap_or(m.distance)
    } else {
        m.distance
    };
    for n in 0..count {
        let dir = if n % 2 == 0 { -1. } else { 1. };
        let x = g.units[i].x + dir * distance * (n / 2 + 1) as f64;
        g.spawn(&m.kind, x, String::new());
    }
}
