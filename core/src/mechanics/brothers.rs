use super::*;

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if g.units[i].role == "object" {
        let value = match phase {
            Phase::Spawn => m.count as i64,
            Phase::Death => 0,
            _ => return,
        };
        for seat in 0..g.seats {
            g.status(seat, &m.id, value);
        }
        return;
    }

    match phase {
        Phase::OtherDown(j) if g.map().targets.contains(&g.units[j].id) => {
            if g.seats == 1 {
                let grace = g
                    .map()
                    .params
                    .get("solo_revive_grace")
                    .copied()
                    .unwrap_or_default();
                g.units[i].due += grace * g.r().delay / g.units[0].speed;
            }
            g.shadows(i, vec![g.units[j].feet()]);
        }
        Phase::Act if m.id == "revive" => revive(g, i, m),
        Phase::Act if !m.kind.is_empty() => raise_totem(g, i, m),
        Phase::Act if m.count > 0 => {
            for _ in 0..m.count {
                if g.living().is_empty() || !g.units[i].alive() {
                    break;
                }
                let delay = g.tick;
                super::throw::apply(g, i, m, Phase::Act);
                if let Some(path) = g.motion.paths.last_mut() {
                    path.delay = delay;
                }
                g.settle();
            }
        }
        _ => {}
    }
}

fn revive(g: &mut Game, i: usize, m: &Move) {
    let Some(j) = g
        .units
        .iter()
        .position(|u| !u.alive() && u.state == "down" && g.map().targets.contains(&u.id))
    else {
        return;
    };
    // Retain the unit ID and move cycle, but never replay missed turns.
    let wake = m.params.get("wake").and_then(Value::as_f64).unwrap_or(1.);
    let due = g.units[i].due + wake * g.r().delay / g.units[j].speed;
    let u = &mut g.units[j];
    u.due = due;
    u.hp = ((u.hp_max as f64 * m.scale).round() as i32).clamp(1, u.hp_max);
    u.state = "alive".into();
    u.next_move.clear();
    u.shadows.clear();
    u.warnings.clear();
    g.effect(
        "revive",
        j,
        json!({"unit":g.units[j].kind, "hp":g.units[j].hp}),
    );
}

fn raise_totem(g: &mut Game, i: usize, m: &Move) {
    if let Some(j) = g.units.iter().position(|u| u.alive() && u.kind == m.kind) {
        let missing = g.units[j].hp_max - g.units[j].hp;
        if missing > 0 {
            g.heal(j, missing);
        }
        return;
    }
    let x = g.units[i].x;
    let inward = (g.ground.span() / 2. - x).signum();
    g.spawn(&m.kind, x + inward * m.distance, String::new());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chamber(seats: usize) -> Game {
        let mut d = Data::load("temple").unwrap();
        d.isolate(3).unwrap();
        let mut g = Game::new(d, false, seats, 31);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        g
    }

    #[test]
    fn either_brother_revives_before_his_third_move() {
        for seats in 1..=3 {
            for side in 0..2 {
                let mut g = chamber(seats);
                let i = seats + side;
                let j = seats + 1 - side;
                g.current = i;
                g.units[i].due = 500.;
                g.units[i].times = 2;
                g.spawn("totem_lock", 19., String::new());
                g.down(j);
                g.intents();
                assert!(!g.cleared());
                assert_eq!(g.units[i].next_move, "revive");
                assert_eq!(g.units[i].shadows, [g.units[j].feet()]);
                g.auto();
                let u = &g.units[j];
                assert_eq!(u.hp, (u.hp_max as f64 * 0.4).round() as i32);
                assert_eq!(u.state, "alive");
                assert!(u.due > 500.);
                assert!(g.units[i].shadows.is_empty());
                assert!(g.events.iter().any(|e| e["kind"] == "revive"
                    && e["target"] == u.id
                    && e["source"] == g.units[i].id
                    && e["hp"] == u.hp));
                g.down(i);
                g.down(j);
                assert!(g.cleared());
                assert!(g.units.last().unwrap().alive());
            }
        }
    }

    #[test]
    fn totems_apply_independently_and_never_stack() {
        let mut g = chamber(3);
        g.status(0, "last_angle", 1);
        g.status(1, "last_angle", 91);
        for (i, kind) in [(3, "totem_heavy"), (4, "totem_lock")] {
            for turns in [2, 5] {
                g.current = i;
                g.units[i].times = turns;
                g.intents();
                assert_eq!(g.actor().next_move, kind);
                g.auto();
                let mut objects = g.units.iter().filter(|u| u.alive() && u.kind == kind);
                let totem = objects.next().unwrap();
                assert!(totem.passive);
                assert_eq!(totem.hp, totem.hp_max);
                assert!(objects.next().is_none());
                g.units.last_mut().unwrap().hp -= 1;
            }
        }
        assert_eq!(g.current, 0);
        assert_eq!(g.actor().stamina, g.actor().stamina_max - 30.);
        assert_eq!(g.units[0].angle_limits(g.r()), [0, 10]);
        assert_eq!(g.units[1].angle_limits(g.r()), [80, 90]);
        assert_eq!(g.units[2].angle_limits(g.r()), g.r().angle);
        let shot = |angle| Action::Shoot {
            facing: Facing::Right,
            angle,
            power: 30,
        };
        assert_eq!(g.act(&shot(11)).unwrap_err(), "angle_lock");
        g.down(5);
        assert_eq!(g.units[0].status("stamina_tax"), 0);
        assert_eq!(g.units[0].angle_limits(g.r()), [0, 10]);
        g.act(&shot(10)).unwrap();
        assert_eq!(g.units[0].status("last_angle"), 11);
        assert_eq!(g.actor().stamina, g.actor().stamina_max);
        g.down(6);
        for u in &g.units[..g.seats] {
            assert_eq!(u.angle_limits(g.r()), g.r().angle);
        }
    }

    #[test]
    fn consecutive_stones_have_distinct_launch_times() {
        let mut g = chamber(3);
        for (i, shots) in [(3, 1), (4, 3)] {
            g.current = i;
            g.auto();
            let launches = g.events.iter().filter(|e| e["kind"] == "fire");
            let ticks: Vec<_> = launches.map(|e| e["tick"].as_u64().unwrap()).collect();
            assert_eq!(ticks.len(), shots);
            assert!(ticks.windows(2).all(|pair| pair[1] > pair[0]));
            let delays: Vec<_> = g.motion.paths.iter().map(|p| p.delay as u64).collect();
            assert_eq!(ticks, delays);
        }
    }
}
