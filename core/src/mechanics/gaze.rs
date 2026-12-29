use super::*;

// The same sight line drives both the warning and the actual gaze. A player
// can turn, move, or dig cover between the warning and the next activation.
fn sight(g: &Game, i: usize, j: usize, m: &Move) -> (Point, Point, &'static str) {
    let medusa = &g.units[i];
    let player = &g.units[j];
    let height = m.params.get("eye_height").and_then(Value::as_f64);
    let from = [medusa.x, medusa.y + height.unwrap_or(medusa.height / 2.)];
    let to = [player.x, player.y + player.height / 2.];
    if (medusa.x - player.x) * player.facing.sign() <= 0. {
        (from, to, "back")
    } else if let Some(t) = g.ground.hit(from, to, 0.) {
        (from, lerp(from, to, t), "ground")
    } else {
        (from, to, "")
    }
}

// Alternate living seats. Keep the summon on the side away from Medusa so
// shooting back at it can double as a way of avoiding the gaze.
fn landing(g: &Game, i: usize, m: &Move) -> Option<Point> {
    let seats = g.living();
    if seats.is_empty() {
        return None;
    }
    let n = g.units[i].value("snakes") as usize;
    let target = &g.units[seats[n % seats.len()]];
    let away = Facing::toward(target.x - g.units[i].x).sign();
    let snake = &g.data.monsters[&m.kind];
    let half = snake.width / 2.;
    let span = g.ground.span();
    let center = (target.x + away * m.distance).clamp(half, span - half);
    let step = snake.width.max(g.r().cell);
    for k in 0..=(span / step).ceil() as usize {
        let d = away * k as f64 * step;
        for x in [center + d, center - d] {
            if !(half..=span - half).contains(&x) {
                continue;
            }
            let Some(y) = g.ground.surface(x, g.ground.top(), snake.width) else {
                continue;
            };
            let body = Rect([x - half, y], [x + half, y + snake.height]);
            if !g.units.iter().any(|u| u.alive() && u.rect().overlaps(body)) {
                return Some([x, y]);
            }
        }
    }
    None
}

fn holds(g: &Game, i: usize, j: usize) -> bool {
    g.units[i].status(&format!("holds_{}", g.units[j].id)) > 0
}

pub(super) fn preview(g: &Game, i: usize, m: &Move) -> Vec<Point> {
    match m.id.as_str() {
        "call_snake" => landing(g, i, m).into_iter().collect(),
        "spit_stone" => vec![g.units[g.nearest(i)].feet()],
        "gaze" | "snap" => g
            .living()
            .into_iter()
            .filter(|&j| {
                if m.id == "snap" {
                    holds(g, i, j)
                } else {
                    sight(g, i, j, m).2.is_empty()
                }
            })
            .map(|j| g.units[j].feet())
            .collect(),
        _ => vec![],
    }
}

fn look(g: &mut Game, i: usize, m: &Move) {
    g.status(i, "eyes_next", 0);
    for j in g.living() {
        let (from, end, blocked) = sight(g, i, j, m);
        g.emit(
            "gaze",
            Some(i),
            Some(j),
            end,
            json!({"from":from,"blocked":blocked}),
        );
        match blocked {
            "back" => g.mark("gaze_back"),
            "ground" => g.mark("gaze_cover"),
            _ => {
                g.status(j, "stone", 1);
                g.mark("petrified");
            }
        }
    }
}

// Each trap owns its catches. Falling into a crater after being caught does
// not free a player, and destroying one plant only opens that plant's jaws.
fn grip(g: &mut Game, i: usize, j: usize, range: f64) {
    let held = holds(g, i, j);
    let catch = g.units[i].alive()
        && g.units[j].alive()
        && (held || distance(g.units[i].feet(), g.units[j].feet()) <= range + 1e-8);
    if held == catch {
        return;
    }
    let key = format!("holds_{}", g.units[j].id);
    let count = g.units[j].status("trapped") + if catch { 1 } else { -1 };
    g.status(i, &key, i64::from(catch));
    g.status(j, "trapped", count);
    g.mark(if catch { "trap_catch" } else { "trap_release" });
}

pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    match (phase, m.id.as_str()) {
        (Phase::Act, "call_snake") => {
            if let Some([x, _]) = landing(g, i, m) {
                g.spawn(&m.kind, x, String::new());
                *g.units[i].counters.entry("snakes".into()).or_default() += 1;
            }
        }
        (Phase::Act, "spit_stone") => {
            super::throw::apply(g, i, m, Phase::Act);
            g.status(i, "eyes_next", 1);
        }
        (Phase::Act, "gaze") => look(g, i, m),
        (Phase::Spawn | Phase::OtherEnd(_) | Phase::Death, "grip") => {
            for j in 0..g.seats {
                grip(g, i, j, m.range);
            }
        }
        (Phase::Pass { unit: j, .. } | Phase::OtherDown(j), "grip") if j < g.seats => {
            // In flight the pass point belongs to the plane. Only the
            // player's feet on touchdown can be caught.
            grip(g, i, j, m.range);
        }
        (Phase::Act, "snap") => {
            for j in g.living() {
                if holds(g, i, j) {
                    g.mark("trap_bite");
                    g.hurt(j, m.damage, g.units[i].feet());
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chamber(seats: usize) -> Game {
        let mut data = Data::load("letters").unwrap();
        data.isolate(3).unwrap();
        data.dungeon.stages[0].params.clear();
        data.r.box_period = usize::MAX;
        data.monsters.get_mut("medusa").unwrap().speed = 110.;
        let f = data.monsters.get_mut("flytrap").unwrap();
        f.speed = 120.;
        f.moves[0].damage = 100.;
        let mut g = Game::new(data, false, seats, 71);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        let speed = g.r().speed;
        for player in &mut g.units[..seats] {
            player.boosts.clear();
            player.speed = speed;
            player.shield = 0;
        }
        g
    }

    fn activate(g: &mut Game, expected: &str) {
        for _ in 0..40 {
            if g.actor().kind == "medusa" {
                assert_eq!(g.actor().next_move, expected);
                g.auto();
                return;
            }
            if g.automatic() {
                g.auto();
            } else {
                g.act(&Action::Skip).unwrap();
            }
        }
        panic!("Medusa did not act");
    }

    #[test]
    fn warned_summon_real_stone_projectile_and_gaze_cycle() {
        let mut g = chamber(3);
        let landing = g.units[3].shadows[0];
        activate(&mut g, "call_snake");
        let snake = g.units.iter().find(|u| u.kind == "snake").unwrap();
        assert_eq!(snake.feet(), landing);
        assert_eq!(g.units[3].value("snakes"), 1);
        assert_eq!(g.units[3].shadows, [g.units[2].feet()]);
        activate(&mut g, "spit_stone");
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "fire" && e["ammo"] == "spit_stone")
        );
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "damage" && e["source"] == "boss")
        );
        assert_eq!(g.units[3].next_move, "gaze");
        assert_eq!(g.units[3].status("eyes_next"), 1);
        activate(&mut g, "gaze");
        assert_eq!(g.units[3].status("eyes_next"), 0);
        assert_eq!(g.units[3].next_move, "call_snake");
        assert!(g.units[3].shadows[0][0] > g.units[1].x);
        for id in ["call_snake", "spit_stone", "gaze"] {
            assert_eq!(g.counts.get(id), Some(&1));
        }
        assert!(!g.counts.contains_key("unwarned"));
    }

    #[test]
    fn warning_tracks_cover_and_free_turn_only_exposed_player_skips() {
        let mut g = chamber(3);
        // Keep exactly one bite between the gaze and the lost turn.
        let speed = g.r().speed;
        for foe in &mut g.units[3..] {
            foe.speed = speed;
        }
        g.units[3].cursor = 2;
        g.intents();
        assert_eq!(g.units[3].shadows.len(), 3);
        g.wall([14., g.map().ground], 0.5, 2.);
        g.intents();
        assert_eq!(g.units[3].shadows, [g.units[0].feet(), g.units[2].feet()]);
        g.act(&Action::Skip).unwrap();
        g.act(&Action::Skip).unwrap();
        let stamina = g.actor().stamina;
        g.act(&Action::Turn).unwrap();
        assert_eq!(g.current, 2);
        assert_eq!(g.actor().stamina, stamina);
        assert_eq!(g.actor().facing, Facing::Left);
        assert_eq!(g.units[3].shadows, [g.units[0].feet()]);
        activate(&mut g, "gaze");
        assert_eq!(g.units[0].status("stone"), 1);
        assert_eq!(g.units[1].status("stone"), 0);
        assert_eq!(g.units[2].status("stone"), 0);
        for id in ["gaze_back", "gaze_cover", "petrified"] {
            assert_eq!(g.counts.get(id), Some(&1));
        }
        let bite = g.data.monsters["flytrap"].moves[0].damage as i32;
        let hp = g.units[0].hp;
        g.auto();
        assert_eq!(g.units[0].hp, hp - 2 * bite);
        g.auto();
        assert_eq!(g.units[1].hp, hp - bite);
        assert_eq!(g.current, 0);
        assert!(g.automatic());
        assert!(g.act(&Action::Turn).is_err());
        g.auto();
        assert_eq!(g.units[0].status("stone"), 0);
        assert_eq!(g.current, 1);
        assert!(!g.automatic());
        assert_eq!(g.counts.get("stone_skip"), Some(&1));
        assert!(!g.counts.contains_key("unwarned"));
    }

    #[test]
    fn a_deep_crater_blocks_sight_but_does_not_open_the_trap() {
        let mut g = chamber(1);
        g.units[1].cursor = 2;
        g.intents();
        assert_eq!(g.units[1].shadows, [g.actor().feet()]);
        g.dig([g.actor().x, g.map().ground - 0.55], 0.8);
        g.settle();
        g.intents();
        assert!(g.actor().y + g.actor().height < g.map().ground);
        assert!(g.units[1].shadows.is_empty());
        activate(&mut g, "gaze");
        assert_eq!(g.counts.get("gaze_cover"), Some(&1));
        assert_eq!(g.units[0].status("stone"), 0);
        assert_eq!(g.units[0].status("trapped"), 1);
    }

    #[test]
    fn trapped_player_can_shoot_but_not_walk_or_fly() {
        let mut g = chamber(1);
        let left = 2;
        assert_eq!(g.actor().status("trapped"), 1);
        assert_eq!(g.units[left].shadows, [g.actor().feet()]);
        let planes = g.actor().plane_left;
        let stamina = g.actor().stamina;
        for action in [
            Action::Walk { dx: 1. },
            Action::Plane {
                facing: Facing::Right,
                angle: 55,
                power: 35,
            },
        ] {
            assert_eq!(g.act(&action).unwrap_err(), "trapped");
        }
        assert_eq!(g.actor().plane_left, planes);
        assert_eq!(g.actor().stamina, stamina);
        g.spawn("flytrap", 9., String::new());
        assert_eq!(g.actor().status("trapped"), 2);
        g.units[left].hp = 1;
        g.wind = 0.;
        g.act(&Action::Shoot {
            facing: Facing::Left,
            angle: 0,
            power: 50,
        })
        .unwrap();
        assert!(!g.units[left].alive());
        assert_eq!(g.units[0].status("trapped"), 1);
        assert_eq!(g.units[0].facing, Facing::Left);
        g.down(g.units.len() - 1);
        assert_eq!(g.units[0].status("trapped"), 0);
        assert_eq!(g.counts.get("trap_release"), Some(&2));
    }

    #[test]
    fn entering_range_stops_the_walk_and_holds_until_death() {
        let mut g = chamber(3);
        let left = 4;
        g.act(&Action::Skip).unwrap();
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.actor().status("trapped"), 0);
        g.act(&Action::Walk { dx: -3. }).unwrap();
        let range = g.data.monsters["flytrap"].traits[0].range;
        assert!((g.actor().x - g.units[left].x - range).abs() < 1e-7);
        assert_eq!(g.actor().status("trapped"), 1);
        assert_eq!(g.units[left].shadows, [g.units[0].feet(), g.actor().feet()]);
        g.push(2, 1.);
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.units[2].status("trapped"), 1);
        g.down(2);
        assert_eq!(g.units[2].status("trapped"), 0);
        assert!(holds(&g, left, 0));
        g.down(left);
        assert_eq!(g.units[0].status("trapped"), 0);
        assert_eq!(g.units[1].status("trapped"), 1);
    }
}
