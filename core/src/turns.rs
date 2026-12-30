use crate::*;
impl Game {
    pub fn new(data: Data, duel: bool, seats: usize, seed: u64) -> Self {
        assert!(if duel {
            seats == 2
        } else {
            (1..=3).contains(&seats)
        });
        let mut g = Self {
            record_events: true,
            warned: vec![],
            cause: String::new(),
            round: 1,
            acted: vec![false; seats],
            goals: BTreeMap::new(),
            map_seed: seed,
            pending_damage: 0.,
            hook_owner: None,
            ground: Ground::new(&data.r, &data.r.duel),
            data,
            duel,
            seats,
            rng: seed,
            stage: 0,
            units: vec![],
            boxes: vec![],
            current: 0,
            turn: 0,
            step: 0,
            wind: 0.,
            wind_prev: 0.,
            forecast: None,
            options: vec![],
            chosen: vec![],
            result: None,
            stats: vec![Stats::default(); seats],
            events: vec![],
            tick: 0,
            action_id: 0,
            motion: Motion::default(),
            signals: BTreeMap::new(),
            notes: BTreeMap::new(),
            counts: BTreeMap::new(),
            ghost_left: 0.,
            elapsed: 0.,
            team_actions: 0,
            initializing: true,
        };
        g.reset_stage();
        g
    }
    pub fn reload(&mut self, data: Data) {
        if !self.duel {
            // A thief may have taken the new choice or returned an older
            // boost at the end of the list. Roll back by ID, not position.
            for j in self.seats..self.units.len() {
                if self.units[j].state != "escaped"
                    && let Some(i) = (self.units[j].status("victim") as usize).checked_sub(1)
                {
                    for id in std::mem::take(&mut self.units[j].stolen) {
                        self.units[i].stolen.retain(|b| b != &id);
                        self.units[i].boosts.push(id);
                    }
                }
            }
            for (i, id) in self.chosen.iter().enumerate() {
                self.units[i].boosts.retain(|b| b != id);
            }
        }
        if self.stage >= data.dungeon.stages.len() {
            self.stage = 0
        }
        self.units.truncate(self.seats);
        for u in &mut self.units {
            u.boosts.retain(|b| data.r.boosts.contains_key(b));
            u.stolen.retain(|b| data.r.boosts.contains_key(b));
            if self.stage == 0 {
                u.hp = data.r.hp
            }
        }
        self.data = data;
        self.result = None;
        self.start_action();
        self.reset_stage();
    }
    pub(crate) fn reset_stage(&mut self) {
        self.prepare_expedition_room();
        // Resolve once for this party. The public stage, life events and loss
        // condition must all use the same number after isolation or reload.
        if self.retries() && self.seats < 3 {
            let s = &mut self.data.dungeon.stages[self.stage];
            if let Some(limit) = s.params.get(["solo_limit", "duo_limit"][self.seats - 1]) {
                s.limit = *limit as i64;
            }
        }
        let map = self.map().clone();
        self.round = 1;
        self.acted.fill(false);
        // Only an uninterrupted orchard expedition shares a life budget.
        let lives = if self.retries() && self.data.expedition.is_none() {
            self.goal("lives")
        } else {
            0
        };
        self.goals.clear();
        if lives > 0 {
            self.add_goal("lives", lives)
        }

        self.add_goal(
            "pending",
            map.waves
                .iter()
                .map(|w| (w.repeats[self.seats - 1].max(0) as i64) * w.x.len() as i64)
                .sum(),
        );
        self.ground = Ground::seeded(
            self.r(),
            &map,
            self.map_seed.wrapping_add(self.stage as u64),
        );
        self.emit(
            "stage",
            None,
            None,
            [0., 0.],
            json!({"stage":self.stage,"terrain":self.ground.encode()}),
        );
        self.boxes.clear();
        self.chosen.clear();
        self.signals.clear();
        self.notes.clear();
        self.team_actions = 0;
        self.current = 0;
        self.wind = 0.;
        self.wind_prev = 0.;
        self.forecast = None;
        self.step = 0;
        self.elapsed = 0.;
        let old = std::mem::take(&mut self.units);
        for i in 0..self.seats {
            let r = self.r();
            let hp = old.get(i).map_or(r.hp, |a| {
                if a.alive() {
                    (a.hp + (r.hp as f64 * r.recovery).round() as i32).min(r.hp)
                } else if self.retries() {
                    r.hp
                } else {
                    (r.hp as f64 * r.revive).round() as i32
                }
            });
            let x = map.players[i];
            self.units.push(Unit {
                id: format!("p{i}"),
                kind: "player".into(),
                role: "player".into(),
                team: if self.duel { i } else { 0 },
                x,
                y: self
                    .ground
                    .surface(x, self.ground.top(), r.width)
                    .unwrap_or(0.),
                width: r.width,
                height: r.height,
                hp,
                hp_max: r.hp,
                speed: r.speed,
                state: "alive".into(),
                facing: Facing::toward(map.size[0] / 2. - x),
                stubborn_used: old.get(i).is_some_and(|a| a.stubborn_used),
                stolen: old.get(i).map(|a| a.stolen.clone()).unwrap_or_default(),
                boosts: old.get(i).map(|a| a.boosts.clone()).unwrap_or_default(),
                ..Default::default()
            });
            self.apply_boosts(i);
            self.emit(
                if old.get(i).is_some_and(|a| !a.alive()) {
                    "revive"
                } else {
                    "spawn"
                },
                None,
                Some(i),
                self.units[i].feet(),
                json!({"unit":"player","hp":hp}),
            );
        }
        if self.opening_draft() {
            return;
        }
        self.mark(&format!("played_{}", self.stage + 1));
        self.initializing = true;
        for s in if self.seats == 1 && !map.solo_spawns.is_empty() {
            map.solo_spawns
        } else if self.seats == 2 && !map.duo_spawns.is_empty() {
            map.duo_spawns
        } else {
            map.spawns
        } {
            self.spawn(&s.kind, s.x, s.id)
        }
        self.initializing = false;
        self.start_expedition_room();
        self.notify(crate::enemies::Phase::Spawn, None);
        self.intents();
        if self.duel || self.data.expedition.is_some() {
            self.begin()
        } else {
            self.offer()
        }
    }
    fn apply_boosts(&mut self, i: usize) {
        let r = &self.data.r;
        let a = &mut self.units[i];
        a.stamina_max = r.stamina + a.bonus(r, "stamina");
        a.stamina = a.stamina_max;
        a.shield = a.bonus(r, "start_shield") as i32;
        a.speed = r.speed + a.bonus(r, "speed");
        a.plane_left = r.plane_limit + a.bonus(r, "planes") as i32;
    }
    fn offer(&mut self) {
        self.current = self.chosen.len();
        let mut pool = self
            .r()
            .boosts
            .keys()
            .filter(|b| !self.actor().boosts.contains(b) && !self.actor().stolen.contains(b))
            .cloned()
            .collect::<Vec<_>>();
        self.options.clear();
        while self.options.len() < self.r().options && !pool.is_empty() {
            let i = self.pick(pool.len());
            self.options.push(pool.swap_remove(i));
        }
    }
    pub fn choose(&mut self, index: usize) -> Result<(), String> {
        let id = self.options.get(index).ok_or("bad_choice")?.clone();
        if self.data.expedition.is_some() {
            self.start_action();
            return self.expedition_choose(id);
        }
        self.start_action();
        self.effect("choose", self.current, json!({"boost":id}));
        self.units[self.current].boosts.push(id.clone());
        self.chosen.push(id);
        self.apply_boosts(self.current);
        if self.chosen.len() == self.seats {
            self.options.clear();
            self.begin()
        } else {
            self.offer()
        }
        Ok(())
    }
    fn delay(&self, i: usize, remaining: f64) -> f64 {
        let a = &self.units[i];
        let r = self.r();
        let saved = if a.human() && a.alive() && !a.frozen && a.cage == 0 {
            r.early * (remaining / a.stamina_max).clamp(0., 1.)
        } else {
            0.
        };
        r.delay / a.speed * (1. - saved)
    }
    fn current_delay(&self) -> f64 {
        let a = self.actor();
        let early = if a.alive() && a.status("hunter") > 0 {
            a.bonus(self.r(), "kill_early")
        } else {
            0.
        };
        self.delay(self.current, a.stamina) * (1. - early).max(0.)
    }
    fn earliest(&self, times: &[f64]) -> usize {
        (0..times.len())
            .filter(|&i| (self.units[i].alive() && !self.units[i].passive) || self.units[i].human())
            .min_by(|&i, &j| times[i].total_cmp(&times[j]).then(i.cmp(&j)))
            .unwrap()
    }
    // Preserve the normal slot after an interrupt. Leave one living player
    // a response to the next clock strike, roll or chant-empowered slam.
    fn after_move(&self, i: usize, due: f64, party: impl Iterator<Item = f64>) -> f64 {
        let u = &self.units[i];
        if (self.data.expedition.is_none() || i < self.seats || u.boss)
            && !matches!(u.kind.as_str(), "clock" | "roller")
            && !(u.kind == "warden" && u.next_value > 400)
        {
            return due;
        }
        party
            .enumerate()
            .filter(|(k, _)| self.units[*k].alive())
            .map(|(_, v)| v)
            .min_by(f64::total_cmp)
            .map_or(due, |first| due.max(first))
    }
    pub fn order(&self) -> Vec<String> {
        let mut times = self.units.iter().map(|a| a.due).collect::<Vec<_>>();
        if self.actor().status("immediate") == 0 {
            times[self.current] += self.current_delay();
        }
        times[self.current] = self.after_move(
            self.current,
            times[self.current],
            times[..self.seats].iter().copied(),
        );
        (0..self.r().queue)
            .map(|_| {
                let n = self.earliest(&times);
                times[n] += self.delay(n, 0.);
                times[n] = self.after_move(n, times[n], times[..self.seats].iter().copied());
                (n, self.units[n].id.clone())
            })
            .filter_map(|(n, id)| (!self.dark() || self.exposed(n)).then_some(id))
            .collect()
    }
    fn begin(&mut self) {
        let times = self.units.iter().map(|a| a.due).collect::<Vec<_>>();
        self.current = self
            .units
            .iter()
            .position(|u| u.alive() && u.status("immediate") > 0)
            .unwrap_or_else(|| self.earliest(&times));
        self.turn += 1;
        if self.current < self.seats && self.retries() && !self.actor().alive() {
            self.respawn(self.current);
        }
        self.step = 0;
        self.elapsed = 0.;
        self.ghost_left = self.r().ghost_range;
        self.advance_wind();
        if self.cursed("storm") {
            self.wind = (self.rand() * 2. - 1.) * self.r().wind_limit;
        }
        self.units[self.current].statuses.remove("flared");
        if self.actor().status("flare_wait") > 0 {
            self.status(
                self.current,
                "flare_wait",
                self.actor().status("flare_wait") - 1,
            );
        }
        if self.actor().status("sticky") > 0 {
            self.status(self.current, "sticky", 0);
        }
        let free = self.actor().bonus(self.r(), "free_walk");
        self.units[self.current].free_walk = free;
        let a = &mut self.units[self.current];
        a.stamina = (a.stamina_max + a.extra - a.status("stamina_tax") as f64).max(0.);
        let limit = a.status("stamina_cap");
        if limit > 0 {
            a.statuses.insert(
                "stamina_debt".into(),
                (a.stamina - limit as f64).max(0.).round() as i64,
            );
            a.stamina = a.stamina.min(limit as f64);
            a.statuses.remove("stamina_cap");
        }
        a.extra = 0.;
        a.items.clear();
        a.plane_wait = (a.plane_wait - 1).max(0);
        self.effect("turn", self.current, json!({}));
        self.emit(
            "wind",
            None,
            None,
            self.actor().feet(),
            json!({"wind":self.wind,"previous":self.wind_prev}),
        );
        self.intents();
    }
    pub fn automatic(&self) -> bool {
        !self.selecting()
            && (!self.actor().human()
                || self.actor().frozen
                || self.actor().cage > 0
                || self.actor().status("stone") > 0)
    }
    pub fn auto(&mut self) {
        self.start_action();
        if self.data.expedition.is_some() && self.current >= self.seats && !self.actor().boss {
            self.expedition_wave();
        } else {
            self.auto_one();
        }
    }
    pub(crate) fn auto_one(&mut self) {
        if self.actor().status("stone") > 0 {
            self.status(self.current, "stone", 0);
            self.mark("stone_skip");
            self.units[self.current].stamina = 0.;
        }
        if self.actor().frozen || self.actor().cage > 0 {
            self.units[self.current].stamina = 0.;
        }
        if self.actor().frozen {
            self.units[self.current].thaw_guard = true;
            self.units[self.current].frozen = false;
            self.mark("frozen");
            self.effect("thaw", self.current, json!({}))
        } else if !self.actor().human() {
            let old = self.actor().facing;
            self.monster_turn();
            self.units[self.current].thaw_guard = false;
            if self.data.monsters[&self.actor().kind]
                .traits
                .iter()
                .any(|m| m.effect == "turn_back")
            {
                self.units[self.current].facing = old;
            }
        }
        self.finish()
    }
    fn finish(&mut self) {
        let i = self.current;
        // A forced action is extra. Keep the normal initiative appointment.
        if self.actor().status("immediate") > 0 {
            self.status(i, "immediate", 0);
        } else {
            self.units[i].due += self.current_delay();
            if self.units[i].status("hunter") > 0 {
                self.status(i, "hunter", 0);
            }
        }
        self.units[i].due = self.after_move(
            i,
            self.units[i].due,
            self.units[..self.seats].iter().map(|u| u.due),
        );
        if !self.duel && i < self.seats && self.units[i].alive() {
            self.team_actions += 1;
            if self.team_actions.is_multiple_of(self.box_interval())
                && self.boxes.iter().filter(|b| b.rotating).count() < self.r().box_limit
            {
                self.drop_box()
            }
        }
        self.counts
            .insert(format!("rounds_{}", self.stage + 1), self.round);
        let round = self.round;
        self.expedition_after_turn(i);
        self.end_activation(i);
        if self.round != round {
            self.expedition_round();
        }
        if !self.check_end() {
            self.begin()
        } else if self.result.is_some() {
            self.signals.clear();
            self.notes.clear();
        }
    }
    fn check_end(&mut self) -> bool {
        if self.duel {
            if let Some(i) = (0..self.seats).find(|&i| !self.units[i].alive()) {
                self.result = Some(if self.units[1 - i].alive() { 1 - i } else { 2 });
                self.effect("result", i, json!({"winner":self.result}));
                return true;
            }
        } else {
            if self.failed() {
                self.result = Some(1);
                self.effect("loss", self.current, json!({}));
                return true;
            }
            if self.cleared() && self.boxes.iter().any(|b| !b.rotating) {
                self.reveal_last();
            }
            if self.cleared() {
                self.effect("clear",self.current,json!({"stage":self.stage,"final":self.stage+1==self.data.dungeon.stages.len()}));
                if self.data.expedition.is_some() {
                    self.expedition_clear();
                } else if self.stage + 1 == self.data.dungeon.stages.len() {
                    self.result = Some(0)
                } else {
                    self.stage += 1;
                    self.reset_stage()
                }
                return true;
            }
        }
        false
    }
    pub fn act(&mut self, action: &Action) -> Result<(), String> {
        if self.selecting() || self.result.is_some() || self.automatic() {
            return Err("wrong_phase".into());
        }
        if let Action::Hand { command, index } = action {
            return self.hand_command(command, *index);
        }
        if self.must_discard() {
            return Err("discard_required".into());
        }
        self.start_action();
        let i = self.current;
        let mut end = false;
        match action {
            Action::Skip => {
                let heal = self.actor().bonus(self.r(), "skip_heal") as i32;
                if heal > 0 && self.actor().alive() {
                    self.heal(i, heal);
                }
                end = true;
            }
            &Action::Float { x, y } if !self.actor().alive() => self.drift([x, y])?,
            _ if !self.actor().alive() => return Err("ghost".into()),
            Action::Turn => {
                let facing = Facing::toward(-self.actor().facing.sign());
                self.units[i].facing = facing;
                self.mark("turn_around");
                self.effect("face", i, json!({"facing":facing}))
            }
            Action::Walk { .. } | Action::Plane { .. }
                if self.actor().status("trapped") > 0 || self.actor().status("bound") > 0 =>
            {
                return Err("trapped".into());
            }
            &Action::Walk { dx } => self.walk(dx)?,
            &Action::Flare {
                facing,
                angle,
                power,
            } => self.flare(facing, angle, power)?,
            Action::Item { id } => {
                let a = self.actor();
                let r = self.r();
                if !r.items.contains_key(id) {
                    return Err("unknown_item".into());
                }
                if (id == "damage" && a.count(id) >= r.power_limit)
                    || (matches!(id.as_str(), "ice" | "heal") && a.count(id) > 0)
                    || (matches!(id.as_str(), "ice" | "heal" | "damage")
                        && a.items
                            .iter()
                            .any(|v| v != id && matches!(v.as_str(), "ice" | "heal" | "damage")))
                {
                    return Err("incompatible".into());
                }
                let cost = a.cost(r, id);
                if a.stamina < cost {
                    return Err("stamina".into());
                }
                self.units[i].stamina -= cost;
                self.units[i].items.push(id.clone());
            }
            &Action::Shoot {
                facing,
                angle,
                power,
            }
            | &Action::Plane {
                facing,
                angle,
                power,
            } => {
                let r = self.r();
                if !(r.angle[0]..=r.angle[1]).contains(&angle)
                    || !(r.power[0]..=r.power[1]).contains(&power)
                {
                    return Err("aim".into());
                }
                let plane = matches!(action, Action::Plane { .. });
                if !plane {
                    let [lo, hi] = self.actor().angle_limits(r);
                    if !(lo..=hi).contains(&angle) {
                        return Err("angle_lock".into());
                    }
                }
                if plane {
                    if self.plane_locked() {
                        return Err("plane_locked".into());
                    }
                    if power > self.plane_power_limit() {
                        return Err("plane_power".into());
                    }
                    if self.actor().plane_left <= 0 || self.actor().plane_wait > 0 {
                        return Err("plane_unavailable".into());
                    }
                    self.units[i].plane_wait =
                        (r.plane_interval + self.actor().bonus(r, "interval") as i32).max(1);
                    self.units[i].plane_left -= 1;
                }
                if let Some(e) = self.data.expedition.as_mut() {
                    if plane {
                        *e.usage.entry("plane".into()).or_default() += 1;
                    } else {
                        for id in &self.units[i].items {
                            *e.usage.entry(id.clone()).or_default() += 1;
                        }
                    }
                }
                self.units[i].facing = facing;
                if !plane {
                    self.units[i]
                        .statuses
                        .insert("last_angle".into(), angle as i64 + 1);
                    self.notify(
                        Phase::Fired {
                            source: i,
                            angle,
                            power,
                        },
                        None,
                    );
                    self.notify(Phase::Spent("shoot"), None);
                    self.mark("shots");
                    if angle > 45 {
                        self.mark("high")
                    }
                }
                self.fire(angle, power, plane);
                end = !plane || (!self.duel && self.cleared());
            }
            _ => return Err("alive".into()),
        }
        let spent = match action {
            Action::Item { .. } => Some("item"),
            Action::Plane { .. } => Some("plane"),
            _ => None,
        };
        if let Some(kind) = spent {
            self.notify(Phase::Spent(kind), None);
            if self.units[self.seats..]
                .iter()
                .any(|u| u.alive() && u.status("immediate") > 0)
            {
                end = true;
            }
        }
        self.units[i].thaw_guard = false;
        self.step += 1;
        self.expedition_gate();
        if end
            || self.reached_door()
            || self.expedition_escaped()
            || (!self.actor().alive() && !matches!(action, Action::Float { .. }))
        {
            self.finish()
        } else {
            self.intents()
        }
        Ok(())
    }
}
