//! A spark has a hitbox but no initiative or room objective. All flames use
//! their owner's clock. Keeping the state on the units also preserves it for
//! cloned shots, including shots which extinguish a flame mid-volley.
use super::*;

const KIND: &str = "spark";
const BOLT: &str = "wisp_bolt";
const DRAIN: &str = "wisp_drain";
const COLLAPSE: &str = "wisp_collapse";
const REST: &str = "wisp_rest";

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pattern {
    hp: i32,
    shield_percent: i64,
    heal_percent: i64,
    damage: [i32; 3],
    rest_turns: i64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Wisps {
    radius: f64,
    max_health_percent: i32,
    spacing: f64,
    bob: f64,
    flight_ticks: usize,
    drift_ticks: usize,
    boss: Pattern,
    apprentice: Pattern,
}

impl Wisps {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("wisps.toml");
        let s: Self = crate::config::read(&path)?;
        if !(0.1..=3.).contains(&s.radius)
            || !(1..=75).contains(&s.max_health_percent)
            || !(0.6..=3.).contains(&s.spacing)
            || !(0.1..=0.9).contains(&s.bob)
            || !(1..=120).contains(&s.flight_ticks)
            || !(1..=120).contains(&s.drift_ticks)
            || [s.boss, s.apprentice].iter().any(|p| {
                !(1..=1000).contains(&p.hp)
                    || !(1..=25).contains(&p.shield_percent)
                    || !(1..=30).contains(&p.heal_percent)
                    || !(1..=4).contains(&p.rest_turns)
                    || p.damage[0] <= 0
                    || p.damage[2] > 500
                    || !p.damage.windows(2).all(|a| a[0] < a[1])
            })
        {
            return Err(format!(
                "{}: invalid flame, timing or attack sequence",
                path.display()
            ));
        }
        Ok(s)
    }

    fn pattern(self, u: &Unit) -> Pattern {
        if u.status("apprentice") > 0 {
            self.apprentice
        } else {
            self.boss
        }
    }
}

fn flame(u: &Unit) -> bool {
    u.alive() && u.status("wisp") > 0
}

impl Game {
    pub(super) fn wisps_start(&mut self) {
        if self.data.expedition.is_some()
            && let Some(i) = (self.seats..self.units.len())
                .find(|&i| self.units[i].alive() && self.challenge(i) == "wisps")
        {
            self.wisp_cycle(i);
        }
    }

    fn wisp_cycle(&mut self, i: usize) {
        if !self.units[i].alive() {
            return;
        }
        let count = if self.units[i].status("apprentice") > 0 {
            1
        } else {
            3
        };
        let hp = self
            .data
            .expedition
            .as_ref()
            .unwrap()
            .wisps
            .pattern(&self.units[i])
            .hp;
        self.status(i, "wisp_step", 1);
        for slot in 1..=count {
            // Spawn at altitude directly. A ground spawn would fall into a
            // hole and assign ordinary monster traits, elite flags and turns.
            let m = &self.data.monsters[KIND];
            let j = self.units.len();
            let [x, y] = self.wisp_spot(i, slot);
            self.units.push(Unit {
                id: format!("wisp_{j}"),
                kind: KIND.into(),
                role: "object".into(),
                team: self.units[i].team,
                state: "alive".into(),
                hp,
                hp_max: hp,
                passive: true,
                passable: true,
                hover: m.height,
                width: m.width,
                height: m.height,
                speed: m.speed,
                weak: [1.; 3],
                x,
                y,
                ..Default::default()
            });
            self.emit(
                "spawn",
                Some(i),
                Some(j),
                [x, y],
                json!({"unit":KIND,"hp":hp,"role":"object","hidden":false,"wisp":slot}),
            );
            self.status(j, "wisp", slot);
            self.status(j, "burning", 1);
        }
        self.wisp_shield(i);
    }

    // Rotate between the two flanks and the high point. Keep the entire
    // formation in bounds, even when the owner moves to a corner or pit.
    fn wisp_spot(&self, i: usize, slot: i64) -> Point {
        let s = self.data.expedition.as_ref().unwrap().wisps;
        let a = &self.units[i];
        let m = &self.data.monsters[KIND];
        let step = a.status("wisp_step");
        let side = ((slot + step - 2) % 3 - 1) as f64;
        let half = m.width * 0.5;
        let mid = self.ground.span() * 0.5;
        let spread = (a.width * 0.5 + s.spacing).min(mid - half);
        let margin = (mid - half - spread).max(0.);
        let center = a.x.clamp(mid - margin, mid + margin);
        let x = center + side * spread;
        let surface = self
            .ground
            .surface(x, self.ground.top(), m.width)
            .unwrap_or(0.);
        let ceiling = self
            .units
            .iter()
            .filter(|u| u.alive() && !flame(u) && (x - u.x).abs() < half + u.width * 0.5)
            .map(|u| u.y + u.height)
            .fold(surface.max(a.y + a.height * 0.5), f64::max);
        let lift = 1. + ((slot + step) % 2) as f64;
        [x, ceiling + lift * s.bob]
    }

    fn drift_wisps(&mut self, i: usize) {
        if self.units[i].status("wisps") == 0 {
            return;
        }
        let start = self.tick;
        self.tick += self.data.expedition.as_ref().unwrap().wisps.drift_ticks;
        for j in self.seats..self.units.len() {
            if flame(&self.units[j]) {
                let from = self.units[j].feet();
                let to = self.wisp_spot(i, self.units[j].status("wisp"));
                [self.units[j].x, self.units[j].y] = to;
                self.effect(
                    "float",
                    j,
                    json!({"from":from,"start":start,"facing":self.units[j].facing,"wisp":true}),
                );
            }
        }
    }

    fn wisp_shield(&mut self, i: usize) {
        let n = self.units.iter().filter(|u| flame(u)).count() as i64;
        let s = self
            .data
            .expedition
            .as_ref()
            .unwrap()
            .wisps
            .pattern(&self.units[i]);
        self.status(i, "wisps", n);
        self.status(i, "wisp_shield", n * s.shield_percent);
    }

    fn fade_wisps(&mut self, i: usize) {
        for j in self.seats..self.units.len() {
            if flame(&self.units[j]) {
                // Expiring a summon is not a kill. No bounty, death burst
                // or side effects on the remaining monsters.
                self.units[j].hp = 0;
                self.units[j].state = "down".into();
                self.effect("down", j, json!({"hp":0,"cause":"wisp_fade"}));
            }
        }
        self.wisp_shield(i);
    }

    pub(crate) fn wisps_down(&mut self, i: usize) {
        if self.data.expedition.is_none() || self.units[i].alive() {
            return;
        }
        if self.units[i].status("wisp_step") > 0 {
            self.fade_wisps(i);
        } else if self.units[i].status("wisp") > 0
            && let Some(owner) = self
                .units
                .iter()
                .position(|u| u.alive() && u.status("wisp_step") > 0)
        {
            self.wisp_shield(owner);
        }
    }

    pub(crate) fn wisps_hit(&self, i: usize, damage: f64) -> f64 {
        let a = &self.units[i];
        if self.data.expedition.is_none() || a.status("wisp_step") == 0 {
            return damage;
        }
        if a.status(REST) > 0 {
            damage * 2.
        } else {
            damage * (1. - a.status("wisp_shield") as f64 / 100.)
        }
    }

    fn wisp_healing(&self, i: usize) -> i32 {
        let a = &self.units[i];
        let p = self.data.expedition.as_ref().unwrap().wisps.pattern(a);
        let max = i64::from(a.hp_max);
        let total = a.status("segments").max(1);
        let phase = a.status("phase").clamp(1, total);
        let ceiling = max * (total - phase + 1) / total;
        let amount = max * a.status("wisps") * p.heal_percent / 100;
        amount.min((ceiling - i64::from(a.hp)).max(0)) as i32
    }

    fn wisp_plan(&self, i: usize) -> (&'static str, f64) {
        let u = &self.units[i];
        let s = self.data.expedition.as_ref().unwrap().wisps;
        let p = s.pattern(u);
        if u.status(REST) > 0 {
            (REST, 0.)
        } else if let Some(&damage) = p.damage.get((u.status("wisp_step") - 1) as usize) {
            // Scale the entire ramp together. Otherwise the mirror's copy
            // cap can make all three impacts identical despite their preview.
            let scale = self.enemy_shot_scale();
            let mut cap = self.r().hp as f64 * s.max_health_percent as f64 / 100.;
            if u.kind == "mirror" {
                let copy_cap = self.map().params.get("copy_cap").copied().unwrap_or(400.);
                cap = cap.min(copy_cap * scale);
            }
            let peak = self.incoming(i, p.damage[2] as f64 * scale);
            (BOLT, damage as f64 * scale * (cap / peak.max(1.)).min(1.))
        } else if u.status("wisps") > 0 {
            (DRAIN, 0.)
        } else {
            (COLLAPSE, 0.)
        }
    }

    pub(crate) fn wisps_intent(&mut self, i: usize) -> bool {
        let u = &self.units[i];
        if !u.alive() || u.status("wisp_step") == 0 || self.challenge(i) != "wisps" {
            return false;
        }
        let (name, damage) = self.wisp_plan(i);
        let mut points = vec![];
        if name == BOLT {
            // Once advertised, a circle belongs to the ground even if the
            // original target has moved or died since the last activation.
            if u.next_move == BOLT && u.warnings.len() == 1 {
                points.push(u.warnings[0]);
            } else if let Some(j) = (0..self.seats)
                .map(|k| (k + u.times) % self.seats)
                .find(|&k| self.units[k].alive())
            {
                points.push(self.units[j].feet());
            }
        }
        let value = self.incoming(i, damage).round() as i32;
        let heal = if name == DRAIN {
            self.wisp_healing(i)
        } else {
            0
        };
        let n = u.status("wisps");
        let step = u.status("wisp_step");
        let rest = u.status(REST);
        if u.next_move != name
            || u.next_value != value
            || u.shadows != points
            || u.value("wisp_heal") != i64::from(heal)
            || u.value("wisp_left") != n
            || u.value("wisp_wait") != rest
        {
            let a = &mut self.units[i];
            a.next_move = name.into();
            a.next_value = value;
            a.next_count = 1;
            a.warnings.clone_from(&points);
            a.shadows.clone_from(&points);
            a.counters.insert("wisp_heal".into(), i64::from(heal));
            a.counters.insert("wisp_left".into(), n);
            a.counters.insert("wisp_wait".into(), rest);
            let radius = self.data.expedition.as_ref().unwrap().wisps.radius;
            self.emit(
                "intent",
                Some(i),
                None,
                self.units[i].feet(),
                json!({"move":name,"value":value,"count":1,"shadows":points,"radius":radius,
                       "step":step,"wisps":n,"heal":heal,"rest":rest}),
            );
        }
        true
    }

    pub(crate) fn wisps_turn(&mut self, i: usize) -> bool {
        let u = &self.units[i];
        if !u.alive() || u.status("wisp_step") == 0 || self.challenge(i) != "wisps" {
            return false;
        }
        let (mut name, damage) = self.wisp_plan(i);
        let step = u.status("wisp_step");
        let s = self.data.expedition.as_ref().unwrap().wisps;
        let target = u.warnings.first().copied();
        if name == BOLT
            && (u.next_move != BOLT
                || target.is_none()
                || u.shadows != u.warnings
                || self.warned.get(i) != Some(&true))
        {
            // No warning at action start: forfeit this attack and telegraph it
            // for the next activation. Never set the engine's warned flag here.
            name = "wisp_aim";
        }
        self.emit(
            "move",
            Some(i),
            None,
            u.feet(),
            json!({"move":name,"step":step}),
        );
        self.mark(name);
        let a = &mut self.units[i];
        a.times += 1;
        a.previous = name.into();
        a.warnings.clear();
        a.shadows.clear();
        // Replace the attack only. In particular, the tower heart must
        // replenish its per-activation damage allowance even while resting.
        self.trigger(i, Phase::Start);
        if !self.units[i].alive() {
            return true;
        }
        match name {
            BOLT => {
                let point = target.unwrap();
                let start = self.tick;
                self.tick += s.flight_ticks;
                self.emit(
                    BOLT, Some(i), None, point,
                    json!({"from":self.units[i].feet(),"start":start,"radius":s.radius,"step":step}),
                );
                self.emit(
                    "explosion",
                    Some(i),
                    None,
                    point,
                    json!({"ammo":BOLT,"radius":s.radius}),
                );
                for j in 0..self.seats {
                    if self.units[j].alive() && self.units[j].rect().gap(point) <= s.radius {
                        self.hurt(j, damage, point);
                    }
                }
                if self.units[i].alive() {
                    self.status(i, "wisp_step", step + 1);
                    self.drift_wisps(i);
                }
            }
            DRAIN => {
                let heal = self.wisp_healing(i);
                self.fade_wisps(i);
                if heal > 0 {
                    self.heal(i, heal);
                }
                self.wisp_cycle(i);
            }
            COLLAPSE => {
                let turns = s.pattern(&self.units[i]).rest_turns;
                self.status(i, REST, turns);
            }
            REST => {
                let left = self.units[i].status(REST) - 1;
                self.status(i, REST, left);
                if left == 0 {
                    self.wisp_cycle(i);
                }
            }
            _ => (),
        }
        self.settle();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(position: usize) -> (Game, usize) {
        themed_room("letters", position)
    }

    fn themed_room(theme: &str, position: usize) -> (Game, usize) {
        let pool = ExpeditionPool::load(theme, &[])
            .unwrap()
            .with_boss_rule("wisps")
            .unwrap();
        let mut g = draft::arena(pool.draw(3).unwrap(), false, 3, 3);
        let e = g.data.expedition.as_mut().unwrap();
        e.position = position;
        e.lane = 0;
        g.stage = e.route[..=position]
            .iter()
            .filter(|row| row[0].map.is_some())
            .count()
            - 1;
        g.events.clear();
        g.reset_stage();
        let i = g
            .units
            .iter()
            .position(|u| u.status("wisp_step") > 0)
            .unwrap();
        (g, i)
    }

    fn act(g: &mut Game, i: usize) {
        g.current = i;
        g.intents();
        g.start_action();
        g.monster_turn();
    }

    fn extinguish(g: &mut Game, n: usize) {
        g.current = 0;
        g.start_action();
        for _ in 0..n {
            let j = g.units.iter().position(flame).unwrap();
            let p = g.units[j].feet();
            g.pellet(j, 500., p);
            assert!(!g.units[j].alive());
        }
    }

    #[test]
    fn flames_can_be_hit_individually_but_never_act_or_hold_the_room_open() {
        let (mut g, i) = room(11);
        assert_eq!(g.units[i].status("wisps"), 3);
        let order = g.order();
        for (j, u) in g.units.iter().enumerate().filter(|(_, u)| flame(u)) {
            assert!(u.passive && u.hover > 0. && !order.contains(&u.id));
            assert!(g.exposed(j));
            let p = [u.x, u.y + u.height / 2.];
            assert!(matches!(
                trace(&g.ground, &g.units, &[], 0, p, p, g.r()),
                Some((_, Hit::Body(k))) if k == j
            ));
        }
        assert_eq!(g.wisps_hit(i, 100.), 85.);
        extinguish(&mut g, 1);
        assert_eq!(g.units[i].status("wisps"), 2);
        assert_eq!(g.wisps_hit(i, 100.), 90.);
        for _ in 0..3 {
            g.start_action();
            g.hurt(i, 1e6, g.units[i].feet());
        }
        assert!(g.cleared() && !g.units.iter().any(flame));
        assert!(!g.wisps_turn(i));
        assert_eq!(g.units[i].hp, 0);
    }

    #[test]
    fn bolts_grow_stronger_keep_the_advertised_circle_and_move_the_flames() {
        let (mut g, i) = room(11);
        let j = g.units.iter().position(flame).unwrap();
        let mut last = 0;
        for seat in 0..3 {
            g.intents();
            let from = g.units[j].feet();
            let u = &g.units[i];
            let value = u.next_value;
            assert!(value > last);
            last = value;
            let mark = g.units[seat].feet();
            assert_eq!(u.shadows, vec![mark]);
            let before = g.units[seat].hp;
            if seat == 0 {
                g.units[seat].x += 4.;
            }
            act(&mut g, i);
            assert_ne!(g.units[j].feet(), from);
            assert_eq!(before - g.units[seat].hp, if seat == 0 { 0 } else { value });
            assert!(
                g.events
                    .iter()
                    .any(|v| v["kind"] == BOLT && v["at"] == json!(mark))
            );
            assert!(
                g.events
                    .iter()
                    .filter(|v| v["kind"] == "damage")
                    .all(|v| v["warned"] == true)
            );
        }
        assert!(last > 400);
        assert!(!g.counts.contains_key("unwarned"));
        g.current = i;
        g.units[i].shadows.clear();
        g.status(i, "wisp_step", 3);
        g.start_action();
        g.monster_turn();
        assert_eq!(g.units[i].previous, "wisp_aim");
        assert!(!g.events.iter().any(|v| v["kind"] == "damage"));
    }

    #[test]
    fn extinguishing_all_three_opens_two_full_rest_activations() {
        let (mut g, i) = room(11);
        extinguish(&mut g, 3);
        for _ in 0..3 {
            act(&mut g, i);
        }
        g.intents();
        assert_eq!(g.units[i].next_move, COLLAPSE);
        assert!(g.units[i].shadows.is_empty());
        act(&mut g, i);
        for left in [2, 1] {
            assert_eq!(g.units[i].status(REST), left);
            g.current = 0;
            g.start_action();
            let hp = g.units[i].hp;
            g.hurt(i, 100., g.units[i].feet());
            assert_eq!(hp - g.units[i].hp, 200);
            act(&mut g, i);
            assert_eq!(g.units[i].previous, REST);
            assert!(!g.events.iter().any(|v| v["kind"] == "damage"));
        }
        assert_eq!(g.units[i].times, 6);
        assert_eq!(g.units[i].status(REST), 0);
        assert_eq!(g.units[i].status("wisps"), 3);
    }

    #[test]
    fn every_remaining_flame_heals_a_tenth_without_reopening_a_bar() {
        let (mut g, i) = room(11);
        for _ in 0..3 {
            act(&mut g, i);
        }
        let max = g.units[i].hp_max;
        for n in 1..=3 {
            let mut trial = g.clone();
            extinguish(&mut trial, 3 - n);
            let hp = max * 2 / 3 + 1;
            trial.units[i].hp = hp;
            act(&mut trial, i);
            assert_eq!(trial.units[i].hp, hp + max * n as i32 / 10);
            assert_eq!(trial.units[i].previous, DRAIN);
        }
        g.current = 0;
        g.start_action();
        g.hurt(i, 1e6, g.units[i].feet());
        g.start_action();
        g.hurt(i, 100., g.units[i].feet());
        assert!(g.units[i].hp < max * 2 / 3);
        act(&mut g, i);
        assert_eq!(g.units[i].hp, max * 2 / 3);
        assert_eq!(g.units[i].status("phase"), 2);
    }

    #[test]
    fn the_tower_heart_reopens_its_damage_allowance_on_a_bolt() {
        let (mut g, i) = themed_room("tower", 11);
        assert_eq!(g.units[i].kind, "heart");
        let cap = g.units[i].value("damage_cap");
        assert!(cap > 0);
        g.current = 0;
        g.start_action();
        g.hurt(i, 100., g.units[i].feet());
        assert!(g.units[i].value("damage_left") < cap);
        act(&mut g, i);
        assert_eq!(g.units[i].value("damage_left"), cap);
    }

    #[test]
    fn one_light_practice_and_fixed_room_isolation() {
        let (mut g, i) = room(1);
        assert_eq!(g.units[i].status("apprentice"), 1);
        assert_eq!(g.units[i].status("wisps"), 1);
        assert_eq!(g.units[i].status("wisp_shield"), 3);
        assert!(g.units[i].next_value < 145);
        extinguish(&mut g, 1);
        for _ in 0..4 {
            act(&mut g, i);
        }
        assert_eq!(g.units[i].status(REST), 1);

        let mut data = Data::load("jungle").unwrap();
        data.isolate(2).unwrap();
        let mut fixed = Game::new(data, false, 1, 7);
        let before = json!(fixed.units);
        fixed.wisps_start();
        assert!(!fixed.wisps_intent(1) && !fixed.wisps_turn(1));
        assert_eq!(fixed.wisps_hit(1, 100.), 100.);
        assert_eq!(json!(fixed.units), before);
    }
}
