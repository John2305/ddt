use super::*;

impl Game {
    pub(crate) fn cursed(&self, key: &str) -> bool {
        self.data
            .expedition
            .as_deref()
            .is_some_and(|e| e.cursed(key))
    }

    pub(crate) fn prepare_expedition_room(&mut self) {
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        e.points = 0;
        e.gained = 0;
        e.soil.clear();
        e.wave = 0;
        e.lights.clear();
        e.guarding = false;
        let mut r = (*e.base).clone();
        r.friendly_ice = self.data.r.friendly_ice;
        let s = &e.settings;
        r.hp = ((s.health + s.growth * e.level as i32) as f64
            * (1. + e.value("hp_pct") as f64 / 100.).max(0.1))
        .round() as i32;
        r.recovery = s.recovery;
        r.revive = if e.cursed("scar") {
            s.curse_life
        } else {
            s.revive
        };
        r.min_item_cost = s.floor;
        for (id, amount) in &mut r.items {
            if matches!(id.as_str(), "double" | "fork") {
                *amount = s.cost;
            }
            *amount = (*amount + e.value(&format!("{id}_cost")) as f64).max(s.floor);
        }
        r.stamina = (r.stamina + e.value("stamina") as f64
            - if e.cursed("strain") { 20. } else { 0. })
        .max(s.floor);
        r.crater = (r.crater + e.value("crater") as f64 / 100.).max(r.cell);
        r.blast = (r.blast + e.value("blast") as f64 / 100.).max(r.full_range + r.cell);
        r.heal = (r.heal + e.value("heal") as f64).max(0.);
        r.plane_limit = (r.plane_limit + e.value("planes") - i32::from(e.cursed("frail"))).max(0);
        r.plane_interval = (r.plane_interval + e.value("interval")).max(1);
        r.power_bonus *= 1. + e.value("power_extra") as f64;
        match e.node().modifier.as_str() {
            "calm" if !e.cursed("storm") => {
                r.wind_limit = 0.;
                r.wind_change = 0.;
            }
            "light" => r.gravity *= 0.5,
            "crates" => {
                r.box_period = 1;
                r.box_limit *= 2;
            }
            _ => (),
        }
        r.fork_angle = (r.fork_angle + e.value("fork_angle") as f64).max(1.);
        if e.cursed("heavy") {
            r.velocity *= 0.9;
        }
        self.data.r = r;
    }

    pub(crate) fn expedition_spawn(&mut self, i: usize) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        let a = &mut self.units[i];
        if a.role != "monster" {
            return;
        }
        if e.cursed("plated") {
            a.statuses.insert("plated".into(), 1);
        }
        if e.cursed("swift") {
            a.speed *= e.settings.curse_speed;
        }
        if e.node().kind == "elite" {
            a.statuses.insert("elite".into(), 1);
        }
        if e.node().rule == "darkness" && self.stage == 0 {
            a.hp_max = (a.hp_max * 2 / 3).max(1);
            a.hp = a.hp.min(a.hp_max);
        }
        if a.boss {
            let phases = if e.position == 4 {
                e.settings.middle_segments
            } else {
                e.settings.segments
            } + i64::from(e.cursed("endure"));
            a.statuses.insert("segments".into(), phases);
            a.statuses.insert("phase".into(), 1);
        }
    }

    pub(crate) fn start_expedition_room(&mut self) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        for a in &mut self.units[..self.seats] {
            a.shield += e.value("shield").max(0);
            for key in ["reverse", "lob"] {
                if e.value(key) > 0 {
                    a.statuses.insert(key.into(), i64::from(e.value(key)));
                }
            }
        }
        let elite = e.node().kind == "elite";
        let escape = e.node().kind == "escape";
        let thrown = e.thrown.len();
        self.effect(
            "expedition_stage",
            0,
            json!({"node":e.node().id,"rule":e.node().rule,"modifier":e.node().modifier}),
        );
        self.boss_rule_start();
        if elite
            && self.data.expedition.as_ref().unwrap().theme != "suits"
            && self.cursed("twins")
            && let Some(a) = self.units.iter().find(|u| u.role == "monster" && !u.boss)
        {
            let (kind, x) = (a.kind.clone(), a.x);
            self.spawn(&kind, self.ground.span() - x, String::new());
        }
        if escape {
            self.start_escape();
        }
        if thrown > 0 {
            self.throw_bottles();
        }
        self.strata_start();
        self.setup_trench();
        self.biome_start();
        self.cage_start();
        self.wisps_start();
        self.burden_warning();
        self.start_hand();
        self.joker_start();
    }

    pub(crate) fn enemy_shot_scale(&self) -> f64 {
        if self.data.hard {
            self.r().hard_damage
        } else if let Some(e) = self.data.expedition.as_ref()
            && e.cursed("fury")
        {
            e.settings.curse_damage
        } else {
            1.
        }
    }

    pub(crate) fn expedition_pressure(&self) -> f64 {
        let Some(e) = self.data.expedition.as_deref() else {
            return 1.;
        };
        // Use the starting party size and the selected theme, even when a
        // mixed room borrows its enemies from another dungeon.
        let party = e
            .settings
            .theme_pressure
            .get(&e.theme)
            .map_or(1., |row| row[self.seats - 1]);
        let pressure = e.settings.pressure[self.stage.min(7)] * party;
        pressure
            * match e.node().kind.as_str() {
                "elite" => e.settings.elite_pressure,
                "boss" => e.settings.boss_pressure,
                _ => 1.,
            }
    }

    pub(crate) fn expedition_bite(&mut self, i: usize) {
        if let Some(e) = self.data.expedition.as_deref()
            && e.cursed("teeth")
        {
            self.hurt(i, e.settings.curse_bite as f64, self.units[i].feet());
        }
    }

    /// Resolve the common initiative window as one action. All telegraphs
    /// precede every impact. Boss turns remain individually interruptible.
    pub(crate) fn expedition_wave(&mut self) {
        let mut targets = vec![];
        let mut attackers = vec![];
        let next = self.units[..self.seats]
            .iter()
            .map(|a| a.due)
            .min_by(f64::total_cmp)
            .unwrap();
        let mut due = (self.seats..self.units.len())
            .filter(|&i| {
                let a = &self.units[i];
                a.alive() && !a.passive && !a.boss && (i == self.current || a.due < next)
            })
            .collect::<Vec<_>>();
        due.sort_by(|&a, &b| {
            self.units[a]
                .due
                .total_cmp(&self.units[b].due)
                .then(a.cmp(&b))
        });
        for &i in &due {
            let unit = &self.units[i];
            let mut shadows = unit.shadows.clone();
            if shadows.is_empty()
                && unit.status("dazzle") == 0
                && self.challenge(i) != "wisps"
                && let Some(player) = self.units[..self.seats]
                    .iter()
                    .filter(|u| u.alive())
                    .min_by(|a, b| (unit.x - a.x).abs().total_cmp(&(unit.x - b.x).abs()))
            {
                shadows.push(player.feet());
            }
            if !shadows.is_empty() {
                self.warned[i] = true;
            }
            targets.extend_from_slice(&shadows);
            attackers.push(
                json!({"id":unit.id,"move":unit.next_move,"at":unit.feet(),"shadows":shadows}),
            );
        }
        self.data.expedition.as_mut().unwrap().wave += 1;
        self.emit(
            "wave_start",
            None,
            None,
            [0., 0.],
            json!({"attackers":attackers,"targets":targets}),
        );
        self.mark("wave_start");
        let mut spans = vec![];
        let mut count = 0;
        while self.result.is_none()
            && !self.selecting()
            && self.current >= self.seats
            && !self.actor().boss
            && due.contains(&self.current)
        {
            let i = self.current;
            due.retain(|&j| j != i);
            self.tick = 48;
            let start = self.events.len();
            let m = self.actor().next_move.clone();
            let gap = self.units[..self.seats]
                .iter()
                .filter(|a| a.alive())
                .map(|u| distance(self.actor().feet(), u.feet()))
                .min_by(f64::total_cmp)
                .unwrap_or(0.);
            self.auto_one();
            spans.push((m, gap, start, self.events.len()));
            count += 1;
        }
        // All slots use one clock. Only the presentation is staggered, so
        // switching event capture on never changes the combat result.
        spans.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut order = BTreeMap::new();
        let mut totals = BTreeMap::<String, [i64; 3]>::new();
        for (name, _, begin, end) in spans {
            let slot = order.entry(name).or_insert(0u64);
            let offset = 144 + 12 * (*slot).min(10);
            *slot += 1;
            let events = &mut self.events[begin..end];
            let is_hit = |e: &Value| {
                matches!(
                    e["kind"].as_str(),
                    Some(
                        "damage"
                            | "heal"
                            | "explosion"
                            | "fire"
                            | "dig"
                            | "down"
                            | "freeze"
                            | "push"
                    )
                )
            };
            let first = events.iter().position(is_hit).unwrap_or(events.len());
            let at = events
                .get(first)
                .and_then(|e| e["tick"].as_u64())
                .unwrap_or(144)
                .max(48);
            let last = events
                .iter()
                .filter_map(|e| e["tick"].as_u64())
                .max()
                .unwrap_or(at)
                .max(at);
            for (j, event) in events.iter_mut().enumerate() {
                if let Some(id) = event["id"].as_str()
                    && matches!(event["kind"].as_str(), Some("damage" | "heal"))
                {
                    let t = totals.entry(id.to_owned()).or_default();
                    let amount = event["value"].as_i64().unwrap_or(0);
                    if event["kind"] == "heal" {
                        t[2] += amount;
                    } else {
                        t[0] += amount;
                        t[1] += event["blocked"].as_i64().unwrap_or(0);
                    }
                }
                for key in ["tick", "start"] {
                    // Collapse.start indexes the dig cell list, not the wave clock.
                    if key == "start" && event["kind"] == "card_collapse" {
                        continue;
                    }
                    let Some(t) = event[key].as_u64() else {
                        continue;
                    };
                    let when = if j < first || (key == "start" && t < at) {
                        48 + t.saturating_sub(48).min(at - 48) * 96 / (at - 48).max(1)
                    } else {
                        offset
                            + t.saturating_sub(at).min(last - at) * (288 - offset)
                                / (last - at).max(1)
                    };
                    event[key] = json!(when);
                }
            }
        }
        let totals=totals.into_iter().map(|(id,[damage,blocked,heal])|json!({"id":id,"damage":damage,"blocked":blocked,"heal":heal})).collect::<Vec<_>>();
        self.tick = 288;
        self.emit(
            "wave_end",
            None,
            None,
            [0., 0.],
            json!({"count":count,"totals":totals,"until":360}),
        );
        self.events.sort_by_key(|v| v["tick"].as_u64());
    }
}
