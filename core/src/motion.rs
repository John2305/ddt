use crate::*;
impl Ground {
    // A tall step is climbable only when leaving a bounded depression.
    pub fn in_pit(&self, r: &Rules, [x, y]: Point, width: f64) -> bool {
        let lip = |d: f64| {
            self.surface(x + d * 2. * r.crater, self.top(), width)
                .is_some_and(|h| h > y + r.cell * 0.5)
        };
        lip(-1.) && lip(1.)
    }
    pub fn climb_limit(&self, r: &Rules, feet: Point, width: f64) -> i32 {
        if self.in_pit(r, feet, width) {
            r.climb_cells.max(r.stairs)
        } else {
            r.stairs
        }
    }
}
impl Game {
    // When a blast leaves a sheer soil face, the next horizontal step
    // can climb it. Never cross a rock wall, roof, or another opponent.
    fn expedition_foothold(&self, x: f64) -> Option<f64> {
        let u = self.actor();
        let g = &self.ground;
        self.data.expedition.as_ref()?;
        if self.current >= self.seats {
            return self.ditch_foothold(x);
        }
        let top = g.surface(x, g.top(), u.width)?;
        let edge = x + (x - u.x).signum() * (u.width / 2. - 1e-7);
        let col = (edge / g.cell) as usize;
        if top <= u.y
            || col >= g.width
            || !g
                .rows(u.y, top - 1e-7)
                .all(|y| g.tiles[y * g.width + col] == 1)
            || !g.free(u.at(x, top))
        {
            return None;
        }
        let path = Rect(u.rect().0, u.at(u.x, top).1);
        if !g.free(path)
            || self
                .units
                .iter()
                .any(|b| b.alive() && b.team != u.team && !b.passable && b.rect().overlaps(path))
        {
            return None;
        }
        Some(top)
    }

    pub fn push(&mut self, i: usize, dx: f64) {
        let mut left = dx.abs();
        let held = (self.units[i].stubborn_used, self.units[i].status("rebirth"));
        while left > 1e-8
            && self.units[i].alive()
            && (self.units[i].stubborn_used, self.units[i].status("rebirth")) == held
        {
            let old = self.units[i].feet();
            let step = left.min(self.r().cell);
            let x = old[0] + dx.signum() * step;
            if !self.ground.free(self.units[i].at(x, old[1])) {
                break;
            }
            self.units[i].x = x;
            self.route("push", i, old, DT);
            self.settle_one(i);
            if self.units[i].status("rebirth") != held.1 {
                break;
            }
            self.touch_mimic(i);
            if i < self.seats && self.retries() && self.units[i].alive() {
                self.pass(i, self.units[i].feet());
            }
            left -= step;
        }
    }
    pub(crate) fn drift(&mut self, p: Point) -> Result<(), String> {
        let from = self.actor().feet();
        let d = distance(from, p);
        if self.ground.out(p)
            || p[1] > self.ground.top()
            || !d.is_finite()
            || d > self.ghost_left + 1e-8
        {
            return Err("float_range".into());
        }
        self.ghost_left = (self.ghost_left - d).max(0.);
        let n = (d / self.r().cell).ceil().max(1.) as usize;
        for k in 1..=n {
            let pos = lerp(from, p, k as f64 / n as f64);
            let old = self.actor().feet();
            let a = &mut self.units[self.current];
            [a.x, a.y] = pos;
            self.route("float", self.current, old, DT);
            self.touch();
            self.motion.walk.push(pos);
        }
        Ok(())
    }
    pub(crate) fn walk(&mut self, dx: f64) -> Result<(), String> {
        let i = self.current;
        if !dx.is_finite()
            || dx == 0.
            || (i < self.seats
                && self.actor().walk_cost(self.r(), dx) > self.actor().stamina + 1e-7)
        {
            return Err("stamina".into());
        }
        self.units[i].facing = Facing::toward(dx);
        let mut left = dx.abs();
        while left > 1e-8 {
            let step = left.min(self.r().cell);
            let a = self.actor();
            let x = a.x + step * dx.signum();
            let limit = if i < self.seats {
                self.ground.climb_limit(self.r(), a.feet(), a.width)
            } else {
                self.r().stairs
            };
            let Some(y) = (0..=limit)
                .map(|n| a.y + self.r().cell * n as f64)
                .find(|&y| self.ground.free(a.at(x, y)))
                .or_else(|| self.expedition_foothold(x))
            else {
                break;
            };
            if i < self.seats
                && self.units.iter().any(|b| {
                    b.alive()
                        && !b.passable
                        && b.team != a.team
                        && a.at(x, y).overlaps(b.rect())
                        && (!a.rect().overlaps(b.rect()) || (x - b.x).abs() < (a.x - b.x).abs())
                })
            {
                break;
            }
            let mut old = a.feet();
            let cost = a.walk_cost(self.r(), step);
            let held = (a.stubborn_used, a.status("rebirth"));
            if y > old[1] + limit as f64 * self.r().cell + 1e-7 {
                let climb = ((y - old[1]) / self.r().walk).min(1.);
                self.units[i].y = y;
                self.route("walk", i, old, climb);
                self.elapsed += climb;
                old[1] = y;
                self.motion.walk.push(old);
            }
            let u = &mut self.units[i];
            u.x = x;
            u.y = y;
            if i < self.seats {
                u.free_walk = (u.free_walk - step).max(0.);
                u.stamina = (u.stamina - cost).max(0.)
            }
            left -= step;
            self.route("walk", i, old, step / self.r().walk);
            self.settle_one(i);
            if self.actor().status("rebirth") != held.1 {
                break;
            }
            if self.units[i].alive() {
                self.pass(i, self.units[i].feet())
            }
            self.motion.walk.push(self.units[i].feet());
            if !self.actor().alive()
                || (self.actor().stubborn_used, self.actor().status("rebirth")) != held
                || self.actor().status("trapped") > 0
                || self.reached_door()
            {
                break;
            }
            if i < self.seats {
                self.touch();
                if !self.actor().alive() || self.actor().status("rebirth") != held.1 {
                    break;
                }
            }
        }
        self.elapsed += (dx.abs() - left) / self.r().walk;
        Ok(())
    }
    // Volley collision tests and playback use the same intermediate heights.
    pub(crate) fn fall_step(&mut self, speeds: &mut Vec<f64>) -> bool {
        speeds.resize(self.units.len(), 0.);
        let mut moved = false;
        for (i, v) in speeds.iter_mut().enumerate() {
            let u = &self.units[i];
            if !u.alive() || u.hover > 0. {
                continue;
            }
            let old = u.feet();
            let floor = self.ground.surface(u.x, u.y, u.width);
            let y = floor.unwrap_or(0.);
            if old[1] <= y {
                *v = 0.;
                continue;
            }
            // Recover the full distance from the pre-step speed, before
            // the last step is clamped to the landing surface.
            let drop = old[1] - y + *v * *v / (2. * self.r().gravity);
            let dy = (*v + 0.5 * self.r().gravity * DT) * DT;
            *v += self.r().gravity * DT;
            self.units[i].y = (old[1] - dy).max(y);
            self.effect(
                "fall",
                i,
                json!({"from":old,"start":self.tick-1,"facing":self.units[i].facing}),
            );
            self.touch_mimic(i);
            if self.units[i].y <= y && self.units[i].alive() {
                *v = 0.;
                if floor.is_none() {
                    self.down(i);
                    if !self.units[i].alive() {
                        self.kill_bonus(self.current, i);
                    }
                } else if self.data.expedition.is_some() {
                    self.trench_landing(i, drop);
                }
            } else {
                moved = true;
            }
        }
        moved
    }
    pub(crate) fn settle_one(&mut self, i: usize) {
        let a = &self.units[i];
        if !a.alive() || a.hover > 0. {
            return;
        }
        let old = a.feet();
        let floor = self.ground.surface(a.x, a.y, a.width);
        let y = floor.unwrap_or(0.);
        self.units[i].y = y;
        if old[1] != y {
            self.route(
                "fall",
                i,
                old,
                (2. * (old[1] - y).abs() / self.r().gravity).sqrt(),
            );
        }
        if floor.is_none() {
            self.down(i)
        } else if self.data.expedition.is_some() {
            self.trench_landing(i, old[1] - y)
        }
    }
    pub(crate) fn settle(&mut self) {
        for i in 0..self.units.len() {
            self.settle_one(i)
        }
    }
    pub(crate) fn land(&mut self, p: Point) {
        let i = self.current;
        if self.ground.out(p) {
            self.down(i);
            return;
        }
        let a = self.actor();
        let c = self.r().cell;
        let n = (self.r().landing / c).ceil() as i32;
        // Hit a body: search at its sides, then apply the normal landing tolerance.
        let mut origins = vec![p[0]];
        for (j, u) in self.units.iter().enumerate() {
            if j != i && u.alive() && !u.scenery() && u.rect().gap(p) <= self.r().radius + 1e-6 {
                let d = (a.width + u.width) * 0.5 + 1e-6;
                origins = vec![u.x - d, u.x + d];
                break;
            }
        }
        let mut best = None;
        let mut gap = self.r().landing + 1e-7;
        for origin in origins {
            for dx in -n..=n {
                let x = origin + dx as f64 * c;
                for dy in -n..=n {
                    let y = (p[1] / c).round() * c + dy as f64 * c;
                    let d = distance([origin, p[1]], [x, y]) + 1e-9 * (x - p[0]).abs();
                    let floor = self.ground.surface(x, y, a.width).unwrap_or(0.);
                    if d < gap
                        && self.ground.free(a.at(x, y))
                        && !self.units.iter().enumerate().any(|(j, b)| {
                            j != i
                                && b.alive()
                                && !b.scenery()
                                && (a.at(x, y).overlaps(b.rect())
                                    || a.at(x, floor).overlaps(b.rect()))
                        })
                    {
                        gap = d;
                        best = Some([x, y]);
                    }
                }
            }
        }
        if let Some([x, y]) = best {
            self.units[i].x = x;
            self.units[i].y = y;
            self.effect("touchdown", i, json!({}));
            self.settle_one(i);
            if self.actor().alive() {
                self.touch();
                self.landing_burst(i);
                self.expedition_burst(
                    self.units[i].feet(),
                    self.expedition_effect("landing"),
                    "landing",
                );
            }
        }
    }
}
