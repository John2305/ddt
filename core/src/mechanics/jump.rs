use super::*;
pub(super) fn apply(g: &mut Game, i: usize, _m: &Move, phase: Phase) {
    if !matches!(phase, Phase::Act) {
        return;
    }
    let old=g.actor().feet();let x = g.ground.span() - g.actor().x;
    g.units[i].x = x;
    g.units[i].y = g.ground.surface(x,g.ground.top(),g.units[i].width).unwrap_or(0.);g.route("jump",i,old,((x-old[0]).abs()/g.r().gravity).sqrt());
    g.units[i].facing = Facing::toward(g.units[g.nearest(i)].x - x);
}
