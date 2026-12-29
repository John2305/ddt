use super::*;

// Align one column with a different seat each turn. Keep the entire row
// fixed until impact, including when that player dies or flies away.
fn warn(g: &mut Game, i: usize) {
    let next = g.plan(i).0;
    let living = g.living();
    let anchor = if living.is_empty() {
        g.units
            .iter()
            .find(|u| u.id == "start")
            .map_or(g.map().players[0], |u| u.x)
    } else {
        g.units[living[g.units[i].times % living.len()]].x
    };
    let reach = (1000. * next.radius).round() as i64;
    let radius = reach as f64 / 1000.;
    let step = next.distance.max(2. * radius + g.r().width + g.r().cell);
    let left = g.r().width / 2.;
    let right = g.units[i].x - g.units[i].width / 2. - left;
    let n = (g.ground.span() / step).ceil() as i32;
    let mut points = vec![];
    for k in -n..=n {
        let x = anchor + k as f64 * step;
        if x >= left - 1e-8
            && x <= right + 1e-8
            && let Some(y) = g.ground.surface(x, g.ground.top(), g.r().cell)
        {
            points.push([x, y]);
        }
    }
    let up = next.id == "fruit_up";
    for (key, value) in [("plane_lock", i64::from(up)), ("reach", reach)] {
        if g.units[i].status(key) != value {
            g.status(i, key, value);
        }
    }
    g.shadows(i, points);
    if g.record_events
        && let Some(shadow) = g.events.last_mut()
    {
        shadow["move"] = json!(next.id);
        shadow["radius"] = json!(radius);
        shadow["count"] = json!(next.count);
    }
    g.mark("crown_warning");
}

fn resolve(g: &mut Game, i: usize, m: &Move) {
    let marks = g.units[i].shadows.clone();
    let radius = g.units[i].status("reach") as f64 / 1000.;
    let up = m.id == "fruit_up";
    let start = g.tick;
    let mut end = start;
    for n in 0..m.count {
        let delay = start + n * m.duration;
        for &at in &marks {
            let in_lane = |u: &Unit| u.alive() && (u.x - at[0]).abs() <= radius + 1e-8;
            let sky = [at[0], g.ground.top()];
            // Ground fruit hit on the ascent. A miss flies out of view
            // without a second hit coming back down.
            let (from, to, hit) = if !up {
                (sky, at, Hit::Tile)
            } else if let Some(j) = g.units[..g.seats].iter().position(in_lane) {
                (at, [at[0], at[1] + g.units[j].height / 2.], Hit::Body(j))
            } else {
                (at, sky, Hit::Out)
            };
            let seconds = (2. * (to[1] - from[1]).abs() / g.r().gravity).sqrt();
            let steps = (seconds / DT).round().max(1.) as usize;
            let k = g.motion.paths.len();
            let angle = if up { 90. } else { -90. };
            g.tick = delay;
            g.emit(
                "fire",
                Some(i),
                None,
                from,
                json!({"shot":k,"ammo":m.id,"angle":angle,"power":0,"facing":g.units[i].facing}),
            );
            let mut points = vec![from];
            for step in 1..=steps {
                let t = step as f64 / steps as f64;
                let p = lerp(from, to, t * t);
                points.push(p);
                g.tick += 1;
                g.emit("flight", Some(i), None, p, json!({"shot":k}));
            }
            end = end.max(g.tick);
            g.mark("crown_fruit");
            g.impact(k, to, hit);
            let impact = !matches!(hit, Hit::Out);
            g.motion.paths.push(Path {
                delay,
                points,
                impact,
            });
            if impact {
                g.emit(
                    "explosion",
                    Some(i),
                    None,
                    to,
                    json!({"shot":k,"ammo":m.id,"radius":radius}),
                );
                for j in 0..g.seats {
                    if in_lane(&g.units[j]) {
                        g.mark("crown_hit");
                        g.hurt(j, m.damage, to);
                    }
                }
            }
        }
    }
    g.tick = end;
    g.events.sort_by_key(|e| e["tick"].as_u64());
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Spawn | Phase::Act if m.id.is_empty() => warn(g, i),
        // The turn engine skips Act while everyone awaits a respawn.
        Phase::Start if m.id.is_empty() && g.living().is_empty() => warn(g, i),
        Phase::Act => resolve(g, i, m),
        Phase::Death => {
            g.status(i, "plane_lock", 0);
            g.status(i, "reach", 0);
            g.shadows(i, vec![]);
        }
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(seats: usize) -> (Game, usize) {
        let mut d = Data::load("orchard").unwrap();
        d.isolate(2).unwrap();
        d.r.box_period = usize::MAX;
        let mut g = Game::new(d, false, seats, 53);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        for u in &mut g.units[..seats] {
            u.boosts.clear();
            u.shield = 0;
        }
        let boss = g.units.iter().position(|u| u.kind == "crown").unwrap();
        (g, boss)
    }

    fn plane() -> Action {
        Action::Plane {
            facing: Facing::Right,
            angle: 45,
            power: 19,
        }
    }

    #[test]
    fn two_full_cycles_match_their_marks_damage_and_plane_lock() {
        let (mut g, i) = stage(3);
        for u in &mut g.units[..3] {
            u.hp = 50000;
            u.hp_max = 50000;
        }
        for wave in 1..=6 {
            let up = wave % 3 == 0;
            let name = if up { "fruit_up" } else { "fruit_down" };
            let a = &g.units[i];
            assert_eq!(a.next_move, name);
            assert_eq!(g.plane_locked(), up);
            assert_eq!(g.progress()["plane_locked"], up);
            let marks = a.shadows.clone();
            let count = a.next_count;
            let damage = a.next_value;
            let reach = a.status("reach") as f64 / 1000.;
            assert!(marks.len() >= 3 && count > 0 && reach > 0.);
            assert!(
                marks
                    .windows(2)
                    .all(|p| p[1][0] - p[0][0] > 2. * reach + g.r().width)
            );
            let mut acted = [false; 3];
            while g.current != i {
                acted[g.current] = true;
                if up {
                    let stock = g.actor().plane_left;
                    assert_eq!(g.act(&plane()).unwrap_err(), "plane_locked");
                    assert_eq!(g.actor().plane_left, stock);
                }
                g.act(&Action::Skip).unwrap();
            }
            assert!(acted.into_iter().all(|did_act| did_act));
            assert_eq!(g.actor().shadows, marks);
            let hits = g.units[..3]
                .iter()
                .filter(|u| marks.iter().any(|p| (u.x - p[0]).abs() <= reach + 1e-8))
                .count();
            assert!(hits > 0);
            g.auto();
            assert!(
                g.events
                    .windows(2)
                    .all(|e| e[0]["tick"].as_u64() <= e[1]["tick"].as_u64())
            );
            assert_eq!(g.motion.paths.len(), marks.len() * count);
            for (k, path) in g.motion.paths.iter().enumerate() {
                let at = marks[k % marks.len()];
                let first = path.points[0];
                let last = *path.points.last().unwrap();
                assert_eq!(if up { first } else { last }, at);
                assert_eq!(last[1] > first[1], up);
                assert!(g.events.iter().any(|e| e["kind"] == "fire"
                    && e["ammo"] == name
                    && e["shot"] == k
                    && e["tick"] == path.delay));
                assert!(g.events.iter().any(|e| e["kind"] == "impact"
                    && e["shot"] == k
                    && e["tick"] == path.delay + path.points.len() - 1));
            }
            let taken: Vec<_> = g.events.iter().filter(|e| e["kind"] == "damage").collect();
            assert_eq!(taken.len(), hits * count);
            assert!(
                taken
                    .iter()
                    .all(|e| e["warned"] == true && e["value"] == damage)
            );
            let next = &g.units[i];
            assert!(g.events.iter().any(|e| e["kind"] == "shadow"
                && e["move"] == next.next_move
                && e["shadows"] == json!(next.shadows)
                && e["count"] == next.next_count
                && e["radius"] == next.status("reach") as f64 / 1000.));
        }
        assert!(!g.counts.contains_key("unwarned"));
    }

    #[test]
    fn both_ends_of_the_orchard_have_walkable_gaps_during_ground_fruit() {
        for side in [-1., 1.] {
            let (mut g, i) = stage(1);
            g.record_events = false;
            g.units[0].x = if side < 0. {
                g.units[i].x - (g.units[i].width + g.r().width) / 2.
            } else {
                g.r().width / 2.
            };
            g.units[i].times = 2;
            warn(&mut g, i);
            g.intents();
            assert!(g.plane_locked());
            let marks = g.units[i].shadows.clone();
            let reach = g.units[i].status("reach") as f64 / 1000.;
            let dx = side * (reach + g.r().width / 2.);
            g.act(&Action::Walk { dx }).unwrap();
            assert!(marks.iter().all(|p| (g.actor().x - p[0]).abs() > reach));
            assert_eq!(g.units[i].shadows, marks);
            g.act(&Action::Skip).unwrap();
            g.auto();
            assert_eq!(g.units[0].hp, g.units[0].hp_max);
            assert!(!g.plane_locked());
            assert!(g.events.is_empty());
        }
    }

    #[test]
    fn falling_fruit_stays_at_the_launch_site_after_a_plane_escape() {
        let (mut g, i) = stage(1);
        g.wind = 0.;
        let before = g.units[i].shadows.clone();
        assert!(before.contains(&g.actor().feet()));
        g.act(&plane()).unwrap();
        assert_eq!(g.units[i].shadows, before);
        g.act(&Action::Skip).unwrap();
        g.auto();
        assert_eq!(g.units[0].hp, g.units[0].hp_max);
        assert!(!g.counts.contains_key("crown_hit"));
    }

    #[test]
    fn one_life_per_volley_and_a_full_turn_to_escape_after_respawning() {
        let (mut g, i) = stage(1);
        g.units[0].hp = 1;
        g.act(&Action::Skip).unwrap();
        g.auto();
        assert_eq!(g.goal("lives"), 1);
        assert_eq!(g.stats[0].downs, 1);
        assert_eq!(g.current, 0);
        assert_eq!(g.actor().hp, g.actor().hp_max);
        assert!(g.units[i].shadows.contains(&g.actor().feet()));
        let dx = g.units[i].status("reach") as f64 / 1000. + g.r().cell;
        g.act(&Action::Walk { dx }).unwrap();
        while g.current != i {
            g.act(&Action::Skip).unwrap();
        }
        g.auto();
        assert_eq!(g.goal("lives"), 1);
        assert_eq!(g.units[0].hp, g.units[0].hp_max);
    }

    #[test]
    fn empty_party_turn_replans_and_boss_death_cancels_the_lock() {
        let (mut g, i) = stage(1);
        g.down(0);
        g.current = i;
        g.units[i].times = 1;
        g.auto();
        assert!(g.motion.paths.is_empty());
        assert!(g.plane_locked());
        assert_eq!(g.units[i].next_move, "fruit_up");
        assert!(g.units[i].shadows.contains(&g.actor().feet()));
        g.down(i);
        assert!(!g.plane_locked());
        assert_eq!(g.units[i].status("plane_lock"), 0);
        assert!(g.units[i].shadows.is_empty());
    }
}
