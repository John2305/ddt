//! Each encounter owns its rule. Temporary state lives on the room's units
//! and goals so moving to another theme cannot carry a clock or a retry over.
use super::*;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Biomes {
    growth: Growth,
    gravity: Gravity,
    clock: Clock,
    rebirth: Rebirth,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Growth {
    bind_radius: f64,
    bind_delay: f64,
    bridge_every: usize,
    bridge_span: f64,
    bridge_depth: f64,
    heal_reach: f64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gravity {
    scale: [f64; 2],
    frost_radius: [f64; 2],
    shatter_damage: [i32; 2],
    frost_rounds: i64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Clock {
    period: i64,
    reserve: i64,
    per_charge: i64,
    empty_cost: i64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rebirth {
    seeds: i64,
    health: f64,
    stamina: i64,
    speed: i64,
}

impl Biomes {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("biomes.toml");
        let rules: Self = crate::config::read(&path)?;
        rules
            .validate()
            .map_err(|section| format!("{}: invalid {section} settings", path.display()))?;
        Ok(rules)
    }

    fn validate(&self) -> Result<(), &'static str> {
        let Self {
            growth: g,
            gravity: f,
            clock: c,
            rebirth: b,
        } = *self;
        if !(0.05..=10.).contains(&g.bind_radius)
            || !(0.01..=2.).contains(&g.bind_delay)
            || !(1..=30).contains(&g.bridge_every)
            || !(0.1..=12.).contains(&g.bridge_span)
            || !(0.01..=1.).contains(&g.bridge_depth)
            || !(0.1..=12.).contains(&g.heal_reach)
        {
            return Err("growth");
        }
        if !f.scale.iter().all(|n| (0.25..=3.).contains(n))
            || !f.frost_radius.iter().all(|n| (0.1..=12.).contains(n))
            || !f.shatter_damage.iter().all(|n| (1..=5000).contains(n))
            || !(1..=10).contains(&f.frost_rounds)
        {
            return Err("gravity");
        }
        if !(2..=12).contains(&c.period)
            || ![c.reserve, c.per_charge, c.empty_cost]
                .iter()
                .all(|n| (1..=100).contains(n))
        {
            return Err("clock");
        }
        if !(1..=10).contains(&b.seeds)
            || !(0.01..=1.).contains(&b.health)
            || ![b.stamina, b.speed].iter().all(|n| (1..=100).contains(n))
        {
            return Err("rebirth");
        }
        Ok(())
    }
}

enum Biome {
    Growth(Growth),
    Gravity(Gravity),
    Clock(Clock),
    Rebirth(Rebirth),
}

impl Game {
    fn active_biome(&self) -> Option<Biome> {
        let run = self.data.expedition.as_deref()?;
        if self.duel
            || self.result.is_some()
            || self.selecting()
            || !run.choice.is_empty()
            || !matches!(run.node().kind.as_str(), "battle" | "elite" | "boss")
        {
            return None;
        }
        let rules = &run.biomes;
        match run.node().rule.as_str() {
            "growth" => Some(Biome::Growth(rules.growth)),
            "gravity" => Some(Biome::Gravity(rules.gravity)),
            "clock" => Some(Biome::Clock(rules.clock)),
            "rebirth" => Some(Biome::Rebirth(rules.rebirth)),
            _ => None,
        }
    }

    pub(crate) fn biome_start(&mut self) {
        match self.active_biome() {
            Some(Biome::Gravity(f)) => self.data.r.gravity *= f.scale[self.stage % 2],
            Some(Biome::Clock(c)) => {
                for i in 0..self.seats {
                    self.status(i, "bell_in", c.period);
                }
            }
            None => return,
            _ => (),
        }
        self.emit("biome", None, None, [0., 0.], self.biome_view());
    }

    pub(crate) fn biome_view(&self) -> Value {
        match self.active_biome() {
            Some(Biome::Growth(g)) => json!({
                "rule":"growth","bind_radius":g.bind_radius,"bind_delay":g.bind_delay,
                "bridge_in":g.bridge_every-(self.round-1)%g.bridge_every,
                "bridge_span":g.bridge_span,"heal_reach":g.heal_reach
            }),
            Some(Biome::Gravity(f)) => json!({
                "rule":"gravity","scale":f.scale[self.stage%2],"gravity":self.r().gravity,
                "frost_radius":f.frost_radius[self.stage%2],"frost_rounds":f.frost_rounds,
                "shatter_damage":f.shatter_damage[self.stage%2]
            }),
            Some(Biome::Clock(c)) => json!({
                "rule":"clock","period":c.period,"reserve":c.reserve,"per_charge":c.per_charge,
                "empty_cost":c.empty_cost,
                "party":self.units[..self.seats].iter().map(|u|json!({
                    "id":u.id,"bell_in":u.status("bell_in"),"saved_beats":u.status("saved_beats"),
                    "bell_stamina":u.status("bell_stamina")
                })).collect::<Vec<_>>()
            }),
            Some(Biome::Rebirth(b)) => json!({
                "rule":"rebirth","seeds":b.seeds,"remaining":b.seeds-self.goal("rebirths"),
                "health":self.seed_fraction(b), "stamina":b.stamina,"speed":b.speed
            }),
            None => Value::Null,
        }
    }

    pub(crate) fn biome_round(&mut self) {
        match self.active_biome() {
            Some(Biome::Growth(g))
                if self.round > 1 && (self.round - 1).is_multiple_of(g.bridge_every) =>
            {
                self.vine_bridge(g, None);
            }
            Some(Biome::Gravity(_)) => {
                for i in self.seats..self.units.len() {
                    let left = self.units[i].status("frost_crack");
                    if left > 0 {
                        self.status(i, "frost_crack", left - 1);
                    }
                }
            }
            _ => (),
        }
    }

    pub(crate) fn biome_after_turn(&mut self, i: usize) {
        match self.active_biome() {
            Some(Biome::Growth(_)) if self.units[i].status("vine") > 0 => self.status(i, "vine", 0),
            Some(Biome::Clock(c)) if i < self.seats && self.units[i].alive() => {
                let left = self.units[i].status("bell_in");
                if left <= 1 {
                    self.status(i, "bell_in", c.period);
                    self.status(i, "saved_beats", 0);
                    self.status(i, "bell_stamina", 0);
                    return;
                }
                let mut saved = self.units[i].status("saved_beats");
                if self.units[i].stamina + 1e-7 >= c.reserve as f64 {
                    saved += 1;
                    self.status(i, "saved_beats", saved);
                    self.mark("clock_saved");
                }
                self.status(i, "bell_in", left - 1);
                if left == 2 {
                    let delta = if saved > 0 {
                        saved * c.per_charge
                    } else {
                        -c.empty_cost
                    };
                    self.units[i].extra += delta as f64;
                    self.status(i, "bell_stamina", delta);
                    self.effect("bell", i, json!({"saved":saved,"stamina":delta}));
                    self.mark(if saved > 0 { "bell_bonus" } else { "bell_tax" });
                }
            }
            _ => (),
        }
    }

    pub(crate) fn biome_impact(&mut self, p: Point, ammo: &str) {
        if self.current >= self.seats || self.hook_owner.is_some_and(|i| i >= self.seats) {
            return;
        }
        match self.active_biome() {
            Some(Biome::Growth(g)) if ammo == "heal" => self.vine_bridge(g, Some(p)),
            Some(Biome::Growth(g)) if ammo == "shell" => {
                for i in self.seats..self.units.len() {
                    let u = &self.units[i];
                    // A volley can bind several targets, but never postpone the
                    // same target again until its pending activation finishes.
                    if !u.alive()
                        || u.role != "monster"
                        || u.boss
                        || u.passive
                        || u.hover > 0.
                        || u.speed <= 0.
                        || u.status("vine") > 0
                        || u.rect().gap(p) > g.bind_radius
                    {
                        continue;
                    }
                    let delay = g.bind_delay * self.r().delay / u.speed;
                    self.units[i].due += delay;
                    self.status(i, "vine", 1);
                    self.effect("vine_bind", i, json!({"delay":delay}));
                    self.mark("vine_bind");
                }
            }
            Some(Biome::Gravity(f)) if matches!(ammo, "ice" | "shell") => {
                let radius = if ammo == "ice" {
                    f.frost_radius[self.stage % 2]
                } else {
                    self.r().blast
                };
                for i in self.seats..self.units.len() {
                    let u = &self.units[i];
                    if !u.alive() || u.role != "monster" || u.rect().gap(p) > radius {
                        continue;
                    }
                    let left = u.status("frost_crack");
                    if ammo == "ice" && left < f.frost_rounds {
                        self.status(i, "frost_crack", f.frost_rounds);
                        self.mark("frost_crack");
                    } else if ammo == "shell" && left > 0 {
                        // Remove first so split shells and chained hits cannot
                        // spend a single crack twice. Normal boss caps apply.
                        let amount = f.shatter_damage[self.stage % 2];
                        self.status(i, "frost_crack", 0);
                        self.effect("frost_shatter", i, json!({"power":amount}));
                        self.mark("frost_shatter");
                        self.hurt(i, amount as f64, p);
                    }
                }
            }
            _ => (),
        }
    }

    // Find a depression bounded on both banks. Restore just its top layer:
    // the cavity stays open below, and another shell can cut the bridge.
    fn vine_bridge(&mut self, rule: Growth, shot: Option<Point>) {
        let g = &self.ground;
        let top = ((self.map().ground / g.cell).round() as usize).min(g.height);
        if top == 0 {
            return;
        }
        let depth = ((rule.bridge_depth / g.cell).round() as usize).clamp(1, top);
        let row = &g.tiles[(top - 1) * g.width..top * g.width];
        let mut best = None;
        let mut score = f64::INFINITY;
        let mut x = 0;
        while x < row.len() {
            if row[x] != 0 {
                x += 1;
                continue;
            }
            let start = x;
            while x < row.len() && row[x] == 0 {
                x += 1;
            }
            let span = (x - start) as f64 * g.cell;
            if start == 0 || x == row.len() || span > rule.bridge_span + 1e-7 {
                continue;
            }
            let from = [start as f64 * g.cell, (top - depth) as f64 * g.cell];
            let to = [x as f64 * g.cell, top as f64 * g.cell];
            let gap = Rect(from, to);
            // Do not bury a pickup or close a roof over a combatant.
            let below = Rect([from[0], 0.], to);
            if self
                .units
                .iter()
                .any(|u| u.alive() && u.rect().overlaps(below))
                || self.boxes.iter().any(|b| b.rect(self.r()).overlaps(below))
            {
                continue;
            }
            // Natural growth favors the widest gap. A healing shot selects
            // the closest gap in reach instead.
            let priority = shot.map_or(-span, |p| gap.gap(p));
            if priority <= rule.heal_reach && priority < score {
                score = priority;
                best = Some((from, to));
            }
        }
        if let Some((from, to)) = best {
            self.wall(from, to[0] - from[0], to[1] - from[1]);
            self.emit(
                "vine_bridge",
                shot.map(|_| self.current),
                None,
                from,
                json!({"to":to,"heal":shot.is_some()}),
            );
            self.mark("vine_bridge");
        }
    }

    fn seed_fraction(&self, b: Rebirth) -> f64 {
        if self.cursed("scar") {
            b.health.min(self.r().revive)
        } else {
            b.health
        }
    }

    pub(crate) fn orchard_retry(&mut self, i: usize) -> bool {
        let Some(Biome::Rebirth(b)) = self.active_biome() else {
            return false;
        };
        if i >= self.seats || self.goal("rebirths") >= b.seeds || self.units[i].state != "alive" {
            return false;
        }
        let count = self.units[i].status("rebirth") + 1;
        let hp = ((self.units[i].hp_max as f64 * self.seed_fraction(b)).round() as i32).max(1);
        self.add_goal("rebirths", 1);
        self.stats[i].downs += 1;
        let cause = if self.cause.is_empty() {
            "fall".to_owned()
        } else {
            self.cause.clone()
        };
        self.mark(&format!("down_{cause}"));
        self.units[i].hp = 0;
        self.effect("down", i, json!({"hp":0,"cause":cause}));
        let mut point = self.checkpoint(i);
        if point[1] <= 0. {
            let width = self.units[i].width;
            let cell = self.ground.cell;
            self.wall([point[0] - width / 2., 0.], width, cell);
            point[1] = cell;
        }
        for enemy in &mut self.units[self.seats..] {
            if enemy.captured == Some(i) {
                enemy.captured = None;
            }
        }
        let u = &mut self.units[i];
        u.hp = hp;
        u.cage = 0;
        u.frozen = false;
        u.thaw_guard = false;
        u.shield = 0;
        u.plane_wait = 0;
        u.extra = 0.;
        u.bonus = 0.;
        u.stamina_max += b.stamina as f64;
        u.speed += b.speed as f64;
        u.statuses
            .retain(|id, _| matches!(id.as_str(), "lob" | "reverse"));
        self.teleport(i, point);
        self.status(i, "rebirth", count);
        self.effect(
            "revive",
            i,
            json!({"unit":"player","hp":hp,"rebirth":count}),
        );
        self.effect(
            "rebirth",
            i,
            json!({
                "count":count,"remaining":b.seeds-self.goal("rebirths"),
                "speed":self.units[i].speed,"stamina_max":self.units[i].stamina_max
            }),
        );
        self.mark("rebirth");
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fight(theme: &str) -> Game {
        draft::arena(Data::expedition(31, theme, &[]).unwrap(), false, 2, 31)
    }

    #[test]
    fn growth_binds_once_per_activation_and_spans_unoccupied_gaps() {
        let mut g = fight("jungle");
        let Some(Biome::Growth(rule)) = g.active_biome() else {
            panic!()
        };
        let enemy = g.seats;
        let p = g.units[enemy].feet();
        let before = g.units[enemy].due;
        g.biome_impact(p, "shell");
        let delayed = g.units[enemy].due;
        assert!(delayed > before);
        g.biome_impact(p, "shell");
        assert_eq!(g.units[enemy].due, delayed);
        g.biome_after_turn(enemy);
        assert_eq!(g.units[enemy].status("vine"), 0);
        g.biome_impact(p, "shell");
        assert!(g.units[enemy].due > delayed);

        let top = g.map().ground;
        g.ground = Ground::new(
            g.r(),
            &Stage {
                size: g.map().size,
                ground: top,
                ..Stage::default()
            },
        );
        let point = [8., top];
        g.ground.crater(point, 0.6);
        g.units[enemy].x = 8.;
        g.units[enemy].y = top - 0.5;
        g.biome_impact(point, "heal");
        assert!(!g.counts.contains_key("vine_bridge"));
        g.units[enemy].x = 5.;
        g.biome_impact(point, "heal");
        assert_eq!(g.counts["vine_bridge"], 1);
        assert!((g.ground.surface(8., top, g.ground.cell).unwrap() - top).abs() < 1e-6);
        g.ground.crater(point, 0.6);
        g.round = rule.bridge_every + 1;
        g.biome_round();
        assert_eq!(g.counts["vine_bridge"], 2);
    }

    #[test]
    fn gravity_alternates_and_a_crack_only_pays_out_once() {
        let mut g = fight("temple");
        let Some(Biome::Gravity(rule)) = g.active_biome() else {
            panic!()
        };
        let base = g.data.expedition.as_ref().unwrap().base.gravity;
        assert_eq!(g.r().gravity, base * rule.scale[0]);
        let enemy = g.seats;
        let p = g.units[enemy].feet();
        g.units[enemy].hp = 5000;
        g.units[enemy].hp_max = 5000;
        g.units[enemy].shield = 0;
        g.biome_impact(p, "ice");
        assert_eq!(g.units[enemy].status("frost_crack"), rule.frost_rounds);
        g.biome_impact(p, "shell");
        let hp = g.units[enemy].hp;
        assert!(hp < 5000);
        g.biome_impact(p, "shell");
        assert_eq!(g.units[enemy].hp, hp);
        g.biome_impact(p, "ice");
        for _ in 0..rule.frost_rounds {
            g.biome_round();
        }
        assert_eq!(g.units[enemy].status("frost_crack"), 0);
        g.stage = 1;
        g.prepare_expedition_room();
        g.biome_start();
        assert_eq!(g.r().gravity, base * rule.scale[1]);
    }

    #[test]
    fn clock_banks_spare_stamina_separately_for_each_player() {
        let mut g = fight("tower");
        let Some(Biome::Clock(rule)) = g.active_biome() else {
            panic!()
        };
        assert_eq!(g.units[0].status("bell_in"), rule.period);
        g.units[0].stamina = rule.reserve as f64;
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.units[0].status("bell_in"), rule.period - 1);
        for step in 1..rule.period {
            if step > 1 {
                g.units[0].stamina = rule.reserve as f64;
                g.biome_after_turn(0);
            }
            g.units[1].stamina = 0.;
            g.biome_after_turn(1);
        }
        assert_eq!(
            g.units[0].extra,
            ((rule.period - 1) * rule.per_charge) as f64
        );
        assert_eq!(g.units[1].extra, -(rule.empty_cost as f64));
        assert_eq!(g.biome_view()["party"][0]["bell_in"], 1);
        g.biome_after_turn(0);
        assert_eq!(g.units[0].status("saved_beats"), 0);
        assert_eq!(g.units[1].status("bell_in"), 1);
    }

    #[test]
    fn rebirth_is_shared_but_the_returning_player_gets_stronger() {
        let mut g = fight("orchard");
        let Some(Biome::Rebirth(rule)) = g.active_biome() else {
            panic!()
        };
        let initial = g.units[0].stamina_max;
        let speed = g.units[0].speed;
        for count in 1..=rule.seeds {
            g.units[0].cage = 1;
            g.units[0].frozen = true;
            g.down(0);
            let u = &g.units[0];
            assert!(u.alive() && !u.frozen && u.cage == 0);
            assert_eq!(u.stamina_max, initial + (count * rule.stamina) as f64);
            assert_eq!(u.speed, speed + (count * rule.speed) as f64);
            assert_eq!(g.biome_view()["remaining"], rule.seeds - count);
        }
        assert_eq!(g.units[1].stamina_max, initial);
        g.down(1);
        assert!(!g.units[1].alive());
        assert_eq!(g.stats[0].downs, rule.seeds as usize);
    }

    #[test]
    fn rules_are_inactive_during_offers_and_outside_themed_battles() {
        let mut g = fight("orchard");
        g.options.push("offer".into());
        assert!(!g.orchard_retry(0));
        assert!(g.biome_view().is_null());
        g.options.clear();
        let run = g.data.expedition.as_mut().unwrap();
        run.position = run
            .route
            .iter()
            .position(|row| row[0].map.is_none())
            .unwrap();
        run.lane = 0;
        assert!(g.biome_view().is_null());
        assert!(!g.orchard_retry(0));
        let ordinary = Game::new(Data::load("jungle").unwrap(), false, 2, 31);
        assert!(ordinary.biome_view().is_null());
    }

    #[test]
    fn invalid_timing_and_non_finite_physics_are_rejected() {
        let mut b = Biomes::load().unwrap();
        b.growth.bridge_every = 0;
        assert_eq!(b.validate(), Err("growth"));
        b.growth.bridge_every = 1;
        b.gravity.scale[0] = f64::NAN;
        assert_eq!(b.validate(), Err("gravity"));
    }
}
