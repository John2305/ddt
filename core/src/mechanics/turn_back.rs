use super::*;
pub(super) fn apply(g: &mut Game, i: usize, _m: &Move, phase: Phase) {
    if matches!(phase, Phase::Spawn) && g.seats == 2
        && let Some(&rear) = g.map().params.get("duo_rear")
    {
        g.units[i].weak[1] = rear;
    }
    if matches!(phase, Phase::Hit) {
        g.units[i].turn_pending = Some(Facing::toward(g.actor().x - g.units[i].x));
    }
}
