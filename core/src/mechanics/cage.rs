use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Start => {
            if let Some(j) = g.units[i].captured.take()
                && g.units[j].cage > 0
            {
                g.units[j].cage = 0;
                g.mark("cage_damage");g.effect("release",j,json!({}));
                g.cause="vine".into();
                g.hurt(j, m.damage, g.units[j].feet());
                g.cause.clear();
            }
        }
        Phase::Act => {
            let living = g.living();
            let j = living[g.pick(living.len())];
            g.units[i].captured = Some(j);
            g.shadows(i,vec![g.units[j].feet()]);
            g.units[j].cage = m.hp;g.effect("cage",j,json!({"hp":m.hp}));
        }
        _ => (),
    }
}
