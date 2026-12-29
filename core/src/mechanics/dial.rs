use super::*;

// Lock the footprints now. A ring may advance the attack, but it must
// never move a warning to a new target at the instant of impact.
fn warn(g: &mut Game, i: usize) {
    let next = g.plan(i).0;
    if g.living().is_empty() {
        return;
    }
    let mut marks = vec![g.units[g.nearest(i)].feet()];
    if next.id == "gears" {
        for j in g.living() {
            let p = g.units[j].feet();
            if marks.len() < next.count && marks.iter().all(|v| (p[0] - v[0]).abs() > next.radius) {
                marks.push(p)
            }
        }
        for k in 1..=next.count * 3 {
            if marks.len() >= next.count {
                break;
            }
            let x = k as f64 * g.ground.span() / (next.count * 3 + 1) as f64;
            if marks.iter().all(|v| (x - v[0]).abs() > next.radius * 2.) {
                let y = g
                    .ground
                    .surface(x, g.ground.top(), g.r().cell)
                    .unwrap_or(0.);
                marks.push([x, y]);
            }
        }
        g.mark("gear_warning")
    }
    g.status(i, "reach", (1000. * next.radius).round() as i64);
    g.shadows(i, marks)
}
fn resolve(g: &mut Game, i: usize, m: &Move) {
    let gear = m.id == "gears";
    let mut pending = vec![];
    let start = g.tick;
    for point in g.units[i].shadows.clone() {
        let k = g.motion.paths.len();
        let x = point[0];
        let y = g
            .ground
            .surface(x, g.ground.top(), g.r().cell)
            .unwrap_or(point[1]);
        let from = if gear {
            [x, g.ground.top()]
        } else {
            [g.units[i].x, g.units[i].y + g.units[i].height * 0.65]
        };
        let target = [x, y];
        let duration = if gear {
            (2. * (from[1] - y).max(0.) / g.r().gravity).sqrt()
        } else {
            distance(from, target) / m.speed
        };
        let steps = (duration / DT).round().max(1.) as usize;
        g.tick = start;
        g.emit("fire",Some(i),None,from,json!({"shot":k,"ammo":m.id,"angle":if gear{-90.}else{libm::atan2(y-from[1],(x-from[0]).abs()).to_degrees()},"power":0,"facing":Facing::toward(x-from[0])}));
        let mut points = vec![from];
        for step in 1..=steps {
            let t = step as f64 / steps as f64;
            let p = lerp(from, target, if gear { t * t } else { t });
            points.push(p);
            g.tick += 1;
            g.emit("flight", Some(i), None, p, json!({"shot":k}))
        }
        g.impact(k, target, Hit::Tile);
        g.emit(
            "explosion",
            Some(i),
            None,
            target,
            json!({"shot":k,"ammo":m.id,"radius":m.radius}),
        );
        g.motion.paths.push(Path {
            delay: start,
            points,
            impact: true,
        });
        pending.push((g.tick, target));
    }
    pending.sort_by_key(|(t, _)| *t);
    for (tick, target) in pending {
        g.tick = tick;
        for j in g.living() {
            if (g.units[j].x - target[0]).abs() <= m.radius {
                g.mark(if gear { "gear_hit" } else { "pendulum_hit" });
                g.hurt(j, m.damage, target)
            }
        }
    }
    g.events.sort_by_key(|e| e["tick"].as_u64());
}
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Spawn => {
            g.units[i].counters.insert("dial".into(), 0);
            g.units[i].counters.insert("twelve".into(), m.count as i64);
            warn(g, i)
        }
        Phase::Spent(kind) => {
            let n = g.units[i].value("dial") + 1;
            let ring = n >= m.count as i64;
            g.units[i]
                .counters
                .insert("dial".into(), if ring { 0 } else { n });
            g.mark(&format!("tick_{kind}"));
            g.emit(
                "clock_tick",
                Some(g.current),
                Some(i),
                g.units[i].feet(),
                json!({"action":kind,"value":n,"ring":ring}),
            );
            if ring {
                g.mark("chime");
                g.mark(&format!("chime_{kind}"));
                g.status(i, "immediate", 1);
                let value = g.units[i].status("attack_pct") + (m.scale * 100.).round() as i64;
                g.status(i, "attack_pct", value);
                g.emit(
                    "chime",
                    Some(i),
                    Some(g.current),
                    g.units[i].feet(),
                    json!({"action":kind,"attack_pct":value}),
                );
            }
        }
        Phase::Act if m.id.is_empty() => warn(g, i),
        Phase::Act => resolve(g, i, m),
        Phase::Death => {
            if g.units[i].status("immediate") > 0 {
                g.status(i, "immediate", 0)
            }
            g.shadows(i, vec![])
        }
        _ => (),
    }
}
