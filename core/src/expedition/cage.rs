use super::*;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Prison {
    anchors: Vec<Point>,
    track: Vec<Point>,
    release: Vec<String>,
    monster: Monster,
    prison: Stage,
    escape: Stage,
    trap_hp: i64,
    pub(super) flare_life: usize,
    glyphs: Vec<Glyph>,
    pub(super) chase_limit: usize,
    pub(super) door_range: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Glyph {
    base: String,
    kind: String,
    model: String,
    title: String,
    attack: Option<[String; 2]>,
}

impl Prison {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("cage.toml");
        let c: Self = crate::config::read(&path)?;
        if c.anchors.len() < 2
            || c.track.len() < 2
            || c.release.is_empty()
            || c.monster.moves.len() != 3
            || !c.monster.boss
            || c.monster.hp < 3
            || c.monster.speed <= 0.
            || c.monster.moves.iter().any(|m| {
                m.effect != "eclipse"
                    || !m.damage.is_finite()
                    || !m.radius.is_finite()
                    || m.radius <= 0.
            })
            || !(1..=10).contains(&c.flare_life)
            || !(0.1..=3.).contains(&c.door_range)
            || c.trap_hp <= 0
            || c.chase_limit > 20
            || c.glyphs.is_empty()
            || c.anchors.iter().chain(&c.track).any(|[x, y]| {
                !(0.0..=c.prison.size[0]).contains(x) || !(0.0..=c.prison.size[1]).contains(y)
            })
        {
            return Err(format!("{}: bad encounter settings", path.display()));
        }
        Ok(c)
    }

    pub(super) fn install(
        &self,
        data: &mut Data,
        route: &mut Vec<Vec<Node>>,
        theme: &str,
    ) -> Result<(), String> {
        if !matches!(theme, "letters" | "mixed") {
            return Ok(());
        }
        for glyph in &self.glyphs {
            let mut monster = data
                .monsters
                .get(&glyph.base)
                .ok_or_else(|| format!("letters: missing {}", glyph.base))?
                .clone();
            if glyph.kind.is_empty()
                || glyph.model.is_empty()
                || glyph.title.is_empty()
                || (glyph.base != glyph.kind && data.monsters.contains_key(&glyph.kind))
            {
                return Err(format!("letters: invalid glyph {}", glyph.kind));
            }
            monster.title = glyph.title.clone();
            monster.model = glyph.model.clone();
            if let Some([name, hint]) = &glyph.attack {
                let m = monster
                    .moves
                    .first_mut()
                    .ok_or_else(|| format!("letters: {} has no move", glyph.kind))?;
                m.title = name.clone();
                m.description = hint.clone();
            }
            data.monsters.insert(glyph.kind.clone(), monster);
        }
        for room in route
            .iter_mut()
            .flatten()
            .filter(|r| r.rule == "darkness" && r.kind != "boss")
        {
            let Some(map) = room.map.as_mut() else {
                continue;
            };
            let replace = |key: &mut String| {
                if let Some(glyph) = self.glyphs.iter().find(|glyph| glyph.base == *key) {
                    key.clone_from(&glyph.kind);
                }
            };
            for s in map
                .spawns
                .iter_mut()
                .chain(&mut map.duo_spawns)
                .chain(&mut map.solo_spawns)
            {
                replace(&mut s.kind);
            }
            for w in &mut map.waves {
                replace(&mut w.kind);
            }
        }
        if theme != "letters" {
            return Ok(());
        }
        data.monsters.insert("eclipse".into(), self.monster.clone());
        if self.release.iter().any(|k| !data.monsters.contains_key(k)) {
            let path = crate::config::expedition_dir().join("cage.toml");
            return Err(format!("{}: unknown cage release", path.display()));
        }
        data.check_stage(&self.prison)?;
        data.check_stage(&self.escape)?;
        let finale = route
            .last_mut()
            .and_then(|v| v.first_mut())
            .ok_or("missing finale")?;
        finale.name = self.prison.name.clone();
        finale.map = Some(self.prison.clone());
        finale.modifier.clear();
        route.push(vec![Node {
            id: "13_1".into(),
            kind: "escape".into(),
            dungeon: "letters".into(),
            rule: "darkness".into(),
            modifier: String::new(),
            name: self.escape.name.clone(),
            map: Some(self.escape.clone()),
        }]);
        Ok(())
    }
}

impl Game {
    fn cage_index(&self) -> Option<usize> {
        if self.data.expedition.is_none() || self.map().name != "lockhouse" {
            return None;
        }
        self.units
            .iter()
            .position(|a| a.kind == "eclipse" && a.alive())
    }

    pub(super) fn cage_start(&mut self) {
        let Some(i) = self.cage_index() else {
            return;
        };
        let e = self.data.expedition.as_ref().unwrap();
        let n = e.cage.anchors.len();
        let pick = self.pick(n);
        let p = self.data.expedition.as_ref().unwrap().cage.anchors[pick];
        self.teleport(i, p);
        self.cage_intent();
    }

    pub(super) fn cage_view(&self) -> Value {
        let Some(i) = self.cage_index() else {
            return Value::Null;
        };
        let a = &self.units[i];
        let e = self.data.expedition.as_ref().unwrap();
        let anchors = if a.status("phase") == 2 {
            &e.cage.track
        } else {
            &e.cage.anchors
        };
        let bound = self.units[..self.seats]
            .iter()
            .find(|u| u.status("bound") > 0)
            .map_or("", |u| &u.id);
        json!({"phase":a.status("phase"),"anchors":anchors,"track":e.cage.track,"side":if a.x<self.ground.span()/2.{-1}else{1},
            "lit":a.status("lit")>0,"bound":bound})
    }

    pub(super) fn cage_light(&mut self) {
        if let Some(i) = self.cage_index() {
            let lit = self.lit_by_path(self.units[i].rect());
            if lit != (self.units[i].status("lit") > 0) {
                self.status(i, "lit", lit as i64);
                self.effect("cage_lock", i, json!({"lit":lit}));
            }
        }
    }

    pub(super) fn cage_intent(&mut self) {
        let Some(i) = self.cage_index() else {
            return;
        };
        let a = &self.units[i];
        if a.status("dazzle") > 0
            || a.status("hoist") > 0
            || self.challenge(i) == "wisps"
            || matches!(
                a.next_move.as_str(),
                "ring_guard" | "raid_upper" | "raid_lower"
            )
        {
            return;
        }
        // Lock the advertised circle until impact even when the cage moves.
        if !a.warnings.is_empty() {
            return;
        }
        let Some(target) = (0..self.seats)
            .filter(|&k| self.units[k].alive())
            .min_by_key(|&k| (k + self.seats - a.times % self.seats) % self.seats)
        else {
            return;
        };
        self.shadows(i, vec![self.units[target].feet()]);
    }

    pub(super) fn cage_shift(&mut self, player: usize) {
        let Some(i) = self.cage_index() else {
            return;
        };
        self.cage_light();
        let a = &self.units[i];
        let phase = a.status("phase");
        if a.status("dazzle") > 0
            || a.status("hoist") > 0
            || a.status("lit") > 0
            || phase >= 3
            || self.units[player].status("bound") > 0
        {
            return;
        }
        let from = a.feet();
        let cage = &self.data.expedition.as_ref().unwrap().cage;
        let candidates = if phase == 2 {
            &cage.track
        } else {
            &cage.anchors
        };
        let free: Vec<_> = candidates
            .iter()
            .copied()
            .filter(|p| *p != from && !self.lit_by_path(a.at(p[0], p[1])))
            .collect();
        if free.is_empty() {
            return;
        }
        let p = if phase == 2 {
            let dir = if a.value("swing_dir") < 0 { -1. } else { 1. };
            let dir = if free.iter().any(|p| (p[0] - a.x) * dir > 0.) {
                dir
            } else {
                -dir
            };
            let next = free
                .iter()
                .filter(|p| (p[0] - a.x) * dir > 0.)
                .min_by(|p, q| (p[0] - a.x).abs().total_cmp(&(q[0] - a.x).abs()))
                .copied()
                .unwrap_or(free[0]);
            self.units[i]
                .counters
                .insert("swing_dir".into(), dir as i64);
            next
        } else {
            free[self.pick(free.len())]
        };
        [self.units[i].x, self.units[i].y] = p;
        self.effect(
            "cage_shift",
            i,
            json!({"from":from,"phase":phase,"side":if p[0]<self.ground.span()/2.{-1}else{1}}),
        );
    }

    pub(crate) fn cage_attack(&mut self, i: usize, m: &Move) {
        if self.data.expedition.is_none() {
            return;
        }
        let point = self.units[i]
            .shadows
            .first()
            .copied()
            .unwrap_or(self.units[0].feet());
        let phase = self.units[i].status("phase");
        // Keep the ray and the trapped player's shared hitbox at ground level.
        self.emit(
            &m.id,
            Some(i),
            None,
            point,
            json!({"radius":m.radius,"phase":phase}),
        );
        let mut trapped = false;
        for j in 0..self.seats {
            if !self.units[j].alive() || self.units[j].rect().gap(point) > m.radius {
                continue;
            }
            self.hurt(j, m.damage, point);
            if phase == 1 && !trapped && self.units[j].alive() {
                let hp = self.data.expedition.as_ref().unwrap().cage.trap_hp;
                self.clear_binding();
                self.status(j, "bound", hp);
                self.status(j, "trapped", 1);
                self.emit("cage_bound", Some(i), Some(j), point, json!({"hp":hp}));
                trapped = true;
            }
        }
        if phase >= 3 {
            let c = &self.data.expedition.as_ref().unwrap().cage;
            let id = c.release[(self.units[i].times - 1) % c.release.len()].clone();
            self.spawn(&id, self.units[i].x, String::new());
        }
        self.units[i].shadows.clear();
        self.units[i].warnings.clear();
    }

    pub(super) fn clear_binding(&mut self) {
        for j in 0..self.seats {
            if self.units[j].status("bound") > 0 {
                self.status(j, "bound", 0);
                self.status(j, "trapped", 0);
                self.effect("cage_free", j, json!({}));
            }
        }
    }

    pub(crate) fn break_binding(&mut self, j: usize, amount: i64) {
        if self.units[j].status("bound") == 0 {
            return;
        }
        let hp = (self.units[j].status("bound") - amount).max(0);
        if hp == 0 {
            self.clear_binding();
        } else {
            self.status(j, "bound", hp);
        }
    }
}
