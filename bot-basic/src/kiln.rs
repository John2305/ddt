//! Follow the moving crack, share a jar of glaze and match the kiln's heat.
use super::{tactics::Board, *};

const VOLLEY: &[&str] = &["double", "damage"];

fn lamp<'a>(b: &'a Board) -> Option<&'a Unit> {
    b.t.monsters
        .iter()
        .filter(|u| u.alive() && matches!(u.kind.as_str(), "wick_cat" | "wick_heron" | "wick_toad"))
        .min_by_key(|u| {
            (
                b.knows("wick") && u.status("wick") == 0,
                ((u.x - b.me.x).abs() * 100.) as i64,
            )
        })
}

fn temper(b: &Board, maw: &Unit) -> Action {
    // Only narrow the candidate search. The actual shot still has hand error.
    let mut rules = b.r.clone();
    let hot = maw.status("stoke") != 0;
    if hot {
        let minimum = maw.value("hard_min") as i32 + rules.bot_power_error;
        rules.power[0] = rules.power[0].max(minimum);
    } else {
        let maximum = maw.value("soft_max") as i32 - rules.bot_power_error;
        rules.power[1] = rules.power[1].min(maximum);
    }
    let limited = Board { r: &rules, ..*b };
    let shot = limited.hit(maw, &[]);
    if matches!(shot, Action::Skip) {
        // A strong headwind can put the kiln out of reach of a gentle shot.
        let dx = maw.x - b.me.x;
        if !hot
            && dx.abs() > maw.width
            && let Some(step) = b.walk(dx.signum() * 2.)
        {
            return step;
        }
        return b.hit(maw, VOLLEY);
    }
    b.tools(VOLLEY).unwrap_or(shot)
}

pub(super) fn decide(b: &Board) -> Option<Action> {
    if let Some(elephant) = b.find("bisque_elephant") {
        if b.knows("glaze")
            && elephant.status("glaze") == 0
            && let Some(jar) = b.find("glaze_jar")
        {
            return Some(b.hit(jar, &[]));
        }
        return Some(b.hit(elephant, VOLLEY));
    }
    if let Some(maw) = b.find("kiln_maw") {
        return Some(if b.knows("stoke") {
            temper(b, maw)
        } else {
            b.hit(maw, VOLLEY)
        });
    }
    Some(b.hit(lamp(b)?, VOLLEY))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(stage: usize) -> Game {
        let mut data = Data::load("kiln").unwrap();
        data.isolate(stage).unwrap();
        let mut game = Game::new(data, false, 3, 9);
        while game.selecting() {
            game.choose(0).unwrap();
        }
        game.wind = 0.;
        game
    }

    #[test]
    fn a_lit_lamp_beats_a_closer_target() {
        let game = room(1);
        let mut t = sample::snapshot(&game, "");
        t.actors[0].x = 10.;
        t.monsters.truncate(2);
        for (i, u) in t.monsters.iter_mut().enumerate() {
            u.x = 12. + i as f64 * 5.;
            u.statuses.insert("wick".into(), i as i64);
        }
        for (ignore, expected) in [("", 17.), ("wick", 12.)] {
            t.ignore = ignore.into();
            let b = Board {
                t: &t,
                r: game.r(),
                ground: &t.terrain,
                units: &game.units,
                me: &t.actors[0],
            };
            assert_eq!(lamp(&b).unwrap().x, expected);
        }
    }

    #[test]
    fn refill_once_then_spend_the_volley_on_the_elephant() {
        let game = room(2);
        let mut t = sample::snapshot(&game, "");
        t.you = 0;
        let elephant = t
            .monsters
            .iter()
            .position(|u| u.kind == "bisque_elephant")
            .unwrap();
        for (glaze, ignore, refill) in [(0, "", true), (1, "", false), (0, "glaze", false)] {
            t.monsters[elephant].statuses.insert("glaze".into(), glaze);
            t.ignore = ignore.into();
            t.actors[0].stamina = 100.;
            let a = crate::decide(&t, game.r());
            if refill {
                assert!(matches!(a, Action::Shoot { .. }));
            } else {
                assert!(matches!(a, Action::Item { .. }));
            }
            t.actors[0].stamina = 0.;
            let Action::Shoot {
                facing,
                angle,
                power,
            } = crate::decide(&t, game.r())
            else {
                panic!("expected a shot");
            };
            let (_, hit) = predict(&t, game.r(), &t.terrain, &game.units, facing, angle, power);
            let Hit::Body(index) = hit else {
                panic!("expected to hit the jar or elephant");
            };
            let target = if refill {
                "glaze_jar"
            } else {
                "bisque_elephant"
            };
            assert_eq!(game.units[index].kind, target);
        }
    }

    #[test]
    fn both_power_bands_allow_for_hand_error() {
        let game = room(3);
        let mut t = sample::snapshot(&game, "");
        t.you = 0;
        t.actors.truncate(1);
        t.monsters.retain(|u| u.kind == "kiln_maw");
        let x = t.monsters[0].x;
        t.actors[0].x = if x >= 8. { x - 7. } else { x + 7. };
        t.actors[0].stamina = 0.;
        for hot in [false, true] {
            let maw = &mut t.monsters[0];
            maw.statuses.insert("stoke".into(), i64::from(hot));
            let low = maw.value("hard_min") as i32;
            let high = maw.value("soft_max") as i32;
            let Action::Shoot { power, .. } = crate::decide(&t, game.r()) else {
                panic!("expected a shot");
            };
            let error = game.r().bot_power_error;
            if hot {
                assert!(power - error >= low);
            } else {
                assert!(power + error <= high);
            }
        }
    }
}
