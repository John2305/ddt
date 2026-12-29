//! Small, readable policies. All choices use the same turn as external bots.
use super::{tactics::Board, *};

pub(super) fn decide(b: &Board) -> Option<Action> {
    let foes = &b.t.monsters;
    let hard_party = b.t.actors.len() == 3 && b.t.progress["hard"] == true;
    let nearest = |u: &&Unit| (distance(b.me.feet(), u.feet()) * 100.).round() as i64;
    let attack = |u: &Unit| {
        if u.hp <= b.r.damage as i32 {
            b.hit(u, &[])
        } else if u.hp <= 280 {
            b.hit(u, &["damage"])
        } else {
            b.hit(u, &["damage", "double"])
        }
    };
    if let Some(m) = b.find("mirror") {
        if b.knows("bricks")
            && m.next_move == "collapse"
            && m.shadows.iter().any(|p| (p[0] - b.me.x).abs() <= 0.65)
        {
            for dx in [-1., 1., -1.75, 1.75, -2.5, 2.5] {
                let x = b.me.x + dx;
                if m.shadows.iter().all(|p| (p[0] - x).abs() > 0.68)
                    && !b
                        .t
                        .actors
                        .iter()
                        .any(|a| a.alive() && a.id != b.me.id && (x - a.x).abs() < 0.8)
                    && let Some(a) = b.walk(dx)
                {
                    return Some(a);
                }
            }
        }
        // The most recent shot is the last one copied. Finish with a short
        // healing lob, except on a cave-in or after a harmless copy.
        let last =
            b.t.order
                .iter()
                .find(|id| b.units.iter().any(|u| u.alive() && u.id == **id));
        if b.knows("copy")
            && (b.t.actors.len() > 1 || b.me.hp <= b.me.hp_max / 2)
            && m.next_move != "collapse"
            && m.status("mirror_harmless") == 0
            && last == Some(&m.id)
            && (b.me.count("heal") > 0
                || (b.me.items.is_empty() && b.me.stamina >= b.me.cost(b.r, "heal")))
        {
            return b.tools(&["heal", "double"]).or(Some(Action::Shoot {
                facing: Facing::toward(m.x - b.me.x),
                angle: 55,
                power: 4,
            }));
        }
        // Long copy fights reward a single boosted hit. A second shell
        // would give the mirror a second opportunity to hurt its shooter.
        if b.knows("copy") && hard_party && m.next_move != "collapse" {
            if b.me.count("damage") < b.r.power_limit && b.me.stamina >= b.me.cost(b.r, "damage") {
                return Some(Action::Item {
                    id: "damage".into(),
                });
            }
            return Some(b.shoot(m, &[], true));
        }
        return Some(b.shoot(m, &["damage", "double"], b.t.actors.len() > 1));
    }
    if let Some(m) = b.find("medusa") {
        // In a hard party there are three shooters and the snakes survive
        // a full volley. Focus on their summoner a few rounds sooner.
        let defensive_rounds = if hard_party { 9 } else { 13 };
        if b.knows("gaze") && m.next_move == "gaze" {
            let back = Facing::toward(b.me.x - m.x);
            if b.me.hp < b.me.hp_max / 2
                && b.round() <= defensive_rounds
                && b.t.actors.len() == 3
                && (b.me.count("heal") > 0
                    || (b.me.items.is_empty() && b.me.stamina >= b.me.cost(b.r, "heal")))
            {
                return b.tools(&["heal", "double"]).or(Some(Action::Shoot {
                    facing: back,
                    angle: 55,
                    power: 4,
                }));
            }
            if let Some(u) = foes
                .iter()
                .filter(|u| (u.x - b.me.x) * back.sign() > 0.)
                .min_by_key(nearest)
            {
                let a = attack(u);
                if !matches!(a,Action::Shoot{facing,..} if facing!=back) {
                    return Some(a);
                }
            }
            if b.me.hp < b.me.hp_max
                && b.round() <= defensive_rounds
                && (b.me.count("heal") > 0
                    || (b.me.items.is_empty() && b.me.stamina >= b.me.cost(b.r, "heal")))
            {
                return b.tools(&["heal", "double"]).or(Some(Action::Shoot {
                    facing: back,
                    angle: 55,
                    power: 4,
                }));
            }
            return Some(if b.me.facing == back {
                Action::Skip
            } else {
                Action::Turn
            });
        }
        // Break the trap first if the next two bites would be dangerous.
        // At this distance, the forked shots can all hit the same plant.
        if b.me.status("trapped") > 0
            && (b.me.hp <= b.me.hp_max / 2 || hard_party)
            && let Some(trap) = foes
                .iter()
                .find(|u| u.kind == "flytrap" && u.status(&format!("holds_{}", b.me.id)) > 0)
        {
            return Some(
                if trap.hp > 400 && distance(trap.feet(), b.me.feet()) < 2.0 {
                    b.hit(trap, &["double", "fork"])
                } else {
                    attack(trap)
                },
            );
        }
        // A cornered survivor can otherwise spend every safe turn on the
        // replacement snake. End the summoning cycle with a high shot.
        if b.round() > defensive_rounds && b.knows("gaze") {
            return Some(b.shoot(m, &["damage", "double"], true));
        }
        let biting = foes
            .iter()
            .filter(|u| u.kind == "snake" && distance(u.feet(), b.me.feet()) < 1.65)
            .min_by_key(nearest);
        if let Some(u) = biting {
            return Some(attack(u));
        }
        return Some(attack(m));
    }
    if foes
        .iter()
        .any(|u| matches!(u.kind.as_str(), "nymph" | "leprechaun" | "orc"))
    {
        // Fleeing thieves no longer attack. If the orcs are down, trade one
        // chance at retrieving the loot for a safer entry into the next room.
        if b.knows("steal")
            && b.t.actors.len() == 3
            && foes.iter().all(|u| u.status("fleeing") > 0)
            && b.me.hp < b.me.hp_max * 3 / 4
            && (b.me.count("heal") > 0
                || (b.me.items.is_empty() && b.me.stamina >= b.me.cost(b.r, "heal")))
        {
            return b.tools(&["heal", "double"]).or(Some(Action::Shoot {
                facing: b.me.facing,
                angle: 55,
                power: 4,
            }));
        }
        // Let thieves blink out of the way, clear the immediate danger
        // and intercept them on the route to the stairs.
        let target = foes.iter().min_by_key(|u| {
            (
                b.knows("steal") != (u.kind == "orc"),
                if u.kind == "orc" {
                    nearest(u)
                } else {
                    -(u.x * 100.) as i64
                },
            )
        })?;
        if !b.knows("steal") && target.status("fleeing") > 0 {
            // Chase a thief carrying loot for a close-range shot.
            let dx = target.x - b.me.x;
            if dx.abs() > 2.5
                && let Some(a) = b.walk(dx.signum() * (dx.abs() - 1.5).min(3.))
            {
                return Some(a);
            }
        }
        if target.kind == "orc" && distance(target.feet(), b.me.feet()) < 3. && target.hp > 400 {
            return Some(b.hit(target, &["double", "fork"]));
        }
        return Some(attack(target));
    }
    if foes
        .iter()
        .any(|u| matches!(u.kind.as_str(), "bat" | "snake" | "hob" | "mimic"))
    {
        // Leave the old crater if the remaining bat has kept the party
        // firing from the same ledge for too long.
        if b.round() > 12
            && b.t.step == 0
            && b.me.plane_left > 0
            && b.me.plane_wait == 0
            && foes.iter().all(|u| u.kind == "bat")
        {
            return Some(Action::Plane {
                facing: Facing::toward(b.ground.span() / 2. - b.me.x),
                angle: 65,
                power: 35,
            });
        }
        let fake = b.t.boxes.iter().find(|v| !v.rotating);
        if !b.knows("mimic")
            && b.round() <= 5
            && b.me.hp < b.me.hp_max
            && let Some(v) =
                b.t.boxes
                    .iter()
                    .filter(|v| v.kind == "heal" && (v.x - b.me.x).abs() < 4.5)
                    .min_by(|x, y| (x.x - b.me.x).abs().total_cmp(&(y.x - b.me.x).abs()))
            && let Some(a) = b.walk(v.x - b.me.x)
        {
            return Some(a);
        }
        let target = foes.iter().min_by_key(|u| (u.kind == "bat", nearest(u)))?;
        if let Some(v) = fake
            && b.knows("mimic")
            && target.kind == "bat"
        {
            return b
                .tools(&["damage", "double"])
                .or_else(|| Some(b.aim([v.x, v.y], None, false)));
        }
        // Bats wander. Use the lull to patch up a wounded party before
        // entering the next room. Alternate with attacks even if hurt.
        let emergency = b.me.hp <= b.me.hp_max / 4
            && b.t
                .actors
                .iter()
                .filter(|a| a.alive() && a.hp <= a.hp_max / 2)
                .count()
                >= 2
            && target.hp > (b.r.damage * (1. + b.r.power_bonus)) as i32;
        if ((fake.is_none() && target.kind == "bat") || emergency)
            && b.round().is_multiple_of(2)
            && b.round() <= 8
            && b.t.actors.len() == 3
            && let Some(low) =
                b.t.actors
                    .iter()
                    .filter(|a| a.alive() && a.hp < a.hp_max * 3 / 4)
                    .min_by_key(|a| a.hp)
            && (b.me.count("heal") > 0
                || (b.me.items.is_empty() && b.me.stamina >= b.me.cost(b.r, "heal")))
        {
            if low.id == b.me.id {
                return b.tools(&["heal", "double"]).or(Some(Action::Shoot {
                    facing: b.me.facing,
                    angle: 55,
                    power: 4,
                }));
            }
            return Some(b.hit(low, &["heal", "double"]));
        }
        return Some(attack(target));
    }
    None
}
