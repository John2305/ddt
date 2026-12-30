use super::*;

impl Game {
    fn sight(&self) -> f64 {
        let Some(e) = self.data.expedition.as_deref() else {
            return self.ground.span();
        };
        if e.cursed("shadow") {
            return self.ground.span().min(e.settings.shadow_radius);
        }
        if e.node().rule == "darkness" {
            (e.settings.vision[self.stage.min(8)] + e.value("sight") as f64 / 100.).max(0.5)
        } else {
            self.ground.span()
        }
    }

    pub fn dark(&self) -> bool {
        self.cursed("shadow")
            || self.stage > 0
                && self
                    .data
                    .expedition
                    .as_deref()
                    .is_some_and(|e| e.node().rule == "darkness")
    }

    fn can_flare(&self) -> bool {
        self.dark()
            && self
                .data
                .expedition
                .as_ref()
                .is_some_and(|e| e.node().rule == "darkness")
            && self.result.is_none()
            && !self.selecting()
            && self.current < self.seats
            && self.actor().alive()
            && !self.automatic()
            && self.actor().status("flared") == 0
            && self.actor().status("flare_wait") == 0
    }

    pub fn exposed(&self, i: usize) -> bool {
        let Some(a) = self.units.get(i) else {
            return false;
        };
        if !a.visible() {
            return false;
        }
        if i < self.seats || !self.dark() || a.status("burning") > 0 || a.status("winch") > 0 {
            return true;
        }
        let rect = a.rect();
        let e = self.data.expedition.as_ref().unwrap();
        let range = self.sight();
        self.units[..self.seats]
            .iter()
            .filter(|u| u.alive())
            .any(|u| {
                let radius = if u.id == e.carrier {
                    e.settings.amulet_light.max(range)
                } else {
                    range
                };
                rect.gap(u.feet()) <= radius
            })
            || self.lit_by_path(rect)
    }

    pub(super) fn lit_by_path(&self, rect: Rect) -> bool {
        self.data.expedition.as_ref().is_some_and(|e| {
            e.lights
                .iter()
                .any(|l| l.points.iter().any(|p| rect.gap(*p) <= l.radius))
        })
    }

    pub(super) fn light_view(&self, view: &mut Value) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        view["rule"] = json!(e.node().rule);
        view["mystery"] = e.mystery();
        view["journal"] = e.journal();
        view["lights"] = json!(e.lights);
        view["light_radius"] = json!(self.sight());
        view["can_flare"] = json!(self.can_flare());
        view["flared"] = json!(self.actor().status("flared") > 0);
        view["carrier"] = json!(e.carrier);
        view["exit"] = json!(if e.carrier.is_empty() {
            0.
        } else {
            e.settings.escape_x
        });
        view["cage"] = self.cage_view();
        view["threats"] = json!(
            self.units
                .iter()
                .skip(self.seats)
                .filter(|a| a.alive() && a.role == "monster" && a.status("trench_stop") == 0)
                .flat_map(|a| a.shadows.iter())
                .copied()
                .collect::<Vec<_>>()
        );
        if self.dark() {
            view["sounds"] = json!(
                self.units
                    .iter()
                    .enumerate()
                    .skip(self.seats)
                    .filter(|(i, u)| u.alive()
                        && u.role == "monster"
                        && u.visible()
                        && !self.exposed(*i))
                    .map(|(_, u)| if u.x < self.ground.span() / 2. { -1 } else { 1 })
                    .collect::<Vec<_>>()
            );
        }
    }

    /// The flare is a free tracer. Bodies and pickups let it through. Soil
    /// and rock stop it at the same swept-circle contact as a normal shot.
    pub(crate) fn flare(&mut self, facing: Facing, angle: i32, power: i32) -> Result<(), String> {
        if !self.can_flare() {
            return Err("flare_unavailable".into());
        }
        let r = self.r();
        if !(r.angle[0]..=r.angle[1]).contains(&angle)
            || !(r.power[0]..=r.power[1]).contains(&power)
        {
            return Err("aim".into());
        }
        let i = self.current;
        let a = self.actor();
        let mut f = Flight::new(
            r,
            [a.x, a.y + r.origin],
            facing.sign(),
            angle as f64,
            power as f64,
            a.wind(r, self.wind),
        );
        let mut points = vec![f.p];
        let mut path = vec![f.p];
        for _ in 0..2400 {
            let p = f.p;
            let q = f.advance();
            if let Some(t) = self.ground.hit(p, q, r.radius) {
                path.push(lerp(p, q, t));
                break;
            }
            if self.ground.out(q) {
                break;
            }
            path.push(q);
            if distance(*points.last().unwrap(), q) >= 0.24 {
                points.push(q);
            }
        }
        points.push(*path.last().unwrap());
        self.units[i].facing = facing;
        self.status(i, "flared", 1);
        if self.cursed("dim") {
            self.status(i, "flare_wait", 2);
        }
        let e = self.data.expedition.as_mut().unwrap();
        let rounds = if e.node().name == "lockhouse" {
            1
        } else {
            e.cage.flare_life + e.value("flare_turns").max(0) as usize
        };
        let radius = (e.settings.flare_radius + e.value("flare_radius") as f64 / 100.).max(0.25);
        e.lights.push(Light {
            points,
            rounds,
            radius,
        });
        self.motion.paths = vec![Path {
            delay: 0,
            points: path.clone(),
            impact: false,
        }];
        self.emit("flare",Some(i),None,path[0],json!({"angle":angle,"power":power,"facing":facing,"points":path,"rounds":rounds,"radius":radius}));
        self.tick += path.len().saturating_sub(1);
        self.mark("flare");
        self.cage_light();
        Ok(())
    }

    pub(crate) fn expedition_flash(&mut self, point: Point) {
        if !self.dark() {
            return;
        }
        self.emit(
            "flash",
            Some(self.current),
            None,
            point,
            json!({"radius":self.r().blast}),
        );
    }

    pub(crate) fn expedition_intents(&mut self) {
        if !self.dark() {
            return;
        }
        for i in self.seats..self.units.len() {
            let a = &self.units[i];
            if !a.alive()
                || a.passive
                || a.role != "monster"
                || a.kind == "eclipse"
                || a.status("dazzle") > 0
                || self.challenge(i) == "wisps"
                || !a.shadows.is_empty()
            {
                continue;
            }
            if let Some(target) = self.units[..self.seats]
                .iter()
                .filter(|p| p.alive())
                .min_by(|u, v| {
                    distance(u.feet(), a.feet()).total_cmp(&distance(v.feet(), a.feet()))
                })
            {
                self.units[i].shadows = vec![target.feet()];
            }
        }
        self.cage_intent();
    }

    pub(crate) fn expedition_after_turn(&mut self, i: usize) {
        if self.data.expedition.is_none() {
            return;
        }
        self.biome_after_turn(i);
        self.boss_rule_after_turn();
        self.burden_turn(i);
        if i < self.seats && !self.failed() {
            self.cage_shift(i);
            self.expedition_gate();
        }
    }

    pub(crate) fn expedition_round(&mut self) {
        self.burden_round();
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        e.lights.retain_mut(|l| {
            l.rounds -= 1;
            l.radius *= 0.8;
            l.rounds > 0
        });
        self.cage_light();
        self.trench_round();
        self.biome_round();
    }

    pub(super) fn remember_pursuit(&mut self) {
        let e = self.data.expedition.as_mut().unwrap();
        if e.theme != "letters" || e.node().kind == "escape" {
            return;
        }
        for u in &self.units[self.seats..] {
            if u.alive() && u.role == "monster" && !u.boss && u.visible() {
                e.chase.push(u.kind.clone());
            }
        }
        let excess = e.chase.len().saturating_sub(e.cage.chase_limit);
        e.chase.drain(..excess);
    }

    pub(super) fn start_escape(&mut self) {
        let first = (0..self.seats).max_by_key(|&i| self.units[i].hp).unwrap();
        let e = self.data.expedition.as_mut().unwrap();
        e.carrier = self.units[first].id.clone();
        let enemies = std::mem::take(&mut e.chase);
        self.status(first, "amulet", 1);
        self.effect("amulet", first, json!({"carrier":self.units[first].id}));
        for (j, id) in enemies.into_iter().enumerate() {
            self.spawn(&id, 0.6 + 0.6 * j as f64, String::new());
        }
    }

    pub(super) fn pass_amulet(&mut self, i: usize) {
        if self.units[i].status("amulet") == 0 {
            return;
        }
        self.status(i, "amulet", 0);
        if let Some(j) = (0..self.seats)
            .filter(|&k| self.units[k].alive())
            .min_by(|&a, &b| {
                let p = self.units[i].feet();
                distance(self.units[a].feet(), p).total_cmp(&distance(self.units[b].feet(), p))
            })
        {
            self.data.expedition.as_mut().unwrap().carrier = self.units[j].id.clone();
            self.status(j, "amulet", 1);
            self.effect("amulet", j, json!({"carrier":self.units[j].id}));
        }
    }

    pub(crate) fn expedition_gate(&mut self) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        if e.carrier.is_empty() || self.goal("reach") > 0 {
            return;
        }
        if let Some(i) = (0..self.seats).find(|&i| {
            self.units[i].id == e.carrier
                && self.units[i].alive()
                && self.units[i].x >= e.settings.escape_x - e.cage.door_range
        }) {
            self.add_goal("reach", 1);
            self.effect("escape", i, json!({}));
        }
    }

    pub(crate) fn expedition_escaped(&self) -> bool {
        self.data.expedition.is_some() && self.reached_door()
    }
}
