//! A guard interrupts a queued move. A raid visits both floors and then
//! yields a slot to the monster's own move. Both keep the old warning lock.
use super::*;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rings {
    radius: f64,
    guard_percent: i64,
    practice_guard: i64,
    raid_percent: i64,
    practice_raid: i64,
    step: f64,
    shelf_width: f64,
    shelf_height: f64,
}

impl Rings {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("rings.toml");
        let r: Self = crate::config::read(&path)?;
        if !(0.5..=4.).contains(&r.radius)
            || !(0.1..=2.).contains(&r.step)
            || !(1.0..=4.).contains(&r.shelf_width)
            || !(r.step..=3.).contains(&r.shelf_height)
            || !(2..=60).contains(&r.guard_percent)
            || !(2..=60).contains(&r.raid_percent)
            || !(1..r.guard_percent).contains(&r.practice_guard)
            || !(1..r.raid_percent).contains(&r.practice_raid)
        {
            return Err(format!(
                "{}: invalid guard or raid settings",
                path.display()
            ));
        }
        Ok(r)
    }
}

#[derive(Clone, Copy)]
enum Area {
    Guard(f64),
    Floor { split: f64, upper: bool },
}

#[derive(Clone, Copy)]
struct Zone {
    area: Area,
    percent: i64,
}

impl Zone {
    fn id(self) -> &'static str {
        match self.area {
            Area::Guard(_) => "ring_guard",
            Area::Floor { upper: true, .. } => "raid_upper",
            Area::Floor { upper: false, .. } => "raid_lower",
        }
    }

    fn damage(self, target: &Unit) -> i32 {
        (i64::from(target.hp_max) * self.percent / 100) as i32
    }

    fn targets(self, game: &Game, i: usize) -> Vec<usize> {
        (0..game.seats)
            .filter(|&j| {
                let player = &game.units[j];
                player.alive()
                    && match self.area {
                        Area::Guard(radius) => {
                            distance(player.feet(), game.units[i].feet()) <= radius + 1e-7
                        }
                        Area::Floor { split, upper } => {
                            let high = player.y + 1e-7 >= split
                                && game.trench_width(j) == 0.
                                && !game.ground.in_pit(game.r(), player.feet(), player.width);
                            high == upper
                        }
                    }
            })
            .collect()
    }

    // The forecast belongs to the area. Moving across its edge before impact
    // changes the victim list, never which floor is going to explode.
    fn view(self, game: &Game, i: usize, targets: &[usize]) -> Value {
        let damage: Vec<_> = game.units[..game.seats]
            .iter()
            .map(|p| self.damage(p))
            .collect();
        let mut view = json!({
            "move": self.id(), "percent": self.percent, "damage": damage, "seats": targets,
        });
        match self.area {
            Area::Guard(radius) => {
                view["radius"] = json!(radius);
                if game.exposed(i) {
                    view["center"] = json!(game.units[i].feet());
                }
            }
            Area::Floor { split, upper } => {
                view["split"] = json!(split);
                view["upper"] = json!(upper);
                view["pit_lower"] = json!(true);
            }
        }
        view
    }
}

impl Game {
    fn ring_zone(&self, i: usize) -> Option<Zone> {
        let u = &self.units[i];
        let r = &self.data.expedition.as_ref()?.rings;
        if !u.alive() || u.passive {
            return None;
        }
        let practice = u.status("apprentice") > 0;
        if practice && u.value("ring_practised") > 0 {
            return None;
        }
        match self.challenge(i) {
            "ring_guard" => Some(Zone {
                area: Area::Guard(r.radius),
                percent: if practice {
                    r.practice_guard
                } else {
                    r.guard_percent
                },
            }),
            "floor_raid" if u.value("raid_resume") != u.times as i64 + 1 => {
                // Use authored terrain so the line stays steady while
                // players move, dig craters or build temporary ice walls.
                let map = self.map();
                let line = map.ground + r.step;
                let raised = u.value("raid_shelves") > 0
                    || map.blocks.iter().any(|b| b[4] > 0. && b[1] + b[3] >= line)
                    || map
                        .shapes
                        .iter()
                        .any(|s| s.kind != "pit" && s.y + s.height >= line);
                let split = if raised { line } else { map.ground };
                Some(Zone {
                    area: Area::Floor {
                        split,
                        upper: u.value("raid_low") == 0,
                    },
                    percent: if practice {
                        r.practice_raid
                    } else {
                        r.raid_percent
                    },
                })
            }
            _ => None,
        }
    }

    pub(super) fn ring_view(&self, view: &mut Value) {
        if !matches!(
            view["boss_rule"]["id"].as_str(),
            Some("ring_guard" | "floor_raid")
        ) {
            return;
        }
        let zones: Vec<_> = (self.seats..self.units.len())
            .filter_map(|i| {
                let zone = self.ring_zone(i)?;
                let targets = zone.targets(self, i);
                if self.units[i].next_move != zone.id()
                    && !(matches!(zone.area, Area::Guard(_))
                        && targets.is_empty()
                        && self.exposed(i))
                {
                    return None;
                }
                Some(zone.view(self, i, &targets))
            })
            .collect();
        view["boss_rule"]["zones"] = Value::Array(zones);
    }

    // In a solid, level arena the party cannot excavate a lower refuge.
    // Place two destructible landing pads at the first warning, clearing
    // both the platform and a player's full height above it.
    fn raid_shelves(&mut self, i: usize) -> bool {
        let floor = self.map().ground;
        let span = self.ground.span();
        if !self.map().blocks.iter().any(|b| {
            b[4] == 2. && b[0] <= 0. && b[0] + b[2] >= span && b[1] < floor && b[1] + b[3] >= floor
        }) {
            return false;
        }
        let r = &self.data.expedition.as_ref().unwrap().rings;
        let (w, h) = (r.shelf_width, r.shelf_height);
        let mut count = 0;
        for side in [1., -1.] {
            for n in 1..=3 {
                let inset = span * n as f64 / 8.;
                let x = if side > 0. { inset } else { span - inset };
                let origin = [x - w * 0.5, floor];
                let space = Rect(origin, [x + w * 0.5, floor + h + self.r().height]);
                if self.ground.free(space)
                    && !self
                        .units
                        .iter()
                        .any(|u| u.alive() && u.rect().overlaps(space))
                {
                    let previous = self.hook_owner.replace(i);
                    self.wall(origin, w, h);
                    self.hook_owner = previous;
                    count += 1;
                    break;
                }
            }
        }
        self.units[i].counters.insert("raid_shelves".into(), count);
        count > 0
    }

    pub(crate) fn ring_intent(&mut self, i: usize) -> bool {
        let Some(mut zone) = self.ring_zone(i) else {
            return false;
        };
        if let Area::Floor { ref mut split, .. } = zone.area
            && self.units[i].times == 0
            && self.units[i].value("ring_ready") == 0
            && *split == self.map().ground
            && self.raid_shelves(i)
        {
            *split += self.data.expedition.as_ref().unwrap().rings.step;
        }
        let targets = zone.targets(self, i);
        let center = self.units[i].feet();
        let guard = matches!(zone.area, Area::Guard(_));
        if guard && targets.is_empty() && !self.exposed(i) {
            self.units[i].counters.remove("ring_ready");
            return false;
        }
        let [x, y] = center.map(|v| (v * 1000.).round() as i64);
        let a = &mut self.units[i];
        // A new zone must first be shown for a player action. In particular,
        // consecutive initiative slots after a phase break cannot double hit.
        let new = a.value("ring_ready") == 0
            || guard && (a.value("ring_x") != x || a.value("ring_y") != y);
        if new {
            a.counters
                .insert("ring_ready".into(), self.team_actions as i64 + 1);
            if guard {
                a.counters.insert("ring_x".into(), x);
                a.counters.insert("ring_y".into(), y);
            }
        }

        // Several moves fire directly at their shadow positions. Keep an
        // empty guard circle separate from the ordinary move's targets.
        if guard && targets.is_empty() {
            if new && self.record_events {
                self.emit(
                    "ring_zone",
                    Some(i),
                    None,
                    center,
                    zone.view(self, i, &targets),
                );
            }
            return false;
        }
        if self.units[i].kind == "eclipse" && self.units[i].warnings.is_empty() {
            self.cage_intent();
        }
        let mut shadows: Vec<_> = targets.iter().map(|&j| self.units[j].feet()).collect();
        if let Area::Floor { split, .. } = zone.area
            && shadows.is_empty()
        {
            // Mark both ends of an empty floor, so it stays visible as a
            // danger zone even while every player is on the safe side.
            shadows = vec![[0., split], [self.ground.span(), split]];
        }
        let value = self.units[..self.seats]
            .iter()
            .enumerate()
            .filter(|(j, p)| p.alive() && (targets.is_empty() || targets.contains(j)))
            .map(|(_, p)| zone.damage(p))
            .max()
            .unwrap_or(0);
        let name = zone.id();
        let a = &mut self.units[i];
        if new || a.next_move != name || a.next_value != value || a.shadows != shadows {
            a.next_move = name.into();
            a.next_value = value;
            a.next_count = 1;
            a.shadows.clone_from(&shadows);
            if self.record_events {
                let mut event = zone.view(self, i, &targets);
                event["value"] = json!(value);
                event["count"] = json!(1);
                event["shadows"] = json!(shadows);
                self.emit("intent", Some(i), None, center, event);
            }
        }
        true
    }

    pub(crate) fn ring_turn(&mut self, i: usize) -> bool {
        let Some(zone) = self.ring_zone(i) else {
            return false;
        };
        let targets = zone.targets(self, i);
        let name = zone.id();
        let a = &self.units[i];
        if matches!(zone.area, Area::Guard(_)) && targets.is_empty() && a.next_move != name {
            return false;
        }
        let ready = a.value("ring_ready");
        let fire = ready > 0
            && ready <= self.team_actions as i64
            && a.next_move == name
            && !a.shadows.is_empty()
            && self.warned.get(i) == Some(&true);
        let action = if fire { name } else { "ring_wait" };
        let center = a.feet();
        self.emit("move", Some(i), None, center, json!({"move":action}));
        self.mark(action);
        let a = &mut self.units[i];
        a.times += 1;
        *a.counters.entry("ring_delays".into()).or_default() += 1;
        // Only the passive traits run here. This restores the Heart's
        // damage budget without releasing a queued charge.
        self.trigger(i, Phase::Start);
        if !fire {
            return true;
        }
        let a = &mut self.units[i];
        a.counters.remove("ring_ready");
        // The scout demonstrates a single slam or a single pair of floors
        // before returning to its own moves for the rest of this room.
        if a.status("apprentice") > 0 && !matches!(zone.area, Area::Floor { upper: true, .. }) {
            a.counters.insert("ring_practised".into(), 1);
        }
        if let Area::Floor { upper, .. } = zone.area {
            a.counters.insert("raid_low".into(), i64::from(upper));
            if !upper {
                a.counters.insert("raid_resume".into(), a.times as i64 + 1);
            }
        }
        let previous = std::mem::replace(&mut a.previous, name.into());
        if self.record_events {
            let at = match zone.area {
                Area::Guard(_) => center,
                Area::Floor { split, .. } => [self.ground.span() / 2., split],
            };
            self.emit(name, Some(i), None, at, zone.view(self, i, &targets));
            match zone.area {
                Area::Guard(radius) => {
                    self.emit(
                        "explosion",
                        Some(i),
                        None,
                        at,
                        json!({"ammo":name,"radius":radius}),
                    );
                }
                Area::Floor { .. } => {
                    for &j in &targets {
                        self.emit(
                            "explosion",
                            Some(i),
                            Some(j),
                            self.units[j].feet(),
                            json!({"ammo":name,"radius":self.units[j].width}),
                        );
                    }
                }
            }
        }
        // A shield can earn the last XP needed for a level-up. Snapshot
        // every maximum before the first hit so seat order has no impact.
        let hits: Vec<_> = targets
            .iter()
            .map(|&j| (j, zone.damage(&self.units[j])))
            .collect();
        for (j, amount) in hits {
            let point = self.units[j].feet();
            let mut multiplier = self.incoming(i, 1.);
            if self.units[j].status("stone") > 0 {
                multiplier *= 2.;
            }
            if multiplier > 0. {
                // Use the normal damage pipeline for guard, shields, XP and
                // death. A percentage hit never inherits room pressure.
                self.hurt(j, f64::from(amount) / multiplier, point);
            }
        }
        let a = &mut self.units[i];
        a.previous = previous;
        a.shadows.clone_from(&a.warnings);
        self.settle();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(theme: &str, rule: &str, position: usize) -> Game {
        let pool = ExpeditionPool::load(theme, &[])
            .unwrap()
            .with_boss_rule(rule)
            .unwrap();
        let mut data = pool.draw(3).unwrap();
        data.expedition.as_mut().unwrap().draft.opening = false;
        let mut g = Game::new(data, false, 3, 3);
        let run = g.data.expedition.as_mut().unwrap();
        run.position = position;
        run.lane = 0;
        g.stage = run.route[..=position]
            .iter()
            .filter(|row| row[0].map.is_some())
            .count()
            - 1;
        g.data.dungeon.stages[g.stage].params.remove("pedestal");
        g.events.clear();
        g.reset_stage();
        g
    }

    fn skip_to_boss(g: &mut Game) {
        for _ in 0..12 {
            if g.actor().boss {
                return;
            }
            if g.automatic() {
                g.auto();
            } else {
                g.act(&Action::Skip).unwrap();
            }
        }
        panic!("boss never received its slot");
    }

    #[test]
    fn a_guard_hit_uses_each_maximum_and_preserves_the_queued_jump() {
        let mut g = room("jungle", "ring_guard", 4);
        let i = g.seats;
        assert_eq!(g.units[i].kind, "captain");
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "ring_zone" && e["radius"] == 2.)
        );
        let [x, y] = g.units[i].feet();
        g.units[i].times = 2;
        g.units[i].cursor = 1;
        g.units[i].previous = "stone".into();
        g.status(i, "attack_pct", 75);
        g.units[0].shield = 53;
        g.units[1].hp_max = 1001;
        g.units[1].hp = 1001;
        let first = g.units[0].hp;
        let last = g.units[2].hp;
        g.teleport(0, [x - 2., y]);
        g.teleport(1, [x + 1.8, y]);
        g.teleport(2, [x + 2.9, y]);
        g.intents();
        let forecast = &g.expedition_view()["boss_rule"]["zones"][0];
        assert_eq!(forecast["seats"], json!([0, 1]));
        assert_eq!(forecast["damage"][1], 600);
        assert_eq!(g.units[i].next_move, "ring_guard");
        skip_to_boss(&mut g);
        let mut silent = g.clone();
        silent.record_events = false;
        silent.auto();
        g.auto();
        assert_eq!(json!(g.units), json!(silent.units));
        assert_eq!(g.units[0].hp, first - first * 60 / 100 + 53);
        assert_eq!(g.units[0].shield, 0);
        assert_eq!(g.units[1].hp, 401);
        assert_eq!(g.units[2].hp, last);
        let hits: Vec<_> = g.events.iter().filter(|e| e["kind"] == "damage").collect();
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().all(|e| e["warned"] == true));
        assert_eq!(g.units[i].times, 3);
        assert_eq!(g.units[i].cursor, 1);
        assert_eq!(g.units[i].previous, "stone");
        g.teleport(0, [4., y]);
        g.teleport(1, [6., y]);
        g.intents();
        assert_eq!(g.units[i].next_move, "jump");
    }

    #[test]
    fn blocking_can_level_the_party_without_inflating_later_hits() {
        let mut g = room("jungle", "ring_guard", 11);
        let i = g.seats;
        let [x, y] = g.units[i].feet();
        g.teleport(0, [x - 1.8, y]);
        g.teleport(1, [x + 1.8, y]);
        let run = g.data.expedition.as_mut().unwrap();
        run.xp = run.settings.xp_per_level - 1;
        g.units[0].shield = 1000;
        g.intents();
        let advertised = g.expedition_view()["boss_rule"]["zones"][0]["damage"][1].clone();
        skip_to_boss(&mut g);
        let maximum = g.units[1].hp_max;
        g.auto();
        assert!(g.units[1].hp_max > maximum);
        assert!(
            g.events
                .iter()
                .any(|e| { e["kind"] == "damage" && e["id"] == "p1" && e["value"] == advertised })
        );
    }

    #[test]
    fn an_extra_activation_never_spends_a_fresh_warning_or_a_stored_charge() {
        let mut g = room("jungle", "ring_guard", 11);
        let i = g.seats;
        let [x, y] = g.units[i].feet();
        g.units[i].cursor = 4;
        g.units[i].charging = true;
        g.teleport(0, [x - 1.8, y]);
        g.intents();
        skip_to_boss(&mut g);
        g.auto();
        assert!(g.units[i].charging);
        let hp = g.units[0].hp;
        g.current = i;
        g.start_action();
        assert!(g.ring_turn(i));
        assert!(g.events.iter().any(|e| e["move"] == "ring_wait"));
        assert_eq!(g.units[0].hp, hp);
        g.teleport(0, [5., y]);
        g.intents();
        assert_eq!(g.units[i].next_move, "release");
    }

    #[test]
    fn a_raid_locks_the_floor_and_the_party_can_cross_the_line() {
        let mut g = room("letters", "floor_raid", 11);
        let i = g.seats;
        let saved = g.units[i].warnings.clone();
        assert!(!saved.is_empty());
        assert_eq!(g.units[i].next_move, "raid_upper");
        let zones = &g.expedition_view()["boss_rule"]["zones"][0];
        assert!(zones["center"].is_null());
        assert_eq!(zones["upper"], true);
        assert_eq!(zones["seats"], json!([]));
        let hp = g.units[0].hp;
        let amount = zones["damage"][0].as_i64().unwrap() as i32;
        assert!(amount > 0);
        g.teleport(0, [8.3, 5.]);
        g.intents();
        skip_to_boss(&mut g);
        g.auto();
        assert_eq!(g.units[0].hp, hp - amount);
        assert_eq!(g.units[1].hp, hp);
        assert!(g.events.iter().any(|e| {
            e["kind"] == "explosion" && e["target"] == "p0" && e["ammo"] == "raid_upper"
        }));
        assert_eq!(g.units[i].next_move, "raid_lower");
        assert_eq!(g.units[i].warnings, saved);
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "intent" && e["move"] == "raid_lower")
        );
        g.teleport(1, [23.7, 5.]);
        g.intents();
        skip_to_boss(&mut g);
        g.auto();
        assert_eq!(g.units[0].hp, hp - amount);
        assert_eq!(g.units[1].hp, hp);
        assert_eq!(g.units[2].hp, hp - amount);
        assert_eq!(g.units[i].next_move, "cage_drop");
        assert_eq!(g.units[i].shadows, saved);
    }

    #[test]
    fn excavating_the_flat_floor_makes_a_lower_refuge() {
        let mut g = room("jungle", "floor_raid", 11);
        let i = g.seats;
        let p = g.units[0].feet();
        g.dig(p, 1.1);
        g.settle();
        assert!(g.trench_width(0) > 0.);
        g.intents();
        let upper = g.ring_zone(i).unwrap();
        assert!(!upper.targets(&g, i).contains(&0));
        assert!(upper.targets(&g, i).contains(&1));
        skip_to_boss(&mut g);
        let hp = g.units[0].hp;
        g.auto();
        assert_eq!(g.units[0].hp, hp);
        assert!(g.ring_zone(i).unwrap().targets(&g, i).contains(&0));
    }

    #[test]
    fn an_unbreakable_flat_arena_gets_two_landing_pads_once() {
        let mut g = room("orchard", "floor_raid", 11);
        let i = g.seats;
        assert_eq!(g.units[i].value("raid_shelves"), 2);
        let pads: Vec<_> = g
            .events
            .iter()
            .filter(|e| e["kind"] == "fill" && e["source"] == "boss")
            .collect();
        assert_eq!(pads.len(), 2);
        let x = pads[0]["at"][0].as_f64().unwrap() + pads[0]["width"].as_f64().unwrap() / 2.;
        let y = g.ground.surface(x, g.ground.top(), g.r().width).unwrap();
        assert!(y > g.map().ground);
        g.teleport(0, [x, y]);
        g.events.clear();
        g.intents();
        assert_eq!(g.ring_zone(i).unwrap().targets(&g, i), vec![0]);
        assert!(g.events.iter().all(|e| e["kind"] != "fill"));
        let ordinary = room("orchard", "none", 11);
        assert_eq!(
            ordinary
                .ground
                .surface(x, ordinary.ground.top(), ordinary.r().width),
            Some(ordinary.map().ground)
        );
    }

    #[test]
    fn replacing_the_heart_move_keeps_its_damage_budget_reset() {
        let mut g = room("tower", "floor_raid", 11);
        let i = g.seats;
        assert!(g.units[i].value("damage_cap") > 0);
        g.units[i].counters.insert("damage_left".into(), 0);
        skip_to_boss(&mut g);
        g.auto();
        assert_eq!(
            g.units[i].value("damage_left"),
            g.units[i].value("damage_cap")
        );
    }

    #[test]
    fn only_the_apprentice_practises_and_fixed_rooms_have_no_zone() {
        for (id, turns) in [("ring_guard", 1), ("floor_raid", 2)] {
            let mut g = room("jungle", id, 1);
            let actors: Vec<_> = (g.seats..g.units.len())
                .filter(|&i| g.ring_zone(i).is_some())
                .collect();
            assert_eq!(actors.len(), 1);
            let i = actors[0];
            assert_eq!(g.units[i].status("apprentice"), 1);
            let boss = room("jungle", id, 11);
            assert!(g.ring_zone(i).unwrap().percent < boss.ring_zone(boss.seats).unwrap().percent);
            let [x, y] = g.units[i].feet();
            g.teleport(0, [x + 1., y]);
            for seat in 0..turns {
                assert!(g.ring_intent(i));
                g.current = seat;
                g.act(&Action::Skip).unwrap();
                assert!(g.ring_intent(i));
                g.current = i;
                g.start_action();
                assert!(g.ring_turn(i));
            }
            assert_eq!(g.units[i].value("ring_practised"), 1);
            assert!(g.ring_zone(i).is_none());
        }
        let mut data = Data::load("jungle").unwrap();
        data.isolate(2).unwrap();
        let mut fixed = Game::new(data, false, 3, 3);
        let i = fixed.seats;
        let before = json!(fixed.units);
        assert!(!fixed.ring_intent(i));
        assert!(!fixed.ring_turn(i));
        assert_eq!(before, json!(fixed.units));
        assert!(room("jungle", "none", 11).ring_zone(i).is_none());
    }
}
