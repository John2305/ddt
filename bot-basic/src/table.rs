//! Card-table policy. Read only the visible units and the public run view.
use super::*;

fn exposed(u: &Unit) -> bool {
    u.alive() && u.visible() && u.role == "monster" && u.status("joker_ghost") == 0
}

fn guarded(t: &Turn, me: &Unit, target: &Unit) -> bool {
    let suit = target.status("suit");
    if suit == 0 || target.status("rank") == 11 {
        return false;
    }
    let dx = target.x - me.x;
    t.monsters.iter().any(|j| {
        let front = j.x - me.x;
        exposed(j)
            && !j.frozen
            && dx * front > 0.
            && front.abs() < dx.abs()
            && ((j.status("rank") == 11 && j.status("suit") == suit)
                || (j.status("joker_rank") == 11 && j.status("joker_suit") == suit))
    })
}

fn target<'a>(t: &'a Turn, me: &Unit, jokers: &Value) -> Option<&'a Unit> {
    let priority = |u: &Unit| {
        // Colour moves between the two bodies. The model name never changes.
        if jokers["colored"] == u.id.as_str() || u.status("joker_color") > 0 {
            return 10;
        }
        if guarded(t, me, u) {
            return 0;
        }
        match (u.next_move.as_str(), u.kind.as_str()) {
            ("heart_mend", _) | (_, "suit_heart") => 9,
            ("king_order" | "queen_deal", _) => 8,
            (_, "king_heart") => 7,
            _ if u.status("rank") == 12 => 6,
            _ if u.status("rank") == 13 => 5,
            _ if u.status("ace") > 0 => 4,
            _ if u.status("rank") == 11 => 1,
            _ => 2,
        }
    };
    let gap = |u: &Unit| u.rect().gap(me.feet());
    t.monsters.iter().filter(|u| exposed(u)).max_by(|a, b| {
        priority(a)
            .cmp(&priority(b))
            .then_with(|| gap(b).total_cmp(&gap(a)))
    })
}

// A visible shield must be removed before the ace tests a single pellet.
// Do not buy a fork or another volley against that threshold.
fn charge_ace(me: &Unit, enemy: &Unit, r: &Rules, run: &Value) -> bool {
    let count = me.count("damage");
    if count >= r.power_limit
        || !r.items.contains_key("damage")
        || me.stamina < me.cost(r, "damage")
    {
        return false;
    }
    let split = me.count("double") + me.count("fork") > 0 || run["hand"]["pending"].is_string();
    let effect = |id: &str| run["effects"][id].as_f64().unwrap_or(0.);
    let nominal = r.damage
        * (1. + count as f64 * r.power_bonus)
        * (1. + (effect("damage_pct") + effect("single_pct")) / 100.)
        * (1. + me.bonus(r, "damage"))
        * (1. + me.bonus)
        * (1. - me.status("slime") as f64 / 100.)
        + effect("hit");
    split || nominal.round() < enemy.status("ace") as f64 + f64::from(enemy.shield)
}

// A remote bot may still have the stage's original rules. Use the live
// values, without applying a wind inversion or gravity change twice.
fn live_rules(r: &Rules, jokers: &Value) -> Option<Rules> {
    let physics = &jokers["physics"];
    if !physics.is_object() {
        return None;
    }
    let mut live = r.clone();
    if let Some(g) = physics["gravity"].as_f64().filter(|&g| g > 0.) {
        live.gravity = g;
    }
    if let Some(k) = physics["wind_factor"].as_f64() {
        live.wind_factor = k;
    }
    if let Some(b) = physics["blast"].as_f64().filter(|&b| b > 0.) {
        live.blast = b;
    }
    if let Some(c) = physics["crater"].as_f64().filter(|&c| c > 0.) {
        live.crater = c;
    }
    Some(live)
}

pub(super) fn aim(t: &Turn, r: &Rules, run: &Value) -> Option<Action> {
    if run["theme"] != "suits" || t.error.is_some() || t.actors.iter().any(|a| a.cage > 0) {
        return None;
    }
    let me = t.actors.get(t.you)?;
    if !me.alive() || me.frozen || me.count("ice") > 0 {
        return None;
    }
    let jokers = &run["jokers"];
    let enemy = target(t, me, jokers)?;
    let exchange = jokers["rule"] == "exchange" || enemy.status("joker_rule") == 4;
    if exchange && me.count("heal") == 0 {
        if me.count("damage") == 0
            && r.items.contains_key("heal")
            && me.stamina >= me.cost(r, "heal")
        {
            return Some(Action::Item { id: "heal".into() });
        }
        // Firing a regular shell here would restore the shared boss bar.
        return Some(Action::Skip);
    }
    if !exchange && me.count("heal") > 0 {
        return None;
    }
    let ace = enemy.status("ace") > 0;
    if ace && !exchange && charge_ace(me, enemy, r, run) {
        return Some(Action::Item {
            id: "damage".into(),
        });
    }
    let active = live_rules(r, jokers);
    let r = active.as_ref().unwrap_or(r);
    let units = t
        .actors
        .iter()
        .chain(
            t.monsters
                .iter()
                .filter(|u| u.visible() && u.status("joker_ghost") == 0),
        )
        .cloned()
        .collect::<Vec<_>>();
    let board = tactics::Board {
        t,
        r,
        me,
        ground: &t.terrain,
        units: &units,
    };
    let nose = jokers["nose"].as_array();
    let shot = if let Some(nose) = nose {
        // Passing no body target scores the point of impact itself, rather
        // than accepting the first hit anywhere on the coloured joker.
        board.aim(
            [nose.first()?.as_f64()?, nose.get(1)?.as_f64()?],
            None,
            false,
        )
    } else {
        board.shoot(enemy, &[], enemy.status("suit") == 3)
    };
    let Action::Shoot {
        facing,
        angle,
        power,
    } = shot
    else {
        return None;
    };
    if exchange {
        // A small aim error can turn a near miss over a teammate's head
        // into a direct hit. Veto unsafe shots, never compensate the aim.
        let unsafe_hit = |a, v| {
            let (p, _) = predict(t, r, &t.terrain, &units, facing, a, v);
            t.actors
                .iter()
                .any(|u| u.alive() && u.rect().gap(p) <= r.blast)
        };
        if unsafe_hit(angle, power)
            || matches!(aim_error(shot.clone(), t, r),
                Action::Shoot {angle: a, power: v, ..}
                if (a, v) != (angle, power) && unsafe_hit(a, v))
        {
            return Some(Action::Skip);
        }
    }
    if ace || exchange || nose.is_some() {
        Some(shot)
    } else {
        Some(crate::expedition::attack(t, r, run, shot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range() -> (Turn, Rules, Value) {
        let g = Game::new(Data::load("jungle").unwrap(), true, 2, 19);
        let mut t = sample::snapshot(&g, "");
        t.you = 0;
        t.wind = 0.;
        t.boxes.clear();
        t.actors.truncate(1);
        let me = &mut t.actors[0];
        me.x = 3.;
        me.y = 3.;
        me.stamina = 100.;
        me.items.clear();
        t.monsters.clear();
        t.terrain.tiles.fill(0);
        let rows = (3. / t.terrain.cell).round() as usize;
        t.terrain.tiles[..rows * t.terrain.width].fill(1);
        (t, g.r().clone(), json!({"theme":"suits"}))
    }

    fn card(kind: &str, x: f64, suit: i64, rank: i64) -> Unit {
        let mut u = Unit::default();
        u.id = kind.into();
        u.kind = kind.into();
        u.role = "monster".into();
        u.team = 1;
        u.x = x;
        u.y = 3.;
        u.width = 1.;
        u.height = 1.;
        u.hp = 250;
        u.hp_max = 250;
        u.statuses.insert("suit".into(), suit);
        u.statuses.insert("rank".into(), rank);
        if rank == 1 {
            u.statuses.insert("ace".into(), 250);
        }
        u
    }

    #[test]
    fn an_ace_needs_one_heavy_pellet_even_on_a_volley_build() {
        let (mut t, mut r, mut run) = range();
        run["school_counts"] = json!({"volley":3});
        t.monsters.push(card("suit_diamond", 11., 3, 1));
        r.damage = 160.;
        r.power_bonus = 0.6;
        r.power_limit = 2;
        r.items.insert("damage".into(), 20.);
        assert!(matches!(aim(&t, &r, &run), Some(Action::Item { id }) if id == "damage"));
        t.actors[0].items.push("damage".into());
        assert!(matches!(aim(&t, &r, &run), Some(Action::Shoot { angle, .. }) if angle > 45));
        t.monsters[0].shield = 20;
        assert!(matches!(aim(&t, &r, &run), Some(Action::Item { id }) if id == "damage"));
        t.actors[0].items.push("damage".into());
        assert!(matches!(aim(&t, &r, &run), Some(Action::Shoot { .. })));
    }

    #[test]
    fn a_frozen_jack_cannot_cover_the_healer() {
        let (mut t, _, run) = range();
        t.monsters.push(card("suit_club", 7., 4, 8));
        t.monsters.push(card("jack_heart", 9., 2, 11));
        t.monsters.push(card("suit_heart", 11., 2, 6));
        let pick = |t: &Turn| {
            target(t, &t.actors[0], &run["jokers"])
                .unwrap()
                .kind
                .clone()
        };
        assert_eq!(pick(&t), "suit_club");
        t.monsters[1].frozen = true;
        assert_eq!(pick(&t), "suit_heart");
        t.monsters[2].statuses.insert("hidden".into(), 1);
        assert_eq!(pick(&t), "suit_club");
    }

    #[test]
    fn regular_cards_keep_the_build_and_a_failed_purchase_is_not_repeated() {
        let (mut t, r, mut run) = range();
        t.monsters.push(card("suit_heart", 11., 2, 6));
        run["school_counts"] = json!({"volley":2});
        assert!(matches!(aim(&t, &r, &run), Some(Action::Item { id }) if id == "double"));
        t.actors[0].stamina = 0.;
        assert!(matches!(aim(&t, &r, &run), Some(Action::Shoot { .. })));
        t.error = Some("stamina".into());
        assert!(aim(&t, &r, &run).is_none());
    }

    #[test]
    fn swap_and_exchange_use_the_current_colour_and_one_healing_shell() {
        let (mut t, r, mut run) = range();
        let mut ghost = card("joker_color", 7., 0, 0);
        ghost.statuses.insert("joker_ghost".into(), 1);
        t.monsters.push(ghost);
        t.monsters.push(card("joker_plain", 11., 0, 0));
        run["jokers"] = json!({
            "colored":"joker_plain","rule":"exchange",
            "physics":{"wind_factor":-0.3,"gravity":6.0}
        });
        let j = &run["jokers"];
        let live = live_rules(&r, j).unwrap();
        assert_eq!((live.gravity, live.wind_factor), (6., -0.3));
        assert_eq!(target(&t, &t.actors[0], j).unwrap().id, "joker_plain");
        assert!(matches!(aim(&t, &r, &run), Some(Action::Item { id }) if id == "heal"));
        t.actors[0].items.push("heal".into());
        assert!(matches!(aim(&t, &r, &run), Some(Action::Shoot { .. })));
        t.monsters[0].statuses.insert("joker_ghost".into(), 0);
        t.monsters[0].statuses.insert("joker_rank".into(), 11);
        assert_eq!(target(&t, &t.actors[0], j).unwrap().id, "joker_plain");
        t.actors[0].items.clear();
        t.actors[0].stamina = 0.;
        assert!(matches!(aim(&t, &r, &run), Some(Action::Skip)));
    }

    #[test]
    fn exchange_never_fires_into_a_teammate_after_aim_error() {
        let (mut t, r, mut run) = range();
        t.actors[0].x = 15.5;
        t.actors[0].items.push("heal".into());
        let mut ally = t.actors[0].clone();
        ally.x = 14.;
        ally.id = "p1".into();
        t.actors.push(ally);
        let mut enemy = card("joker_plain", 6., 0, 0);
        enemy.y = 3.81;
        t.monsters.push(enemy);
        run["jokers"] = json!({"colored":"joker_plain","rule":"exchange"});
        let units = t
            .actors
            .iter()
            .chain(&t.monsters)
            .cloned()
            .collect::<Vec<_>>();
        let mut fired = 0;
        for turn in 1..=32 {
            t.turn_id = turn;
            let shot = aim(&t, &r, &run).unwrap();
            if let Action::Shoot {
                facing,
                angle,
                power,
            } = aim_error(shot, &t, &r)
            {
                let (at, _) = predict(&t, &r, &t.terrain, &units, facing, angle, power);
                assert!(t.actors.iter().all(|u| u.rect().gap(at) > r.blast));
                fired += 1;
            }
        }
        assert!(fired > 0);
    }

    #[test]
    fn final_shot_targets_the_nose_instead_of_the_feet() {
        let (mut t, r, mut run) = range();
        let mut u = card("joker_plain", 11., 0, 0);
        u.width = 1.1;
        u.height = 1.8;
        u.hp = 1;
        t.monsters.push(u);
        run["jokers"] = json!({"colored":"joker_plain","nose":[11.,4.18],"nose_radius":0.76});
        run["school_counts"] = json!({"volley":2});
        let Some(Action::Shoot {
            facing,
            angle,
            power,
        }) = aim(&t, &r, &run)
        else {
            panic!("expected a single finishing shot");
        };
        let units: Vec<_> = t.actors.iter().chain(&t.monsters).cloned().collect();
        let (p, hit) = predict(&t, &r, &t.terrain, &units, facing, angle, power);
        assert!(matches!(hit, Hit::Body(1)));
        assert!(distance(p, [11., 4.18]) <= 0.76);
        run["theme"] = json!("letters");
        assert!(aim(&t, &r, &run).is_none());
    }
}
