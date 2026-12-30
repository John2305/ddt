use super::*;

fn setup(g: &mut Game, i: usize, m: &Move) {
    let scaled = |key: &str, base: i32| {
        let party = ["solo", "duo", "trio"][g.seats - 1];
        g.map()
            .params
            .get(&format!("{party}_{key}"))
            .copied()
            .unwrap_or(base as f64)
            .round() as i64
    };
    let moves = &g.data.monsters[&g.units[i].kind].moves;
    let shield = moves.iter().find(|a| a.id == "harden").map_or(0, |a| a.hp);
    let barrage = moves.iter().find(|a| a.id == "barrage");
    let counters = [
        ("damage_cap", scaled("cap", m.hp).max(1)),
        ("reflect", g.incoming(i, m.damage).round() as i64),
        ("harden_shield", scaled("shield", shield).max(0)),
        ("barrage_target", 0),
        ("barrage_count", barrage.map_or(0, |a| a.count as i64)),
        (
            "barrage_radius",
            barrage.map_or(0, |a| (a.radius * 1000.).round() as i64),
        ),
    ];
    for (key, value) in counters {
        g.units[i].counters.insert(key.into(), value);
    }
    let cap = g.units[i].value("damage_cap");
    limit(g, i, cap);
}

fn limit(g: &mut Game, i: usize, left: i64) {
    let a = &mut g.units[i];
    a.counters.insert("damage_left".into(), left);
    let data = json!({
        "damage_cap":a.value("damage_cap"), "damage_left":left, "reflect":a.value("reflect")
    });
    g.effect("heart_limit", i, data);
}

fn reflect(g: &mut Game, shooter: usize, damage: f64) {
    if shooter >= g.seats {
        return;
    }
    // The hook owner remains the Heart, even when this was the killing shot.
    g.mark("heart_reflect");
    let cause = std::mem::replace(&mut g.cause, "heart_reflect".into());
    g.hurt(shooter, damage, g.units[shooter].feet());
    g.cause = cause;
}

fn beat(g: &mut Game, i: usize, m: &Move) {
    let y = g.units[i].y;
    let ticks = 2 * m.duration;
    for k in 1..=ticks {
        let from = g.units[i].feet();
        let t = k as f64 / ticks as f64;
        g.units[i].y = y + m.distance * 4. * t * (1. - t);
        g.route("float", i, from, DT);
    }
}

fn warn(g: &mut Game, i: usize, m: &Move) {
    let living = g.living();
    if living.is_empty() {
        return;
    }
    let j = living[g.pick(living.len())];
    let at = g.units[j].feet();
    g.units[i]
        .counters
        .insert("barrage_target".into(), j as i64 + 1);
    g.shadows(i, vec![at]);
    if g.record_events
        && let Some(shadow) = g.events.last_mut()
    {
        shadow["target"] = json!(g.units[j].id);
        shadow["radius"] = json!(m.radius);
        shadow["count"] = json!(m.count);
    }
    g.mark("heart_warning");
}

fn clear_warning(g: &mut Game, i: usize) {
    g.units[i].counters.insert("barrage_target".into(), 0);
    if !g.units[i].shadows.is_empty() {
        g.shadows(i, vec![]);
    }
}

fn barrage(g: &mut Game, i: usize, m: &Move) {
    // Reuse the vertical flight but give each spike a separate launch, impact
    // and hit. The lane stays fixed even if the marked player has fallen.
    let Some(&at) = g.units[i].shadows.first() else {
        return;
    };
    let [x, y] = at;
    let in_lane = |u: &Unit| (u.x - x).abs() + 1e-8 < m.radius;
    if let Some(target) = (g.units[i].value("barrage_target") as usize).checked_sub(1)
        && g.units[target].alive()
        && !in_lane(&g.units[target])
    {
        g.mark("heart_dodge");
    }
    let from = [x, g.ground.top()];
    let power = m.speed / g.r().velocity;
    let mut flight = Flight::new(g.r(), from, 1., -90., power, 0.);
    let mut points = vec![from];
    while flight.p[1] > y {
        points.push([x, flight.advance()[1].max(y)]);
    }
    let start = g.tick;
    for n in 0..m.count {
        let delay = start + n * m.duration;
        let k = g.motion.paths.len();
        g.tick = delay;
        g.emit(
            "fire",
            Some(i),
            None,
            from,
            json!({"shot":k,"ammo":m.id,"angle":-90.,"power":power,"facing":g.units[i].facing}),
        );
        for &p in points.iter().skip(1) {
            g.tick += 1;
            g.emit("flight", Some(i), None, p, json!({"shot":k}));
        }
        g.motion.paths.push(Path {
            delay,
            points: points.clone(),
            impact: true,
        });
        g.impact(k, at, Hit::Tile);
        g.emit(
            "explosion",
            Some(i),
            None,
            at,
            json!({"shot":k,"ammo":m.id,"radius":m.radius}),
        );
        g.mark("heart_spike");
        for j in g.living() {
            if in_lane(&g.units[j]) {
                g.mark("heart_spike_hit");
                g.hurt(j, m.damage, at);
            }
        }
    }
    g.events.sort_by_key(|e| e["tick"].as_u64());
    clear_warning(g, i);
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Spawn => setup(g, i, m),
        Phase::Start if m.id.is_empty() => {
            let cap = g.units[i].value("damage_cap");
            limit(g, i, cap);
            beat(g, i, m);
        }
        Phase::Before { source, .. } => {
            let a = &mut g.units[i];
            let room = a.value("damage_left") + a.shield as i64;
            // Keep these two fields only until the post-hit hook, so shield
            // absorption and rounding use the combat engine's actual result.
            a.counters.insert("before_hp".into(), a.hp as i64);
            a.counters.insert("before_source".into(), source as i64);
            if g.pending_damage.round() > room as f64 {
                g.pending_damage = room as f64;
                g.mark("heart_capped");
            }
        }
        Phase::Hit => {
            let a = &mut g.units[i];
            let hp = a.counters.remove("before_hp").unwrap();
            let source = a.counters.remove("before_source").unwrap() as usize;
            let spent = hp - a.hp as i64;
            if spent > 0 && a.alive() {
                let left = a.value("damage_left") - spent;
                limit(g, i, left);
            }
            if !g.motion.plane {
                reflect(g, source, m.damage);
            }
        }
        Phase::Ice(source) | Phase::HealShot(source) => reflect(g, source, m.damage),
        Phase::Act if m.id == "heartbeat" => {
            for j in g.living() {
                g.hurt(j, m.damage, g.units[j].feet());
            }
            let next = g.plan(i).0;
            if next.id == "barrage" {
                warn(g, i, &next);
            }
        }
        Phase::Act if m.id == "barrage" => barrage(g, i, m),
        Phase::Act if m.id == "harden" => {
            let shield = g.units[i].value("harden_shield") as i32;
            g.units[i].shield += shield;
            g.effect(
                "shield",
                i,
                json!({"value":shield,"shield":g.units[i].shield}),
            );
        }
        Phase::Death => {
            clear_warning(g, i);
            limit(g, i, 0);
        }
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(seats: usize) -> Game {
        let mut d = Data::load("tower").unwrap();
        d.isolate(4).unwrap();
        d.r.box_period = usize::MAX;
        let mut g = Game::new(d, false, seats, 39);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        for u in &mut g.units[..seats] {
            u.boosts.clear();
            u.shield = 0;
        }
        g
    }

    fn activate(g: &mut Game, id: &str) {
        g.current = g.seats;
        g.intents();
        assert_eq!(g.actor().next_move, id);
        let from = g.actor().feet();
        g.auto();
        assert_eq!(g.units[g.seats].feet(), from);
        assert!(
            g.events
                .windows(2)
                .all(|pair| { pair[0]["tick"].as_u64() <= pair[1]["tick"].as_u64() })
        );
    }

    fn shoot_up(g: &mut Game, items: &[&str]) {
        g.wind = 0.;
        g.units[0].x = g.units[g.seats].x;
        // Isolate reflection from friendly healing splash.
        g.units[g.seats].y = g.units[0].y + 2.;
        for &id in items {
            g.act(&Action::Item { id: id.into() }).unwrap();
        }
        g.act(&Action::Shoot {
            facing: Facing::Right,
            angle: 90,
            power: 80,
        })
        .unwrap();
    }

    #[test]
    fn cap_is_shared_and_debited_only_for_hp_after_rounding_and_shields() {
        let mut g = stage(3);
        let cap = g.units[3].value("damage_cap");
        let at = g.units[3].feet();
        let hp = g.units[3].hp;
        g.units[3].shield = 84;
        g.hurt(3, 50.4, at);
        assert_eq!(g.units[3].shield, 34);
        assert_eq!(g.units[3].value("damage_left"), cap);
        g.hurt(3, 66.7, at);
        assert_eq!(g.units[3].shield, 0);
        assert_eq!(g.units[3].value("damage_left"), cap - 33);
        g.current = 1;
        g.hurt(3, 5000., at);
        g.current = 2;
        g.hurt(3, 100., at);
        assert_eq!(g.units[3].value("damage_left"), 0);
        assert_eq!(hp - g.units[3].hp, cap as i32);
        assert_eq!(g.stats[0].damage, 33);
        assert_eq!(g.stats[1].damage, cap as i32 - 33);
        assert_eq!(g.stats[2].damage, 0);
        assert_eq!(g.counts["heart_capped"], 2);
        assert_eq!(g.counts["heart_reflect"], 4);
        activate(&mut g, "heartbeat");
        assert_eq!(g.units[3].value("damage_left"), cap);
        assert!(g.events.iter().any(|e| e["kind"] == "heart_limit"
            && e["damage_left"] == cap
            && e["damage_cap"] == cap));
    }

    #[test]
    fn six_capped_shells_still_reflect_six_times_without_recording() {
        let mut g = stage(1);
        g.record_events = false;
        let hp = g.units[0].hp;
        let reflected = g.units[1].value("reflect") as i32;
        let boss_hp = g.units[1].hp;
        limit(&mut g, 1, 0);
        shoot_up(&mut g, &["double", "fork"]);
        assert_eq!(g.motion.paths.len(), 6);
        assert_eq!(g.counts["heart_reflect"], 6);
        assert_eq!(g.units[0].hp, hp - 6 * reflected);
        assert_eq!(g.units[1].hp, boss_hp);
        assert_eq!(g.stats[0].damage, 0);
        assert!(g.events.is_empty());
    }

    #[test]
    fn direct_ice_and_healing_hits_reflect_without_freezing_or_spending_hp() {
        for id in ["ice", "heal"] {
            let mut g = stage(1);
            let hp = g.units[0].hp;
            let reflected = g.units[1].value("reflect") as i32;
            shoot_up(&mut g, &[id]);
            assert_eq!(g.units[0].hp, hp - reflected);
            assert_eq!(g.units[1].hp, g.units[1].hp_max);
            assert!(!g.units[1].frozen);
            assert_eq!(
                g.units[1].value("damage_left"),
                g.units[1].value("damage_cap")
            );
        }
    }

    #[test]
    fn final_hit_can_down_the_shooter_and_clears_the_pending_barrage() {
        let mut g = stage(1);
        activate(&mut g, "heartbeat");
        assert_eq!(g.units[1].shadows.len(), 1);
        g.units[0].hp = 1;
        g.units[1].hp = 1;
        shoot_up(&mut g, &[]);
        assert_eq!(g.result, Some(1));
        assert_eq!(g.stats[0].damage, 1);
        assert_eq!(g.counts["down_heart_reflect"], 1);
        assert_eq!(g.units[1].value("damage_left"), 0);
        assert_eq!(g.units[1].value("barrage_target"), 0);
        assert!(g.units[1].shadows.is_empty());
        for (source, target, cause) in [("boss", "p0", "heart_reflect"), ("p0", "boss", "shell")] {
            assert!(g.events.iter().any(|e| e["kind"] == "down"
                && e["source"] == source
                && e["target"] == target
                && e["cause"] == cause));
        }
    }

    #[test]
    fn marked_lane_does_not_track_walkers_or_planes() {
        for dodge in [
            Action::Walk { dx: 1.5 },
            Action::Plane {
                facing: Facing::Right,
                angle: 45,
                power: 24,
            },
        ] {
            let mut g = stage(1);
            let marked = g.units[0].feet();
            activate(&mut g, "heartbeat");
            assert_eq!(g.units[1].value("barrage_target"), 1);
            assert_eq!(g.units[1].value("barrage_radius"), 1500);
            assert_eq!(g.units[1].next_count, 12);
            assert!(g.events.iter().any(|e| e["kind"] == "shadow"
                && e["target"] == "p0"
                && e["radius"] == 1.5
                && e["count"] == 12));
            assert!(
                g.events
                    .iter()
                    .any(|e| e["kind"] == "float" && e["at"][1].as_f64().unwrap() > g.units[1].y)
            );
            g.wind = 0.;
            g.act(&dodge).unwrap();
            assert!((g.units[0].x - marked[0]).abs() >= 1.5 - 1e-8);
            assert_eq!(g.units[1].shadows, [marked]);
            let hp = g.units[0].hp;
            activate(&mut g, "barrage");
            assert_eq!(g.units[0].hp, hp);
            assert_eq!(g.counts["heart_dodge"], 1);
            assert_eq!(g.counts["heart_spike"], 12);
            assert_eq!(g.motion.paths.len(), 12);
            for path in &g.motion.paths {
                assert_eq!(path.points.last(), Some(&marked));
            }
            assert!(g.units[1].shadows.is_empty());
            assert_eq!(g.units[1].value("barrage_target"), 0);
        }
    }

    #[test]
    fn party_limits_intents_and_twelve_separate_warned_hits_match_the_cycle() {
        for seats in 1..=3 {
            let mut g = stage(seats);
            let cap = g.units[seats].value("damage_cap") as i32;
            let shield = g.units[seats].value("harden_shield") as i32;
            let pulse = g.units[seats].next_value;
            let targets = g.units[..seats].iter().map(Unit::feet).collect::<Vec<_>>();
            assert_eq!(g.units[seats].shadows, targets);
            assert_eq!(cap, [450, 720, 900][seats - 1]);
            assert_eq!(shield, [180, 300, 400][seats - 1]);
            for u in &mut g.units[..seats] {
                u.x = 6.;
                u.hp = 3000;
                u.hp_max = 3000;
            }
            activate(&mut g, "heartbeat");
            assert!(g.units[..seats].iter().all(|u| u.hp == 3000 - pulse));
            assert_eq!(g.units[seats].shadows.len(), 1);
            assert_eq!(
                g.events.iter().filter(|e| e["kind"] == "damage" && e["warned"] == true).count(),
                seats
            );
            let spike = g.units[seats].next_value;
            if seats > 1 {
                g.units[1].x += 1.49;
            }
            activate(&mut g, "barrage");
            assert_eq!(g.counts["heart_spike_hit"], 12 * seats);
            assert!(
                g.units[..seats]
                    .iter()
                    .all(|u| u.hp == 3000 - pulse - 12 * spike)
            );
            let hits: Vec<_> = g.events.iter().filter(|e| e["kind"] == "damage").collect();
            assert_eq!(hits.len(), 12 * seats);
            assert!(
                hits.iter()
                    .all(|e| e["warned"] == true && e["value"] == spike)
            );
            for n in 1..12 {
                assert!(hits[(n - 1) * seats]["tick"].as_u64() < hits[n * seats]["tick"].as_u64());
            }
            assert_eq!(g.units[seats].next_value, shield);
            activate(&mut g, "harden");
            assert_eq!(g.units[seats].shield, shield);
            assert_eq!(g.units[seats].next_move, "heartbeat");
            let targets = g.units[..seats].iter().map(Unit::feet).collect::<Vec<_>>();
            assert_eq!(g.units[seats].shadows, targets);
            assert!(
                g.events
                    .iter()
                    .any(|e| e["kind"] == "shield" && e["value"] == shield)
            );
            assert!(!g.counts.contains_key("unwarned"));
        }
    }
}
