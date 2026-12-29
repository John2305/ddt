use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    let pct = match phase {
        Phase::Act if m.id == "chant" => {
            g.add_goal("chants", 1);
            (m.scale * g.goal("chants") as f64 * 100.).round() as i64
        }
        Phase::Death if !g.units.iter().any(|u| u.alive() && u.kind == "chanter") => {
            g.goals.remove("chants");
            g.mark("chant_cleared");
            0
        }
        _ => return,
    };
    let first = g
        .living()
        .into_iter()
        .map(|j| g.units[j].due)
        .min_by(f64::total_cmp);
    let mut rising = vec![];
    for j in g.seats..g.units.len() {
        if g.units[j].alive() && g.units[j].team == g.units[i].team {
            if g.units[j].kind == "warden" && g.units[j].next_value <= 400 {
                rising.push(j);
            }
            g.status(j, "attack_pct", pct)
        }
    }
    g.intents();
    // Crossing the heavy-hit threshold must not take away the last
    // chance to walk or fly out of reach before the first big swing.
    if let Some(first) = first {
        for j in rising {
            if g.units[j].next_value > 400 {
                g.units[j].due = g.units[j].due.max(first)
            }
        }
    }
}
