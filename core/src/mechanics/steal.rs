use super::*;

// A thief carries the identity of the victim, including after that player
// falls. The draft history belongs to the victim, so escape can't reroll it.
fn adjust(g: &mut Game, i: usize, j: usize, id: &str, recover: bool) {
    let r = g.r();
    let a = &g.units[j];
    let speed = r.speed + a.bonus(r, "speed");
    let max = r.stamina + a.bonus(r, "stamina");
    let extra = r.boosts[id].get("planes").copied().unwrap_or(0.) as i32;
    let planes = if recover {
        g.units[i].value("planes") as i32
    } else {
        -extra.min(a.plane_left)
    };
    if !recover {
        g.units[i]
            .counters
            .insert("planes".into(), (-planes) as i64);
    }
    let a = &mut g.units[j];
    a.speed = speed;
    a.stamina_max = max;
    a.stamina = a.stamina.min(max);
    a.plane_left += planes;
}

fn steal(g: &mut Game, i: usize, m: &Move) {
    let nymph = g.units[i].kind == "nymph";
    let a = g.units[i].feet();
    let Some(j) = g
        .living()
        .into_iter()
        .filter(|&j| !nymph || !g.units[j].boosts.is_empty())
        .min_by(|&x, &y| distance(a, g.units[x].feet()).total_cmp(&distance(a, g.units[y].feet())))
    else {
        // No loot remains. A thief with empty pockets still leaves.
        g.status(i, "fleeing", 1);
        return;
    };
    let dx = g.units[j].x - a[0];
    let gap = (dx.abs() - (g.units[j].width + g.units[i].width) / 2.).max(0.);
    if gap > 0. {
        let _ = g.walk(dx.signum() * gap.min(m.distance));
    }
    let a = g.units[i].feet();
    if !g.units[i].alive() || g.units[j].rect().gap(a) > m.range {
        return;
    }
    let mut loot = "stamina".to_string();
    if nymph {
        let k = g.pick(g.units[j].boosts.len());
        loot = g.units[j].boosts.remove(k);
        g.units[j].stolen.push(loot.clone());
        g.units[i].stolen.push(loot.clone());
        adjust(g, i, j, &loot, false);
        g.mark("stole_boost");
    } else {
        g.status(j, "stamina_cap", m.hp as i64);
        g.mark("stole_stamina");
    }
    g.status(i, "victim", (j + 1) as i64);
    g.status(i, "fleeing", 1);
    g.emit("steal", Some(i), Some(j), a, json!({"loot":loot}));
    let x0 = g.units[j].x;
    let w = g.units[i].width;
    let x = if x0 - m.radius >= w * 0.5 {
        x0 - m.radius
    } else {
        x0 + m.radius
    }
    .clamp(w * 0.5, g.ground.span() - w * 0.5);
    let y = g.ground.surface(x, g.ground.top(), w).unwrap_or(a[1]);
    g.teleport(i, [x, y]);
    g.units[i].facing = Facing::Right;
}

fn escape(g: &mut Game, i: usize, m: &Move) {
    let end = g
        .map()
        .params
        .get("stairs_x")
        .copied()
        .unwrap_or(g.ground.span() - g.units[i].width / 2.);
    let gap = end - g.units[i].x;
    if gap > 0. {
        let _ = g.walk(gap.min(m.distance));
    }
    if !g.units[i].alive() || end - g.units[i].x > 1e-6 {
        return;
    }
    let u = &mut g.units[i];
    u.hp = 0;
    u.state = "escaped".into();
    g.effect("escape", i, json!({"hp":0,"stolen":g.units[i].stolen}));
    g.add_goal("escaped", 1);
    g.mark("escaped");
}

fn recover(g: &mut Game, i: usize) {
    if let Some(j) = (g.units[i].status("victim") as usize).checked_sub(1) {
        let loot = if let Some(id) = g.units[i].stolen.pop() {
            g.units[j].stolen.retain(|k| *k != id);
            g.units[j].boosts.push(id.clone());
            adjust(g, i, j, &id, true);
            g.mark("returned_boost");
            id
        } else {
            if g.units[j].status("stamina_cap") > 0 {
                g.status(j, "stamina_cap", 0)
            } else {
                let amount = g.units[j].status("stamina_debt") as f64;
                g.units[j].extra += amount;
                g.status(j, "stamina_debt", 0);
            }
            g.mark("returned_stamina");
            "stamina".into()
        };
        g.emit(
            "recover",
            Some(i),
            Some(j),
            g.units[i].feet(),
            json!({"loot":loot}),
        );
    }
    // A defeated thief always drops its own bonus chest, even if normal
    // timed drops are currently capped.
    let h = g.r().box_size / 2.;
    let x = g.units[i].x;
    let y = g
        .ground
        .surface(x, g.ground.top(), 2. * h)
        .unwrap_or(g.units[i].y)
        + h;
    let k = g.pick(g.r().boxes.len());
    let kind = g.r().boxes.keys().nth(k).unwrap().clone();
    g.place_box(Pickup {
        x,
        y,
        kind,
        rotating: true,
    });
    g.mark("loot_box");
}
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Act if m.id == "flee" => escape(g, i, m),
        Phase::Act if m.id == "pilfer" || m.id == "sap" => steal(g, i, m),
        Phase::Death => recover(g, i),
        _ => (),
    }
}
