use super::*;

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if matches!(phase, Phase::Act) {
        g.court_act(i, m);
    }
}
