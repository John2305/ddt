//! Timing, threat markers and per-activation limits in the tower.
use super::{tactics::Board, *};

fn dodge(b: &Board, u: &Unit, radius: f64) -> Option<Action> {
    if b.t.step as usize != b.me.items.len() {
        return None;
    }
    if !u.shadows.iter().any(|p| (p[0] - b.me.x).abs() <= radius) {
        return None;
    }
    let toward = Facing::toward(b.ground.span() / 2. - b.me.x).sign();
    for i in 1..=18 {
        for dx in [toward, -toward] {
            let dx = dx * (i as f64) * 0.25;
            let x = b.me.x + dx;
            if x > 1.6
                && x < b.ground.span() - 1.6
                && u.shadows.iter().all(|p| (x - p[0]).abs() > radius + 0.02)
                && b.units.iter().all(|a| {
                    a.id == b.me.id || !a.alive() || (a.x - x).abs() > (a.width + b.me.width) / 2.
                })
                && b.me.walk_cost(b.r, dx) <= b.me.stamina
                && b.ground.surface(x, b.ground.top(), b.me.width).is_some()
            {
                return Some(Action::Walk { dx });
            }
        }
    }
    None
}

fn recover(b: &Board) -> Action {
    b.tools(&["heal", "double"]).unwrap_or(Action::Shoot {
        facing: b.me.facing,
        angle: 60,
        power: 4,
    })
}

fn heavy(b: &Board, target: &Unit) -> Action {
    if b.me.count("damage") < b.r.power_limit && b.me.stamina >= b.me.cost(b.r, "damage") {
        return Action::Item {
            id: "damage".into(),
        };
    }
    b.hit(target, &[])
}

pub(super) fn decide(b: &Board) -> Option<Action> {
    if let Some(heart) = b.find("heart") {
        if heart.next_move == "barrage"
            && b.knows("spikes")
            && let Some(a) = dodge(b, heart, heart.value("barrage_radius") as f64 / 1000.)
        {
            return Some(a);
        }
        if !b.knows("heart") {
            return Some(b.hit(heart, &["double", "fork"]));
        }
        let remaining = heart.value("damage_left") + heart.shield as i64;
        if remaining <= 0 || b.me.hp as i64 <= heart.value("reflect") {
            return Some(if b.me.hp < b.me.hp_max {
                recover(b)
            } else {
                Action::Skip
            });
        }
        return Some(heavy(b, heart));
    }
    if let Some(clock) = b.find("clock") {
        let smart = b.knows("clock");
        let gears = clock.next_move == "gears";
        let left = clock.value("twelve") - clock.value("dial");
        if (!gears || b.knows("gears"))
            && let Some(Action::Walk { dx }) = dodge(b, clock, clock.status("reach") as f64 / 1000.)
        {
            // Arm the shot while reserving enough stamina to reach cover.
            // Close to midnight even a single tool may end the turn first.
            if (!smart || left > 3)
                && let Some(Action::Item { id }) = b.tools(&["damage", "double"])
                && b.me.stamina - b.me.cost(b.r, &id) >= b.me.walk_cost(b.r, dx)
            {
                return Some(Action::Item { id });
            }
            return Some(Action::Walk { dx });
        }
        // In a drawn-out fight the clock can drain the same three lights
        // faster than a survivor can damage it. Extinguish them between dodges.
        if smart
            && b.round() > 20
            && clock.status("wisps") > 0
            && b.me.count("heal") == 0
            && let Some(flame) =
                b.t.monsters
                    .iter()
                    .filter(|u| u.alive() && u.team == clock.team && u.status("wisp") > 0)
                    .min_by(|a, c| {
                        a.rect()
                            .gap(b.me.feet())
                            .total_cmp(&c.rect().gap(b.me.feet()))
                    })
        {
            return Some(b.hit(flame, &[]));
        }
        let in_danger = |u: &Unit| {
            clock
                .shadows
                .iter()
                .any(|p| (p[0] - u.x).abs() <= clock.status("reach") as f64 / 1000.)
        };
        let waiting =
            b.t.order
                .iter()
                .take_while(|id| **id != clock.id)
                .any(|id| {
                    b.t.actors
                        .iter()
                        .any(|u| u.alive() && u.id == *id && u.id != b.me.id && in_danger(u))
                });
        // Don't ring before a teammate gets the chance to clear a warning.
        if smart && waiting && left <= 3 {
            return Some(if left == 1 {
                Action::Skip
            } else {
                b.hit(clock, &[])
            });
        }
        if (!smart || left >= 2)
            && b.me.hp < b.me.hp_max
            && b.me.hp < clock.next_value
            && b.me.items.is_empty()
            && b.me.stamina >= b.me.cost(b.r, "heal")
        {
            return Some(Action::Item { id: "heal".into() });
        }
        if b.me.count("heal") > 0 {
            return Some(Action::Shoot {
                facing: b.me.facing,
                angle: 55,
                power: 4,
            });
        }
        if smart && left <= 1 {
            // Complete this shot before the bell. If a healthier teammate
            // is next, let them take a dangerous twelfth tick instead.
            if b.me.hp < clock.next_value
                && b.t
                    .order
                    .first()
                    .is_some_and(|id| b.t.actors.iter().any(|a| a.id == *id && a.hp > b.me.hp))
            {
                return Some(Action::Skip);
            }
            return Some(b.hit(clock, &[]));
        }
        return Some(b.hit(clock, &["damage", "double"]));
    }
    if b.find("warden").is_some() || b.find("chanter").is_some() {
        if b.knows("chant")
            && let Some(u) = b.find("chanter")
        {
            return Some(b.shoot(u, &["damage", "double"], true));
        }
        let u = b.find("warden").or_else(|| b.find("chanter"))?;
        return Some(b.hit(u, &["damage", "double"]));
    }
    let glob =
        b.t.monsters
            .iter()
            .filter(|u| matches!(u.kind.as_str(), "glob" | "glob_mid" | "glob_small"))
            .min_by_key(|u| {
                (
                    u.status("splitting") == 0,
                    u.hp,
                    ((u.x - b.me.x).abs() * 100.) as i64,
                )
            })?;
    if b.knows("split") && glob.kind != "glob_small" {
        let margin = glob.hp - glob.hp_max / 2;
        // Keep the split off the initiative bar until our side has a
        // longer uninterrupted run of shots.
        if margin > 0
            && margin <= 420
            && glob.hp > b.r.damage as i32 * b.t.actors.len() as i32
            && b.me.items.is_empty()
            && b.round() <= if b.t.actors.len() < 3 { 4 } else { 10 }
        {
            let run = 1 + b
                .t
                .order
                .iter()
                .take_while(|id| **id != glob.id)
                .filter(|id| b.t.actors.iter().any(|a| a.alive() && a.id == **id))
                .count();
            if run <= b.t.actors.iter().filter(|u| u.alive()).count() {
                return Some(if b.me.hp < b.me.hp_max {
                    recover(b)
                } else {
                    Action::Skip
                });
            }
        }
        if b.me.count("heal") > 0 {
            return Some(recover(b));
        }
    }
    Some(b.hit(glob, &["damage", "double"]))
}

#[test]
fn a_surviving_player_targets_clock_lights_before_another_drain() {
    let mut data = Data::load("tower").unwrap();
    data.isolate(3).unwrap();
    let mut game = Game::new(data, false, 1, 19);
    while game.selecting() {
        game.choose(0).unwrap();
    }
    let mut t = sample::snapshot(&game, "");
    t.you = 0;
    t.wind = 0.;
    t.boxes.clear();
    t.actors[0].x = 10.;
    t.actors[0].y = 3.;
    t.actors[0].stamina = 100.;
    t.terrain.tiles.fill(0);
    let clock = t.monsters.iter_mut().find(|u| u.kind == "clock").unwrap();
    clock.x = 17.;
    clock.shadows.clear();
    clock.next_move = "wisp_drain".into();
    clock.statuses.insert("wisps".into(), 1);
    let mut flame = clock.clone();
    flame.id = "light".into();
    flame.kind = "spark".into();
    flame.role = "object".into();
    flame.boss = false;
    flame.passive = true;
    flame.passable = true;
    flame.x = 6.;
    flame.y = 5.;
    flame.statuses.clear();
    flame.statuses.insert("wisp".into(), 1);
    t.monsters.push(flame);
    t.progress["round"] = json!(20);
    assert!(matches!(super::decide(&t, game.r()), Action::Item { .. }));
    t.progress["round"] = json!(21);
    assert!(matches!(
        super::decide(&t, game.r()),
        Action::Shoot {
            facing: Facing::Left,
            ..
        }
    ));
    t.monsters.pop();
    assert!(matches!(super::decide(&t, game.r()), Action::Item { .. }));
}

#[test]
fn count_before_arming_an_escape_shot() {
    let mut d = Data::load("tower").unwrap();
    d.isolate(3).unwrap();
    let mut g = Game::new(d, false, 3, 19);
    while g.selecting() {
        g.choose(0).unwrap()
    }
    g.act(&Action::Skip).unwrap();
    g.act(&Action::Skip).unwrap();
    let choose = |g: &Game, ignore: &str| super::decide(&sample::snapshot(g, ignore), g.r());
    assert!(matches!(choose(&g, ""), Action::Item { .. }));
    g.units[3].counters.insert("dial".into(), 11);
    assert!(matches!(choose(&g, "clock"), Action::Item { .. }));
    let escape = choose(&g, "");
    assert!(matches!(escape, Action::Walk { .. }));
    g.act(&escape).unwrap();
    let shot = choose(&g, "");
    assert!(matches!(shot, Action::Shoot { .. }));
    g.act(&shot).unwrap();
    assert_eq!(g.current, 3);
    assert_eq!(g.counts["chime_shoot"], 1);
    g.auto();
    assert_eq!(g.units[2].hp, g.units[2].hp_max);
}
