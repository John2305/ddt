//! Follow the visible route, choose a safe lane and dig in the roller's path.
use super::{tactics::Board, *};

fn escape_plane(b: &Board, smart: bool) -> Option<Action> {
    if b.me.plane_left == 0 || b.me.plane_wait > 0 || b.t.step > 1 {
        return None;
    }
    let power = b.t.progress["plane_power"].as_i64()? as i32;
    let mut best = None;
    let mut far = b.me.x + 1.2;
    for strength in (20..=power).rev().step_by(2) {
        for angle in [40, 47, 54, 33, 61, 68, 74] {
            let mut f = Flight::new(
                b.r,
                [b.me.x, b.me.y + b.r.origin],
                1.,
                angle as f64,
                strength as f64,
                b.me.wind(b.r, b.t.wind),
            );
            let (p, hit) = loop {
                let p = f.p;
                let q = f.advance();
                if let Some(c) = trace(b.ground, b.units, &[], b.t.you, p, q, b.r) {
                    break c;
                }
            };
            if !matches!(hit, Hit::Tile)
                || p[0] <= far
                || p[0] >= b.ground.span() - b.me.width * 0.5
            {
                continue;
            }
            if smart
                && b.t.monsters.iter().any(|u| match u.kind.as_str() {
                    "fruit_up" => u.x >= b.me.x - 0.4 && u.x <= p[0] + 0.5,
                    "fruit_down" => u.x >= b.me.x - 0.5 && u.x <= p[0] + 0.5,
                    "spike" | "flag_false" => (u.x - p[0]).abs() < 0.7,
                    _ => false,
                })
            {
                continue;
            }
            far = p[0];
            best = Some(Action::Plane {
                facing: Facing::Right,
                angle,
                power: strength,
            });
        }
        if far > b.me.x + 5. {
            break;
        }
    }
    best
}
fn gate(b: &Board, door: &Unit) -> Action {
    let smart = b.knows("gate");
    let x = b.me.x;
    if door.x - x <= 0.2 {
        return b
            .walk(if door.x < x - 0.1 { door.x - x } else { 0.15 })
            .unwrap_or(Action::Skip);
    }
    let fruit =
        b.t.monsters
            .iter()
            .filter(|u| u.kind == "fruit_down" && u.x > x - 0.5)
            .min_by(|u, v| u.x.total_cmp(&v.x));
    if smart
        && let Some(u) = fruit
        && u.x - x < 5.4
    {
        if let Some(edge) = b.find("thorn_wall").and_then(|u| u.shadows.first()) {
            let step = edge[0] + b.me.width * 0.5 + 0.1 - x;
            if step > 0.
                && x + step < u.x - 0.55
                && let Some(a) = b.walk(step)
            {
                return a;
            }
        }
        return b.hit(u, &[]);
    }
    let danger =
        b.t.monsters
            .iter()
            .filter(|u| smart && matches!(u.kind.as_str(), "spike" | "flag_false") && u.x >= x)
            .map(|u| u.x - x - 0.75)
            .min_by(f64::total_cmp)
            .unwrap_or(30.);
    let mut walk = (door.x - x).min(b.me.stamina / b.r.move_cost + b.me.free_walk);
    let mut obstacle = None;
    let mut y = b.me.y;
    for k in 1..=(walk / b.r.cell).ceil() as usize {
        let dx = k as f64 * b.r.cell;
        let top = b
            .ground
            .surface(x + dx, b.ground.top(), b.me.width)
            .unwrap_or(0.);
        let limit = if top > y + b.r.cell * b.r.stairs as f64 + 1e-6 {
            b.ground
                .climb_limit(b.r, [x + dx - b.r.cell, y], b.me.width)
        } else {
            b.r.stairs
        };
        if top - y > limit as f64 * b.r.cell + 1e-6 || y - top > 0.8 {
            obstacle = Some([x + dx + b.me.width * 0.5, top - 0.1]);
            walk = (dx - 0.15).max(0.);
            break;
        }
        y = top;
    }
    if (danger < walk || obstacle.is_some())
        && let Some(a) = escape_plane(b, smart)
    {
        return a;
    }
    if let Some(a) = b.walk(walk.min(danger).max(0.)) {
        return a;
    }
    if let Some(p) = obstacle
        && p[1] > b.me.y + 0.05
    {
        // Leave the crowd before digging so the shell clears the muzzle.
        if b.t.actors.iter().any(|a| {
            a.id != b.me.id && a.alive() && a.rect().gap([x, b.me.y + b.r.origin]) <= b.r.radius
        }) && let Some(a) = b.walk(-b.me.width)
        {
            return a;
        }
        return b.aim(p, None, false);
    }
    if smart && let Some(f) = fruit {
        return b.hit(f, &[]);
    }
    Action::Skip
}
fn canopy(b: &Board, u: &Unit) -> Action {
    let radius = u.status("reach") as f64 / 1000.;
    let clear = |x: f64| u.shadows.iter().all(|p| (x - p[0]).abs() > radius + 0.02);
    if b.knows("fruit") && !clear(b.me.x) {
        for k in 1..=20 {
            for sign in [1., -1.] {
                let dx = sign * k as f64 * 0.25;
                let x = b.me.x + dx;
                if x > 0.5
                    && x < u.x - (u.width + b.me.width) * 0.5
                    && clear(x)
                    && let Some(a) = b.walk(dx)
                {
                    return a;
                }
            }
        }
    }
    b.hit(u, &["damage", "double"])
}
fn roll(b: &Board, u: &Unit) -> Action {
    if b.knows("pit") && u.status("stuck") == 0 {
        let end = u.shadows.last().map_or(u.x, |p| p[0]);
        if let Some(pits) = b.t.progress["pits"].as_array() {
            for p in pits {
                let Some(x) = p[0].as_f64() else { continue };
                if x < u.x.min(end) || x > u.x.max(end) {
                    continue;
                }
                let y = b
                    .ground
                    .surface(x, b.ground.top(), 0.15)
                    .unwrap_or_default();
                if y >= p[1].as_f64().unwrap_or(0.) - 0.15 {
                    return b.aim([x, y], None, true);
                }
            }
        }
    }
    b.hit(u, &["damage", "double"])
}
pub(super) fn decide(b: &Board) -> Option<Action> {
    if let Some(u) = b.find("door") {
        return Some(gate(b, u));
    }
    if let Some(u) = b.find("crown") {
        return Some(canopy(b, u));
    }
    b.find("roller").map(|u| roll(b, u))
}

#[test]
fn a_plane_overshooting_the_gate_can_backtrack_and_chase_it() {
    let mut g = Game::new(Data::load("orchard").unwrap(), false, 1, 413);
    g.choose(0).unwrap();
    g.teleport(0, [27.4, 3.]);
    let a = super::decide(&sample::snapshot(&g, ""), g.r());
    assert!(matches!(a,Action::Walk{dx} if dx<0.));
    g.act(&a).unwrap();
    assert_eq!(g.counts["door_run"], 1);
    g.act(&Action::Skip).unwrap();
    let chase = super::decide(&sample::snapshot(&g, ""), g.r());
    g.act(&chase).unwrap();
    assert_eq!(g.stage, 1);
}

#[test]
fn clear_the_gate_when_several_players_land_next_to_the_last_step() {
    let mut data = Data::load("orchard").unwrap();
    data.isolate(1).unwrap();
    let mut g = Game::new(data, false, 3, 93445);
    while g.selecting() {
        g.choose(0).unwrap()
    }
    while g.result.is_none() && g.round <= 20 {
        let t = sample::snapshot(&g, "");
        let a = aim_error(super::decide(&t, g.r()), &t, g.r());
        g.act(&a).unwrap();
    }
    assert_eq!(g.result, Some(0));
}
