use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Act => {
            g.units[i].charging = true;
            g.units[i].interrupted = false
        }
        Phase::Start if g.units[i].charging => {
            g.units[i].charging = false;
            for j in g.living() {
                g.hurt(j, m.damage, g.units[j].feet())
            }
        }
        _ => (),
    }
}
