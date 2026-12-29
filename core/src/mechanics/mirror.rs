use super::*;

// One record per Shoot action, even for a delayed or forked volley. The
// public seat number is one-based so an empty slot can use the usual zero.
struct Shot {
    source: usize,
    angle: i32,
    power: i32,
    items: Vec<String>,
}

impl Shot {
    fn harmless(&self) -> bool {
        self.items
            .iter()
            .any(|id| matches!(id.as_str(), "heal" | "ice"))
    }

    fn read(g: &Game, i: usize, slot: &str) -> Option<Self> {
        let get = |key: &str| g.units[i].status(&format!("{slot}_{key}"));
        let source = usize::try_from(get("source") - 1).ok()?;
        let mut items = vec![];
        for id in g.r().items.keys() {
            items.extend(std::iter::repeat_n(id.clone(), get(id) as usize));
        }
        Some(Self {
            source,
            angle: get("angle") as i32,
            power: get("power") as i32,
            items,
        })
    }
}

fn store(g: &mut Game, i: usize, slot: &str, shot: Option<&Shot>) {
    let mut values = vec![
        ("source".to_owned(), shot.map_or(0, |s| s.source as i64 + 1)),
        ("angle".to_owned(), shot.map_or(0, |s| s.angle as i64)),
        ("power".to_owned(), shot.map_or(0, |s| s.power as i64)),
    ];
    for id in g.r().items.keys() {
        let n = shot.map_or(0, |s| s.items.iter().filter(|&v| v == id).count());
        values.push((id.clone(), n as i64));
    }
    for (field, value) in values {
        let key = format!("{slot}_{field}");
        if g.units[i].status(&key) != value {
            g.status(i, &key, value);
        }
    }
}

// Test the central shell against actual wind, terrain and intervening
// bodies. Start near the original power, then try every legal integer if
// needed. Even an impossible angle must be honoured.
fn aim(g: &Game, shot: &Shot) -> i32 {
    let r = g.r();
    let u = g.actor();
    let from = [u.x, u.y + r.origin];
    let target = g.units[shot.source].rect();
    let mut powers: Vec<_> = (r.power[0]..=r.power[1]).collect();
    powers.sort_unstable_by_key(|&p| ((p - shot.power).abs(), p));
    let mut best = (f64::INFINITY, shot.power);
    for power in powers {
        let mut f = Flight::new(
            r,
            from,
            u.facing.sign(),
            shot.angle as f64,
            power as f64,
            u.wind(r, g.wind),
        );
        loop {
            let p = f.p;
            let q = f.advance();
            if let Some((at, hit)) = trace(&g.ground, &g.units, &g.boxes, g.current, p, q, r) {
                if matches!(hit, Hit::Body(j) if j == shot.source) {
                    return power;
                }
                let d = target.gap(at);
                if !matches!(hit, Hit::Out) && d < best.0 {
                    best = (d, power);
                }
                break;
            }
        }
    }
    best.1
}

fn launch(g: &mut Game, i: usize, shot: Shot) {
    g.units[i].facing = Facing::toward(g.units[shot.source].x - g.units[i].x);
    let power = aim(g, &shot);
    g.status(i, "mirror_harmless", i64::from(shot.harmless()));
    g.units[i].items = shot.items;
    g.mark(if g.actor().count("heal") > 0 {
        "mirror_heal"
    } else if g.actor().count("ice") > 0 {
        "mirror_ice"
    } else {
        "mirror_shell"
    });

    // fire() starts a fresh volley. Keep both volleys on the same action
    // timeline and give each shell a unique index in motion and events.
    let mut paths = std::mem::take(&mut g.motion.paths);
    let first = g.events.len();
    let at = g.tick;
    g.fire(shot.angle, power, false);
    for e in &mut g.events[first..] {
        if let Some(k) = e["shot"].as_u64() {
            e["shot"] = json!(paths.len() + k as usize);
        }
        if e["kind"] == "fire" {
            e["target"] = json!(g.units[shot.source].id);
        }
    }
    for path in &mut g.motion.paths {
        path.delay += at;
    }
    paths.append(&mut g.motion.paths);
    g.motion.paths = paths;
    g.units[i].items.clear();
}

fn reply(g: &mut Game, i: usize, m: &Move, mut shot: Option<Shot>) {
    if shot.as_ref().is_some_and(Shot::harmless) && g.units[i].status("mirror_harmless") > 0 {
        g.mark("mirror_substitute");
        shot = Shot::read(g, i, "attack");
    }
    if let Some(shot) = shot.filter(|s| g.units[s.source].alive()) {
        launch(g, i, shot);
    } else {
        let stone = Move {
            id: "mirror_stone".into(),
            damage: m.damage,
            ..Move::default()
        };
        g.mark(&stone.id);
        g.status(i, "mirror_harmless", 0);
        let at = g.tick;
        super::throw::apply(g, i, &stone, Phase::Act);
        if let Some(p) = g.motion.paths.last_mut() {
            p.delay = at;
        }
        g.settle();
    }
}

fn warn(g: &mut Game, i: usize, m: &Move) {
    let mut points: Vec<Point> = vec![];
    for j in g.living() {
        let p = g.units[j].feet();
        if points.len() < m.count && points.iter().all(|q| (q[0] - p[0]).abs() > m.radius) {
            points.push(p);
        }
    }
    // Fill unused lanes in solo/duo and when several people stand together.
    let lanes = 2 * m.count + 1;
    let mut free: Vec<_> = (0..lanes)
        .map(|k| (k as f64 + 0.5) * g.ground.span() / lanes as f64)
        .filter(|x| points.iter().all(|p| (x - p[0]).abs() > 2. * m.radius))
        .collect();
    while points.len() < m.count && !free.is_empty() {
        let x = free.swap_remove(g.pick(free.len()));
        let y = g
            .ground
            .surface(x, g.ground.top(), g.r().cell)
            .unwrap_or(0.);
        points.push([x, y]);
    }
    g.shadows(i, points);
    g.mark("mirror_warning");
}

fn collapse(g: &mut Game, i: usize, m: &Move) {
    let start = g.tick;
    let mut impacts = vec![];
    // The marked columns stay fixed even if a player moves or digs.
    for [x, y] in g.units[i].shadows.clone() {
        let y = g.ground.surface(x, g.ground.top(), g.r().cell).unwrap_or(y);
        let from = [x, g.ground.top()];
        let k = g.motion.paths.len();
        g.tick = start;
        g.emit(
            "fire",
            Some(i),
            None,
            from,
            json!({"shot":k,"ammo":m.id,"angle":-90.,"power":0,"facing":g.units[i].facing}),
        );
        let mut f = Flight::new(g.r(), from, 1., 0., 0., 0.);
        let mut points = vec![from];
        while f.p[1] > y {
            let p = [x, f.advance()[1].max(y)];
            points.push(p);
            g.tick += 1;
            g.emit("flight", Some(i), None, p, json!({"shot":k}));
        }
        g.impact(k, [x, y], Hit::Tile);
        g.emit(
            "explosion",
            Some(i),
            None,
            [x, y],
            json!({"shot":k,"ammo":m.id,"radius":m.radius}),
        );
        g.motion.paths.push(Path {
            points,
            delay: start,
            impact: true,
        });
        impacts.push((g.tick, [x, y]));
    }
    // A player between two marked columns can be hit twice. Resolve HP
    // in landing order even if the first brick falls into a deeper hole.
    impacts.sort_by_key(|&(tick, _)| tick);
    for (tick, [x, y]) in impacts {
        g.tick = tick;
        for j in g.living() {
            if (g.units[j].x - x).abs() <= m.radius {
                g.mark("mirror_brick_hit");
                g.hurt(j, m.damage, [x, y]);
            }
        }
    }
    g.events.sort_by_key(|e| e["tick"].as_u64());
    g.shadows(i, vec![]);
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match phase {
        Phase::Fired {
            source,
            angle,
            power,
        } if source < g.seats => {
            let previous = Shot::read(g, i, "copy");
            let shot = Shot {
                source,
                angle,
                power,
                items: g.units[source].items.clone(),
            };
            store(g, i, "second", previous.as_ref());
            store(g, i, "copy", Some(&shot));
            if !shot.harmless() {
                store(g, i, "attack", Some(&shot));
            }
        }
        Phase::Death if !g.units[i].shadows.is_empty() => g.shadows(i, vec![]),
        Phase::Act if m.id == "collapse" => collapse(g, i, m),
        Phase::Act if matches!(m.id.as_str(), "copy" | "copy_two") => {
            // Replay older first, so the final shooter still gets the last word.
            if m.count > 1
                && let Some(older) = Shot::read(g, i, "second")
            {
                reply(g, i, m, Some(older));
            }
            if !g.living().is_empty() {
                let latest = Shot::read(g, i, "copy");
                reply(g, i, m, latest);
            }
            g.units[i].last = g.motion.paths.iter().map(|p| p.points.clone()).collect();
        }
        Phase::Act => {
            // The trait runs once after every action, including collapse.
            store(g, i, "copy", None);
            store(g, i, "second", None);
            let next = g.plan(i).0;
            if next.id == "collapse" && !g.living().is_empty() {
                warn(g, i, &next);
            }
        }
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(seats: usize) -> Game {
        let mut d = Data::load("letters").unwrap();
        let index = d
            .dungeon
            .stages
            .iter()
            .position(|s| s.name == "mirror")
            .unwrap();
        d.isolate(index + 1).unwrap();
        d.r.box_period = usize::MAX;
        let s = &mut d.dungeon.stages[0];
        s.params.retain(|k, _| k == "copy_cap");
        s.players = vec![6., 8., 10.];
        s.spawns[0].x = 18.;
        s.blocks = vec![[0., 0., s.size[0], s.ground, 2.]];
        s.shapes.clear();
        let mut g = Game::new(d, false, seats, 27);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        for u in &mut g.units[..seats] {
            u.shield = 0;
            u.boosts.clear();
        }
        g
    }

    fn record(g: &mut Game, source: usize, angle: i32, items: &[&str]) {
        g.units[source].items = items.iter().map(|s| s.to_string()).collect();
        g.notify(
            Phase::Fired {
                source,
                angle,
                power: 90,
            },
            None,
        );
        g.units[source].items.clear();
    }

    fn activate(g: &mut Game, expected: &str) {
        g.current = g.seats;
        g.wind = 0.;
        g.intents();
        assert_eq!(g.actor().next_move, expected);
        g.auto();
        assert!(
            g.events
                .windows(2)
                .all(|w| w[0]["tick"].as_u64() <= w[1]["tick"].as_u64())
        );
    }

    #[test]
    fn copy_a_real_healing_volley_but_never_a_plane_or_two_harmless_shots() {
        let mut g = stage(1);
        g.units[0].hp = 100;
        g.units[1].hp -= 100;
        let boss_hp = g.units[1].hp;
        g.act(&Action::Plane {
            facing: Facing::Left,
            angle: 45,
            power: 1,
        })
        .unwrap();
        assert_eq!(g.units[1].status("copy_source"), 0);
        for item in ["heal", "double"] {
            g.act(&Action::Item { id: item.into() }).unwrap();
        }
        g.act(&Action::Shoot {
            facing: Facing::Left,
            angle: 52,
            power: 90,
        })
        .unwrap();
        let before = g.units[0].hp;
        assert_eq!(g.actor().kind, "mirror");
        assert_eq!(g.actor().status("copy_source"), 1);
        assert_eq!(g.actor().status("copy_double"), 1);
        assert_eq!(g.actor().status("second_source"), 0);
        activate(&mut g, "copy");
        assert_eq!(g.units[0].hp, before + 2 * g.r().heal as i32);
        assert_eq!(g.units[1].hp, boss_hp);
        assert_eq!(g.units[1].status("mirror_harmless"), 1);
        assert_eq!(g.units[1].status("copy_source"), 0);
        assert_eq!(g.motion.paths.len(), 2);
        assert!(g.events.iter().any(|e| e["kind"] == "fire"
            && e["target"] == "p0"
            && e["angle"] == 52.
            && e["power"] != 90
            && e["ammo"] == "heal"));
        record(&mut g, 0, 47, &["ice"]);
        activate(&mut g, "copy");
        assert_eq!(g.counts.get("mirror_stone"), Some(&1));
        assert_eq!(g.counts.get("mirror_substitute"), Some(&1));
        assert_eq!(g.units[1].status("mirror_harmless"), 0);
        assert!(!g.units[0].frozen);
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "damage" && e["value"] == 180)
        );
    }

    #[test]
    fn below_half_return_only_the_last_two_in_order_and_remember_the_attack() {
        let mut g = stage(3);
        g.units[2].hp = 300;
        record(&mut g, 0, 55, &["ice"]);
        record(&mut g, 1, 50, &["damage", "double"]);
        record(&mut g, 2, 48, &["heal"]);
        assert_eq!(g.units[3].status("second_source"), 2);
        assert_eq!(g.units[3].status("copy_source"), 3);
        g.units[3].hp = g.units[3].hp_max / 2;
        g.intents();
        assert_eq!(g.units[3].next_move, "copy");
        g.units[3].hp -= 1;
        activate(&mut g, "copy_two");
        assert!(g.units[1].hp < g.r().hp && g.units[2].hp > 300);
        assert_eq!(g.units[3].status("attack_source"), 2);
        assert_eq!(g.units[3].status("attack_damage"), 1);
        assert_eq!(g.units[3].status("second_source"), 0);
        let shots: Vec<_> = g.events.iter().filter(|e| e["kind"] == "fire").collect();
        assert_eq!(shots.len(), 3);
        assert_eq!(g.motion.paths.len(), shots.len());
        for (k, shot) in shots.iter().enumerate() {
            assert_eq!(shot["shot"], k);
            assert_eq!(shot["tick"], g.motion.paths[k].delay);
            assert_eq!(shot["target"], if k < 2 { "p1" } else { "p2" });
        }
        assert!(g.motion.paths[2].delay > g.motion.paths[1].delay);
        record(&mut g, 0, 60, &["heal"]);
        activate(&mut g, "copy_two");
        assert_eq!(g.counts.get("mirror_substitute"), Some(&1));
        assert_eq!(g.motion.paths.len(), 2);
        assert!(
            g.events
                .iter()
                .filter(|e| e["kind"] == "fire")
                .all(|e| e["target"] == "p1" && e["angle"] == 50. && e["ammo"] == "shell")
        );
    }

    #[test]
    fn capped_damage_and_motion_do_not_depend_on_recording_events() {
        let mut g = stage(1);
        g.record_events = false;
        record(&mut g, 0, 45, &["damage", "damage"]);
        assert_eq!(g.units[1].status("copy_damage"), 2);
        activate(&mut g, "copy");
        assert_eq!(g.r().hp - g.units[0].hp, g.map().params["copy_cap"] as i32);
        assert!(g.events.is_empty());
        assert_eq!(g.motion.paths.len(), 1);
        assert!(!g.counts.contains_key("unwarned"));
    }

    #[test]
    fn overlapping_columns_resolve_hp_in_impact_order() {
        let mut g = stage(1);
        let y = g.map().ground;
        g.units[1].times = 2;
        g.wall([6.5, y], 0.1, 1.);
        g.shadows(1, vec![[5.45, y], [6.55, y], [11., y], [13., y]]);
        activate(&mut g, "collapse");
        let hits: Vec<_> = g.events.iter().filter(|e| e["kind"] == "damage").collect();
        assert_eq!(hits.len(), 2);
        assert!(hits[0]["tick"].as_u64() < hits[1]["tick"].as_u64());
        assert!(hits[0]["hp"].as_i64() > hits[1]["hp"].as_i64());
        assert_eq!(hits[1]["hp"], g.units[0].hp);
    }

    #[test]
    fn every_third_turn_hits_the_four_warned_columns_and_clears_the_queue() {
        for seats in 1..=3 {
            let mut g = stage(seats);
            activate(&mut g, "copy");
            assert!(g.units[seats].shadows.is_empty());
            activate(&mut g, "copy");
            let marks = g.units[seats].shadows.clone();
            assert_eq!(marks.len(), 4);
            assert_eq!(g.units[seats].next_move, "collapse");
            let hp = g.units[0].hp;
            g.units[0].x = (1..23)
                .map(f64::from)
                .find(|x| marks.iter().all(|p| (p[0] - x).abs() > 1.))
                .unwrap();
            record(&mut g, 0, 45, &["heal"]);
            g.intents();
            assert_eq!(g.units[seats].shadows, marks);
            activate(&mut g, "collapse");
            assert_eq!(g.units[0].hp, hp);
            assert_eq!(g.motion.paths.len(), marks.len());
            for (path, p) in g.motion.paths.iter().zip(&marks) {
                assert_eq!(path.points.last(), Some(p));
            }
            let hits: Vec<_> = g.events.iter().filter(|e| e["kind"] == "damage").collect();
            assert_eq!(hits.len(), seats - 1);
            assert!(hits.iter().all(|e| e["warned"] == true
                && e["value"] == g.data.monsters["mirror"].moves[0].damage as i64));
            assert_eq!(g.units[seats].status("copy_source"), 0);
            assert!(g.units[seats].shadows.is_empty());
            activate(&mut g, "copy");
            assert_eq!(g.counts.get("mirror_stone"), Some(&3));
        }
    }
}
