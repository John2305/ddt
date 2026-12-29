use super::*;

// Reserve both landing spots before removing the parent. Moving into a
// warning changes the landing spot, never the amount of health inherited.
pub(super) fn preview(g: &Game, i: usize, m: &Move) -> Vec<Point> {
    if m.id != "split" {
        return vec![g.units[g.nearest(i)].feet()];
    }
    let child = &g.data.monsters[&m.kind];
    let half = child.width / 2.;
    let span = g.ground.span();
    let step = half.max(g.r().cell);
    let mut spots: Vec<Point> = Vec::with_capacity(2);
    for side in [-1., 1.] {
        let origin = (g.units[i].x + side * m.distance).clamp(half, span - half);
        let spot = (0..=(span / step).ceil() as usize)
            .flat_map(|k| {
                let dx = side * k as f64 * step;
                [origin + dx, origin - dx]
            })
            .find_map(|x| {
                if !(half..=span - half).contains(&x)
                    || spots.iter().any(|p| (x - p[0]).abs() < child.width - 1e-8)
                {
                    return None;
                }
                let y = g.ground.surface(x, g.ground.top(), child.width)?;
                let body = Rect([x - half, y], [x + half, y + child.height]);
                let occupied = g
                    .units
                    .iter()
                    .enumerate()
                    .any(|(j, u)| j != i && u.alive() && u.rect().overlaps(body));
                (!occupied).then_some([x, y])
            });
        spots.extend(spot);
    }
    spots
}

fn divide(g: &mut Game, i: usize, m: &Move) {
    let spots = preview(g, i, m);
    if spots.len() != 2 {
        return;
    }
    let hp = g.units[i].hp;
    g.status(i, "splitting", 0);
    let previous = std::mem::replace(&mut g.cause, m.id.clone());
    g.down(i);
    g.cause = previous;
    for [x, _] in spots {
        g.spawn_hp(&m.kind, x, String::new(), Some(hp));
    }
}

fn spit(g: &mut Game, i: usize, m: &Move) {
    // Use the actual recipients of the splash, including shield hits, even
    // in headless matches where the event stream is switched off.
    let before: Vec<_> = g
        .living()
        .into_iter()
        .map(|j| (j, g.units[j].hp, g.units[j].shield))
        .collect();
    super::throw::apply(g, i, m, Phase::Act);
    for (j, hp, shield) in before {
        if g.units[j].hp < hp || g.units[j].shield < shield {
            g.mark("hit_spit");
            if g.units[j].alive() {
                g.status(j, "slime", (m.scale * 100.).round() as i64);
                g.mark("slime_applied");
            }
        }
    }
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Hit | Phase::Healed if g.units[i].alive() => {
            let u = &g.units[i];
            let ready = (u.hp as f64) <= m.below * u.hp_max as f64;
            if ready != (u.status("splitting") > 0) {
                g.status(i, "splitting", i64::from(ready));
                if ready {
                    g.mark("split_ready");
                }
            }
            // A later projectile in the same volley can still lower the
            // displayed health of each child or prevent the split entirely.
            g.intents();
        }
        Phase::Death if g.units[i].status("splitting") > 0 => {
            g.status(i, "splitting", 0);
            g.mark("split_prevented");
        }
        Phase::Act if !m.id.is_empty() => {
            g.mark(&format!("{}_{}", g.units[i].kind, m.id));
            match m.id.as_str() {
                "split" => divide(g, i, m),
                "spit" => spit(g, i, m),
                "press" => {
                    let j = g.nearest(i);
                    g.units[i].facing = Facing::toward(g.units[j].x - g.units[i].x);
                    g.mark("hit_press");
                    g.hurt(j, m.damage, g.units[i].feet());
                }
                _ => {}
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chamber(seats: usize) -> Game {
        let mut d = Data::load("tower").unwrap();
        d.isolate(1).unwrap();
        d.dungeon.stages[0].params.clear();
        d.r.box_period = usize::MAX;
        let mut g = Game::new(d, false, seats, 17);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        for player in &mut g.units[..seats] {
            player.boosts.clear();
            player.shield = 0;
        }
        g
    }

    fn lower_to(g: &mut Game, i: usize, hp: i32) {
        let damage = g.units[i].hp - hp;
        g.hurt(i, damage as f64, g.units[i].feet());
        assert_eq!(g.units[i].hp, hp);
    }

    #[test]
    fn immediate_warning_then_both_generations_inherit_at_activation() {
        for seats in 1..=3 {
            let mut g = chamber(seats);
            for (i, child) in [(seats, "glob_mid"), (seats + 1, "glob_small")] {
                let half = g.units[i].hp_max / 2;
                lower_to(&mut g, i, half + 1);
                assert_ne!(g.units[i].next_move, "split");
                lower_to(&mut g, i, half);
                assert_eq!(g.units[i].next_move, "split");
                assert_eq!(g.units[i].next_value, half);
                assert_eq!(g.units[i].next_count, 2);
                assert_eq!(g.units[i].status("splitting"), 1);
                assert!(g.events.iter().any(|e| e["kind"] == "intent"
                    && e["move"] == "split"
                    && e["value"] == half
                    && e["count"] == 2));
                assert!(!g.units.iter().any(|u| u.kind == child));

                if child == "glob_small" {
                    g.units[i].frozen = true;
                    g.current = i;
                    g.auto();
                    assert!(g.units[i].alive() && g.units[i].thaw_guard);
                    assert!(!g.units.iter().any(|u| u.kind == child));
                }
                let hp = half - 37;
                lower_to(&mut g, i, hp);
                assert_eq!(g.units[i].next_value, hp);
                let old_spot = g.units[i].shadows[0];
                g.teleport(0, old_spot);
                g.intents();
                let predicted = g.units[i].shadows.clone();
                assert_eq!(predicted.len(), 2);
                assert!(!predicted.contains(&old_spot));

                let first = g.units.len();
                g.current = i;
                g.auto();
                assert!(!g.units[i].alive() && !g.cleared());
                assert!(g.events.iter().any(|e| e["kind"] == "down"
                    && e["target"] == g.units[i].id
                    && e["cause"] == "split"));
                assert_eq!(g.units.len(), first + 2);
                for (u, at) in g.units[first..].iter().zip(predicted) {
                    assert_eq!(u.kind, child);
                    assert_eq!((u.hp, u.hp_max), (hp, hp));
                    assert_eq!(u.feet(), at);
                    assert!(!u.rect().overlaps(g.units[0].rect()));
                    assert!(g.events.iter().any(|e| e["kind"] == "spawn"
                        && e["source"] == g.units[i].id
                        && e["target"] == u.id
                        && e["unit"] == child
                        && e["hp"] == hp
                        && e["at"] == json!(at)));
                }
            }
            let small = g.units.len() - 1;
            lower_to(&mut g, small, 1);
            assert_ne!(g.units[small].next_move, "split");
            assert_eq!(g.counts.get("split"), Some(&2));
            assert_eq!(g.counts.get("split_ready"), Some(&2));
            assert!(!g.counts.contains_key("split_prevented"));
        }
    }

    #[test]
    fn defeating_the_parent_during_the_warning_prevents_both_spawns() {
        let mut g = chamber(3);
        lower_to(&mut g, 3, 1);
        assert_eq!(g.units[3].next_move, "split");
        lower_to(&mut g, 3, 0);
        assert!(g.cleared());
        assert_eq!(g.units.len(), 4);
        assert_eq!(g.counts.get("split_prevented"), Some(&1));
        assert!(!g.counts.contains_key("split"));
    }

    #[test]
    fn press_includes_two_units_and_spit_only_coats_actual_hits() {
        let mut g = chamber(1);
        let [x, y] = g.units[1].feet();
        g.teleport(0, [x - 2., y]);
        g.intents();
        assert_eq!(g.units[1].next_move, "press");
        let hp = g.units[0].hp;
        let damage = g.units[1].next_value;
        g.current = 1;
        g.auto();
        assert_eq!(g.units[0].hp, hp - damage);
        assert_eq!(g.units[0].status("slime"), 0);
        assert_eq!(g.counts.get("glob_press"), Some(&1));

        g.teleport(0, [x - 4., y]);
        g.intents();
        assert_eq!(g.units[1].next_move, "spit");
        assert_eq!(g.units[1].shadows, [g.units[0].feet()]);
        g.current = 1;
        g.wind = 0.;
        let mut blocked = g.clone();
        blocked.wall([x - 2., y], 0.3, 4.);
        blocked.auto();
        assert_eq!(blocked.units[0].status("slime"), 0);
        assert!(
            blocked
                .events
                .iter()
                .any(|e| e["kind"] == "impact" && e["what"] == "tile")
        );
        assert!(!blocked.counts.contains_key("hit_spit"));

        let mut shielded = g.clone();
        shielded.record_events = false;
        shielded.units[0].shield = 1000;
        shielded.auto();
        assert_eq!(shielded.units[0].hp, g.units[0].hp);
        assert_eq!(shielded.units[0].status("slime"), 30);
        g.auto();
        assert_eq!(g.units[0].status("slime"), 30);
        assert_eq!(g.counts.get("glob_spit"), Some(&1));
        assert_eq!(g.counts.get("hit_spit"), Some(&1));
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "fire" && e["ammo"] == "spit")
        );
        assert!(g.events.iter().any(|e| e["kind"] == "status"
            && e["target"] == "p0"
            && e["status"] == "slime"
            && e["value"] == 30));
    }

    #[test]
    fn only_the_large_glob_resists_ice() {
        for kind in ["glob", "glob_mid", "glob_small"] {
            let mut g = chamber(1);
            let [x, y] = g.units[1].feet();
            g.teleport(0, [x - 4., y]);
            if kind != "glob" {
                g.down(1);
                g.spawn(kind, x, String::new());
            }
            g.wind = 0.;
            g.act(&Action::Item { id: "ice".into() }).unwrap();
            g.act(&Action::Shoot {
                facing: Facing::Right,
                angle: 0,
                power: 100,
            })
            .unwrap();
            let u = g.units.last().unwrap();
            assert!(
                g.events
                    .iter()
                    .any(|e| e["kind"] == "impact" && e["target"] == u.id)
            );
            assert_eq!(u.frozen, kind != "glob");
        }
    }
}
