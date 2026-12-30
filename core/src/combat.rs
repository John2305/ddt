use crate::*;
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Tile,
    Body(usize),
    Box(usize),
    Out,
}
pub fn trace(
    ground: &Ground,
    units: &[Unit],
    boxes: &[Pickup],
    shooter: usize,
    p: Point,
    q: Point,
    r: &Rules,
) -> Option<(Point, Hit)> {
    let mut nearest = ground.hit(p, q, r.radius).map(|v| (v, Hit::Tile));
    let mut consider = |t: f64, what| {
        if nearest.is_none_or(|(old, _)| t < old) {
            nearest = Some((t, what))
        }
    };
    for (i, u) in units.iter().enumerate() {
        if i == shooter || !u.alive() || u.scenery() {
            continue;
        }
        if let Some(t) = u.rect().hit(p, q, r.radius) {
            consider(t, Hit::Body(i))
        }
    }
    for (i, b) in boxes.iter().enumerate() {
        if let Some(t) = b.rect(r).hit(p, q, r.radius) {
            consider(t, Hit::Box(i))
        }
    }
    if ground.out(q) {
        for (i, bound) in [(0, 0.), (0, ground.span()), (1, 0.)] {
            if (q[i] < bound && bound == 0.) || (q[i] > bound && bound > 0.) {
                let t = (bound - p[i]) / (q[i] - p[i]);
                consider(t, Hit::Out)
            }
        }
    }
    nearest.map(|(t, h)| {
        (
            if matches!(h, Hit::Out) {
                q
            } else {
                lerp(p, q, t)
            },
            h,
        )
    })
}
struct Shell {
    flight: Flight,
    delay: usize,
    done: bool,
    bounce: bool,
    glinted: bool,
    rebounds: i32,
}
impl Game {
    pub(crate) fn down(&mut self, i: usize) {
        if self.units[i].state != "alive" {
            return;
        }
        if self.save_boss_fall(i) || self.orchard_retry(i) {
            return;
        }
        if self.hold_on(i) {
            // A trap or a fall can bypass damage. Put the survivor on
            // solid ground instead of spending the save on the same hazard twice.
            if self.retries()
                || self
                    .ground
                    .surface(self.units[i].x, self.units[i].y, self.units[i].width)
                    .is_none()
            {
                self.teleport(i, self.checkpoint(i));
            }
            return;
        }
        if let Some(j) = self.units[i].captured.take()
            && self.units[j].cage > 0
        {
            self.units[j].cage = 0;
            self.emit("release", Some(i), Some(j), self.units[j].feet(), json!({}));
        }
        let retries = self.retries();
        let a = &mut self.units[i];
        a.hp = 0;
        a.cage = 0;
        a.frozen = false;
        if a.human() {
            a.statuses.remove("stone");
            a.state = if retries { "respawn" } else { "ghost" }.into();
            self.stats[i].downs += 1
        } else {
            a.state = "down".into()
        }
        let cause = if self.cause.is_empty() {
            "fall".to_string()
        } else {
            self.cause.clone()
        };
        if i < self.seats {
            self.mark(&format!("down_{cause}"))
        }
        self.effect("down", i, json!({"hp":0,"cause":cause}));
        if self.units[i].role == "ally" && self.units[i].status("rammed") == 0 {
            self.add_goal("broken", 1)
        }
        if self.units[i].human() {
            self.add_goal("lives", 1);
            if retries {
                self.effect(
                    "life",
                    i,
                    json!({"lost":self.goal("lives"),"limit":self.map().limit}),
                );
            }
        }
        self.trigger(i, Phase::Death);
        self.notify(Phase::OtherDown(i), Some(i));
        self.expedition_death(i);
    }
    pub(crate) fn heal(&mut self, i: usize, hp: i32) {
        if self.joker_reverse_heal(i, hp) {
            return;
        }
        if i < self.seats && self.cursed("wither") {
            return;
        }
        let a = &mut self.units[i];
        if !a.alive() {
            return;
        }
        let mut n = hp.min(a.hp_max - a.hp);
        if a.status("heal_limit") > 0 {
            n = n.min(a.status("heal_left") as i32);
            let remaining = a.status("heal_left") - n as i64;
            a.statuses.insert("heal_left".into(), remaining);
        }
        a.hp += n;
        if self.current < self.seats {
            self.stats[self.current].healing += n;
        }
        self.effect("heal", i, json!({"value":n,"hp":self.units[i].hp}));
        if self.current < self.seats {
            self.expedition_xp("heal", n);
        }
        self.trigger(i, Phase::Healed);
    }
    // Keep the threat printed on a monster and the actual hit in sync.
    pub(crate) fn incoming(&self, source: usize, amount: f64) -> f64 {
        amount
            * self
                .map()
                .params
                .get(["solo_damage", "duo_damage", "trio_damage"][self.seats - 1])
                .copied()
                .unwrap_or(1.)
            * self.expedition_pressure()
            * self.boss_rule_power(source)
            * (1. + self.units[source].status("attack_pct") as f64 / 100.)
    }
    pub(crate) fn incoming_ally(&self, amount: f64) -> f64 {
        amount
            * self
                .map()
                .params
                .get(["solo_ally", "duo_ally", "trio_ally"][self.seats - 1])
                .copied()
                .unwrap_or(1.)
    }
    pub(crate) fn hurt(&mut self, i: usize, amount: f64, impact: Point) {
        if !self.units[i].alive()
            || self.units[i].scenery()
            || (i < self.seats && self.retries() && self.failed())
        {
            return;
        }
        if self.burden_block(i, amount, impact) {
            return;
        }
        let open = self.units[i].status("dazzle") > 0;
        let scale = if open {
            1.
        } else if i >= self.seats {
            self.defense(i, impact)
        } else if self.units[i].status("stone") > 0 {
            2.
        } else {
            1.
        };
        let source = self.hook_owner.unwrap_or(self.current);
        if self.court_guard(i, source, amount, impact) {
            return;
        }
        // Volatile is a fixed environmental blast on both teams. Newly
        // spawned fragments can detonate before they have an attack preview.
        let amount = if self.cause == "volatile" {
            amount
        } else if source >= self.seats && i < self.seats {
            self.incoming(source, amount)
        } else if source >= self.seats && self.units[i].role == "ally" {
            self.incoming_ally(amount)
        } else {
            amount
        };
        let scaled = amount * scale * self.pit_scale(i);
        let scaled = self.boss_rule_hit(i, source, scaled);
        let scaled = self.wisps_hit(i, scaled);
        let prior = std::mem::replace(&mut self.pending_damage, scaled);
        if !open {
            self.trigger(
                i,
                Phase::Before {
                    source,
                    point: impact,
                },
            );
        }
        let mut n = std::mem::replace(&mut self.pending_damage, prior)
            .max(0.)
            .round() as i32;
        if self.units[source].kind == "mirror"
            && !matches!(
                self.units[source].previous.as_str(),
                "collapse" | "ring_guard" | "raid_upper" | "raid_lower"
            )
            && i < self.seats
        {
            let cap = self.map().params.get("copy_cap").copied().unwrap_or(400.);
            let scale = self.enemy_shot_scale();
            n = n.min((cap * scale).round() as i32);
        }
        n = self.joker_hit(i, n, impact);
        if n == 0 && self.units[i].status("joker_ghost") > 0 {
            return;
        }
        n = self.guard_damage(i, source, n, impact);
        n = self.cap_expedition_hit(i, n);
        n = self.court_damage(i, n);
        let a = &mut self.units[i];
        let absorb = n.min(a.shield);
        a.shield -= absorb;
        n = (n - absorb).min(a.hp);
        a.hp -= n;
        if a.hp == 0 && self.hold_on(i) {
            n -= self.units[i].hp;
        }
        if source < self.seats {
            self.stats[source].damage += n
        }
        let warned = self.warned.get(source) == Some(&true) || self.warned.get(i) == Some(&true);
        if i < self.seats && n > 400 && !warned {
            self.mark("unwarned")
        }
        self.effect(
            "damage",
            i,
            json!({"value":n,"hp":self.units[i].hp,"blocked":absorb,"impact":impact,"warned":warned}),
        );
        self.joker_sync(i, n);
        self.expedition_damage(i, source, n, absorb);
        self.court_hit(i);
        if !open {
            self.trigger(i, Phase::Hit);
        }
        if n + absorb > 0 {
            self.sticky_hit(source, i);
        }
        if !self.units[i].alive() && self.units[i].state == "alive" {
            let prev = std::mem::take(&mut self.cause);
            self.cause = if !prev.is_empty() {
                prev.clone()
            } else if self.units[source].human() {
                "shell".into()
            } else {
                format!(
                    "{}_{}",
                    self.units[source].kind, self.units[source].previous
                )
            };
            self.down(i);
            if !self.units[i].alive() {
                self.kill_bonus(source, i);
            }
            self.cause = prev;
        }
    }
    pub fn preview(&self, facing: Facing, angle: i32, power: i32) -> Vec<Point> {
        self.preview_path(facing, angle, power, false)
    }
    pub fn preview_path(&self, facing: Facing, angle: i32, power: i32, plane: bool) -> Vec<Point> {
        let a = self.actor();
        let r = self.r();
        let mut f = Flight::new(
            r,
            [a.x, a.y + r.origin],
            facing.sign(),
            angle as f64,
            power as f64,
            a.wind(r, self.wind),
        );
        let mut remaining = r.preview * (1. + a.bonus(r, "preview"));
        let mut line = vec![f.p];
        let (mut bounce, drill) = if plane {
            (false, 0.)
        } else {
            a.shell_effects(r)
        };
        let mut glinted = false;
        while remaining > 0. {
            let p = f.p;
            let q = f.advance();
            let d = distance(p, q);
            if let Some((mut end, hit)) = trace(
                &self.ground,
                &self.units,
                if plane { &[] } else { &self.boxes },
                self.current,
                p,
                q,
                r,
            ) {
                if !plane
                    && !glinted
                    && let Hit::Body(j) = hit
                    && self.court_reflect(j, &mut f, p)
                {
                    glinted = true;
                    line.push(f.p);
                    remaining -= distance(p, f.p);
                    continue;
                }
                if matches!(hit, Hit::Tile) {
                    match shell_tile(&mut f, &self.ground, p, end, r, &mut bounce, drill) {
                        TileImpact::Bounce(at) => {
                            let dist = distance(p, at);
                            line.push(lerp(p, at, (remaining / dist).min(1.)));
                            remaining -= dist;
                            continue;
                        }
                        TileImpact::Explode(at) => end = at,
                    }
                }
                line.push(lerp(p, end, (remaining / distance(p, end)).min(1.)));
                break;
            }
            line.push(lerp(p, q, (remaining / d).min(1.)));
            remaining -= d;
        }
        line
    }
    pub(crate) fn fire(&mut self, angle: i32, power: i32, plane: bool) {
        let mods = self.artillery(angle, plane);
        let angle = mods.angle;
        let i = self.current;
        let r = self.r();
        let a = self.actor();
        let volleys = mods.volley;
        let forks = mods.pair;
        let (bounce, drill) = if plane {
            (false, 0.)
        } else {
            a.shell_effects(r)
        };
        let drill = drill + mods.drill;
        let mut shells = vec![];
        for k in 0..=volleys {
            for offset in -(forks as i32)..=forks as i32 {
                shells.push(Shell {
                    flight: Flight::new(
                        r,
                        [a.x, a.y + r.origin],
                        a.facing.sign(),
                        angle as f64 + offset as f64 * r.fork_angle,
                        power as f64,
                        a.wind(r, self.wind),
                    ),
                    delay: (r.double_delay * k as f64 / DT).round() as usize,
                    done: false,
                    bounce,
                    glinted: false,
                    rebounds: mods.ricochets,
                });
            }
        }
        let scale = if mods.active {
            mods.power
        } else {
            (if volleys > 0 { r.double_scale } else { 1. })
                * if forks > 0 { r.fork_scale } else { 1. }
        };
        let opener = !plane && a.count("heal") + a.count("ice") == 0 && a.value("fired") == 0;
        let damage = mods.extra_damage
            + r.damage
                * if a.role == "monster" {
                    self.enemy_shot_scale()
                } else {
                    1.
                }
                * if opener {
                    1. + a.bonus(r, "first_damage")
                } else {
                    1.
                }
                * scale
                * (1. + a.count("damage") as f64 * r.power_bonus)
                * (1. + a.bonus(r, "damage"))
                * (1. + a.bonus)
                * (1. - a.status("slime") as f64 / 100.);
        let size = r.crater * (1. + a.bonus(r, "crater"));
        let ice = a.count("ice") > 0;
        let heal = a.count("heal") > 0;
        let guardian = a.bonus(r, "heal_shield") as i32 + mods.ward;
        let amount = (r.heal * (1. + a.bonus(r, "healing"))).round() as i32;
        let ammo = if plane {
            "plane"
        } else if ice {
            "ice"
        } else if heal {
            "heal"
        } else {
            "shell"
        };
        let facing = a.facing;
        let held = (a.stubborn_used, a.status("rebirth"));
        let spread = r.fork_angle;
        if opener {
            self.units[i].counters.insert("fired".into(), 1);
        }
        self.motion.plane = plane;
        self.motion.paths = shells
            .iter()
            .map(|s| Path {
                delay: s.delay,
                points: vec![s.flight.p],
                impact: false,
            })
            .collect();
        if !plane {
            self.units[i].bonus = 0.;
            if self.units[i].status("slime") > 0 {
                self.status(i, "slime", 0);
                self.mark("slimed_shot")
            }
        }
        let start = self.tick;
        let mut tick = 0;
        let mut end = start;
        let mut falling = false;
        let mut speeds = vec![0.; self.units.len()];
        while falling || shells.iter().any(|s| !s.done) {
            if falling {
                self.tick = start + tick + 1;
                falling = self.fall_step(&mut speeds);
            }
            let mut impacts = vec![];
            let mut picked = vec![];
            for (k, s) in shells.iter_mut().enumerate() {
                if s.done || tick < s.delay {
                    continue;
                }
                self.tick = start + tick;
                let p = s.flight.p;
                if tick == s.delay {
                    let offset = (k % (2 * forks + 1)) as f64 - forks as f64;
                    self.emit(if plane{"takeoff"}else{"fire"},Some(i),None,p,json!({"angle":angle as f64+offset*spread,"power":power,"ammo":ammo,"shot":k,"facing":facing}));
                }
                self.tick += 1;
                let q = s.flight.advance();
                let mut dest = q;
                while let Some((mut point, hit)) =
                    trace(&self.ground, &self.units, &self.boxes, i, p, q, self.r())
                {
                    if !plane
                        && !s.glinted
                        && let Hit::Body(j) = hit
                        && self.court_reflect(j, &mut s.flight, p)
                    {
                        s.glinted = true;
                        dest = s.flight.p;
                        self.emit("diamond_glint", Some(j), Some(i), point, json!({"shot":k}));
                        break;
                    }
                    if matches!(hit, Hit::Tile) && !plane {
                        if s.rebounds > 0 {
                            s.rebounds -= 1;
                            s.flight.p = p;
                            if self
                                .ground
                                .hit(p, [dest[0], p[1]], self.r().radius)
                                .is_some()
                            {
                                s.flight.v[0] *= -0.82;
                            } else {
                                s.flight.v[1] *= -0.82;
                            }
                            dest = p;
                            self.emit("ricochet", Some(i), None, point, json!({"shot":k}));
                            break;
                        }
                        match shell_tile(
                            &mut s.flight,
                            &self.ground,
                            p,
                            point,
                            self.r(),
                            &mut s.bounce,
                            drill,
                        ) {
                            TileImpact::Bounce(at) => {
                                dest = at;
                                self.emit("ricochet", Some(i), None, point, json!({"shot":k}));
                                break;
                            }
                            TileImpact::Explode(at) => {
                                if at != point {
                                    self.emit(
                                        "drill",
                                        Some(i),
                                        None,
                                        at,
                                        json!({"shot":k,"from":point}),
                                    );
                                }
                                point = at;
                            }
                        }
                    }
                    if let Hit::Box(b) = hit {
                        if plane {
                            self.impact(k, point, hit);
                            self.take_box(b, Some(i));
                            if !self.actor().alive() {
                                dest = point;
                                break;
                            }
                            continue;
                        }
                        picked.push(b);
                    }
                    dest = point;
                    s.done = true;
                    self.emit("flight", Some(i), None, point, json!({"shot":k}));
                    self.impact(k, point, hit);
                    if plane {
                        self.land(point);
                        if self.actor().alive() && self.retries() {
                            self.pass(i, self.actor().feet());
                        }
                        self.effect("land", i, json!({"out":self.ground.out(point)}))
                    } else if !matches!(hit, Hit::Out) {
                        self.motion.paths[k].impact = true;
                        impacts.push((point, hit, k));
                    }
                    break;
                }
                if !s.done {
                    self.emit("flight", Some(i), None, dest, json!({"shot":k}));
                }
                self.motion.paths[k].points.push(dest);
                if plane {
                    if !s.done {
                        self.pass_mimic(i, p, dest);
                    }
                    if self.actor().alive() && (!s.done || !self.retries()) {
                        self.pass(i, dest)
                    }
                    if (!self.actor().alive()
                        || (self.actor().stubborn_used, self.actor().status("rebirth")) != held)
                        && !s.done
                    {
                        s.done = true;
                        self.effect("land", i, json!({"out":false,"aborted":true}))
                    }
                }
            }
            picked.sort_unstable();
            picked.dedup();
            for b in picked.into_iter().rev() {
                self.take_box(b, None)
            }
            for &(point, hit, k) in &impacts {
                let damage = damage * (1. + mods.rising * (k / (2 * forks + 1)).min(4) as f64);
                self.emit(
                    "explosion",
                    Some(i),
                    None,
                    point,
                    json!({"shot":k,"ammo":ammo,"radius":self.r().blast}),
                );
                self.expedition_flash(point);
                self.biome_impact(point, ammo);
                if ice {
                    for j in 0..self.units.len() {
                        if !self.units[j].alive()
                            || !(matches!(hit,Hit::Body(target) if target==j)
                                || (mods.ice > 0. && self.units[j].rect().gap(point) <= mods.ice))
                        {
                            continue;
                        }
                        if !self.r().friendly_ice && self.units[j].team == self.units[i].team {
                            continue;
                        }
                        self.burden_contact(j);
                        self.sticky_hit(i, j);
                        self.trigger(j, Phase::Ice(i));
                        if self.units[j].charging {
                            self.units[j].charging = false;
                            self.units[j].interrupted = true;
                            self.mark("interrupt");
                            self.effect("interrupt", j, json!({}))
                        } else if !self.units[j].boss
                            && !self.units[j].passive
                            && !self.units[j].thaw_guard
                        {
                            self.units[j].frozen = true;
                            self.effect("freeze", j, json!({}))
                        }
                    }
                    continue;
                }
                if heal
                    && let Hit::Body(j) = hit
                    && self.units[j].alive()
                {
                    self.trigger(j, Phase::HealShot(i));
                }
                if mods.active && !heal {
                    self.expedition_pull(point);
                    if matches!(hit, Hit::Tile) {
                        self.expedition_split(point);
                    }
                }
                for j in 0..self.units.len() {
                    let u = &self.units[j];
                    let d = u.rect().gap(point);
                    let r = self.r();
                    if !u.alive() || d > r.blast {
                        continue;
                    }
                    let friend = u.team == self.units[i].team;
                    let strength = 1.
                        - (1. - r.edge) * ((d - r.full_range) / (r.blast - r.full_range)).max(0.);
                    if heal {
                        // An exchanged heal can reveal the final nose and stop
                        // exchange during this hit. It must not also grant a ward.
                        let exchanged = self.joker_exchange();
                        if (self.units[i].kind == "mirror" && j < self.seats)
                            || ((friend || exchanged) && self.units[i].kind != "mirror")
                        {
                            self.heal(j, amount);
                            if !exchanged {
                                self.shield(j, guardian);
                            }
                        }
                    } else if u.status("bound") > 0 && friend {
                        self.break_binding(j, (damage * strength).round() as i64);
                    } else if u.cage > 0 && friend {
                        self.units[j].cage =
                            (self.units[j].cage - (damage * strength).round() as i32).max(0);
                        self.effect("cage_hit", j, json!({"hp":self.units[j].cage}));
                        if self.units[j].cage == 0 {
                            self.mark("cage_broken");
                            self.effect("release", j, json!({}))
                        }
                    } else if !friend
                        || self.joker_exchange()
                        || (r.friendly_fire && i < self.seats)
                    {
                        if mods.active {
                            self.pellet(j, damage * strength, point);
                        } else {
                            self.hurt(j, damage * strength, point)
                        }
                    }
                }
            }
            if !ice && !heal && !impacts.is_empty() {
                for (point, _, _) in impacts {
                    self.dig(point, size);
                    if mods.active {
                        self.plant_mine(point);
                    }
                }
                falling = true;
            }
            end = end.max(self.tick);
            tick += 1;
        }
        self.tick = end;
        self.burden_shot(i, ammo);
        // Keep simultaneous launches before their first integration step.
        self.events.sort_by_key(|v| v["tick"].as_u64());
        for j in self.seats..self.units.len() {
            if let Some(face) = self.units[j].turn_pending.take()
                && self.units[j].alive()
            {
                self.units[j].facing = face;
                self.mark("turn_back");
                self.effect("face", j, json!({"facing":face}));
            }
        }
        if !plane {
            self.units[i].last = self.motion.paths.iter().map(|p| p.points.clone()).collect()
        }
    }
}
