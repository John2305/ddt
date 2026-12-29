use super::*;

const EPS: f64 = 1e-8;

// Index the inside edges of the two lips in terrain columns. Recording the
// opening keeps later shots from moving the exit to a different depression.
#[derive(Clone, Copy)]
struct Pit {
    left: usize,
    right: usize,
}

struct Lane {
    heights: Vec<usize>,
    left: f64,
    right: f64,
    pits: Vec<Pit>,
}

impl Lane {
    fn new(g: &Game, body: f64, depth: f64) -> Self {
        let ground = &g.ground;
        let c = ground.cell;
        let w = ground.width;
        let rim = ((g.map().ground / c).round() as usize).min(ground.height);
        // The orchard is a level track with stone end walls. Measure both
        // walls at track level and every hole from the current tile field.
        let row = ground.tiles.get(rim * w..(rim + 1) * w).unwrap_or(&[]);
        let left = row.iter().take_while(|&&v| v == 2).count();
        let right = w - row.iter().rev().take_while(|&&v| v == 2).count();
        let mut heights = Vec::with_capacity(w);
        let mut pits = vec![];
        let mut start = None;
        for col in 0..w {
            let mut h = rim;
            while h > 0 && ground.tiles[(h - 1) * w + col] == 0 {
                h -= 1;
            }
            heights.push(h);
            if (rim - h) as f64 * c > depth + EPS && col < right {
                start.get_or_insert(col);
            } else if let Some(first) = start.take()
                && (col - first) as f64 * c > body + EPS
            {
                pits.push(Pit {
                    left: first,
                    right: col,
                });
            }
        }
        Self {
            heights,
            left: left as f64 * c + body * 0.5,
            right: right as f64 * c - body * 0.5,
            pits,
        }
    }

    fn floor(&self, ground: &Ground, x: f64, half: f64) -> f64 {
        let cols = ground.cols(x - half, x + half - 1e-7);
        self.heights[cols].iter().max().copied().unwrap_or(0) as f64 * ground.cell
    }

    fn first_pit(&self, x: f64, end: f64, c: f64, half: f64) -> Option<(Pit, f64)> {
        self.pits
            .iter()
            .filter_map(|&pit| {
                let lo = pit.left as f64 * c + half;
                let hi = pit.right as f64 * c - half;
                if end.max(x) + EPS < lo || end.min(x) - EPS > hi {
                    return None;
                }
                let stop = ((lo + hi) * 0.5).clamp(x.min(end), x.max(end));
                Some((pit, stop))
            })
            .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
    }
}

#[derive(Default)]
struct Roll {
    points: Vec<Point>,
    strikes: Vec<(usize, usize)>,
    shadows: Vec<Point>,
    pit: Option<Pit>,
    facing: Facing,
}

// Determine the exact first contact with each player once, before pushing
// anyone. An outbound hit and the return pass never charge two lives.
fn plan(g: &Game, i: usize, m: &Move) -> Roll {
    let u = &g.units[i];
    let lane = Lane::new(g, u.width, m.radius);
    let half = u.width * 0.5;
    let c = g.ground.cell;
    let mut roll = Roll {
        facing: u.facing,
        ..Default::default()
    };
    let mut left = m.distance;
    let mut x = u.x;
    while left > EPS && lane.right - lane.left > EPS {
        let dir = roll.facing.sign();
        let wall = if dir > 0. { lane.right } else { lane.left };
        let mut end = x + dir * (wall - x).abs().min(left);
        if let Some((pit, stop)) = lane.first_pit(x, end, c, half) {
            end = stop;
            roll.pit = Some(pit);
        }
        let steps = (((end - x).abs() / c - EPS).ceil() as usize).max(1);
        for k in 1..=steps {
            let px = x + (end - x) * k as f64 / steps as f64;
            let y = lane.floor(&g.ground, px, half);
            let body = u.at(px, y);
            for (j, p) in g.units[..g.seats].iter().enumerate() {
                if p.alive()
                    && body.overlaps(p.rect())
                    && !roll.strikes.iter().any(|&(_, seat)| seat == j)
                {
                    roll.strikes.push((roll.points.len(), j));
                    roll.shadows.push(p.feet());
                }
            }
            roll.points.push([px, y]);
        }
        roll.shadows.push(*roll.points.last().unwrap());
        if roll.pit.is_some() || (end - wall).abs() > EPS {
            break;
        }
        roll.facing = Facing::toward(-dir);
        left -= (end - x).abs();
        x = wall;
    }
    roll
}

fn trapped(u: &Unit) -> Pit {
    Pit {
        left: u.value("pit_start") as usize,
        right: u.value("pit_end") as usize,
    }
}

fn exit(g: &Game, i: usize, pit: Pit) -> Point {
    let u = &g.units[i];
    let mut sides = [
        pit.left as f64 * g.ground.cell - u.width * 0.5,
        pit.right as f64 * g.ground.cell + u.width * 0.5,
    ];
    if u.facing == Facing::Right {
        sides.reverse();
    }
    let mut fallback = None;
    for x in sides {
        let Some(y) = g.ground.surface(x, g.ground.top(), u.width) else {
            continue;
        };
        let body = u.at(x, y);
        if !g.ground.free(body) || y > g.map().ground + EPS {
            continue;
        }
        fallback.get_or_insert([x, y]);
        if !g.units[..g.seats]
            .iter()
            .any(|p| p.alive() && body.overlaps(p.rect()))
        {
            return [x, y];
        }
    }
    fallback.unwrap_or(u.feet())
}

pub(super) fn preview(g: &Game, i: usize, m: &Move) -> Vec<Point> {
    match g.units[i].status("stuck") {
        0 => plan(g, i, m).shadows,
        1 => vec![exit(g, i, trapped(&g.units[i]))],
        _ => vec![],
    }
}

fn struggle(g: &mut Game, i: usize, m: &Move) {
    let remaining = g.units[i].status("stuck") - 1;
    g.status(i, "stuck", remaining);
    if remaining > 0 {
        return;
    }
    let pit = trapped(&g.units[i]);
    let old = g.units[i].feet();
    let to = exit(g, i, pit);
    let u = &mut g.units[i];
    u.weak = g.data.monsters[&u.kind].weak;
    u.counters.remove("pit_start");
    u.counters.remove("pit_end");
    [u.x, u.y] = to;
    g.route("jump", i, old, distance(old, to) / m.speed.max(EPS));
    g.mark("roller_climb");

    let c = g.ground.cell;
    let left = pit.left as f64 * c;
    let width = (pit.right - pit.left) as f64 * c;
    let floor = (pit.left..pit.right)
        .filter_map(|x| g.ground.surface((x as f64 + 0.5) * c, g.map().ground, c))
        .min_by(f64::total_cmp)
        .unwrap_or(old[1]);
    let height = ((g.map().ground - floor) / (2. * c)).round() * c;
    // Publish displacement before the fill so nobody ends up inside a tile.
    let fill = Rect([left, floor], [left + width, floor + height]);
    for j in g.living() {
        if g.units[j].rect().overlaps(fill) {
            let from = g.units[j].feet();
            g.units[j].y = fill.1[1];
            g.route("push", j, from, (fill.1[1] - from[1]) / m.speed.max(EPS));
        }
    }
    g.wall([left, floor], width, height);
}

fn roll(g: &mut Game, i: usize, m: &Move) {
    let route = plan(g, i, m);
    let Some(&end) = route.points.last() else {
        return;
    };
    let mut hits = route.strikes.into_iter().peekable();
    let mut trailing = Vec::new();
    for (k, at) in route.points.into_iter().enumerate() {
        let old = g.units[i].feet();
        let dx = at[0] - old[0];
        if dx.abs() > EPS {
            let face = Facing::toward(dx);
            if face != g.units[i].facing {
                g.mark("roller_bounce");
                g.units[i].facing = face;
            }
        }
        [g.units[i].x, g.units[i].y] = at;
        let kind = if at[1] + EPS < old[1] { "fall" } else { "walk" };
        g.route(kind, i, old, distance(old, at) / m.speed.max(EPS));
        while let Some((_, j)) = hits.next_if(|&(step, _)| step == k) {
            g.mark("hit_roll");
            g.hurt(j, m.damage, at);
            if g.units[j].alive() {
                let mut push = g.units[i].facing.sign() * m.range;
                let offset = g.units[j].x - end[0];
                if (offset + push).abs() < (g.units[i].width + g.units[j].width) * 0.5 {
                    push = Facing::toward(offset).sign() * m.range;
                }
                if push * dx < 0. {
                    // A runner coming out behind the roller should be
                    // displaced after it passes, never through its front.
                    trailing.push((j, push));
                } else {
                    g.push(j, push);
                }
            }
        }
    }
    for (j, dx) in trailing {
        g.push(j, dx);
    }
    if route.facing != g.units[i].facing {
        g.mark("roller_bounce");
        g.units[i].facing = route.facing;
        g.effect("face", i, json!({"facing":route.facing}));
    }
    if let Some(pit) = route.pit {
        let u = &mut g.units[i];
        u.weak = [m.scale; 3];
        u.counters.insert("pit_start".into(), pit.left as i64);
        u.counters.insert("pit_end".into(), pit.right as i64);
        g.status(i, "stuck", m.duration as i64);
        g.mark("roller_pit");
    }
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if matches!(phase, Phase::Act) {
        match m.id.as_str() {
            "roll" => roll(g, i, m),
            "struggle" => struggle(g, i, m),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn orchard() -> Game {
        let mut data = Data::load("orchard").unwrap();
        data.isolate(3).unwrap();
        data.r.box_period = usize::MAX;
        let mut g = Game::new(data, false, 1, 37);
        g.choose(0).unwrap();
        g.units[0].boosts.clear();
        g.units[0].shield = 0;
        g.wind = 0.;
        g
    }

    fn boss(g: &Game) -> usize {
        g.units.iter().position(|u| u.kind == "roller").unwrap()
    }

    #[test]
    fn a_player_is_only_ejected_behind_the_roller_after_it_passes() {
        let mut g = orchard();
        let i = boss(&g);
        let origin = g.units[0].x;
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.current, i);
        g.auto();
        let pass = g
            .events
            .iter()
            .position(|e| {
                e["target"] == g.units[i].id
                    && e["kind"] == "walk"
                    && e["at"][0].as_f64().is_some_and(|x| x > origin)
            })
            .unwrap();
        let push = g
            .events
            .iter()
            .position(|e| e["target"] == "p0" && e["kind"] == "push")
            .unwrap();
        assert!(pass < push);
        assert!((g.units[0].x - origin + 1.).abs() < EPS);
        assert!(!g.units[0].rect().overlaps(g.units[i].rect()));
    }

    #[test]
    fn both_thresholds_are_strict_and_need_a_continuous_opening() {
        let mut g = orchard();
        let mut map = g.map().clone();
        map.shapes.clear();
        for (width, depth, expected) in [(1.6, 1., false), (1.65, 0.8, false), (1.65, 0.85, true)] {
            map.blocks = vec![[3., map.ground - depth, width, depth, 0.]];
            g.ground = Ground::new(g.r(), &map);
            let lane = Lane::new(&g, 1.6, 0.8);
            assert_eq!(!lane.pits.is_empty(), expected);
        }
        g.wall([3.8, map.ground - 0.85], g.r().cell, 0.85);
        assert!(Lane::new(&g, 1.6, 0.8).pits.is_empty());
    }

    #[test]
    fn wall_and_contact_are_telegraphed_and_a_return_pass_cannot_hit_twice() {
        let mut g = orchard();
        let i = boss(&g);
        g.teleport(i, [11., 3.]);
        g.units[i].facing = Facing::Right;
        g.teleport(0, [12.5, 3.]);
        g.intents();
        let next = g.units[i].shadows.clone();
        assert_eq!(next[0], g.units[0].feet());
        assert!((next[1][0] - 13.2).abs() < EPS);
        assert!((next[2][0] - 9.4).abs() < EPS);
        let hp = g.units[0].hp;
        let damage = g.units[i].next_value;
        g.current = i;
        g.auto();
        assert_eq!(g.units[i].feet(), next[2]);
        assert_eq!(g.units[i].facing, Facing::Left);
        assert_eq!(g.units[0].hp, hp - damage);
        assert!((g.units[0].x - 13.5).abs() < EPS);
        assert_eq!(g.counts.get("roller_bounce"), Some(&1));
        assert_eq!(g.counts.get("hit_roll"), Some(&1));
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "damage" && e["target"] == "p0" && e["warned"] == true)
        );
        assert!(!g.counts.contains_key("unwarned"));
    }

    #[test]
    fn one_normal_shot_opens_the_trap_and_two_actions_later_the_fill_replays() {
        let mut g = orchard();
        let i = boss(&g);
        assert!(g.units[i].boss);
        assert_eq!(g.units[i].next_move, "roll");
        assert!(g.units[i].shadows.contains(&g.units[0].feet()));
        let hp = g.units[i].hp;
        g.hurt(i, 100., g.units[i].feet());
        assert_eq!(g.units[i].hp, hp - 20);

        // Real projectile, first player spawn, ordinary shell, no wind.
        g.act(&Action::Shoot {
            facing: Facing::Left,
            angle: 51,
            power: 16,
        })
        .unwrap();
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "dig" && !e["cells"].as_array().unwrap().is_empty())
        );
        let predicted = *g.units[i].shadows.last().unwrap();
        assert!((predicted[0] - g.map().params["pit_left"]).abs() < EPS);
        assert_eq!(g.current, i);
        g.auto();
        assert_eq!(g.units[i].feet(), predicted);
        assert_eq!(g.units[i].status("stuck"), 2);
        assert_eq!(g.units[i].next_move, "struggle");
        assert_eq!(g.units[i].next_value, 0);
        assert_eq!(g.units[0].hp, g.r().hp);
        g.hurt(i, 100., predicted);
        assert_eq!(g.units[i].hp, hp - 220);

        g.current = i;
        g.auto();
        assert_eq!(g.units[i].status("stuck"), 1);
        assert_eq!(g.units[i].feet(), predicted);
        g.hurt(i, 100., predicted);
        assert_eq!(g.units[i].hp, hp - 420);
        g.teleport(0, predicted);
        g.intents();
        let exit = g.units[i].shadows[0];
        let mut replay = g.ground.clone();
        g.current = i;
        g.auto();
        assert_eq!(g.units[i].feet(), exit);
        assert_eq!(g.units[i].status("stuck"), 0);
        assert_eq!(g.units[i].next_move, "roll");
        assert_eq!(g.counts.get("struggle"), Some(&2));
        assert_eq!(g.counts.get("roller_climb"), Some(&1));
        g.hurt(i, 100., exit);
        assert_eq!(g.units[i].hp, hp - 440);

        for e in g.events.iter().filter(|e| e["kind"] == "fill") {
            for cell in e["cells"].as_array().unwrap() {
                let [x, y, from, to]: [usize; 4] = serde_json::from_value(cell.clone()).unwrap();
                let tile = &mut replay.tiles[y * replay.width + x];
                assert_eq!(*tile as usize, from);
                *tile = to as u8;
            }
        }
        assert_eq!(g.ground.tiles, replay.tiles);
        let half = (g.map().ground + predicted[1]) * 0.5;
        assert!((g.units[0].y - half).abs() <= g.r().cell * 0.5 + EPS);
        for j in [0, i] {
            assert!(g.ground.free(g.units[j].rect()));
            assert!(g.events.iter().any(|e| e["target"] == g.units[j].id
                && matches!(e["kind"].as_str(), Some("jump" | "push"))
                && e["at"] == json!(g.units[j].feet())));
        }
    }
}
