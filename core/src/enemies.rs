use crate::*;
#[derive(Clone, Copy)]
pub enum Phase {
    Spawn,
    Before {
        source: usize,
        point: Point,
    },
    Fired {
        source: usize,
        angle: i32,
        power: i32,
    },
    Contact(usize),
    Spent(&'static str),
    HealShot(usize),
    Death,
    OtherDown(usize),
    OtherEnd(usize),
    Round,
    Pass {
        unit: usize,
        point: Point,
        above: bool,
    },
    Ice(usize),
    Act,
    Hit,
    Healed,
    Start,
}
include!(concat!(env!("OUT_DIR"), "/registry.rs"));
impl Game {
    pub(crate) fn trigger(&mut self, i: usize, phase: Phase) {
        if i < self.seats {
            return;
        }
        let previous = self.hook_owner.replace(i);
        for m in self.data.monsters[&self.units[i].kind].traits.clone() {
            run(self, i, &m, phase)
        }
        self.hook_owner = previous;
    }
    pub(crate) fn notify(&mut self, phase: Phase, except: Option<usize>) {
        for i in self.seats..self.units.len() {
            if self.units[i].alive() && Some(i) != except {
                self.trigger(i, phase)
            }
        }
    }
    pub(crate) fn pass(&mut self, unit: usize, point: Point) {
        for i in self.seats..self.units.len() {
            let u = &self.units[i];
            if u.role == "object"
                && u.kind != "thorn_wall"
                && let Some(&radius) = u.counters.get("trigger_radius")
                && (point[0] - u.x).abs() > radius as f64 / 1000. + 1e-7
            {
                continue;
            }
            if self.units[i].alive()
                && i != unit
                && !self.data.monsters[&self.units[i].kind].traits.is_empty()
            {
                self.trigger(
                    i,
                    Phase::Pass {
                        unit,
                        point,
                        above: point[1] >= self.units[i].y,
                    },
                )
            }
        }
    }
    pub(crate) fn spawn(&mut self, kind: &str, x: f64, id: String) {
        self.spawn_hp(kind, x, id, None)
    }
    pub(crate) fn spawn_hp(&mut self, kind: &str, x: f64, id: String, override_hp: Option<i32>) {
        if kind == "mimic" && self.initializing {
            self.hide_box(x);
            return;
        }
        let m = &self.data.monsters[kind];
        let hp = if let Some(value) = override_hp {
            value.max(1)
        } else if m.fixed_hp {
            m.hp
        } else {
            (m.hp as f64 * self.r().hp_scale[self.seats - 1])
                .round()
                .max(1.) as i32
        };
        let initial = m.initial_hp.map_or(hp, |n| {
            ((n as f64 * hp as f64 / m.hp as f64).round() as i32).clamp(1, hp)
        });
        let mut x = x.clamp(m.width / 2., self.ground.span() - m.width / 2.);
        if self.data.expedition.is_some()
            && !self.initializing
            && m.hover == 0.
            && self.ground.surface(x, self.ground.top(), m.width).is_none()
        {
            for n in 1..=self.ground.width {
                let dx = n as f64 * self.r().cell;
                if let Some(free) = [x - dx, x + dx].into_iter().find(|v| {
                    *v >= m.width * 0.5
                        && *v <= self.ground.span() - m.width * 0.5
                        && self
                            .ground
                            .surface(*v, self.ground.top(), m.width)
                            .is_some()
                }) {
                    x = free;
                    break;
                }
            }
        }
        let y = self
            .ground
            .surface(x, self.ground.top(), m.width)
            .unwrap_or(0.)
            + m.hover;
        let due = if !self.initializing {
            self.actor().due + self.r().delay / m.speed
        } else {
            0.
        };
        let id = if id.is_empty() {
            let mut n = self.units.len() - self.seats;
            while self.units.iter().any(|u| u.id == format!("m{n}")) {
                n += 1
            }
            format!("m{n}")
        } else {
            id
        };
        self.units.push(Unit {
            id,
            role: m.role.clone(),
            passive: m.passive,
            passable: m.passable,
            hover: m.hover,
            team: if m.role == "ally" { 0 } else { 1 },
            kind: kind.into(),
            x,
            y,
            width: m.width,
            height: m.height,
            hp: initial,
            hp_max: hp,
            speed: m.speed,
            state: "alive".into(),
            facing: Facing::toward(self.units[0].x - x),
            weak: m.weak,
            boss: m.boss,
            due,
            ..Default::default()
        });
        let j = self.units.len() - 1;
        self.expedition_spawn(j);
        if kind == "spike" {
            self.units[j].statuses.insert("hidden".into(), 1);
        }
        self.emit(
            "spawn",
            if !self.initializing {
                Some(self.current)
            } else {
                None
            },
            Some(j),
            [x, y],
            json!({"unit":kind,"hp":initial,"role":self.units[j].role,"hidden":!self.units[j].visible()}),
        );
        if self
            .data
            .expedition
            .as_ref()
            .is_some_and(|e| e.theme == "suits")
        {
            let spawn = self.events.len().checked_sub(1);
            self.assign_card(j);
            if self.record_events
                && let Some(index) = spawn
                && self.units[j].status("rank") > 0
            {
                self.events[index]["hp"] = json!(self.units[j].hp);
                self.events[index]["at"] = json!(self.units[j].feet());
            }
        }
        if !self.initializing {
            if self.data.expedition.is_some() && self.units[j].hover == 0. && self.units[j].y == 0.
            {
                self.down(j);
                return;
            }
            self.trigger(j, Phase::Spawn)
        }
    }
    fn living(&self) -> Vec<usize> {
        (0..self.seats).filter(|&i| self.units[i].alive()).collect()
    }
    fn nearest(&self, i: usize) -> usize {
        let d = |j: usize| distance(self.units[i].feet(), self.units[j].feet());
        self.living()
            .into_iter()
            .min_by(|&a, &b| d(a).total_cmp(&d(b)))
            .unwrap_or(0)
    }
    pub(crate) fn plan(&self, i: usize) -> (Move, bool) {
        if let Some(m) = self.court_plan(i) {
            return (m, false);
        }
        let u = &self.units[i];
        let moves = &self.data.monsters[&u.kind].moves;
        if u.kind == "eclipse" && self.data.expedition.is_some() {
            return (
                moves[(u.status("phase") - 1).clamp(0, 2) as usize].clone(),
                false,
            );
        }
        let turn = u.times.saturating_sub(u.value("ring_delays") as usize) + 1;
        let mut cycle = vec![];
        for m in moves {
            if !m.conditional() {
                cycle.push(m);
                continue;
            }
            if (m.every == 0 || turn.is_multiple_of(m.every))
                && (m.activation == 0 || m.activation == turn)
                && m.allies.is_none_or(|n| {
                    self.units
                        .iter()
                        .enumerate()
                        .filter(|(j, b)| {
                            *j != i && b.alive() && b.team == u.team && b.role == u.role
                        })
                        .count()
                        == n
                })
                && (m.previous.is_empty() || u.previous == m.previous)
                && (m.status.is_empty() || u.status(&m.status) > 0)
                && (m.near == 0.
                    || distance(u.feet(), self.units[self.nearest(i)].feet()) <= m.near)
                && (m.below == 0. || (u.hp as f64) < m.below * u.hp_max as f64)
            {
                return (
                    if m.min_players > self.living().len() {
                        moves.iter().find(|a| a.id == m.fallback).unwrap().clone()
                    } else {
                        m.clone()
                    },
                    false,
                );
            }
        }
        let mut m = cycle[u.cursor % cycle.len()].clone();
        if m.min_players > self.living().len() {
            m = moves.iter().find(|a| a.id == m.fallback).unwrap().clone()
        }
        if m.effect == "fatigue" && !u.interrupted {
            m.id = if u.charging { "release" } else { "rest" }.into();
            if u.charging
                && let Some(charge) = moves.iter().find(|m| m.effect == "charge")
            {
                // Start resolves the stored attack before this fatigue slot.
                m.damage = charge.damage;
            }
        }
        (m, true)
    }
    pub(crate) fn intents(&mut self) {
        harbor::sync(self);
        for i in self.seats..self.units.len() {
            if self.units[i].alive() && !self.units[i].passive {
                if self.joker_intent(i) {
                    continue;
                }
                if self.data.expedition.is_some()
                    && (self.ring_intent(i) || self.hoist_intent(i) || self.wisps_intent(i))
                {
                    continue;
                }
                let next = self.plan(i).0;
                // Show what will hit the objective if nobody intercepts.
                let objective = (self.units[i].role == "monster"
                    && (next.effect == "escort"
                        || (next.effect == "throw" && !next.kind.is_empty())))
                .then(|| {
                    self.units.iter().find(|u| {
                        u.alive()
                            && u.role == "ally"
                            && (next.kind.is_empty() || next.kind == u.kind)
                    })
                })
                .flatten();
                let damage = if objective.is_some() {
                    self.incoming_ally(next.damage)
                } else {
                    self.incoming(i, next.damage)
                };
                let shadows = match next.effect.as_str() {
                    "court" => self.court_shadows(i, &next),
                    _ if objective.is_some() && damage.round() > 400. => {
                        objective.map(Unit::feet).into_iter().collect()
                    }
                    "roller" => roller::preview(self, i, &next),
                    "split" => split::preview(self, i, &next),
                    "approach" | "throw"
                        if self.units[i].kind == "warden" || damage.round() > 400. =>
                    {
                        let target = if next.effect == "throw" && !next.kind.is_empty() {
                            self.units.iter().find(|u| u.alive() && u.kind == next.kind)
                        } else {
                            Some(&self.units[self.nearest(i)])
                        };
                        target.map(Unit::feet).into_iter().collect()
                    }
                    "gaze" => gaze::preview(self, i, &next),
                    "harbor" => harbor::targets(self, &next),
                    "kiln" if next.id == "kiln_draft" => kiln::draft_targets(self),
                    "drake" if next.id == "breathe" => drake::preview(self, i, &next),
                    "jump" => {
                        let x = self.ground.span() - self.units[i].x;
                        vec![[
                            x,
                            self.ground
                                .surface(x, self.ground.top(), self.units[i].width)
                                .unwrap_or(0.),
                        ]]
                    }
                    // A pulse follows the entire living party. Only the next
                    // barrage is tied to a single fixed lane.
                    "heart" if next.id == "heartbeat" => self
                        .living()
                        .iter()
                        .map(|&j| self.units[j].feet())
                        .collect(),
                    "charge" | "quake" => self
                        .living()
                        .iter()
                        .map(|&j| self.units[j].feet())
                        .collect(),
                    "fatigue" if self.units[i].charging => self
                        .living()
                        .iter()
                        .map(|&j| self.units[j].feet())
                        .collect(),
                    _ => self.units[i].warnings.clone(),
                };
                let value = match next.id.as_str() {
                    "split" => self.units[i].hp,
                    "chant" => (next.scale * 100.).round() as i32,
                    "harden" => self.units[i].value("harden_shield") as i32,
                    _ => damage.round() as i32,
                };
                let count = next.count.max(1);
                if self.units[i].next_move != next.id
                    || self.units[i].shadows != shadows
                    || self.units[i].next_value != value
                    || self.units[i].next_count != count
                {
                    self.units[i].next_value = value;
                    self.units[i].next_count = count;
                    self.units[i].next_move = next.id.clone();
                    self.units[i].shadows = shadows.clone();
                    self.emit(
                        "intent",
                        Some(i),
                        None,
                        self.units[i].feet(),
                        json!({"move":next.id,"shadows":shadows,"value":value,"count":count}),
                    );
                }
            }
        }
        if self.data.expedition.is_some() {
            self.expedition_intents();
            self.trench_intents();
        }
    }
    pub(crate) fn defense(&mut self, i: usize, point: Point) -> f64 {
        let u = &self.units[i];
        let side = if point[1] >= u.y + u.height {
            2
        } else if (point[0] - u.x) * u.facing.sign() >= 0. {
            0
        } else {
            1
        };
        let scale = u.weak[side] * u.tired.max(1.);
        if u.weak != [1.; 3] {
            self.mark(["front", "rear", "top"][side])
        }
        scale
    }
    pub(crate) fn monster_turn(&mut self) {
        let i = self.current;
        if self.joker_turn(i) {
            return;
        }
        if self.expedition_trench_turn(i) {
            return;
        }
        if self.data.expedition.is_some()
            && (self.ring_turn(i) || self.hoist_turn(i) || self.wisps_turn(i))
        {
            return;
        }
        let spec = self.data.monsters[&self.actor().kind].clone();
        let (action, cycle) = self.plan(i);
        self.emit(
            "move",
            Some(i),
            None,
            self.actor().feet(),
            json!({"move":action.id}),
        );
        let a = &mut self.units[i];
        a.warnings.clear();
        a.previous = action.id.clone();
        a.times += 1;
        if cycle {
            a.cursor += 1
        }
        if a.turns_left > 0 {
            a.turns_left -= 1;
            if a.turns_left == 0 {
                a.tired = 0.
            }
        }
        for m in spec.moves.iter().chain(&spec.traits) {
            run(self, i, m, Phase::Start)
        }
        if self.living().is_empty() || !self.actor().alive() {
            return;
        }
        self.mark(&action.id);
        run(self, i, &action, Phase::Act);
        for m in &spec.traits {
            run(self, i, m, Phase::Act)
        }
        self.settle();
    }
}
