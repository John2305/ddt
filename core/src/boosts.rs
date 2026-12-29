//! Per-turn perks, team effects and one-shot saves.
use crate::*;

impl Unit {
    pub fn shell_effects(&self, r: &Rules) -> (bool, f64) {
        let drill = if self.count("heal") + self.count("ice") == 0 {
            self.bonus(r, "drill")
        } else {
            0.
        };
        (self.bonus(r, "bounce") > 0., drill)
    }
}

impl Game {
    /// Count a run once per distinct pick, including any stolen upgrades.
    pub fn boost_outcomes(&self) -> BTreeMap<String, usize> {
        let mut totals = BTreeMap::new();
        for a in &self.units[..self.seats] {
            for id in a.boosts.iter().chain(&a.stolen) {
                totals.insert(format!("took_{id}"), 1);
                if self.result == Some(0) {
                    totals.insert(format!("won_{id}"), 1);
                }
            }
        }
        totals
    }

    pub(crate) fn box_interval(&self) -> usize {
        self.units[..self.seats]
            .iter()
            .map(|a| a.bonus(self.r(), "box_period") as usize)
            .filter(|&n| n > 0)
            .min()
            .map_or(self.r().box_period, |n| n.min(self.r().box_period))
    }

    fn roll_wind(&mut self) -> f64 {
        let limit = (self.r().wind_limit * 10.).round() as i32;
        let change = (self.r().wind_change * 10.).round() as i32;
        ((self.wind * 10.).round() as i32 + self.pick((change * 2 + 1) as usize) as i32 - change)
            .clamp(-limit, limit) as f64
            / 10.
    }

    pub(crate) fn advance_wind(&mut self) {
        self.wind_prev = self.wind;
        self.wind = self.forecast.take().unwrap_or_else(|| self.roll_wind());
        // Reserve this roll before random loot, summons, or a stage transition.
        // A new stage starts a new weather sequence.
        if self.actor().bonus(self.r(), "forecast") > 0. {
            self.forecast = Some(self.roll_wind());
        }
    }

    pub fn wind_next(&self) -> Option<f64> {
        self.forecast
            .filter(|_| self.actor().bonus(self.r(), "forecast") > 0.)
    }

    pub(crate) fn shield(&mut self, i: usize, amount: i32) {
        if amount > 0 && self.units[i].alive() {
            self.units[i].shield += amount;
            self.effect(
                "shield",
                i,
                json!({"value":amount,"shield":self.units[i].shield}),
            );
        }
    }

    pub(crate) fn hold_on(&mut self, i: usize) -> bool {
        let a = &self.units[i];
        if i >= self.seats || a.stubborn_used {
            return false;
        }
        let hp = (a.bonus(self.r(), "hold_hp") as i32).min(a.hp_max);
        if hp <= 0 {
            return false;
        }
        self.units[i].stubborn_used = true;
        self.units[i].hp = hp;
        self.effect("survive", i, json!({"hp":hp}));
        self.mark("survive");
        true
    }

    pub(crate) fn pit_scale(&self, i: usize) -> f64 {
        let a = &self.units[i];
        let guard = a.bonus(self.r(), "pit_guard");
        if guard > 0. && self.ground.in_pit(self.r(), a.feet(), a.width) {
            (1. - guard).max(0.)
        } else {
            1.
        }
    }

    pub(crate) fn sticky_hit(&mut self, source: usize, target: usize) {
        let u = &self.units[target];
        if source >= self.seats
            || u.role != "monster"
            || !u.alive()
            || u.passive
            || u.status("sticky") > 0
        {
            return;
        }
        // Extend only the remaining wait. A simultaneous slot has no time left.
        let wait = (u.due - self.units[source].due).max(0.);
        let delay = self.units[source].bonus(self.r(), "hit_late") * wait;
        if delay > 0. {
            self.units[target].due += delay;
            self.status(target, "sticky", 1);
        }
    }

    pub(crate) fn kill_bonus(&mut self, source: usize, target: usize) {
        if source == self.current
            && source < self.seats
            && self.units[target].role == "monster"
            && self.units[source].bonus(self.r(), "kill_early") > 0.
            && self.units[source].status("hunter") == 0
        {
            self.status(source, "hunter", 1);
        }
    }

    pub(crate) fn landing_burst(&mut self, i: usize) {
        let a = &self.units[i];
        let range = a.bonus(self.r(), "landing_range");
        if !a.alive() || range <= 0. {
            return;
        }
        let origin = a.feet();
        let damage = a.bonus(self.r(), "landing_damage");
        let push = a.bonus(self.r(), "landing_push");
        for j in self.seats..self.units.len() {
            let u = &self.units[j];
            if !u.alive() || u.role != "monster" || u.rect().gap(origin) > range {
                continue;
            }
            let dx = (u.x - origin[0]).signum() * push;
            self.hurt(j, damage, origin);
            if self.units[j].alive() {
                self.push(j, dx);
                if !self.units[j].alive() {
                    self.kill_bonus(i, j);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str, seats: usize) -> Game {
        let mut g = Game::new(Data::load("jungle").unwrap(), false, seats, 90216);
        assert_eq!(g.r().boosts.len(), 24);
        while g.selecting() {
            g.options = vec![id.into()];
            g.choose(0).unwrap();
        }
        g
    }
    fn next_stage(g: &mut Game) {
        g.units.truncate(g.seats);
        g.goals.clear();
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.stage, 1);
        assert!(g.selecting());
        assert!(g.options.iter().all(|id| !g.actor().boosts.contains(id)));
        g.options = vec!["sight".into()];
        g.choose(0).unwrap();
    }

    fn shoot() -> Action {
        Action::Shoot {
            angle: 0,
            power: 80,
            facing: Facing::Right,
        }
    }

    #[test]
    fn team_picks_include_stolen_boosts_and_count_once_per_run() {
        let mut g = game("quick", 3);
        g.units[0].stolen.push("steady".into());
        assert_eq!(g.boost_outcomes()["took_quick"], 1);
        assert_eq!(g.boost_outcomes()["took_steady"], 1);
        assert_eq!(g.boost_outcomes().len(), 2);
        g.result = Some(0);
        assert_eq!(g.boost_outcomes()["won_steady"], 1);
        assert_eq!(g.boost_outcomes()["won_quick"], 1);
    }

    #[test]
    fn padded_refreshes_instead_of_accumulating() {
        let mut g = game("padded", 1);
        assert_eq!(g.actor().shield, 200);
        g.hurt(0, 80., [0., 0.]);
        assert_eq!(g.actor().shield, 120);
        next_stage(&mut g);
        assert_eq!(g.actor().shield, 200);
    }
    #[test]
    fn opener_doubles_only_the_first_damaging_volley_in_each_room() {
        let mut g = game("opener", 1);
        g.wind = 0.;
        g.units[1].x = g.actor().x + 2.;
        g.units[1].hp = 2000;
        g.units[0].items.push("double".into());
        g.fire(0, 80, false);
        assert_eq!(g.stats[0].damage, 560);
        g.units[0].items.clear();
        g.fire(0, 80, false);
        assert_eq!(g.stats[0].damage, 760);
        next_stage(&mut g);
        assert_eq!(g.actor().value("fired"), 0);
    }
    #[test]
    fn lucky_is_shared_but_cannot_stack() {
        let mut g = game("lucky", 3);
        assert_eq!(g.box_interval(), 2);
        for n in 0..2 {
            g.act(&Action::Skip).unwrap();
            assert_eq!(g.boxes.len(), n);
        }
    }

    #[test]
    fn breather_requires_a_voluntary_skip() {
        let mut g = game("breather", 2);
        g.units[0].hp = 500;
        g.units[1].hp = 500;
        g.units[1].frozen = true;
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.units[0].hp, 620);
        g.auto();
        assert_eq!(g.units[1].hp, 500);
    }

    #[test]
    fn light_feet_debits_the_actual_distance_across_commands() {
        let mut g = game("light_feet", 1);
        for dx in [1.5, -0.5] {
            g.act(&Action::Walk { dx }).unwrap();
        }
        assert!((g.actor().stamina - 100.).abs() < 1e-8);
        g.act(&Action::Walk { dx: 1. }).unwrap();
        assert!((g.actor().stamina - 80.).abs() < 1e-8);
        g.act(&Action::Skip).unwrap();
        while g.automatic() {
            g.auto()
        }
        assert_eq!(g.actor().free_walk, 2.);
    }

    #[test]
    fn mole_needs_two_higher_lips() {
        let mut g = game("mole", 1);
        let p = g.actor().feet();
        g.hurt(0, 100., p);
        assert_eq!(g.actor().hp, 900);
        g.dig(p, 0.68);
        g.settle_one(0);
        assert!(g.actor().y < p[1]);
        g.hurt(0, 100., p);
        assert_eq!(g.actor().hp, 830);
    }

    #[test]
    fn hunter_uses_the_killers_next_slot() {
        let mut g = game("hunter", 2);
        g.units[2].x = g.actor().x + 2.;
        g.units[2].hp = 100;
        g.act(&shoot()).unwrap();
        assert!(!g.units[2].alive());
        assert!((g.units[0].due - 49.).abs() < 1e-7);
        g.act(&Action::Skip).unwrap();
        assert!((g.units[1].due - 70.).abs() < 1e-7);
        assert_eq!(g.units[0].status("hunter"), 0);
    }
    #[test]
    fn sticky_delays_a_monster_once_per_pending_turn() {
        let mut g = game("sticky", 2);
        g.units[2].x = g.actor().x + 2.;
        g.units[2].hp = 1000;
        g.units[2].due = 30.;
        g.units[0].items.push("double".into());
        g.act(&shoot()).unwrap();
        assert!((g.units[2].due - 36.).abs() < 1e-7);
        assert_eq!(g.units[2].status("sticky"), 1);
        g.act(&Action::Skip).unwrap();
        while g.current != 2 && g.automatic() {
            g.auto()
        }
        assert_eq!(g.current, 2);
        assert_eq!(g.actor().status("sticky"), 0);
    }
    #[test]
    fn guardian_protects_a_full_health_teammate() {
        let mut g = game("guardian", 2);
        g.units[1].x = g.actor().x + 2.;
        g.act(&Action::Item { id: "heal".into() }).unwrap();
        g.act(&shoot()).unwrap();
        assert_eq!(g.units[1].shield, 100);
        assert_eq!(g.units[0].shield, 0);
        assert_eq!(g.stats[0].healing, 0);
    }
    #[test]
    fn rough_landing_pushes_and_damages_a_nearby_enemy() {
        let mut g = game("rough_landing", 2);
        let x = g.actor().x + 2.;
        g.units[2].x = x;
        let hp = g.units[2].hp;
        g.act(&Action::Plane {
            facing: Facing::Right,
            angle: 0,
            power: 80,
        })
        .unwrap();
        assert_eq!(g.units[2].hp, hp - 100);
        assert!((g.units[2].x - x - 1.).abs() < 1e-7);
        assert_eq!(g.units[1].hp, g.r().hp);
    }
    #[test]
    fn a_fatal_landing_clears_the_room_without_an_extra_command() {
        let mut g = game("rough_landing", 1);
        g.units.truncate(2);
        g.goals.clear();
        g.units[1].hp = 90;
        g.units[1].x = g.actor().x + 2.;
        g.act(&Action::Plane {
            facing: Facing::Right,
            angle: 0,
            power: 80,
        })
        .unwrap();
        assert_eq!(g.stage, 1);
        assert!(g.selecting());
    }

    #[test]
    fn redundant_special_ammo_does_not_charge_twice() {
        for id in ["ice", "heal"] {
            let mut g = game("medic", 1);
            let item = Action::Item { id: id.into() };
            g.act(&item).unwrap();
            let stamina = g.actor().stamina;
            assert_eq!(g.act(&item).unwrap_err(), "incompatible");
            assert_eq!(g.actor().stamina, stamina);
        }
    }

    #[test]
    fn stubborn_is_spent_across_rooms() {
        let mut g = game("stubborn", 1);
        g.hurt(0, 3000., [0., 0.]);
        assert_eq!(g.actor().hp, 1);
        assert_eq!(g.stats[0].downs, 0);
        next_stage(&mut g);
        assert!(g.actor().stubborn_used);
        g.hurt(0, 3000., [0., 0.]);
        assert_eq!(g.actor().hp, 0);
        assert_eq!(g.stats[0].downs, 1);
    }
    #[test]
    fn weather_eye_reserves_the_real_next_roll_across_loot() {
        let mut g = game("weather_eye", 2);
        g.units[1].boosts.clear();
        let next = g.wind_next().unwrap();
        g.drop_box();
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.wind, next);
        assert_eq!(g.wind_next(), None);
    }

    #[test]
    fn preview_and_actual_paths_agree_for_both_tile_effects() {
        for (id, kind, material) in [("ricochet", "ricochet", 2), ("drill", "drill", 1)] {
            let mut g = game(id, 1);
            g.wind = 0.;
            g.data.r.preview = 100.;
            g.ground
                .tiles
                .iter_mut()
                .filter(|t| **t != 0)
                .for_each(|t| *t = material);
            let line = g.preview(Facing::Right, 0, 35);
            let plane = g.preview_path(Facing::Right, 0, 35, true);
            g.act(&Action::Shoot {
                facing: Facing::Right,
                angle: 0,
                power: 35,
            })
            .unwrap();
            assert!(g.events.iter().any(|e| e["kind"] == kind));
            assert_ne!(line.last(), plane.last());
            assert_eq!(line.len(), g.motion.paths[0].points.len());
            for (predicted, actual) in line.iter().zip(&g.motion.paths[0].points) {
                assert!(distance(*predicted, *actual) < 1e-7);
            }
        }
    }
}
