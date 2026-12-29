use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if !matches!(phase, Phase::Act) {
        return;
    }
    let from = g.units[i].feet();
    let max = m
        .params
        .get("max")
        .and_then(Value::as_f64)
        .unwrap_or(m.distance);
    let delta = m.distance + g.rand() * (max - m.distance);
    let dx = if g.pick(2) == 0 { delta } else { -delta };
    let half = g.units[i].width / 2.;
    let dir = if (half..=g.ground.span() - half).contains(&(from[0] + dx)) {
        dx
    } else {
        -dx
    };
    let x = (from[0] + dir).clamp(half, g.ground.span() - half);
    let y = g.ground.surface(x, g.ground.top(), half * 2.).unwrap_or(0.) + g.units[i].hover;
    g.units[i].x = x;
    g.units[i].y = y;
    g.units[i].facing = Facing::toward(dir);
    g.route("float", i, from, delta / g.r().walk);
    let j = g.nearest(i);
    if g.units[j].rect().gap([x, y]) <= m.range {
        g.mark("bat_bite");
        g.hurt(j, m.damage, [x, y])
    }
}
