use super::*;
pub(super) fn apply(g:&mut Game,i:usize,m:&Move,phase:Phase){
    if matches!(phase,Phase::Hit|Phase::Start)&&g.units[i].alive()&&(g.units[i].hp as f64)<m.below*g.units[i].hp_max as f64&&g.units[i].speed!=m.speed{
        g.units[i].speed=m.speed;
        g.mark("haste")
    }
}
