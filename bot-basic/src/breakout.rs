//! Late expedition fights. Search the noisy half in strips and cut a way
//! out of a trench when the usual shots and short walks no longer work.
use super::*;

pub(super) fn escape(t: &Turn, r: &Rules, run: &Value) -> Option<Action> {
    let round = t.progress["round"].as_u64()?;
    let me = &t.actors[t.you];
    if round <= 20
        // Scouting already had a chance to fire a flare. Visible targets
        // can still require a step to clear a teammate's muzzle.
        || (run["can_flare"] == true && t.monsters.is_empty())
        || run["cage"].is_object()
        || run["carrier"].as_str().is_some_and(|id| !id.is_empty())
        || matches!(run["kind"].as_str(), Some("boss" | "escape"))
        || t.actors.iter().any(|a| a.alive() && a.cage > 0)
        || !me.items.is_empty()
    {
        return None;
    }
    let visible = t
        .monsters
        .iter()
        .filter(|u| u.alive() && u.team != me.team && !u.scenery())
        .min_by(|a, b| a.rect().gap(me.feet()).total_cmp(&b.rect().gap(me.feet())));
    let goal = match visible {
        Some(u) => [u.x, u.y + u.height / 2.],
        None => sweep(t, run, round)?,
    };
    let muzzle = [me.x, me.y + r.origin];
    let crowded = t
        .actors
        .iter()
        .any(|u| u.alive() && u.id != me.id && u.rect().gap(muzzle) <= r.radius);
    let walk = || {
        if t.step != 0 || me.status("trapped") > 0 || me.status("bound") > 0 {
            return None;
        }
        let dx = goal[0] - me.x;
        let dir = Facing::toward(dx).sign();
        let range = if crowded {
            dx.abs().max(2. * me.width)
        } else {
            dx.abs()
        };
        let drop = me.height * (1. + (round - 20) as f64 / 3.);
        let spread = crowded && t.monsters.is_empty();
        advance(t, r, dir * range.min(3.5), drop, spread)
            .or_else(|| advance(t, r, -dir * me.width * 1.5, drop, spread))
    };
    if (crowded || visible.is_none())
        && let Some(a) = walk()
    {
        return Some(a);
    }
    let units = t
        .actors
        .iter()
        .chain(&t.monsters)
        .cloned()
        .collect::<Vec<_>>();
    let (shot, damaging) = probe(t, r, &units, goal);
    if visible.is_some()
        && !damaging
        && let Some(a) = walk()
    {
        return Some(a);
    }
    shot
}

// Sounds are map halves, not bearings. Stay on one strip long enough to
// reach it from the opposite end. A thin probe also sees the bottom of a
// shaft that admits a small monster but is spanned by a player's feet.
fn sweep(t: &Turn, run: &Value, round: u64) -> Option<Point> {
    let sounds = run["sounds"].as_array()?;
    let left = sounds.iter().any(|s| s.as_i64() == Some(-1));
    let right = sounds.iter().any(|s| s.as_i64() == Some(1));
    let phase = round / 7 + 2 * t.you as u64;
    let side = match (left, right) {
        (false, false) => return None,
        (true, false) => -1.,
        (false, true) => 1.,
        (true, true) if (phase + t.you as u64).is_multiple_of(2) => -1.,
        _ => 1.,
    };
    let strip = (if left && right { phase / 2 } else { phase }) % 6;
    let g = &t.terrain;
    let half = g.span() / 2.;
    let center = half + side * (strip as f64 + 0.5) * half / 6.;
    let sight = run["light_radius"].as_f64().unwrap_or(0.);
    let me = &t.actors[t.you];
    (0..g.width)
        .filter_map(|col| {
            let x = (col as f64 + 0.5) * g.cell;
            if (x - half) * side < 0. || (x - center).abs() > half / 6. {
                return None;
            }
            let y = g.surface(x, g.top(), me.width / 3.)?;
            let p = [x, y];
            let lit = t
                .actors
                .iter()
                .any(|a| a.alive() && distance(a.feet(), p) <= sight);
            Some((p, (lit, y, (x - center).abs())))
        })
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(p, _)| p)
}

// Allies can pass each other. Keep a real floor under each step, including
// in tunnels where the topmost surface would give a false landing height.
/// Prefer a walk that can actually start. If a dirt shelf blocks the first
/// step and no enemy is in the way, carve out headroom to reach the stairs.
pub(super) fn carry(t: &Turn, r: &Rules, units: &[Unit], dx: f64) -> Option<Action> {
    let me = &t.actors[t.you];
    if let Some(walk) = advance(t, r, dx, me.height * 2., false) {
        return Some(walk);
    }
    if !me.items.is_empty()
        || t.monsters
            .iter()
            .any(|u| u.alive() && !u.passable && u.x >= me.x && u.x <= me.x + dx)
    {
        return None;
    }
    let goal = [me.x + me.width * 0.5, me.y + me.height];
    probe(t, r, units, goal)
        .0
        .or_else(|| advance(t, r, -me.width, me.height, false))
}

fn advance(t: &Turn, r: &Rules, dx: f64, drop: f64, spread: bool) -> Option<Action> {
    let me = &t.actors[t.you];
    let g = &t.terrain;
    let mut y = me.y;
    let mut moved = 0.;
    let mut clear = 0.;
    while moved + r.cell <= dx.abs() + 1e-7 {
        let next = moved + r.cell;
        if me.walk_cost(r, next) > me.stamina + 1e-7 {
            break;
        }
        let x = me.x + dx.signum() * next;
        // When two players share a shaft, the new foothold may be a
        // small step below an overhang, not the top of the entire map.
        let old_x = x - dx.signum() * r.cell;
        let limit = if spread {
            g.climb_limit(r, [old_x, y], me.width)
        } else {
            0
        };
        let floor = if let Some(feet) = (0..=limit)
            .map(|step| y + step as f64 * r.cell)
            .find(|&feet| g.free(me.at(x, feet)))
        {
            g.surface(x, feet, me.width)
        } else {
            g.surface(x, g.top(), me.width)
        };
        let Some(h) = floor else { break };
        if y - h > drop || !g.free(me.at(x, h)) {
            break;
        }
        // High banks must be solid soil with headroom on the way up.
        if h > y + r.stairs as f64 * r.cell + 1e-7
            && h > y + g.climb_limit(r, [old_x, y], me.width) as f64 * r.cell + 1e-7
        {
            let edge = x + dx.signum() * (me.width / 2. - 1e-7);
            let col = (edge / g.cell) as usize;
            if col >= g.width
                || g.rows(y, h - 1e-7).any(|j| g.tiles[j * g.width + col] != 1)
                || !g.free(Rect(me.at(old_x, y).0, me.at(old_x, h).1))
            {
                break;
            }
        }
        let body = me.at(x, h);
        if t.monsters
            .iter()
            .any(|u| u.alive() && !u.passable && u.team != me.team && u.rect().overlaps(body))
        {
            break;
        }
        moved = next;
        y = h;
        // One short step on each side can clear a blocked muzzle.
        if !t.actors.iter().any(|u| {
            u.alive()
                && u.id != me.id
                && u.rect().gap([x, h + r.origin]) <= r.radius
                && !(spread && (x - u.x).abs() > (me.x - u.x).abs() + 1e-7)
        }) {
            clear = moved;
        }
    }
    (clear > 0.).then_some(Action::Walk {
        dx: dx.signum() * clear,
    })
}

fn probe(t: &Turn, r: &Rules, units: &[Unit], goal: Point) -> (Option<Action>, bool) {
    let me = &t.actors[t.you];
    let ground = &t.terrain;
    let crater = r.crater * (1. + me.bonus(r, "crater"));
    let safe = |p: Point| {
        t.actors.iter().filter(|u| u.alive()).all(|u| {
            let gap = u.rect().gap(p);
            if r.friendly_fire && gap <= r.blast {
                return false;
            }
            if gap > crater {
                return true;
            }
            // A nearby escort can be well inside the blast but still stand
            // on solid rock or on the far lip of a ledge. Check the ground
            // under their feet before giving up on a blocked passage.
            if u.id != me.id {
                if me.status("amulet") > 0 {
                    return supported(ground, u, p, crater, 0.);
                }
                // In a shaft as narrow as a player an ally can cover the
                // muzzle completely. Only excavate from that shared spot
                // when no step clears it and the landing is supported.
                return t.step == 0
                    && t.monsters.is_empty()
                    && gap <= r.radius
                    && distance(p, [me.x, me.y + r.origin]) < 1e-7
                    && supported(ground, u, p, crater, crater);
            }
            p[1] - crater >= me.y
                || ground
                    .surface(me.x, p[1] - crater, me.width)
                    .is_some_and(|h| me.y - h <= me.height + crater)
        })
    };
    let [lo, hi] = me.angle_limits(r);
    let mut arcs = candidates(r, me, t.wind, goal);
    // Very high targets may be beyond the arc solver. Test the side wall
    // and ceiling directly, even if the target is almost vertically above us.
    for facing in [Facing::Left, Facing::Right] {
        for angle in [0, 35, 65, 85, 90] {
            for power in [12, 44, r.power[1]] {
                arcs.push((facing, angle, power.clamp(r.power[0], r.power[1])));
            }
        }
    }
    let mut best = None;
    let mut score = f64::INFINITY;
    for (facing, angle, power) in arcs {
        let angle = angle.clamp(lo, hi);
        let (p, hit) = predict(t, r, ground, units, facing, angle, power);
        if matches!(hit, Hit::Out) || !safe(p) {
            continue;
        }
        let damaging = t
            .monsters
            .iter()
            .any(|u| u.alive() && u.team != me.team && !u.scenery() && u.rect().gap(p) <= r.blast);
        let gap = distance(p, goal);
        if !damaging && (gap >= score || !exposed_soil(ground, p, crater)) {
            continue;
        }
        let shot = Action::Shoot {
            facing,
            angle,
            power,
        };
        // As in ordinary play, hand error is used only to veto unsafe fire.
        if let Action::Shoot {
            angle: a, power: v, ..
        } = aim_error(shot.clone(), t, r)
            && (a != angle || v != power)
            && !safe(predict(t, r, ground, units, facing, a, v).0)
        {
            continue;
        }
        if damaging {
            return (Some(shot), true);
        }
        score = gap;
        best = Some(shot);
    }
    (best, false)
}

fn supported(g: &Ground, u: &Unit, p: Point, radius: f64, drop: f64) -> bool {
    let half = u.width * 0.5;
    g.rows(u.y - drop - g.cell, u.y - 1e-7).any(|y| {
        g.cols(u.x - half, u.x + half - 1e-7).any(|x| {
            let tile = g.tiles[y * g.width + x];
            let center = [(x as f64 + 0.5) * g.cell, (y as f64 + 0.5) * g.cell];
            tile != 0 && (tile != 1 || distance(p, center) > radius)
        })
    })
}

fn exposed_soil(g: &Ground, p: Point, radius: f64) -> bool {
    g.rows(p[1] - radius, p[1] + radius).any(|y| {
        g.cols(p[0] - radius, p[0] + radius).any(|x| {
            g.tiles[y * g.width + x] == 1
                && distance(p, [(x as f64 + 0.5) * g.cell, (y as f64 + 0.5) * g.cell]) <= radius
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> (Turn, Rules) {
        let g = Game::new(Data::load("jungle").unwrap(), true, 2, 19);
        let mut t = sample::snapshot(&g, "");
        t.progress = json!({"round":42});
        t.you = 0;
        t.step = 0;
        t.wind = 0.;
        t.actors.truncate(1);
        t.monsters.clear();
        t.boxes.clear();
        t.actors[0].x = t.terrain.span() / 2.;
        t.actors[0].y = 5.;
        t.actors[0].stamina = 100.;
        let rows = (5. / t.terrain.cell).round() as usize;
        t.terrain.tiles.fill(0);
        t.terrain.tiles[..rows * t.terrain.width].fill(1);
        (t, g.r().clone())
    }

    fn cut(g: &mut Ground, x: f64, half: f64, floor: f64, roof: f64) {
        for y in g.rows(floor, roof - 1e-7) {
            for col in g.cols(x - half, x + half - 1e-7) {
                g.tiles[y * g.width + col] = 0;
            }
        }
    }

    #[test]
    fn keep_the_opening_flare_and_special_objectives() {
        let (mut t, r) = arena();
        for run in [
            json!({"sounds":[1],"can_flare":true}),
            json!({"sounds":[1],"carrier":"p0"}),
            json!({"sounds":[1],"kind":"boss"}),
            json!({"sounds":[1],"cage":{"phase":1}}),
        ] {
            assert!(escape(&t, &r, &run).is_none());
        }
        t.progress["round"] = json!(10);
        assert!(escape(&t, &r, &json!({"sounds":[1]})).is_none());
    }

    #[test]
    fn sweep_visits_each_side_and_descends_into_a_supported_shaft() {
        let (mut t, r) = arena();
        let half = t.terrain.span() / 2.;
        let center = half + half / 12.;
        t.actors[0].x = half - 1.;
        cut(&mut t.terrain, center, 0.75, 2., 5.);
        let run = json!({"sounds":[1],"light_radius":1.});
        let p = sweep(&t, &run, 42).unwrap();
        assert!(p[0] > half && p[1] == 2.);
        let Some(Action::Walk { dx }) = escape(&t, &r, &run) else {
            panic!("expected a walk into the trench");
        };
        let me = &t.actors[0];
        assert_eq!(t.terrain.surface(me.x + dx, me.y, me.width), Some(2.));
        let both = json!({"sounds":[-1,1]});
        let a = sweep(&t, &both, 42).unwrap();
        let b = sweep(&t, &both, 49).unwrap();
        assert!((a[0] - half) * (b[0] - half) < 0.);
    }

    #[test]
    fn clear_a_teammates_muzzle_before_firing() {
        let (mut t, r) = arena();
        let mut ally = t.actors[0].clone();
        ally.id = "ally".into();
        t.actors.push(ally);
        let mut foe = t.actors[0].clone();
        foe.id = "enemy".into();
        foe.team += 1;
        foe.x += 6.;
        t.monsters.push(foe);
        let run = json!({"kind":"battle"});
        let lit = json!({"kind":"elite","can_flare":true,"sounds":[]});
        assert!(matches!(escape(&t, &r, &lit), Some(Action::Walk { .. })));
        let Some(Action::Walk { dx }) = escape(&t, &r, &run) else {
            panic!("expected separation");
        };
        t.actors[0].x += dx;
        t.step = 1;
        let shot = escape(&t, &r, &run).unwrap();
        let units = t
            .actors
            .iter()
            .chain(&t.monsters)
            .cloned()
            .collect::<Vec<_>>();
        for action in [shot.clone(), aim_error(shot, &t, &r)] {
            let Action::Shoot {
                facing,
                angle,
                power,
            } = action
            else {
                panic!("expected a shot after walking");
            };
            let (p, _) = predict(&t, &r, &t.terrain, &units, facing, angle, power);
            assert!(t.actors[1].rect().gap(p) > r.crater);
        }
    }

    #[test]
    fn a_carrier_under_an_overhang_cuts_headroom_instead_of_walking_in_place() {
        let (mut t, r) = arena();
        let x = t.actors[0].x;
        let width = t.actors[0].width;
        cut(&mut t.terrain, x, width / 2., 3.5, 4.25);
        t.actors[0].y = 3.5;
        t.actors[0].plane_left = 0;
        t.progress["expedition"] = json!({"carrier":"p0","exit":x + 4.});
        assert!(t.terrain.free(t.actors[0].rect()));
        assert!(!t.terrain.free(t.actors[0].at(x + r.cell, 3.5)));
        let Action::Shoot {
            facing,
            angle,
            power,
        } = aim_error(crate::decide(&t, &r), &t, &r)
        else {
            panic!("expected a shot at the shelf");
        };
        let (p, hit) = predict(&t, &r, &t.terrain, &t.actors, facing, angle, power);
        assert!(matches!(hit, Hit::Tile) && exposed_soil(&t.terrain, p, r.crater));
    }

    #[test]
    fn a_close_escort_on_rock_does_not_block_digging_toward_the_gate() {
        let (mut t, mut r) = arena();
        r.crater = 1.;
        let x = t.actors[0].x;
        let width = t.actors[0].width;
        cut(&mut t.terrain, x - width / 2., width, 3.5, 4.25);
        let rows = (3.5 / r.cell).round() as usize;
        t.terrain.tiles[..rows * t.terrain.width].fill(2);
        t.actors[0].y = 3.5;
        let mut ally = t.actors[0].clone();
        ally.id = "ally".into();
        ally.x -= width;
        t.actors.push(ally);
        t.actors[0].statuses.insert("amulet".into(), 1);
        let Some(Action::Shoot {
            facing,
            angle,
            power,
        }) = carry(&t, &r, &t.actors, 4.)
        else {
            panic!("expected an excavation shot");
        };
        let (p, _) = predict(&t, &r, &t.terrain, &t.actors, facing, angle, power);
        assert!(p[0] > x && t.actors[1].rect().gap(p) <= r.crater);
        t.terrain.crater(p, r.crater);
        assert_eq!(t.terrain.surface(x - width, 3.5, width), Some(3.5));
        assert!(matches!(carry(&t, &r, &t.actors, 4.), Some(Action::Walk { dx }) if dx > 0.));
    }

    #[test]
    fn a_pinned_party_can_open_a_shaft_only_with_a_safe_floor_below() {
        let (mut t, mut r) = arena();
        let x = t.actors[0].x;
        r.crater = 1.;
        cut(&mut t.terrain, x, t.actors[0].width / 2., 2., 4.);
        t.actors[0].y = 2.;
        let mut ally = t.actors[0].clone();
        ally.id = "ally".into();
        t.actors.push(ally);
        let run = json!({"kind":"elite","sounds":[-1],"light_radius":1.});
        assert!(matches!(escape(&t, &r, &run), Some(Action::Shoot { .. })));
        r.friendly_fire = true;
        assert!(escape(&t, &r, &run).is_none());
        r.friendly_fire = false;
        let shaft = t.terrain.clone();
        cut(&mut t.terrain, x, 0.65, 2.1, 3.);
        assert!(matches!(escape(&t, &r, &run), Some(Action::Walk { dx }) if dx.abs() <= 0.21));
        t.terrain = shaft;
        cut(&mut t.terrain, x, 1., 0., 1.9);
        assert!(escape(&t, &r, &run).is_none());
    }

    #[test]
    fn a_buried_listener_can_cut_through_the_wall_without_moving() {
        let (mut t, r) = arena();
        let x = t.actors[0].x;
        cut(&mut t.terrain, x, 0.6, 1., 2.);
        t.actors[0].y = 1.;
        t.actors[0].statuses.insert("bound".into(), 1);
        let run = json!({"sounds":[1]});
        let Some(Action::Shoot {
            facing,
            angle,
            power,
        }) = escape(&t, &r, &run)
        else {
            panic!("expected an excavation shot");
        };
        let (p, hit) = predict(&t, &r, &t.terrain, &t.actors, facing, angle, power);
        assert!(matches!(hit, Hit::Tile) && exposed_soil(&t.terrain, p, r.crater));
        assert!(t.terrain.surface(x, p[1] - r.crater, r.width).is_some());
    }
}
