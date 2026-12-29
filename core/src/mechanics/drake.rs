use super::*;

enum Cover {
    Open,
    Ground,
    Wall(usize),
}

struct Ray {
    from: Point,
    to: Point,
    cover: Cover,
}

// Flames are sight lines, not projectiles. Other players, pickups and
// springs do not intercept them, and the shell radius must not widen them.
fn ray(g: &Game, i: usize, j: usize, m: &Move) -> Ray {
    let dragon = &g.units[i];
    let player = &g.units[j];
    let height = m
        .params
        .get("mouth_height")
        .and_then(Value::as_f64)
        .unwrap_or(dragon.height / 2.);
    let from = [
        dragon.x + dragon.facing.sign() * dragon.width / 2.,
        dragon.y + height,
    ];
    let center = [player.x, player.y + player.height / 2.];
    let (mut end, mut cover) = match g.ground.hit(from, center, 0.) {
        Some(t) => (t, Cover::Ground),
        None => (1., Cover::Open),
    };
    for (k, wall) in g.units.iter().enumerate() {
        if wall.kind == "ice_wall"
            && wall.alive()
            && let Some(t) = wall.rect().hit(from, center, 0.)
            && t < end
        {
            end = t;
            cover = Cover::Wall(k);
        }
    }
    Ray {
        from,
        to: lerp(from, center, end),
        cover,
    }
}

pub(super) fn preview(g: &Game, i: usize, m: &Move) -> Vec<Point> {
    g.living()
        .into_iter()
        .filter(|&j| matches!(ray(g, i, j, m).cover, Cover::Open))
        .map(|j| g.units[j].feet())
        .collect()
}

fn breathe(g: &mut Game, i: usize, m: &Move) {
    let mut walls = BTreeMap::new();
    for j in g.living() {
        let Ray { from, to, cover } = ray(g, i, j, m);
        let blocked = match cover {
            Cover::Open => "",
            Cover::Ground => {
                g.mark("breath_ground");
                "ground"
            }
            Cover::Wall(k) => {
                walls.entry(k).or_insert(to);
                g.mark("breath_wall");
                "ice_wall"
            }
        };
        g.emit(
            "breath",
            Some(i),
            Some(j),
            to,
            json!({"from":from,"blocked":blocked}),
        );
        if blocked.is_empty() {
            g.hurt(j, m.damage, to);
        }
    }
    // One breath can melt a wall, but it shields everyone behind it for
    // that entire breath, regardless of their seat order.
    for (k, point) in walls {
        g.hurt(k, m.damage, point);
    }
    g.status(i, "inhaling", 0);
    g.shadows(i, Vec::new());
}

fn gust(g: &mut Game, m: &Move) {
    let start = g.tick;
    let mut end = start;
    for j in g.living() {
        g.tick = start;
        let mut left = m.distance;
        while left > 1e-8 && g.units[j].alive() {
            let player = &g.units[j];
            let x = player.x;
            let mut step = left.min(g.r().cell);
            for wall in &g.units {
                if wall.kind == "ice_wall"
                    && wall.alive()
                    && wall.x < x
                    && wall.y < player.y + player.height
                    && player.y < wall.y + wall.height
                {
                    step = step.min(x - wall.x - (wall.width + player.width) / 2.);
                }
            }
            if step <= 1e-8 {
                break;
            }
            g.push(j, -step);
            if g.units[j].x == x {
                break;
            }
            left -= step;
        }
        end = end.max(g.tick);
    }
    g.tick = end;
    g.events.sort_by_key(|e| e["tick"].as_u64());
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match (phase, m.id.as_str()) {
        (Phase::Ice(_), "freeze_spring") => {
            let x = g.units[i].x;
            if !g
                .units
                .iter()
                .any(|u| u.alive() && u.kind == m.kind && u.x == x)
            {
                g.spawn(&m.kind, x, String::new());
                g.mark("freeze_spring");
            }
        }
        (Phase::Act, "gust") => gust(g, m),
        (Phase::Act, "inhale") => g.status(i, "inhaling", 1),
        (Phase::Act, "breathe") => breathe(g, i, m),
        (Phase::Act, "pant") => {
            g.units[i].weak = [1.; 3];
            g.units[i].tired = m.scale;
            g.units[i].turns_left = m.duration;
            g.status(i, "panting", 1);
        }
        (Phase::Start, "pant")
            if g.units[i].status("panting") > 0 && g.units[i].turns_left == 0 =>
        {
            g.units[i].weak = g.data.monsters[&g.units[i].kind].weak;
            g.status(i, "panting", 0);
        }
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(seats: usize) -> Game {
        let mut data = Data::load("temple").unwrap();
        let index = data
            .dungeon
            .stages
            .iter()
            .position(|s| s.name == "drake")
            .unwrap();
        data.isolate(index + 1).unwrap();
        data.dungeon.stages[0].params.clear();
        data.r.box_period = usize::MAX;
        let mut g = Game::new(data, false, seats, 27);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        let speed = g.r().speed;
        for u in &mut g.units[..seats] {
            u.boosts.clear();
            u.shield = 0;
            u.speed = speed;
        }
        g
    }

    fn activate(g: &mut Game, expected: &str) {
        for _ in 0..30 {
            if g.automatic() {
                assert_eq!(g.actor().kind, "drake");
                assert_eq!(g.actor().next_move, expected);
                g.auto();
                return;
            }
            g.act(&Action::Skip).unwrap();
        }
        panic!("drake did not act");
    }

    fn inhaling(seats: usize) -> Game {
        let mut g = stage(seats);
        activate(&mut g, "gust");
        activate(&mut g, "inhale");
        assert_eq!(g.units[seats].status("inhaling"), 1);
        assert_eq!(
            g.units[seats].shadows,
            g.units[..seats].iter().map(Unit::feet).collect::<Vec<_>>()
        );
        g
    }

    #[test]
    fn warned_breath_and_one_window_without_scales() {
        let mut g = inhaling(3);
        let boss = g.units[3].clone();
        let front = [boss.x - boss.width / 2., boss.y + boss.height / 2.];
        let top = [boss.x, boss.y + boss.height];
        assert!(g.defense(3, front) < g.defense(3, top));
        activate(&mut g, "breathe");
        let hp = g.r().hp - g.data.monsters["drake"].moves[2].damage as i32;
        assert!(g.units[..3].iter().all(|u| u.hp == hp));
        assert_eq!(g.units[3].status("inhaling"), 0);
        assert!(g.units[3].shadows.is_empty());
        assert!(!g.counts.contains_key("unwarned"));
        assert_eq!(
            g.events
                .iter()
                .filter(|e| e["kind"] == "damage" && e["warned"] == true)
                .count(),
            3
        );
        activate(&mut g, "pant");
        assert_eq!(g.units[3].status("panting"), 1);
        assert_eq!(g.defense(3, front), 1.5);
        assert_eq!(g.defense(3, top), 1.5);
        activate(&mut g, "gust");
        assert_eq!(g.units[3].status("panting"), 0);
        assert_eq!(g.defense(3, front), boss.weak[0]);
        assert_eq!(g.defense(3, top), boss.weak[2]);
    }

    #[test]
    fn direct_ice_hit_raises_one_breakable_wall_even_in_solo() {
        let mut g = inhaling(1);
        let spring = g.units.iter().position(|u| u.kind == "spring").unwrap();
        g.units[0].x = g.units[spring].x - 1.;
        g.wind = 0.;
        g.act(&Action::Item { id: "ice".into() }).unwrap();
        g.act(&Action::Shoot {
            facing: Facing::Right,
            angle: 0,
            power: 16,
        })
        .unwrap();
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "impact" && e["target"] == g.units[spring].id)
        );
        assert!(!g.units[spring].frozen);
        let wall = g.units.iter().position(|u| u.kind == "ice_wall").unwrap();
        assert_eq!(g.units[wall].hp, 300);
        assert_eq!(g.units[wall].feet(), g.units[spring].feet());
        assert!(g.units[1].shadows.is_empty());
        g.trigger(spring, Phase::Ice(0));
        assert_eq!(g.units.iter().filter(|u| u.kind == "ice_wall").count(), 1);
        g.hurt(wall, 300., g.units[wall].feet());
        g.intents();
        assert_eq!(g.units[1].shadows, vec![g.units[0].feet()]);
        g.trigger(spring, Phase::Ice(0));
        assert!(g.units.iter().any(|u| u.kind == "ice_wall" && u.alive()));
    }

    #[test]
    fn a_single_wall_shields_the_whole_party_before_melting() {
        for spring in ["near_spring", "far_spring"] {
            let mut g = inhaling(3);
            let index = g.units.iter().position(|u| u.id == spring).unwrap();
            g.trigger(index, Phase::Ice(0));
            g.intents();
            assert!(g.units[3].shadows.is_empty());
            activate(&mut g, "breathe");
            assert!(g.units[..3].iter().all(|u| u.hp == u.hp_max));
            assert!(g.units.iter().all(|u| u.kind != "ice_wall" || !u.alive()));
            assert_eq!(
                g.events
                    .iter()
                    .filter(|e| e["kind"] == "breath" && e["blocked"] == "ice_wall")
                    .count(),
                3
            );
        }
    }

    #[test]
    fn digging_to_cover_removes_only_the_sheltered_target() {
        let mut g = inhaling(3);
        assert_eq!(g.current, 0);
        g.wind = 0.;
        g.act(&Action::Item {
            id: "double".into(),
        })
        .unwrap();
        g.act(&Action::Shoot {
            facing: Facing::Right,
            angle: 0,
            power: 1,
        })
        .unwrap();
        assert!(g.units[0].y + g.units[0].height / 2. < g.map().ground);
        assert_eq!(
            g.units[3].shadows,
            vec![g.units[1].feet(), g.units[2].feet()]
        );
        activate(&mut g, "breathe");
        assert_eq!(g.units[0].hp, g.r().hp);
        assert!(g.units[1].hp < g.r().hp && g.units[2].hp < g.r().hp);
        assert!(
            g.events.iter().any(|e| {
                e["kind"] == "breath" && e["target"] == "p0" && e["blocked"] == "ground"
            })
        );
    }

    #[test]
    fn gust_respects_both_walls_and_drops_an_unprotected_player() {
        let mut g = stage(3);
        let spring = g.units.iter().position(|u| u.id == "near_spring").unwrap();
        g.trigger(spring, Phase::Ice(0));
        let wall = g.units.last().unwrap().clone();
        g.units[0].x = wall.x + 1.;
        g.units[1].x = 4.1;
        g.units[2].x = 13.;
        g.wall([11.8, g.units[2].y], 0.4, 0.7);
        activate(&mut g, "gust");
        assert!((g.units[0].rect().0[0] - wall.rect().1[0]).abs() < 1e-7);
        assert_eq!(g.units[1].state, "ghost");
        assert!((12.2..13.).contains(&g.units[2].x));
        assert!(
            g.events
                .windows(2)
                .all(|w| w[0]["tick"].as_u64() <= w[1]["tick"].as_u64())
        );
    }
}
