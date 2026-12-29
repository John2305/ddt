use super::*;

// Fruit and false flags are consumed. A real spike stays dangerous but
// remains marked for everyone after its first victim.
fn lose(g: &mut Game, i: usize, j: usize, point: Point) {
    if !g.units[j].alive() || g.failed() || g.reached_door() {
        return;
    }
    let trap = g.units[i].kind.clone();
    if g.motion.plane && point != g.units[j].feet() {
        g.teleport(j, point);
    }
    g.mark(&format!("hit_{trap}"));
    g.emit("trap", Some(i), Some(j), point, json!({"trap":trap}));
    let reason = std::mem::replace(&mut g.cause, trap);
    g.down(j);
    g.cause = reason;
}
fn next_x(g: &Game, i: usize, m: &Move) -> f64 {
    // Keep the original approach to the door reachable even if the
    // party waits until the wall has swept the entire course.
    let limit = g
        .units
        .iter()
        .find(|u| u.kind == "door")
        .map_or(g.ground.span(), |d| {
            d.x - d.status("ran") as f64 * d.value("escape_distance") as f64 / 1000. - m.range
        });
    (g.units[i].x + m.distance).min(limit - g.units[i].width * 0.5)
}
fn warn(g: &mut Game, i: usize, m: &Move) {
    let a = &g.units[i];
    let x = next_x(g, i, m);
    let marks = if x > a.x {
        vec![[x + a.width * 0.5, a.y]]
    } else {
        vec![]
    };
    g.shadows(i, marks)
}
fn sweep(g: &mut Game, i: usize, m: &Move) {
    if g.failed() || g.reached_door() {
        return;
    }
    let from = g.units[i].feet();
    let x = next_x(g, i, m);
    if x > from[0] {
        g.units[i].x = x;
        g.route("push", i, from, m.duration as f64 * DT);
        g.mark("wall_step");
        warn(g, i, m);
    }
    let edge = x + g.units[i].width * 0.5;
    for k in g.seats..g.units.len() {
        if g.units[k].kind == "flag" && g.units[k].x <= edge && g.units[k].status("covered") == 0 {
            g.status(k, "covered", 1);
            g.mark("flag_covered");
        }
    }
    for j in g.living() {
        if g.units[j].x - g.units[j].width * 0.5 <= edge {
            lose(g, i, j, g.units[j].feet());
        }
    }
}
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    let kind = g.units[i].kind.clone();
    match phase {
        Phase::Spawn => {
            let u = &mut g.units[i];
            u.counters
                .insert("trigger_radius".into(), (m.radius * 1000.).round() as i64);
            match kind.as_str() {
                "flag" if u.id == "start" => g.status(i, "active", 1),
                "flag_false" => g.status(i, "against_wind", 1),
                "thorn_wall" => {
                    u.counters
                        .insert("step".into(), (m.distance * 1000.).round() as i64);
                    u.counters
                        .insert("return_gap".into(), (m.range * 1000.).round() as i64);
                    warn(g, i, m);
                }
                "door" => {
                    u.counters.insert(
                        "escape_distance".into(),
                        (m.distance * 1000.).round() as i64,
                    );
                }
                _ => (),
            }
        }
        Phase::Round if kind == "thorn_wall" => sweep(g, i, m),
        Phase::Death if kind == "fruit_down" && g.units[i].status("spent") == 0 => {
            g.mark("fruit_shot")
        }
        Phase::Pass { unit: j, point, .. }
            if j < g.seats && g.units[j].alive() && !g.failed() && !g.reached_door() =>
        {
            let u = &g.units[i];
            let a = &g.units[j];
            let dx = (point[0] - u.x).abs();
            let flight = g.motion.plane && point != a.feet();
            let ground = !flight && (point[1] - u.y).abs() < a.height + g.r().cell;
            match kind.as_str() {
                "thorn_wall" if point[0] - a.width * 0.5 <= u.x + u.width * 0.5 => {
                    lose(g, i, j, point)
                }
                "fruit_down" | "fruit_up"
                    if dx <= m.radius
                        && (if kind == "fruit_down" {
                            point[1] < u.y
                        } else {
                            flight && point[1] > u.y + u.height
                        }) =>
                {
                    let from = u.feet();
                    g.status(i, "spent", 1);
                    g.units[i].y = point[1];
                    g.route("jump", i, from, m.duration as f64 * DT);
                    lose(g, i, j, point);
                    g.down(i);
                }
                "flag"
                    if ground
                        && dx <= m.radius
                        && u.status("active") == 0
                        && u.status("covered") == 0 =>
                {
                    g.status(i, "active", 1);
                    g.mark("checkpoint");
                    g.emit("checkpoint", Some(j), Some(i), g.units[i].feet(), json!({}));
                }
                "flag_false" if ground && dx <= m.radius => {
                    lose(g, i, j, point);
                    g.down(i)
                }
                "spike" if ground && dx <= m.radius => {
                    if !u.visible() {
                        for k in g.seats..g.units.len() {
                            if g.units[k].kind == "spike" && !g.units[k].visible() {
                                g.status(k, "hidden", 0);
                                g.emit(
                                    "reveal",
                                    Some(k),
                                    Some(j),
                                    g.units[k].feet(),
                                    json!({"unit":"spike","reason":"contact","spec":g.data.monsters["spike"]}),
                                );
                            }
                        }
                        g.mark("spike_reveal");
                    }
                    lose(g, i, j, point)
                }
                "door" if ground && dx <= m.radius && u.status("ran") == 0 => {
                    let from = u.feet();
                    let x = (from[0] + m.distance).min(g.ground.span() - u.width * 0.5);
                    let y = g
                        .ground
                        .surface(x, g.ground.top(), u.width)
                        .unwrap_or(from[1]);
                    g.status(i, "ran", 1);
                    g.mark("door_run");
                    [g.units[i].x, g.units[i].y] = [x, y];
                    g.route("walk", i, from, m.duration as f64 * DT);
                }
                "door" if ground && dx <= m.range => {
                    g.add_goal("reach", 1);
                    g.mark("door_reached");
                    g.emit("reach", Some(j), Some(i), point, json!({}));
                }
                _ => (),
            }
        }
        _ => (),
    }
}
