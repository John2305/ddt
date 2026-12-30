use super::*;

#[derive(Default)]
pub(crate) struct Artillery {
    pub volley: usize,
    pub pair: usize,
    pub extra_damage: f64,
    pub rising: f64,
    pub power: f64,
    pub angle: i32,
    pub ricochets: i32,
    pub drill: f64,
    pub ward: i32,
    pub ice: f64,
    pub active: bool,
}

impl Game {
    // Start every shot with its item stacks, including ordinary battles.
    fn equipped_artillery(&self, angle: i32, plane: bool) -> Artillery {
        let mut mods = Artillery {
            angle,
            power: 1.,
            ..Default::default()
        };
        if plane {
            return mods;
        }
        let Some(a) = self.units.get(self.current) else {
            return mods;
        };
        mods.volley = a.count("double");
        mods.pair = a.count("fork");
        if self.current < self.seats
            && let Some(e) = &self.data.expedition
        {
            mods.active = true;
            mods.volley *= 1 + e.value("double_extra").max(0) as usize;
            mods.pair *= 1 + e.value("fork_extra").max(0) as usize;
        }
        mods
    }

    fn cannon_shell(&self) -> bool {
        self.actor().count("ice") + self.actor().count("heal") == 0
    }

    /// Primary shells per volley and number of volleys for the current shot.
    /// Previewing never spends a loaded hand, charges, or items.
    pub fn salvo_counts(&self) -> (usize, usize) {
        let mut mods = self.equipped_artillery(0, false);
        if mods.active && self.cannon_shell() {
            self.hand_artillery(&mut mods);
        }
        (2 * mods.pair + 1, mods.volley + 1)
    }

    pub(crate) fn artillery(&mut self, angle: i32, plane: bool) -> Artillery {
        let mut mods = self.equipped_artillery(angle, plane);
        if !mods.active {
            return mods;
        }
        let i = self.current;
        let e = self.data.expedition.as_ref().unwrap();
        let count = (mods.volley + 1) * (2 * mods.pair + 1);
        mods.ice = e.value("ice_radius") as f64 / 100.;
        mods.ward = e.value("ward").max(0);
        mods.ricochets = e.value("bounce").max(0);
        mods.drill = e.value("drill").max(0) as f64 / 100.;
        let single = if count == 1 { e.value("single_pct") } else { 0 };
        mods.power = (1. + (single + e.value("damage_pct")) as f64 / 100.).max(0.05)
            / libm::pow(count as f64, e.settings.spread_power);
        if self.cannon_shell() {
            let n = self.actor().value("cannon") + 1;
            let wild = e.value("wild");
            if wild > 0 && n % 3 == 0 {
                mods.angle = (angle + (if n % 2 == 0 { 1 } else { -1 }) * e.settings.wild_angle)
                    .clamp(0, 90);
                mods.power *= wild as f64;
                self.mark("wild");
            }
            let a = &mut self.units[i];
            a.counters.insert("cannon".into(), n);
            mods.extra_damage =
                a.counters.remove("return").unwrap_or_default() as f64 / count as f64;
            self.hand_artillery(&mut mods);
            self.consume_hand();
            let count = (mods.volley + 1) * (2 * mods.pair + 1);
            self.mark(&format!("salvo_{count}"));
        }
        mods
    }

    /// A spent boss bar consumes the *whole* current action, including every
    /// pellet in a fork, a mine and any death explosions it triggered.
    pub(crate) fn cap_expedition_hit(&mut self, i: usize, n: i32) -> i32 {
        if self.data.expedition.is_none() || !self.units[i].boss || n <= 0 {
            return n;
        }
        let a = &self.units[i];
        let action = self.action_id as i64;
        if a.value("bar_lock") == action && action > 0 {
            return 0;
        }
        let (phase, total) = (a.status("phase"), a.status("segments"));
        if phase >= total || phase == 0 {
            return n;
        }
        let floor = ((a.hp_max as i64 * (total - phase)) / total).max(1) as i32;
        let capped = n.min((a.hp - floor).max(0));
        if capped < n || a.hp - capped == floor {
            self.units[i].counters.insert("bar_lock".into(), action);
            self.status(i, "phase", phase + 1);
            if i != self.current && self.challenge(i) != "dazzle" {
                self.status(i, "immediate", 1);
            }
            self.effect("boss_break", i, json!({"phase":phase+1,"segments":total}));
            self.mark("boss_break");
        }
        capped
    }

    pub(crate) fn save_boss_fall(&mut self, i: usize) -> bool {
        let a = &self.units[i];
        if self.data.expedition.is_none() || !a.boss || a.status("segments") == 0 {
            return false;
        }
        let (phase, total) = (a.status("phase"), a.status("segments"));
        let locked = a.value("bar_lock") == self.action_id as i64 && self.action_id != 0;
        if !locked && phase >= total {
            return false;
        }
        let phase = if locked { phase } else { phase + 1 };
        let hp = (a.hp_max as i64 * (total - phase + 1) / total).max(1) as i32;
        let x = a.x.clamp(a.width * 0.5, self.ground.span() - a.width * 0.5);
        let w = a.width;
        let mut y = self.ground.surface(x, self.ground.top(), w);
        if y.is_none() {
            self.wall([x - w * 0.5, 0.], w, self.r().cell * 2.);
            y = self.ground.surface(x, self.ground.top(), w);
        }
        self.units[i].hp = hp;
        self.units[i]
            .counters
            .insert("bar_lock".into(), self.action_id as i64);
        self.status(i, "phase", phase);
        if i != self.current && self.challenge(i) != "dazzle" {
            self.status(i, "immediate", 1);
        }
        self.teleport(i, [x, y.unwrap_or(0.) + self.units[i].hover]);
        if !locked {
            self.hoist_hit(i);
        }
        self.effect(
            "boss_break",
            i,
            json!({"phase":phase,"segments":total,"hp":hp}),
        );
        true
    }

    pub(crate) fn guard_damage(&mut self, i: usize, source: usize, n: i32, point: Point) -> i32 {
        if i >= self.seats || source < self.seats || n <= 0 {
            return n;
        }
        let Some(e) = self.data.expedition.as_deref() else {
            return n;
        };
        if e.guarding {
            return n;
        }
        let part = n * e.value("guard_pct").clamp(0, 90) / 100;
        if part <= 0 {
            return n;
        }
        let origin = self.units[source].feet();
        let d = distance(self.units[i].feet(), origin);
        let Some(j) = (0..self.seats)
            .filter(|&j| {
                j != i && self.units[j].alive() && distance(self.units[j].feet(), origin) < d
            })
            .min_by(|&j, &k| {
                distance(self.units[j].feet(), origin)
                    .total_cmp(&distance(self.units[k].feet(), origin))
            })
        else {
            return n;
        };
        self.data.expedition.as_mut().unwrap().guarding = true;
        self.emit("guard", Some(j), Some(i), point, json!({"amount":part}));
        let scale = self.incoming(source, 1.).max(0.01);
        self.hurt(j, part as f64 / scale, point);
        self.data.expedition.as_mut().unwrap().guarding = false;
        self.expedition_xp("guard", part);
        n - part
    }

    pub(crate) fn expedition_damage(&mut self, i: usize, source: usize, hp: i32, blocked: i32) {
        if self.data.expedition.is_none() {
            return;
        }
        if source < self.seats && self.units[i].role == "monster" {
            self.expedition_xp("damage", hp);
        }
        if i < self.seats && source >= self.seats {
            self.expedition_xp("block", blocked);
            let store = hp as i64 * self.expedition_effect("return_pct") as i64 / 100;
            if store > 0 {
                *self.units[i].counters.entry("return".into()).or_default() += store;
            }
        }
        self.boss_rule_damage(i, source, hp);
        if hp > 0 {
            self.hoist_hit(i);
        }
    }

    pub(crate) fn expedition_death(&mut self, i: usize) {
        if self.data.expedition.is_none() {
            return;
        }
        self.wisps_down(i);
        if self.units[i].kind == "eclipse" {
            self.clear_binding();
        }
        if i < self.seats {
            self.pass_amulet(i);
            return;
        }
        if self.units[i].role != "monster" {
            return;
        }
        self.capture_card(i);
        self.hoist_death(i);
        self.burden_death(i);
        if self.cause.is_empty() {
            self.expedition_xp("fall", self.units[i].hp_max);
        }
        let amount = self.expedition_effect("death");
        if amount > 0 && self.current < self.seats {
            let p = self.units[i].feet();
            self.expedition_burst(p, amount, "death");
        }
    }

    pub(crate) fn expedition_burst(&mut self, p: Point, amount: i32, kind: &str) {
        if amount <= 0 {
            return;
        }
        let radius = self.r().blast + 1.;
        self.emit(
            "explosion",
            Some(self.current),
            None,
            p,
            json!({"ammo":kind,"radius":radius}),
        );
        for i in self.seats..self.units.len() {
            let u = &self.units[i];
            if u.alive() && u.role == "monster" && u.rect().gap(p) <= radius {
                self.hurt(i, amount as f64, p)
            }
        }
    }

    pub(crate) fn expedition_split(&mut self, p: Point) {
        self.hand_split(p);
        let damage = self.expedition_effect("split");
        if damage <= 0 {
            return;
        }
        // Two fragments leave the wall at opposite angles. The first
        // monster or terrain face on either ray stops that fragment.
        for dir in [-1., 1.] {
            let mut from = [p[0], p[1] + self.r().radius * 1.1];
            let mut flight = Flight::new(self.r(), from, dir, 38., 34., self.wind);
            let mut path = vec![from];
            let mut target = None;
            for _ in 0..360 {
                let to = flight.advance();
                if let Some((point, hit)) = trace(
                    &self.ground,
                    &self.units,
                    &[],
                    self.current,
                    from,
                    to,
                    self.r(),
                ) {
                    path.push(point);
                    if let Hit::Body(j) = hit
                        && self.units[j].role == "monster"
                    {
                        target = Some(j);
                    }
                    break;
                }
                path.push(to);
                from = to;
            }
            self.emit(
                "fragment",
                Some(self.current),
                target,
                p,
                json!({"points":path}),
            );
            if let Some(j) = target {
                self.pellet(j, damage as f64, *path.last().unwrap());
            }
        }
    }

    pub(crate) fn expedition_pull(&mut self, p: Point) {
        let pull = self.expedition_effect("pull") as f64 / 100.;
        if pull <= 0. {
            return;
        }
        for j in self.seats..self.units.len() {
            let a = &self.units[j];
            let dx = p[0] - a.x;
            if a.alive()
                && a.role == "monster"
                && !a.boss
                && a.rect().gap(p) < self.r().blast + pull
            {
                self.push(j, dx.clamp(-pull, pull));
            }
        }
    }

    pub(crate) fn pellet(&mut self, i: usize, damage: f64, impact: Point) {
        let a = &self.units[i];
        if a.role != "monster" {
            self.hurt(i, damage, impact);
            return;
        }
        self.burden_contact(i);
        let a = &self.units[i];
        let (hp, shield) = (a.hp, a.shield);
        let protected = a.boss || a.status("elite") > 0;
        let settings = &self.data.expedition.as_ref().unwrap().settings;
        let same = a.value("contact_salvo") == self.action_id as i64;
        let hits = if same { a.value("contact_count") } else { 0 };
        let bursts = if same { a.value("burst_count") } else { 0 };
        let hit = if protected && hits >= settings.extra_hit_cap {
            0
        } else {
            self.expedition_effect("hit")
        };
        let damage = if a.kind == "eclipse" && self.actor().status("bound") > 0 {
            damage * 2.
        } else {
            damage
        };
        let shatter = if a.frozen {
            self.expedition_effect("shatter")
        } else {
            0
        };
        let depth = (self.map().ground - a.y).max(0.) * self.expedition_effect("depth") as f64;
        let trench = if self.expedition_effect("trench") > 0 {
            self.trench_width(i) * self.expedition_effect("trench") as f64
        } else {
            0.
        };
        self.hurt(i, damage + depth + trench + (shatter + hit) as f64, impact);
        if self.units[i].hp < hp || self.units[i].shield < shield {
            self.hand_heal();
        }
        let a = &self.units[i];
        if !a.alive() || (hp <= a.hp && shield <= a.shield) {
            return;
        }
        let e = self.data.expedition.as_ref().unwrap();
        let n = a.status("mark") + 1 + e.value("mark") as i64;
        let limit = e.settings.mark_limit;
        let pct = if a.boss {
            e.settings.boss_mark_pct
        } else {
            e.settings.mark_pct
        };
        let burst = a.hp_max as i64 * pct / 100;
        let cap = if a.boss {
            e.settings.boss_mark_cap
        } else {
            e.settings.mark_cap
        };
        let push = e.value("push") as f64 / 100. * (a.x - impact[0]).signum();
        if protected {
            let c = &mut self.units[i].counters;
            c.insert("contact_salvo".into(), self.action_id as i64);
            c.insert("contact_count".into(), hits + 1);
            c.insert("burst_count".into(), bursts);
        }
        self.status(
            i,
            "mark",
            if protected && bursts >= cap {
                n.min(limit - 1)
            } else {
                n % limit
            },
        );
        if n >= limit && (!protected || bursts < cap) {
            if protected {
                self.units[i]
                    .counters
                    .insert("burst_count".into(), bursts + 1);
            }
            self.effect("mark_burst", i, json!({"count":n}));
            self.mark("mark_burst");
            if protected {
                self.hurt(i, burst as f64, impact);
            } else {
                let hp = self.units[i].hp;
                self.stats[self.current].damage += hp;
                self.expedition_xp("damage", hp);
                let prior = std::mem::replace(&mut self.cause, "mark".into());
                self.down(i);
                self.cause = prior;
            }
        }
        if self.units[i].alive() && !self.units[i].boss && push != 0. {
            self.push(i, push);
        }
    }
}
