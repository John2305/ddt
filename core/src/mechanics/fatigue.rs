use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if matches!(phase, Phase::Act) && g.units[i].interrupted {
        let a = &mut g.units[i];
        a.tired = m.scale;
        a.turns_left = m.duration;
        a.interrupted = false;
    }
}
