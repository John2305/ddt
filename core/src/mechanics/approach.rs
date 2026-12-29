use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if !matches!(phase, Phase::Act) {
        return;
    }
    let j = g.nearest(i);
    let a = &g.units[i];
    let b = &g.units[j];
    let dx = b.x - a.x;
    let gap = (dx.abs() - (a.width + b.width) / 2.).max(0.);
    let _ = g.walk(dx.signum() * gap.min(m.distance));
    if !g.actor().alive() {
        return;
    }
    let a = g.actor();
    let center = [a.x, a.y + a.height / 2.];
    if g.units[j].rect().gap(center) > m.range + a.width / 2. {
        return;
    }
    if m.radius > 0. {
        g.mark("self_destruct");
        g.emit(
            "explosion",
            Some(i),
            None,
            center,
            json!({"ammo":"burst","radius":m.radius}),
        );
        for t in g.living() {
            if g.units[t].rect().gap(center) <= m.radius {
                g.hurt(t, m.damage, center)
            }
        }
        g.dig(center, g.r().crater);
        g.down(i)
    } else {
        g.mark("contact");
        g.mark(&format!("hit_{}", m.id));
        g.hurt(j, m.damage, center)
    }
}
