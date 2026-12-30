// The two instruments latch the first damaging contact in a volley.
// Resolve it at turn end so forked shells and repeat shots cannot double count.
use super::*;

fn instruments(g: &Game, kind: &str) -> Vec<usize> {
    (g.seats..g.units.len())
        .filter(|&i| g.units[i].kind == kind && g.units[i].alive())
        .collect()
}

fn instrument(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    let kind = &g.units[i].kind;
    match phase {
        Phase::Spawn if m.id == "bell" => {
            let pitch = instruments(g, kind).iter().position(|&j| j == i).unwrap() + 1;
            g.status(i, "pitch", pitch as i64);
        }
        Phase::Spawn => {
            if let [left, right] = instruments(g, kind)[..]
                && i == left
            {
                weights(g, left, right, 1, 3);
            }
        }
        Phase::Before { source, .. } => {
            if source < g.seats
                && !g.motion.plane
                && g.pending_damage.round() > f64::from(g.units[i].shield)
            {
                let first = instruments(g, kind)[0];
                g.units[first]
                    .counters
                    .entry("contact".into())
                    .or_insert(i as i64);
            }
            g.pending_damage = 0.;
        }
        Phase::OtherEnd(j) if j < g.seats => {
            if let Some(hit) = g.units[i].counters.remove("contact") {
                let hit = hit as usize;
                let previous = g.hook_owner.replace(hit);
                if m.id == "pan" {
                    weigh(g, hit, m);
                } else {
                    ring(g, hit, m);
                }
                g.hook_owner = previous;
            }
        }
        _ => {}
    }
}

// The wave or note is the damage source. Credit the triggering player with
// the actual health lost, including the last partial hit.
fn strike(g: &mut Game, target: usize, damage: f64) {
    let before = g.units[target].hp;
    g.hurt(target, damage, g.units[target].feet());
    g.stats[g.current].damage += before - g.units[target].hp;
}

fn weights(g: &mut Game, a: usize, b: usize, x: i64, y: i64) {
    g.status(a, "ballast", x);
    g.status(b, "ballast", y);
    g.status(a, "light_pan", i64::from(x < y));
    g.status(b, "light_pan", i64::from(y < x));
}

fn weigh(g: &mut Game, i: usize, m: &Move) {
    let Some(other) = instruments(g, "tide_pan").into_iter().find(|&j| j != i) else {
        return;
    };
    let n = (g.units[i].status("ballast") + 1).min(4);
    let opposite = g.units[other].status("ballast");
    g.effect("ballast_drop", i, json!({"ballast":n}));
    g.mark("ballast_drop");
    if n != opposite {
        weights(g, i, other, n, opposite);
        return;
    }
    g.effect("ballast_even", i, json!({"ballast":n}));
    g.mark("ballast_even");
    for j in g.seats..g.units.len() {
        if g.units[j].role == "monster" && g.units[j].alive() {
            strike(g, j, m.damage);
        }
    }
    weights(g, i, other, 3, 1);
}

fn score(g: &mut Game, i: usize) {
    let tunes = [123, 132, 213, 231, 312, 321];
    let last = g.units[i].value("melody");
    let mut index = g.pick(if last == 0 { 6 } else { 5 });
    if tunes[index] == last {
        index = 5;
    }
    let tune = tunes[index];
    g.units[i].counters.insert("melody".into(), tune);
    g.status(i, "beat", 0);
    g.status(i, "next_pitch", tune / 100);
}

fn ring(g: &mut Game, i: usize, m: &Move) {
    let Some(&j) = instruments(g, "baton").first() else {
        return;
    };
    let pitch = g.units[i].status("pitch");
    let ok = pitch == g.units[j].status("next_pitch");
    let beat = if ok { g.units[j].status("beat") + 1 } else { 0 };
    g.effect("shell_ring", i, json!({"pitch":pitch,"ok":ok}));
    let sound = match (ok, pitch) {
        (true, 1) => "shell_1",
        (true, 2) => "shell_2",
        (true, 3) => "shell_3",
        _ => "shell_error",
    };
    g.effect(sound, i, json!({}));
    g.mark(sound);
    if ok {
        strike(g, j, m.damage);
    }
    if beat == 3 {
        g.effect("shell_phrase", j, json!({}));
        g.mark("shell_phrase");
        strike(g, j, m.damage * m.scale);
        if g.units[j].alive() {
            score(g, j);
        }
    } else {
        let next = g.units[j].value("melody") / [100, 10, 1][beat as usize] % 10;
        g.status(j, "beat", beat);
        g.status(j, "next_pitch", next);
    }
}

fn light(g: &mut Game, i: usize, lit: bool) {
    g.status(i, "lit", i64::from(lit));
    g.effect(if lit { "lamp_lit" } else { "lamp_out" }, i, json!({}));
}

pub(super) fn sync(g: &mut Game) {
    let Some(lamp) = g
        .units
        .iter()
        .find(|u| u.kind == "harbor_lamp" && u.status("lit") > 0)
    else {
        return;
    };
    let center = lamp.x;
    let reach = lamp.value("reach") as f64 / 1000.;
    for j in g.living() {
        let lit = (g.units[j].x - center).abs() <= reach + 1e-7;
        if g.units[j].status("lamplight") != i64::from(lit)
            || g.units[j].status("mist") != i64::from(!lit)
        {
            g.status(j, "lamplight", i64::from(lit));
            g.status(j, "mist", i64::from(!lit));
            g.effect("lamplight", j, json!({"value":i64::from(lit)}));
        }
    }
}

fn victims(g: &Game, m: &Move) -> Vec<usize> {
    g.living()
        .into_iter()
        .filter(|&j| m.id != "mist_breath" || g.units[j].status("mist") > 0)
        .collect()
}

pub(super) fn targets(g: &Game, m: &Move) -> Vec<Point> {
    victims(g, m)
        .into_iter()
        .map(|j| g.units[j].feet())
        .collect()
}

fn spray(g: &mut Game, m: &Move) {
    for j in victims(g, m) {
        g.hurt(j, m.damage, g.units[j].feet());
    }
    if m.id == "mist_breath"
        && let [a, b] = instruments(g, "harbor_lamp")[..]
    {
        let (old, new) = if g.units[a].status("lit") > 0 {
            (a, b)
        } else {
            (b, a)
        };
        light(g, old, false);
        light(g, new, true);
        sync(g);
    }
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match (m.id.as_str(), phase) {
        ("bell" | "pan", _) => instrument(g, i, m, phase),
        ("score", Phase::Spawn) => score(g, i),
        ("score" | "shell_guard", Phase::Before { source, .. }) if source < g.seats => {
            g.pending_damage *= m.scale;
        }
        ("lamp", Phase::Spawn) => {
            g.units[i]
                .counters
                .insert("reach".into(), (m.radius * 1000.).round() as i64);
            if instruments(g, "harbor_lamp").first() == Some(&i) {
                light(g, i, true);
            }
        }
        ("fog", Phase::Before { source, .. })
            if source < g.seats && g.units[source].status("lamplight") == 0 =>
        {
            g.pending_damage *= m.scale;
        }
        ("fog", Phase::Hit)
            if g.units[i].alive()
                && g.units[i].hp <= g.units[i].hp_max / 2
                && g.units[i].status("rage") == 0 =>
        {
            g.status(i, "rage", 1);
            g.status(i, "attack_pct", m.count as i64);
            g.mark("whale_rage");
        }
        ("downbeat" | "mist_breath" | "tail_wave", Phase::Act) => spray(g, m),
        _ => {}
    }
}
