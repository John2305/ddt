use super::*;

// Before runs ahead of rounding and shield absorption. The jar also
// checks this before it cancels the impact to stay intact.
fn damaging(g: &Game, i: usize) -> bool {
    g.pending_damage.round() > f64::from(g.units[i].shield)
}

// Only the current lamp can pass the wick. Wait for the end of a shot
// before selecting a successor, even if its first shell broke the lamp.
fn light(g: &mut Game, previous: Option<usize>) {
    let lamps: Vec<_> = (g.seats..g.units.len())
        .filter(|&j| {
            let u = &g.units[j];
            u.alive() && matches!(u.kind.as_str(), "wick_cat" | "wick_heron" | "wick_toad")
        })
        .collect();
    if lamps.is_empty()
        || previous.is_none() && lamps.iter().any(|&j| g.units[j].status("wick") > 0)
    {
        return;
    }
    let choices: Vec<_> = lamps.into_iter().filter(|&j| Some(j) != previous).collect();
    if choices.is_empty() {
        return;
    }
    if let Some(j) = previous {
        g.status(j, "wick", 0);
    }
    let next = choices[g.pick(choices.len())];
    g.status(next, "wick", 1);
    g.mark("wick_light");
}

fn wick(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    let lit = g.units[i].status("wick") > 0;
    match phase {
        Phase::Spawn => light(g, None),
        Phase::Before { .. } if !lit => {
            g.pending_damage *= m.scale;
            g.mark("wick_dim");
        }
        Phase::Before { source, .. }
            if source < g.seats && !g.motion.plane && damaging(g, i) =>
        {
            g.units[i].counters.insert("wick_hit".into(), 1);
        }
        Phase::Death if lit => {
            g.units[i].counters.remove("wick_hit");
            g.status(i, "wick", 0);
            // A landing can break a lamp without ending the player's turn.
            if g.motion.plane {
                light(g, None);
            }
        }
        Phase::OtherEnd(j) if j < g.seats => {
            if g.units[i].counters.remove("wick_hit").is_some() {
                light(g, Some(i));
            } else if !lit {
                // Recover the light if a volley killed its original owner.
                light(g, None);
            }
        }
        _ => {}
    }
}

// A volley can splash both the jar and the elephant. All hits use the
// previous reserve. A refill takes effect after spending the old drop.
fn glaze(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    let drops = g.units[i].status("glaze");
    match phase {
        Phase::Spawn => {
            g.units[i].counters.insert("glaze_max".into(), m.count as i64);
        }
        Phase::Death => {
            g.units[i].counters.remove("glaze_hit");
            g.units[i].counters.remove("glaze_fill");
        }
        Phase::Before { source, .. } => {
            if drops == 0 || g.motion.plane || source >= g.seats {
                g.pending_damage *= m.scale;
                g.mark("glaze_dry");
            } else if damaging(g, i) {
                g.units[i].counters.insert("glaze_hit".into(), 1);
            }
        }
        Phase::OtherEnd(j) if j < g.seats => {
            if g.units[i].counters.remove("glaze_hit").is_some() {
                g.mark("glaze_spent");
                g.status(i, "glaze", drops - 1);
            }
            if g.units[i].counters.remove("glaze_fill").is_some() {
                g.mark("glaze_refill");
                g.status(i, "glaze", m.count as i64);
            }
        }
        _ => {}
    }
}

fn stoke(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    let high = g.units[i].status("stoke") > 0;
    match phase {
        Phase::Spawn => {
            for key in ["soft_max", "hard_min"] {
                g.units[i].counters.insert(key.into(), m.params[key].as_i64().unwrap());
            }
            g.status(i, "stoke", 0);
        }
        Phase::Fired { source, power, .. } if source < g.seats => {
            let u = &mut g.units[i];
            let matched = if high {
                i64::from(power) >= u.value("hard_min")
            } else {
                i64::from(power) <= u.value("soft_max")
            };
            if matched {
                u.counters.insert("stoke_match".into(), 1);
            }
        }
        Phase::Before { source, .. } => {
            if source < g.seats && !g.motion.plane && g.units[i].value("stoke_match") > 0 {
                if damaging(g, i) {
                    g.units[i].counters.insert("stoke_hit".into(), 1);
                }
            } else {
                g.pending_damage *= m.scale;
                g.mark("stoke_miss");
            }
        }
        Phase::Death => {
            g.units[i].counters.remove("stoke_match");
            g.units[i].counters.remove("stoke_hit");
        }
        Phase::OtherEnd(j) if j < g.seats => {
            g.units[i].counters.remove("stoke_match");
            if g.units[i].counters.remove("stoke_hit").is_some() {
                g.mark(if high { "stoke_hard" } else { "stoke_soft" });
                g.status(i, "stoke", i64::from(!high));
            }
        }
        _ => {}
    }
}

// Re-evaluate the target positions on each intent, even after a walk
// that leaves the player free to keep moving or fire.
pub(super) fn draft_targets(g: &Game) -> Vec<Point> {
    g.living().iter().map(|&j| g.units[j].feet()).collect()
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match m.id.as_str() {
        "wick" => wick(g, i, m, phase),
        "glaze" => glaze(g, i, m, phase),
        "jar" => {
            if let Phase::Before { source, .. } = phase {
                if source < g.seats
                    && !g.motion.plane
                    && damaging(g, i)
                    && let Some(u) = g
                        .units
                        .iter_mut()
                        .find(|u| u.alive() && u.kind == "bisque_elephant")
                {
                    u.counters.insert("glaze_fill".into(), 1);
                }
                g.pending_damage = 0.;
            }
        }
        "stoke" => stoke(g, i, m, phase),
        "kiln_draft" if matches!(phase, Phase::Act) => {
            for j in g.living() {
                g.hurt(j, m.damage, g.units[j].feet());
            }
        }
        _ => {}
    }
}
