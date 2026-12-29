use super::*;

fn number(m: &Move, key: &str) -> f64 {
    m.params
        .get(key)
        .and_then(Value::as_f64)
        .unwrap_or_default()
}

fn gate(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Before { source, .. } if g.units[source].kind != "cart" => {
            g.pending_damage = 0.;
        }
        Phase::OtherDown(j) if g.units[j].kind == m.kind => {
            g.status(i, "slinger_round", (g.round + m.duration) as i64);
        }
        Phase::Round if g.units[i].status("slinger_round") == (g.round + 1) as i64 => {
            g.status(i, "slinger_round", 0);
            g.spawn(&m.kind, number(m, "ledge"), String::new());
            g.mark("slinger_replaced");
        }
        _ => {}
    }
}

fn cart(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Act if m.id == "haul" => {
            let Some(j) = g.units.iter().position(|u| u.kind == m.kind && u.alive()) else {
                return;
            };
            let door = g.units[j].x - (g.units[i].width + g.units[j].width) * 0.5;
            let _ = g.walk((door - g.units[i].x).min(m.distance));
            if g.units[i].alive() && g.units[i].x + 1e-7 >= door {
                let p = g.units[j].feet();
                g.status(i, "rammed", 1);
                g.emit(
                    "explosion",
                    Some(i),
                    Some(j),
                    p,
                    json!({"ammo":"cart","radius":g.units[i].width}),
                );
                g.hurt(j, m.damage, p);
                g.add_goal("ram", 1);
                g.mark("breach");
                g.down(i);
            }
        }
        Phase::Death => {
            if g.units[i].status("rammed") == 0 {
                g.mark("lost_cart");
            }
            if !g.cleared() && !g.failed() {
                g.spawn("cart", number(m, "home"), String::new());
            }
        }
        _ => {}
    }
}

fn sapling(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    let spec = &g.data.monsters[&g.units[i].kind];
    let max = g.units[i].hp_max;
    let base = spec.height;
    let limit = (m.hp as f64 * max as f64 / spec.hp as f64).round() as i64;
    if matches!(phase, Phase::Spawn | Phase::Round) {
        g.status(i, "heal_limit", limit);
        g.status(i, "heal_left", limit);
    }
    if matches!(phase, Phase::Spawn | Phase::Hit | Phase::Healed) {
        let ratio = g.units[i].hp as f64 / max as f64;
        g.units[i].height = base + number(m, "growth") * ratio;
        g.status(i, "leaves", (number(m, "leaves") * ratio).ceil() as i64);
        if matches!(phase, Phase::Healed) {
            g.mark("water");
        }
    }
}

fn detonate(g: &mut Game, i: usize, j: usize, m: &Move) {
    let p = g.units[i].feet();
    g.emit(
        "explosion",
        Some(i),
        Some(j),
        p,
        json!({"ammo":"mud","radius":m.radius}),
    );
    g.hurt(j, m.damage, p);
    g.mark("mud_blast");
    g.down(i);
}

fn advance(g: &mut Game, i: usize, m: &Move) {
    let Some(target) = g.units.iter().position(|u| u.alive() && u.role == "ally") else {
        return;
    };
    let start = g.units[i].x;
    let dx = g.units[target].x - start;
    let escort = g.units[target].kind == "cart";
    // A player can intercept a charge or stand between a beetle and the seedling.
    let j = if escort || m.id == "gnaw" {
        g.living()
            .into_iter()
            .filter(|&j| {
                let d = g.units[j].x - start;
                (d * dx >= 0. && d.abs() < dx.abs())
                    && (g.units[j].y - g.units[i].y).abs() < g.units[i].height
            })
            .min_by(|&a, &b| {
                (g.units[a].x - start)
                    .abs()
                    .total_cmp(&(g.units[b].x - start).abs())
            })
            .unwrap_or(target)
    } else {
        target
    };
    let radius = (g.units[j].width + g.units[i].width) * 0.5;
    let gap = ((g.units[j].x - start).abs() - radius).max(0.);
    if gap > 0. {
        let _ = g.walk(dx.signum() * gap.min(m.distance));
    }
    if !g.units[i].alive() || (g.units[j].x - g.units[i].x).abs() > radius + m.range {
        return;
    }
    if j != target {
        if escort {
            g.mark("bump");
            g.hurt(j, number(m, "bump"), g.units[i].feet());
            g.push(j, dx.signum() * number(m, "shove"));
        } else {
            g.mark("blocked_beetle");
        }
    } else if m.id == "gnaw" {
        g.mark("leaf_bite");
        g.hurt(j, m.damage, g.units[i].feet());
    } else {
        detonate(g, i, j, m);
    }
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match g.units[i].kind.as_str() {
        "gate" => gate(g, i, m, phase),
        "cart" => cart(g, i, m, phase),
        "sprout" => sapling(g, i, m, phase),
        "beetle" | "mudling" => match phase {
            Phase::Act if !m.id.is_empty() => advance(g, i, m),
            Phase::Pass { unit, .. }
                if g.units[unit].kind == "cart"
                    && g.units[unit].alive()
                    && g.units[i].rect().overlaps(g.units[unit].rect()) =>
            {
                let attack = g.data.monsters[&g.units[i].kind].moves[0].clone();
                detonate(g, i, unit, &attack);
            }
            _ => {}
        },
        _ => {}
    }
}
