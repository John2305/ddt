use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if let Phase::Contact(j) = phase {
        g.units[i].previous = m.id.clone();
        g.mark(&m.id);
        g.hurt(j, m.damage, g.units[i].feet());
    }
}
