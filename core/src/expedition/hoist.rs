//! The hoist locks world positions, never target IDs. Dazzle interrupts the
//! regular move queue without consuming the move that was about to happen.
use super::*;

const CARDS: [&str; 5] = [
    "hoist_pin",
    "hoist_pair",
    "hoist_arc",
    "hoist_sweep",
    "hoist_storm",
];

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Hoist {
    damage: [i32; 5],
    radius: [f64; 5],
    height: f64,
    spread: f64,
    arc_height: f64,
    max_flight: f64,
    max_hp_pct: i32,
    winch_hp: i32,
    bat_hp: i32,
    bat_attack_pct: i64,
    practice_pct: i32,
}

impl Hoist {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("hoist.toml");
        let c: Self = crate::config::read(&path)?;
        if !c.damage.iter().all(|n| (1..=1000).contains(n))
            || c.damage.windows(2).any(|pair| pair[0] >= pair[1])
            || !c.radius.iter().all(|n| (0.1..=4.).contains(n))
            || !(0.1..=2.).contains(&c.height)
            || !(0.1..=4.).contains(&c.spread)
            || !(0.1..=4.).contains(&c.arc_height)
            || !(0.5..=3.).contains(&c.max_flight)
            || !(1..=60).contains(&c.max_hp_pct)
            || !(1..=1000).contains(&c.winch_hp)
            || !(1..=1000).contains(&c.bat_hp)
            || !(1..=60).contains(&c.bat_attack_pct)
            || !(1..100).contains(&c.practice_pct)
        {
            return Err(format!(
                "{}: invalid hoist or dazzle settings",
                path.display()
            ));
        }
        Ok(c)
    }
}

impl Game {
    pub(super) fn hoist_start(&mut self) {
        if self.data.expedition.is_none() {
            return;
        }
        for i in self.seats..self.units.len() {
            if self.units[i].alive() && !self.units[i].passive && self.challenge(i) == "hoist" {
                // The rolling shell cannot fall into its usual vulnerable
                // stance once suspended. Open the top to lobbed shots.
                if self.units[i].kind == "roller" {
                    self.units[i].weak[2] = 1.;
                }
                self.status(i, "hoist", 1);
            }
        }
    }

    fn hoist_points(&self, i: usize, card: usize, spread: f64) -> Vec<Point> {
        let a = &self.units[i];
        let mut party: Vec<_> = self.units[..self.seats]
            .iter()
            .filter(|p| p.alive())
            .map(Unit::feet)
            .collect();
        let Some(&first) = party.get(a.times % party.len().max(1)) else {
            return vec![];
        };
        let flank =
            |[x, y]: Point, side: f64| [(x + side * spread).clamp(0., self.ground.span()), y];
        match card {
            0 => vec![first],
            1 => vec![first, flank(first, (first[0] - a.x).signum())],
            2 => vec![first, flank(first, -1.), flank(first, 1.)],
            3 => party,
            _ => {
                party.sort_by(|p, q| p[0].total_cmp(&q[0]));
                let left = flank(party[0], -1.);
                let right = flank(party[party.len() - 1], 1.);
                party.extend([left, right]);
                party
            }
        }
    }

    fn hoist_damage(&self, i: usize, card: usize) -> f64 {
        let c = &self.data.expedition.as_ref().unwrap().hoist;
        let scale = if self.units[i].status("apprentice") > 0 {
            c.practice_pct as f64 / 100.
        } else {
            1.
        };
        let mut cap = self.r().hp as f64 * c.max_hp_pct as f64 / 100.;
        if self.units[i].kind == "mirror" {
            let copy = self.map().params.get("copy_cap").copied().unwrap_or(400.);
            cap = cap.min(copy * self.enemy_shot_scale());
        }
        let raw = c.damage[card] as f64 * scale * self.enemy_shot_scale();
        raw.min(cap / self.incoming(i, 1.).max(0.01))
    }

    pub(crate) fn hoist_intent(&mut self, i: usize) -> bool {
        let a = &self.units[i];
        if !a.alive() || a.passive {
            return false;
        }
        let blind = a.status("dazzle");
        if blind > 0 && self.challenge(i) == "dazzle" {
            if a.next_move != "dazzle" || a.next_count != blind as usize || !a.shadows.is_empty() {
                let a = &mut self.units[i];
                a.next_move = "dazzle".into();
                a.next_value = 0;
                a.next_count = blind as usize;
                a.shadows.clear();
                // Preserve the native cycle's stored circles. The next
                // ordinary intent will display them again after recovery.
                self.emit(
                    "intent",
                    Some(i),
                    None,
                    self.units[i].feet(),
                    json!({"move":"dazzle","value":0,"count":blind,"shadows":[]}),
                );
            }
            return true;
        }
        let level = a.status("hoist");
        if level == 0 || self.challenge(i) != "hoist" {
            return false;
        }
        let card = (level - 1) as usize;
        let c = self.data.expedition.as_ref().unwrap().hoist;
        let name = CARDS[card];
        let value = self.incoming(i, self.hoist_damage(i, card)).round() as i32;
        if a.next_move == name
            && !a.warnings.is_empty()
            && a.warnings == a.shadows
            && a.next_value == value
        {
            return true;
        }
        // Repricing a warning must not move its circles after a player dodges.
        let points = if a.next_move == name && !a.warnings.is_empty() {
            a.warnings.clone()
        } else {
            self.hoist_points(i, card, c.spread)
        };
        let a = &mut self.units[i];
        a.next_move = name.into();
        a.next_value = value;
        a.next_count = 1;
        self.shadows(i, points);
        if self.record_events {
            let cards: Vec<_> = CARDS
                .iter()
                .enumerate()
                .map(|(k, id)| {
                    let value = self.incoming(i, self.hoist_damage(i, k)).round() as i32;
                    json!({"move":id,"value":value,"radius":c.radius[k]})
                })
                .collect();
            self.emit(
                "intent",
                Some(i),
                None,
                self.units[i].feet(),
                json!({"move":name,"value":value,"count":1,"shadows":self.units[i].shadows,
                       "card":level,"cards":cards,"radius":c.radius[card]}),
            );
        }
        true
    }

    fn hoist_move(&mut self, i: usize, name: &str) {
        let a = &mut self.units[i];
        a.times += 1;
        a.previous = name.into();
        if name != "dazzle" {
            a.warnings.clear();
        }
        a.shadows.clear();
        self.emit(
            "move",
            Some(i),
            None,
            self.units[i].feet(),
            json!({"move":name}),
        );
        self.mark(name);
        // The tower heart renews its damage allowance on Start, including
        // turns where it never runs the native attack.
        if self.units[i].kind == "heart" {
            self.trigger(i, Phase::Start);
        }
    }

    pub(crate) fn hoist_turn(&mut self, i: usize) -> bool {
        let a = &self.units[i];
        if !a.alive() || a.passive {
            return false;
        }
        let blind = a.status("dazzle");
        if blind > 0 && self.challenge(i) == "dazzle" {
            self.hoist_move(i, "dazzle");
            self.status(i, "dazzle", blind - 1);
            if blind == 1
                && let Some(lock) = self.units[i].counters.remove("dazzle_lock")
            {
                self.status(i, "plane_lock", lock);
            }
            return true;
        }
        let level = a.status("hoist");
        if level == 0 || self.challenge(i) != "hoist" {
            return false;
        }
        let card = (level - 1) as usize;
        let name = CARDS[card];
        // A lost forecast costs an activation. No attack may supply its own
        // warning or silently switch back to a different, unannounced move.
        if a.next_move != name
            || a.warnings.is_empty()
            || a.warnings != a.shadows
            || self.warned.get(i) != Some(&true)
        {
            self.hoist_move(i, "hoist_aim");
            self.hoist_intent(i);
            return true;
        }
        let apprentice = a.status("apprentice") > 0;
        let points = a.warnings.clone();
        let c = self.data.expedition.as_ref().unwrap().hoist;
        let damage = self.hoist_damage(i, card);
        let radius = c.radius[card];
        self.hoist_move(i, name);
        self.hoist_volley(i, name, &points, radius, c.arc_height);
        // Overlapping circles are one hit, including when all players stack.
        for j in 0..self.seats {
            let target = &self.units[j];
            if target.alive()
                && let Some(&p) = points.iter().find(|&&p| target.rect().gap(p) <= radius)
            {
                let scale = if target.status("stone") > 0 { 2. } else { 1. };
                self.hurt(j, damage / scale, p);
            }
        }
        if self.units[i].alive() {
            let next = (level + 1).min(if apprentice { 3 } else { 5 });
            if next != level {
                self.hoist_raise(i, c.height);
                self.status(i, "hoist", next);
            }
            // Dead operators stay in the room roster. All bodies of a boss
            // encounter share just one winch, including after the first drop.
            if next >= 4 && !self.units.iter().any(|u| u.status("winch") > 0) {
                self.hoist_helper(i, true);
            }
            self.hoist_intent(i);
        }
        self.settle();
        true
    }

    // Fire all rounds on the same tick. A shared flight time makes every
    // advertised circle land together even when the targets stand on stairs.
    fn hoist_volley(&mut self, i: usize, name: &str, points: &[Point], radius: f64, arc: f64) {
        let a = &self.units[i];
        let from = [a.x, a.y + a.height];
        let gravity = self.r().gravity;
        let high = points.iter().map(|p| p[1]).fold(0., f64::max);
        let peak = high.max(from[1]) + arc;
        let duration =
            (2. * (peak - from[1]) / gravity).sqrt() + (2. * (peak - high) / gravity).sqrt();
        let limit = self.data.expedition.as_ref().unwrap().hoist.max_flight;
        let ticks = (duration.min(limit) / DT).round().max(1.) as usize;
        let delay = self.tick;
        let first = self.motion.paths.len();
        // Linear drag lets us measure the free drift and the range per unit
        // of power once. The same integrator as player shots then lands each
        // shell on its locked point, including under wind or half gravity.
        let wind = a.wind(self.r(), self.wind);
        let mut drift = Flight::new(self.r(), from, 1., 0., 0., wind);
        let mut unit = Flight::new(self.r(), [0., 0.], 1., 0., 1., 0.);
        for _ in 0..ticks {
            drift.advance();
            unit.advance();
        }
        let mut rounds = Vec::with_capacity(points.len());
        for &to in points {
            let shot = self.motion.paths.len();
            let dx = to[0] - drift.p[0];
            let dy = to[1] - drift.p[1];
            let angle = libm::atan2(dy, dx.abs()).to_degrees();
            let power = (dx * dx + dy * dy).sqrt() / unit.p[0].max(f64::EPSILON);
            let facing = Facing::toward(dx);
            rounds.push(Flight::new(
                self.r(),
                from,
                facing.sign(),
                angle,
                power,
                wind,
            ));
            self.emit(
                "fire",
                Some(i),
                None,
                from,
                json!({"shot":shot,"ammo":name,"angle":angle,"power":power,"facing":facing}),
            );
            self.motion.paths.push(Path {
                delay,
                points: vec![from],
                impact: true,
            });
        }
        for _ in 0..ticks {
            self.tick += 1;
            for (k, round) in rounds.iter_mut().enumerate() {
                let shot = first + k;
                let point = round.advance();
                self.motion.paths[shot].points.push(point);
                if self.record_events {
                    self.emit("flight", Some(i), None, point, json!({"shot":shot}));
                }
            }
        }
        for (k, &to) in points.iter().enumerate() {
            let shot = first + k;
            self.impact(shot, to, Hit::Tile);
            self.emit(
                "explosion",
                Some(i),
                None,
                to,
                json!({"shot":shot,"ammo":name,"radius":radius}),
            );
        }
    }

    fn hoist_raise(&mut self, i: usize, height: f64) {
        let a = &self.units[i];
        let from = a.feet();
        let y = (a.y + height).min(self.ground.top() - a.height);
        let swept = Rect(a.rect().0, a.at(a.x, y).1);
        if y <= a.y
            || !self.ground.free(swept)
            || self.units.iter().enumerate().any(|(j, other)| {
                j != i && other.alive() && !other.passable && other.rect().overlaps(swept)
            })
        {
            return;
        }
        self.units[i].hover += y - from[1];
        self.units[i].y = y;
        self.route("float", i, from, height / self.r().walk);
    }

    pub(super) fn hoist_death(&mut self, i: usize) {
        if self.units[i].status("winch") == 0 || self.units[i].alive() {
            return;
        }
        for j in self.seats..self.units.len() {
            let a = &self.units[j];
            if !a.alive() || a.status("hoist") <= 1 || self.challenge(j) != "hoist" {
                continue;
            }
            // Restore only the extra lift. A naturally airborne enemy must
            // keep flying. New terrain below it may have shortened the fall.
            let native = self.data.monsters[&a.kind].hover;
            let from = a.feet();
            let floor = self.ground.surface(a.x, a.y, a.width).unwrap_or(0.);
            let y = (a.y - (a.hover - native)).max(floor).min(a.y);
            self.units[j].hover = native;
            self.units[j].y = y;
            self.units[j].warnings.clear();
            self.units[j].shadows.clear();
            self.status(j, "hoist", 1);
            self.effect("hoist_fall", j, json!({"from":from}));
            self.hoist_intent(j);
            self.mark("hoist_fall");
        }
    }

    pub(super) fn hoist_hit(&mut self, i: usize) {
        let a = &self.units[i];
        if self.data.expedition.is_none() || !a.alive() || self.challenge(i) != "dazzle" {
            return;
        }
        // HP, not phase number: an extra segment changes the bar boundaries
        // but a flash still requires losing another fifth of total health.
        let practice = a.status("apprentice") > 0;
        let step = if practice {
            i64::from(a.hp <= a.hp_max / 2)
        } else {
            i64::from(a.hp_max - a.hp) * 5 / i64::from(a.hp_max)
        };
        let crossed = step - a.status("dazzle_step");
        if crossed <= 0 {
            return;
        }
        let turns = a.status("dazzle") + crossed * if practice { 1 } else { 2 };
        let bats = a.value("dazzle_pending") + crossed;
        let lock = a.status("plane_lock");
        if lock > 0 {
            self.units[i].counters.insert("dazzle_lock".into(), lock);
            self.status(i, "plane_lock", 0);
        }
        self.units[i].counters.insert("dazzle_pending".into(), bats);
        self.status(i, "dazzle_step", step);
        self.status(i, "dazzle", turns);
        self.hoist_intent(i);
        self.effect("dazzle", i, json!({"step":step,"turns":turns}));
        self.mark("dazzle_start");
    }

    // Never insert a flier in the middle of tracing a volley. Repeated hits
    // at the same threshold (including after a heal) buy no more summons.
    pub(super) fn hoist_after_turn(&mut self) {
        for i in self.seats..self.units.len() {
            let a = &self.units[i];
            let pending = a.value("dazzle_pending");
            if pending == 0 || !a.alive() || self.challenge(i) != "dazzle" {
                continue;
            }
            self.units[i].counters.remove("dazzle_pending");
            for _ in 0..pending {
                self.hoist_helper(i, false);
            }
        }
    }

    fn hoist_helper(&mut self, i: usize, winch: bool) {
        let c = self.data.expedition.as_ref().unwrap().hoist;
        let practice = self.units[i].status("apprentice") > 0;
        let (kind, hp) = if winch {
            ("crawler", c.winch_hp)
        } else {
            ("bat", c.bat_hp)
        };
        let Some(m) = self.data.monsters.get(kind) else {
            return;
        };
        let g = &self.ground;
        let half = m.width / 2.;
        let owner = &self.units[i];
        let desired = if winch {
            if owner.x < g.span() * 0.5 {
                half
            } else {
                g.span() - half
            }
        } else {
            owner.x + (g.span() * 0.5 - owner.x).signum() * (owner.width / 2. + half + g.cell)
        };
        let spot = (0..=g.width)
            .flat_map(|step| {
                let dx = g.cell * step as f64;
                [desired - dx, desired + dx]
            })
            .find(|&x| {
                if !(half..=g.span() - half).contains(&x) {
                    return false;
                }
                let floor = g.surface(x, g.top(), m.width);
                if winch && floor.is_none() {
                    return false;
                }
                let y = floor.unwrap_or(0.) + m.hover;
                let rect = Rect([x - half, y], [x + half, y + m.height]);
                rect.1[1] <= g.top()
                    && g.free(rect)
                    && !self
                        .units
                        .iter()
                        .any(|u| u.alive() && u.rect().overlaps(rect))
                    && !self.boxes.iter().any(|b| b.rect(self.r()).overlaps(rect))
            });
        let Some(x) = spot else {
            return;
        };
        let j = self.units.len();
        let hp = if practice {
            hp * c.practice_pct / 100
        } else {
            hp
        };
        self.spawn_hp(kind, x, String::new(), Some(hp.max(1)));
        if winch {
            // Stay at the handle, targetable but without a second attack.
            self.units[j].passive = true;
            self.status(j, "winch", 1);
            self.mark("winch");
        } else {
            let pct = if practice {
                c.bat_attack_pct * i64::from(c.practice_pct) / 100
            } else {
                c.bat_attack_pct
            };
            self.status(j, "attack_pct", pct - 100);
            self.status(j, "dazzle_bat", 1);
            self.mark("dazzle_bat");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(theme: &str, rule: &str, position: usize, curses: &[String]) -> Game {
        let pool = ExpeditionPool::load(theme, curses)
            .unwrap()
            .with_boss_rule(rule)
            .unwrap();
        let mut g = draft::arena(pool.draw(3).unwrap(), false, 3, 3);
        let e = g.data.expedition.as_mut().unwrap();
        e.position = position;
        e.lane = 0;
        g.stage = e.route[..=position]
            .iter()
            .filter(|row| row[0].map.is_some())
            .count()
            - 1;
        g.events.clear();
        g.reset_stage();
        g
    }

    fn activate(g: &mut Game, i: usize) {
        g.current = i;
        g.intents();
        g.start_action();
        g.monster_turn();
    }

    #[test]
    fn five_telegraphs_one_hit_per_player_and_one_winch_per_room() {
        let mut g = room("letters", "hoist", 11, &[]);
        let i = g.seats;
        assert_eq!(g.units[i].kind, "eclipse");
        let anchor = g.units[i].feet();
        assert!(g.events.iter().any(|e| {
            e["kind"] == "intent"
                && e["card"] == 1
                && e["cards"].as_array().is_some_and(|cards| cards.len() == 5)
        }));
        // All three players stand inside overlapping circles.
        let x = g.units[0].x;
        for a in &mut g.units[..i] {
            a.x = x;
            a.hp = 10_000;
            a.hp_max = a.hp;
        }
        g.wind = g.r().wind_limit;
        g.data.r.gravity *= 0.5;
        let mut last = 0;
        for (index, name) in CARDS.iter().enumerate() {
            let level = index as i64 + 1;
            assert_eq!(g.units[i].status("hoist"), level);
            assert_eq!(g.units[i].next_move, *name);
            let amount = g.units[i].next_value;
            assert!(amount > last);
            last = amount;
            let marks = g.units[i].shadows.clone();
            assert!(!marks.is_empty());
            let hp = g.units[0].hp;
            activate(&mut g, i);
            assert_eq!(g.units[i].times, index + 1);
            assert_eq!(g.units[i].previous, *name);
            assert_eq!(g.motion.paths.len(), marks.len());
            for (path, to) in g.motion.paths.iter().zip(marks) {
                assert!(distance(*path.points.last().unwrap(), to) < 1e-6);
            }
            assert_eq!(hp - g.units[0].hp, amount);
            assert!(
                g.events
                    .iter()
                    .filter(|e| e["kind"] == "damage")
                    .all(|e| e["warned"] == true)
            );
            assert_eq!(g.units.len(), i + 1 + usize::from(level >= 3));
        }
        assert!(last > 400 && !g.counts.contains_key("unwarned"));
        assert!(g.units[i].y > anchor[1]);
        let j = i + 1;
        assert_eq!(g.units[j].status("winch"), 1);
        g.current = 0;
        g.start_action();
        g.hurt(j, 10000., g.units[j].feet());
        assert!(!g.units[j].alive());
        assert_eq!(g.units[i].status("hoist"), 1);
        assert_eq!(g.units[i].next_move, CARDS[0]);
        assert!(distance(g.units[i].feet(), anchor) < 1e-6);
        for _ in 0..5 {
            activate(&mut g, i);
        }
        assert_eq!(g.units[i].status("hoist"), 5);
        assert_eq!(g.units.len(), j + 1);
    }

    #[test]
    fn dodging_does_not_retarget_and_missing_forecasts_do_no_damage() {
        let mut g = room("letters", "hoist", 11, &[]);
        let i = g.seats;
        let hp = g.units[0].hp;
        let marks = g.units[i].shadows.clone();
        g.units[0].x += 4.;
        g.intents();
        assert_eq!(g.units[i].shadows, marks);
        activate(&mut g, i);
        assert_eq!(g.units[0].hp, hp);
        g.units[i].shadows.clear();
        g.start_action();
        g.monster_turn();
        assert!(!g.events.iter().any(|e| e["kind"] == "damage"));
        assert_eq!(g.units[i].previous, "hoist_aim");
        assert!(!g.units[i].shadows.is_empty());
    }

    #[test]
    fn four_flashes_pause_the_cycle_and_release_exactly_four_fliers() {
        let mut g = room("letters", "dazzle", 11, &[]);
        let i = g.seats;
        let cursor = g.units[i].cursor;
        assert_eq!(g.units[i].status("segments"), 5);
        for step in 1..=4 {
            g.current = 0;
            g.start_action();
            g.hurt(i, 100000., g.units[i].feet());
            let hp = g.units[i].hp;
            g.hurt(i, 100000., g.units[i].feet());
            assert_eq!(g.units[i].hp, hp);
            assert_eq!(g.units[i].status("dazzle_step"), step);
            assert_eq!(g.units.len(), i + step as usize);
            g.boss_rule_after_turn();
            g.boss_rule_after_turn();
            assert_eq!(g.units.len(), i + 1 + step as usize);
            let bat = g.units.last().unwrap();
            assert!(bat.hover > 0. && bat.status("dazzle_bat") == 1);
            assert!(bat.status("attack_pct") < 0);
            for left in [2, 1] {
                assert_eq!(g.units[i].status("dazzle"), left);
                activate(&mut g, i);
                assert_eq!(g.units[i].previous, "dazzle");
                assert_eq!(g.units[i].cursor, cursor);
                assert!(!g.events.iter().any(|e| e["kind"] == "damage"));
            }
            assert_eq!(g.units[i].status("dazzle"), 0);
            g.intents();
            assert_ne!(g.units[i].next_move, "dazzle");
        }
        g.current = 0;
        g.start_action();
        g.hurt(i, 100000., g.units[i].feet());
        g.boss_rule_after_turn();
        assert!(g.cleared());
        assert_eq!(g.units.len(), i + 5);
    }

    #[test]
    fn extra_segment_and_healing_do_not_reissue_a_flash() {
        let mut g = room("letters", "dazzle", 11, &["endure".into()]);
        let i = g.seats;
        g.current = 0;
        assert_eq!(g.units[i].status("segments"), 6);
        g.start_action();
        g.hurt(i, 100000., g.units[i].feet());
        assert_eq!(g.units[i].status("dazzle"), 0);
        g.start_action();
        g.hurt(i, 100000., g.units[i].feet());
        assert_eq!(g.units[i].status("dazzle"), 2);
        g.heal(i, 100000);
        g.start_action();
        g.hurt(i, g.units[i].hp_max as f64 * 0.25, g.units[i].feet());
        assert_eq!(g.units[i].status("dazzle"), 2);
        g.boss_rule_after_turn();
        assert_eq!(g.units.len(), i + 2);
    }

    #[test]
    fn dazzle_opens_the_entire_shell_for_two_activations() {
        let mut g = room("orchard", "dazzle", 4, &[]);
        let i = g.units.iter().position(|a| a.kind == "roller").unwrap();
        let a = &g.units[i];
        let points = [
            [a.x - a.width * 0.5, a.y],
            [a.x + a.width * 0.5, a.y],
            [a.x, a.y + a.height],
        ];
        g.current = 0;
        g.start_action();
        g.hurt(i, 100000., points[0]);
        assert_eq!(g.units[i].status("dazzle"), 2);
        for p in points {
            g.start_action();
            let hp = g.units[i].hp;
            g.hurt(i, 100., p);
            assert_eq!(hp - g.units[i].hp, 100);
        }
        activate(&mut g, i);
        activate(&mut g, i);
        g.current = 0;
        g.start_action();
        let hp = g.units[i].hp;
        g.hurt(i, 100., points[0]);
        assert_eq!(hp - g.units[i].hp, 20);
    }

    #[test]
    fn apprentice_rules_are_lighter_and_do_not_touch_fixed_rooms() {
        for id in ["hoist", "dazzle"] {
            let mut g = room("letters", id, 1, &[]);
            let i = g
                .units
                .iter()
                .position(|a| a.status("apprentice") == 1)
                .unwrap();
            let start = g.units.len();
            if id == "hoist" {
                for _ in 0..4 {
                    activate(&mut g, i);
                }
                assert_eq!(g.units[i].status("hoist"), 3);
                assert_eq!(g.units.len(), start);
            } else {
                g.units[i].hp = g.units[i].hp_max / 2;
                g.hoist_hit(i);
                g.hoist_hit(i);
                assert_eq!(g.units[i].status("dazzle"), 1);
                g.boss_rule_after_turn();
                assert_eq!(g.units.len(), start + 1);
                activate(&mut g, i);
                assert_eq!(g.units[i].status("dazzle"), 0);
            }
        }
        let mut d = Data::load("jungle").unwrap();
        d.isolate(2).unwrap();
        let mut g = Game::new(d, false, 1, 3);
        let before = g.events.len();
        g.hoist_start();
        g.hoist_hit(1);
        assert!(!g.hoist_intent(1));
        assert!(!g.hoist_turn(1));
        g.hoist_after_turn();
        assert_eq!(g.events.len(), before);
    }

    #[test]
    fn replacing_the_heart_attack_renews_its_damage_budget() {
        let mut g = room("tower", "hoist", 11, &[]);
        let i = g.units.iter().position(|a| a.kind == "heart").unwrap();
        g.current = 0;
        g.start_action();
        g.hurt(i, 100000., g.units[i].feet());
        assert_eq!(g.units[i].value("damage_left"), 0);
        activate(&mut g, i);
        assert!(g.units[i].value("damage_left") > 0);
    }
}
