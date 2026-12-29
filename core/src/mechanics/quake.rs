use super::*;
pub(super) fn apply(g: &mut Game, _i: usize, m: &Move, phase: Phase) {
    if !matches!(phase, Phase::Act) {
        return;
    }
    for j in g.living() {
        let p = g.units[j].feet();
        if g.ground.surface(p[0], p[1], g.units[j].width).is_some() {
            g.hurt(j, m.damage, p);
            g.dig(p, m.radius)
        }
    }
}
