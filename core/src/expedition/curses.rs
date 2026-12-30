//! Optional battle rules. Forecasts use the map seed, never the draw or combat RNG.
use super::*;

#[derive(Serialize)]
struct Calamity {
    hazard: &'static str,
    round: usize,
    radius: f64,
    targets: Vec<Point>,
    party_damage: i32,
    monster_damage: i32,
}

impl Expedition {
    /// The first tick is due at the end of the last free round if the room
    /// is still occupied. The HUD and resolution pass the same round number.
    fn closing_loss(&self, round: usize) -> i32 {
        if !self.cursed("closing") {
            return 0;
        }
        let ticks = round
            .saturating_add(1)
            .saturating_sub(self.settings.curse_limit);
        self.settings
            .overtime_step
            .saturating_mul(i32::try_from(ticks).unwrap_or(i32::MAX))
    }
}

impl Game {
    /// Called before defense and the boss phase cap. A blocked hit neither
    /// spends a real shield nor pushes a boss through a phase boundary.
    pub(crate) fn burden_block(&mut self, i: usize, amount: f64, impact: Point) -> bool {
        if amount <= 0.
            || self.units[i].status("plated") == 0
            || !self.cursed("plated")
            || self.units[i].role != "monster"
        {
            return false;
        }
        self.status(i, "plated", 0);
        self.effect(
            "damage",
            i,
            json!({"value":0,"hp":self.units[i].hp,"blocked":amount.round() as i32,
                   "impact":impact,"warned":true,"cause":"plated"}),
        );
        self.mark("plate_break");
        true
    }

    /// Ice, fragments and impacts stopped by an armor plate all count.
    /// No dependency on events, which can be disabled in batch play.
    pub(crate) fn burden_contact(&mut self, target: usize) {
        if self.current < self.seats
            && self.units[target].role == "monster"
            && self.units[target].alive()
            && self.cursed("misfire")
        {
            self.units[self.current]
                .counters
                .insert("burden_contact".into(), self.action_id as i64);
        }
    }

    pub(crate) fn burden_shot(&mut self, i: usize, ammo: &str) {
        if i >= self.seats || !self.cursed("misfire") {
            return;
        }
        let hit = self.units[i].counters.remove("burden_contact") == Some(self.action_id as i64);
        if !hit && matches!(ammo, "shell" | "ice") {
            self.burden_loss(
                i,
                self.data.expedition.as_ref().unwrap().settings.misfire_cost,
                "misfire",
            );
        }
    }

    pub(crate) fn burden_turn(&mut self, i: usize) {
        if i < self.seats && self.cursed("bleed") {
            self.burden_loss(
                i,
                self.data.expedition.as_ref().unwrap().settings.bleed_cost,
                "bleed",
            );
        }
    }

    /// Fixed HP costs bypass shields, party damage scaling and guard. Only
    /// environmental strikes are shieldable. Never credit a player for
    /// damage to their own party or turn it into experience.
    fn burden_loss(&mut self, i: usize, amount: i32, cause: &str) {
        let u = &mut self.units[i];
        if !u.alive() || amount <= 0 {
            return;
        }
        let shield = if cause == "calamity" {
            u.shield.clamp(0, amount)
        } else {
            0
        };
        let floor = i32::from(cause == "bleed");
        let loss = (amount - shield).min(u.hp - floor);
        if loss + shield == 0 {
            return;
        }
        u.shield -= shield;
        u.hp -= loss;
        let at = u.feet();
        let hp = u.hp;
        self.emit(
            "damage",
            None,
            Some(i),
            at,
            json!({"id":self.units[i].id,"value":loss,"hp":hp,"blocked":shield,
                   "impact":at,"warned":true,"cause":cause}),
        );
        if hp == 0 {
            let previous = std::mem::replace(&mut self.cause, cause.into());
            self.down(i);
            self.cause = previous;
        }
    }

    /// Resolve a chain iteratively. A second down during the blast joins
    /// the queue. Its own explosion starts after all targets of this one.
    pub(crate) fn burden_death(&mut self, i: usize) {
        if self.units[i].role != "monster" || !self.cursed("volatile") {
            return;
        }
        let s = &self.data.expedition.as_ref().unwrap().settings;
        let (radius, damage) = (s.volatile_radius, s.volatile_damage);
        const PENDING: &str = "volatile_pending";
        let draining = self.units.iter().any(|u| u.value(PENDING) > 0);
        self.units[i].counters.insert(PENDING.into(), 1);
        if draining {
            return;
        }
        let owner = self.hook_owner;
        let previous = std::mem::replace(&mut self.cause, "volatile".into());
        while let Some(source) = self.units.iter().position(|u| u.value(PENDING) > 0) {
            self.hook_owner = Some(source);
            let at = self.units[source].feet();
            self.emit(
                "explosion",
                Some(source),
                None,
                at,
                json!({"ammo":"volatile","radius":radius,"damage":damage}),
            );
            for j in 0..self.units.len() {
                let u = &self.units[j];
                if u.alive()
                    && matches!(u.role.as_str(), "player" | "ally" | "monster")
                    && u.rect().gap(at) <= radius
                {
                    self.hurt(j, damage as f64, at);
                }
            }
            self.units[source].counters.remove(PENDING);
        }
        self.cause = previous;
        self.hook_owner = owner;
    }

    /// Keep the forecast on a fixed world-space plane for the whole round.
    /// Digging a trench, walking away or pushing a foe under a marker works.
    fn calamity(&self, round: usize) -> Option<Calamity> {
        let e = self.data.expedition.as_deref()?;
        if !e.cursed("calamity") {
            return None;
        }
        let seed = crate::mix(self.map_seed.wrapping_add(self.stage as u64));
        let step = seed.wrapping_add(round as u64);
        let roll = crate::mix(step);
        let offset = (roll % 21) as f64 / 100.;
        let (hazard, radius, marks) = match e.node().rule.as_str() {
            // Two lines of roots close in, then start again at the edges.
            "growth" => {
                let x = 0.39 + 0.025 * (step % 5) as f64;
                ("brambles", 1.85, vec![x, 1. - x])
            }
            // Hail falls between the previous impacts on alternate rounds.
            "gravity" => {
                let x = if step.is_multiple_of(2) { 0.33 } else { 0.40 };
                ("hail", 1.45, vec![x, x + 0.14, x + 0.28])
            }
            // A single broad strike sweeps the face of the clock.
            "clock" => ("thunder", 2.7, vec![(3. + (step % 5) as f64) / 10.]),
            // The two sides of the orchard shed fruit in turn.
            "rebirth" => {
                let x = if step.is_multiple_of(2) { 0.36 } else { 0.52 };
                ("windfall", 1.9, vec![x, x + 0.12])
            }
            "darkness" => (
                "rockfall",
                2.,
                vec![0.33 + offset, 0.47 + (roll / 21 % 21) as f64 / 100.],
            ),
            _ => ("squall", 2.5, vec![0.38 + 1.2 * offset]),
        };
        let targets = marks
            .into_iter()
            .map(|x| [x * self.ground.span(), self.map().ground + 0.5])
            .collect();
        Some(Calamity {
            hazard,
            round,
            radius,
            targets,
            party_damage: e.settings.calamity_damage,
            monster_damage: e.settings.monster_damage(),
        })
    }

    pub(crate) fn burden_warning(&mut self) {
        if let Some(e) = self.data.expedition.as_deref()
            && e.closing_loss(self.round) > 0
        {
            self.emit(
                "closing_warning",
                None,
                None,
                [0., 0.],
                json!({"round":self.round,"damage":e.closing_loss(self.round)}),
            );
        }
        if let Some(c) = self.calamity(self.round) {
            self.emit("calamity_warning", None, None, c.targets[0], json!(c));
        }
    }

    pub(crate) fn burden_view(&self, view: &mut Value) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        let mut info = json!({});
        if e.cursed("misfire") {
            info["misfire"] = json!(e.settings.misfire_cost);
        }
        if e.cursed("bleed") {
            info["bleed"] = json!(e.settings.bleed_cost);
        }
        if e.cursed("volatile") {
            info["volatile"] =
                json!({"radius":e.settings.volatile_radius,"damage":e.settings.volatile_damage});
        }
        if e.cursed("closing") {
            info["closing"] = json!({"limit":e.settings.curse_limit,"round":self.round,
                                    "damage":e.closing_loss(self.round),"step":e.settings.overtime_step});
        }
        if let Some(c) = self.calamity(self.round) {
            if let Some(threats) = view["threats"].as_array_mut() {
                threats.extend(c.targets.iter().map(|p| json!(p)));
            }
            info["calamity"] = json!(c);
        }
        view["burdens"] = info;
    }

    fn strike_calamity(&mut self, c: &Calamity) {
        for &at in &c.targets {
            self.emit(
                "explosion",
                None,
                None,
                at,
                json!({"ammo":c.hazard,"cause":"calamity","radius":c.radius,"round":c.round}),
            );
        }
        // Even a large boss spanning two markers only takes one hit.
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if !u.alive() || !matches!(u.role.as_str(), "player" | "monster" | "ally") {
                continue;
            }
            let Some(&at) = c.targets.iter().find(|&&p| u.rect().gap(p) <= c.radius) else {
                continue;
            };
            if i < self.seats {
                self.burden_loss(i, c.party_damage, "calamity");
            } else {
                // Neutral damage passes through normal enemy defenses and
                // phase caps without crediting the last player to act.
                let owner = self.hook_owner.replace(i);
                let previous = std::mem::replace(&mut self.cause, "calamity".into());
                let damage = if u.role == "monster" {
                    c.monster_damage
                } else {
                    c.party_damage
                };
                self.hurt(i, damage as f64, at);
                self.cause = previous;
                self.hook_owner = owner;
            }
        }
    }

    /// end_activation has already advanced the round counter.
    pub(crate) fn burden_round(&mut self) {
        if self.round < 2 || !(self.cursed("closing") || self.cursed("calamity")) {
            return;
        }
        if self.cleared() || self.failed() {
            return;
        }
        let ended = self.round - 1;
        if let Some(c) = self.calamity(ended) {
            self.strike_calamity(&c);
            if self.cleared() || self.failed() {
                return;
            }
        }
        let damage = self.data.expedition.as_ref().unwrap().closing_loss(ended);
        if damage > 0 {
            for i in 0..self.seats {
                self.burden_loss(i, damage, "closing");
            }
        }
        if !self.failed() {
            self.burden_warning();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battle(curses: &[&str]) -> Game {
        let ids = curses.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let data = Data::expedition(19, "letters", &ids).unwrap();
        let mut g = Game::new(data, false, 3, 19);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        g.data.expedition.as_mut().unwrap().effects.clear();
        g.reset_stage();
        g.current = 0;
        g.start_action();
        g
    }

    #[test]
    fn costs_and_catalog_cover_all_optional_rules() {
        let rules = Data::curses().unwrap();
        assert_eq!(rules.len(), 24);
        assert!(rules.values().all(|c| (1..=3).contains(&c.points)));
        assert!(!rules.contains_key("scarce"));
        for id in [
            "misfire", "narrow", "toll", "volatile", "nameless", "shadow", "bleed", "calamity",
        ] {
            assert!(rules.contains_key(id));
        }
    }

    #[test]
    fn first_hit_breaks_only_the_plate_and_counts_even_without_recording() {
        let mut g = battle(&["plated", "misfire"]);
        g.record_events = false;
        let i = g.seats;
        let p = g.units[i].feet();
        let hp = g.units[i].hp;
        let shooter = g.units[0].hp;
        g.units[i].shield = 13;
        g.hurt(i, 0., p);
        assert_eq!(g.units[i].status("plated"), 1);
        g.pellet(i, 1_000_000., p);
        assert_eq!(g.units[i].status("plated"), 0);
        assert_eq!((g.units[i].hp, g.units[i].shield), (hp, 13));
        g.burden_shot(0, "shell");
        assert_eq!(g.units[0].hp, shooter);
        g.hurt(i, 100., p);
        assert!(g.units[i].hp < hp);
        assert_eq!(g.units[g.seats + 1].status("plated"), 1);
    }

    #[test]
    fn an_empty_salvo_charges_once_and_never_spends_a_shield() {
        let mut g = battle(&["misfire"]);
        let hp = g.units[0].hp;
        g.units[0].shield = 500;
        g.units[0].x = 0.5;
        g.units[0].y = g.ground.top() + 1.;
        g.units[0].facing = Facing::Left;
        g.units[0].items = vec!["double".into(), "fork".into()];
        g.fire(40, 70, false);
        assert!(g.motion.paths.len() > 1);
        assert_eq!(g.units[0].hp, hp - 80);
        assert_eq!(g.units[0].shield, 500);
        assert_eq!(g.stats[0].damage, 0);
        g.burden_shot(0, "plane");
        g.burden_shot(0, "heal");
        g.burden_contact(g.seats);
        g.burden_shot(0, "ice");
        assert_eq!(g.units[0].hp, hp - 80);
        g.start_action();
        g.burden_shot(0, "ice");
        assert_eq!(g.units[0].hp, hp - 160);
    }

    #[test]
    fn personal_bleeding_stops_at_one_but_overtime_can_finish_a_player() {
        let mut g = battle(&["bleed", "closing"]);
        let bleed = g.data.expedition.as_ref().unwrap().settings.bleed_cost;
        g.units[0].hp = bleed + 3;
        g.units[0].shield = 700;
        let hp = g.units[1].hp;
        g.burden_turn(0);
        assert_eq!(g.units[0].hp, 3);
        g.burden_turn(0);
        g.burden_turn(0);
        assert_eq!(g.units[0].hp, 1);
        assert_eq!(g.units[1].hp, hp);
        g.round = g.data.expedition.as_ref().unwrap().settings.curse_limit;
        g.burden_round();
        assert_eq!(g.units[1].hp, hp);
        assert_eq!(g.expedition_view()["burdens"]["closing"]["damage"], 40);
        g.round += 1;
        g.burden_round();
        assert!(!g.units[0].alive());
        assert_eq!(g.units[1].hp, hp - 40);
        assert!(!g.failed());
        g.round += 1;
        g.burden_round();
        assert_eq!(g.units[1].hp, hp - 120);
        assert_eq!(g.stats[0].downs, 1);
    }

    #[test]
    fn volatile_deaths_hit_both_teams_in_range_only_once_each() {
        let mut g = battle(&["volatile"]);
        let first = g.seats;
        for u in &mut g.units {
            u.x = 2.;
            u.y = 4.;
            u.shield = 0;
        }
        for i in [0, first, first + 1, first + 2] {
            g.units[i].x = 12.;
        }
        g.units[first + 1].hp = 1;
        g.units[first + 2].hp = 2000;
        let near = g.units[0].hp;
        let far = g.units[1].hp;
        g.down(first);
        assert!(!g.units[first + 1].alive());
        assert!(g.units[first + 2].hp < 2000);
        assert!(g.units[0].hp < near);
        assert_eq!(g.units[1].hp, far);
        assert_eq!(
            g.events.iter().filter(|v| v["ammo"] == "volatile").count(),
            2
        );
        assert!(g.units.iter().all(|u| u.value("volatile_pending") == 0));
        assert_eq!(g.hook_owner, None);
        assert!(g.cause.is_empty());
    }

    #[test]
    fn a_forecast_survives_other_rng_draws_and_hurts_monsters_more() {
        let mut g = battle(&["calamity"]);
        g.burden_warning();
        let initial = g.expedition_view()["burdens"]["calamity"].clone();
        assert_eq!(initial["hazard"], "rockfall");
        assert_eq!(initial["targets"], g.events.last().unwrap()["targets"]);
        for _ in 0..10 {
            g.random();
        }
        assert_eq!(g.expedition_view()["burdens"]["calamity"], initial);
        let forecast = g.calamity(1).unwrap();
        let p = forecast.targets[0];
        let monster = g.seats;
        for i in [0, monster] {
            g.units[i].x = p[0];
            g.units[i].y = p[1];
            g.units[i].shield = 0;
            g.units[i].weak = [1.; 3];
            g.units[i].hp = 1000;
        }
        g.round += 1;
        g.burden_round();
        assert_eq!(g.units[0].hp, 1000 - forecast.party_damage);
        assert_eq!(g.units[monster].hp, 1000 - forecast.monster_damage);
        assert_eq!(g.stats[0].damage, 0);
        assert_eq!(g.events.last().unwrap()["kind"], "calamity_warning");
        assert_eq!(g.events.last().unwrap()["round"], 2);
    }

    #[test]
    fn calamity_can_tune_the_monster_hit_without_changing_the_player_hit() {
        let mut g = battle(&["calamity"]);
        let s = Arc::make_mut(&mut g.data.expedition.as_mut().unwrap().settings);
        s.calamity_damage = 70;
        s.calamity_monster_damage = None;
        assert_eq!(g.calamity(1).unwrap().monster_damage, 210);
        Arc::make_mut(&mut g.data.expedition.as_mut().unwrap().settings).calamity_monster_damage =
            Some(75);
        let c = g.calamity(1).unwrap();
        assert_eq!((c.party_damage, c.monster_damage), (70, 75));
    }

    #[test]
    fn mixed_rooms_use_the_active_theme_and_overlapping_targets_hit_once() {
        let mut g = battle(&["calamity"]);
        for (rule, hazard) in [
            ("growth", "brambles"),
            ("gravity", "hail"),
            ("clock", "thunder"),
            ("rebirth", "windfall"),
            ("darkness", "rockfall"),
        ] {
            let e = g.data.expedition.as_mut().unwrap();
            Arc::make_mut(&mut e.route)[e.position][e.lane].rule = rule.into();
            let c = g.calamity(1).unwrap();
            assert_eq!(c.hazard, hazard);
            assert!(c.monster_damage > c.party_damage);
            assert!(
                c.targets
                    .iter()
                    .all(|p| (0.0..=g.ground.span()).contains(&p[0]))
            );
        }
        let mut c = g.calamity(1).unwrap();
        c.targets = vec![g.units[0].feet(); 2];
        let hp = g.units[0].hp;
        g.units[0].shield = 10;
        g.strike_calamity(&c);
        assert_eq!(g.units[0].hp, hp - (c.party_damage - 10).max(0));
        assert_eq!(g.units[0].shield, 0);
    }
}
