//! Two bodies, one life bar. The unit statuses also travel with public shot
//! simulations, so a preview sees the same ghost, mask and last target.
use super::*;

const COLOR: &str = "joker_color";
const PLAIN: &str = "joker_plain";
const SUITS: [&str; 4] = ["spade", "heart", "diamond", "club"];
const FACES: [&str; 3] = ["jack", "queen", "king"];
const MOVES: [&str; 5] = [
    "joker_rule",
    "joker_juggle",
    "joker_wild",
    "joker_swap",
    "joker_last",
];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    plain_title: String,
    swap_speed: f64,
    nose_height: f64,
    nose_radius: f64,
    ball_interval: usize,
    body: Monster,
}

#[derive(Clone, Debug)]
pub(super) struct Jokers {
    spec: Arc<Spec>,
    converting: bool,
}

impl Jokers {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("jokers.toml");
        let s: Spec = crate::config::read(&path)?;
        let m = &s.body;
        if !m.boss
            || m.passive
            || m.passable
            || m.role != "monster"
            || m.model != COLOR
            || m.title.trim().is_empty()
            || s.plain_title.trim().is_empty()
            || !(100..=1_000_000).contains(&m.hp)
            || !(1.0..=500.).contains(&m.speed)
            || !(0.001..=1.).contains(&m.hover)
            || !(0.5..=4.).contains(&m.width)
            || !(0.5..=4.).contains(&m.height)
            || !(1.01..=1.5).contains(&s.swap_speed)
            || !(0.1..m.height).contains(&s.nose_height)
            || !(m.width * 0.5..s.nose_height).contains(&s.nose_radius)
            || !(1..=60).contains(&s.ball_interval)
            || m.moves.len() != MOVES.len()
            || !m.traits.is_empty()
            || m.moves.iter().zip(MOVES).any(|(a, id)| {
                a.id != id
                    || a.effect != "joker"
                    || a.title.trim().is_empty()
                    || a.description.trim().is_empty()
            })
            || m.moves[1].count != 3
            || !(1.0..=1000.).contains(&m.moves[1].damage)
            || !(0.1..=5.).contains(&m.moves[1].radius)
        {
            return Err(format!("{}: invalid joker encounter", path.display()));
        }
        Ok(Self {
            spec: Arc::new(s),
            converting: false,
        })
    }

    pub(super) fn install(&self, data: &mut Data) -> Result<(), String> {
        if [COLOR, PLAIN]
            .iter()
            .any(|id| data.monsters.contains_key(*id))
        {
            return Err("suits: duplicate joker".into());
        }
        let mut plain = self.spec.body.clone();
        plain.title.clone_from(&self.spec.plain_title);
        plain.model = PLAIN.into();
        data.monsters.insert(COLOR.into(), self.spec.body.clone());
        data.monsters.insert(PLAIN.into(), plain);
        Ok(())
    }
}

fn joker(u: &Unit) -> bool {
    matches!(u.kind.as_str(), COLOR | PLAIN)
}

fn rule_name(rule: i64) -> &'static str {
    match rule {
        1 => "wind",
        2 => "gravity",
        3 => "blast",
        4 => "exchange",
        _ => "",
    }
}

fn mask_name(mask: Option<(usize, usize)>) -> String {
    mask.map_or_else(String::new, |(suit, rank)| {
        format!("{}_{}", FACES[rank - 11], SUITS[suit])
    })
}

fn mask(u: &Unit) -> Option<(usize, usize)> {
    match (u.status("joker_suit"), u.status("joker_rank")) {
        (suit @ 1..=4, rank @ 11..=13) => Some((suit as usize - 1, rank as usize)),
        _ => None,
    }
}

impl Game {
    /// The first entry is the actor currently holding the colour. A swap
    /// exchanges both roles and positions without changing either unit ID.
    fn joker_pair(&self) -> Option<(usize, usize)> {
        if self.data.expedition.is_none() || self.map().name != "last_laugh" {
            return None;
        }
        let a = self.units.iter().position(|u| u.kind == COLOR)?;
        let b = self.units.iter().position(|u| u.kind == PLAIN)?;
        Some(if self.units[b].status(COLOR) > 0 {
            (b, a)
        } else {
            (a, b)
        })
    }

    pub(super) fn joker_start(&mut self) {
        let Some((a, b)) = self.joker_pair() else {
            return;
        };
        self.status(a, COLOR, 1);
        self.joker_mask(b, None);
        // The opening preview is always a physics card. In particular, the
        // party can fire an ordinary shot before the first healing reversal.
        let first = 1 + self.pick(3) as i64;
        self.joker_rules(0, first);
    }

    fn joker_mask(&mut self, i: usize, form: Option<(usize, usize)>) {
        let (suit, rank) = form.map_or((0, 0), |(s, r)| (s as i64 + 1, r as i64));
        let ghost = form.is_none() && self.units[i].status(COLOR) == 0;
        self.units[i].passable = ghost;
        for (key, value) in [
            ("joker_suit", suit),
            ("joker_rank", rank),
            ("joker_ghost", i64::from(ghost)),
        ] {
            if self.units[i].status(key) != value {
                self.status(i, key, value);
            }
        }
    }

    fn joker_next_mask(&self, i: usize) -> Option<(usize, usize)> {
        let e = self.data.expedition.as_ref()?;
        if self.units[i].hp <= 1 {
            return None;
        }
        let remaining: Vec<usize> = (0..4)
            .filter(|&s| e.deck.crowns & (1_u8 << s) == 0)
            .collect();
        if remaining.is_empty() {
            return None;
        }
        let turn = self.units[i].value("joker_deals") as usize;
        let rank = turn % 3;
        Some((remaining[(turn / 3 + rank) % remaining.len()], 11 + rank))
    }

    fn joker_nose(&self, i: usize) -> Point {
        let u = &self.units[i];
        let s = &self.data.expedition.as_ref().unwrap().jokers.spec;
        [u.x, u.y + s.nose_height]
    }

    pub(super) fn joker_view(&self) -> Value {
        let Some((a, b)) = self.joker_pair() else {
            return Value::Null;
        };
        let u = &self.units[a];
        let plain = &self.units[b];
        let spec = &self.data.expedition.as_ref().unwrap().jokers.spec;
        let saturation = if u.hp <= 0 {
            1.
        } else {
            f64::from(u.hp - 1) / f64::from((u.hp_max - 1).max(1))
        };
        let segments = u.status("segments").max(1);
        let phase = u.status("phase").clamp(1, segments);
        let top = i64::from(u.hp_max) * (segments - phase + 1) / segments;
        let floor = (i64::from(u.hp_max) * (segments - phase) / segments).max(1);
        let transfer = if u.hp <= 1 {
            0.
        } else {
            ((top - i64::from(u.hp)) as f64 / (top - floor).max(1) as f64).clamp(0., 1.) * 0.5
        };
        json!({
            "colored":u.id, "plain":plain.id, "shared_hp":u.hp, "hp_max":u.hp_max,
            "phase":phase, "segments":segments, "swaps":phase - 1,
            "saturation":saturation, "transfer":transfer, "warning_saturation":1.,
            "wild":mask_name(mask(plain)), "next_wild":mask_name(self.joker_next_mask(b)),
            "rule":rule_name(u.status("joker_rule")),
            "next_rule":rule_name(u.status("joker_next")),
            "nose":(u.hp == 1).then(|| self.joker_nose(a)), "nose_radius":spec.nose_radius,
            "physics":{"gravity":self.r().gravity, "wind_factor":self.r().wind_factor,
                       "blast":self.r().blast, "crater":self.r().crater}
        })
    }

    /// Invert the previous change before dealing a new card. Scaling the
    /// live rules preserves the team's perks and any room modifiers.
    fn joker_rules(&mut self, active: i64, next: i64) {
        let Some((a, b)) = self.joker_pair() else {
            return;
        };
        let previous = self.units[a].status("joker_rule");
        let r = &mut self.data.r;
        for (card, entering) in [(previous, false), (active, true)] {
            match card {
                1 => r.wind_factor *= -1.,
                2 => r.gravity *= if entering { 0.5 } else { 2. },
                3 => {
                    let scale = if entering { 2. } else { 0.5 };
                    r.blast *= scale;
                    r.crater *= scale;
                }
                _ => (),
            }
        }
        for i in [a, b] {
            self.status(i, "joker_rule", active);
            self.status(i, "joker_next", next);
        }
        self.emit(
            "joker_rule",
            Some(a),
            None,
            self.units[a].feet(),
            json!({"rule":rule_name(active),"next_rule":rule_name(next),
                   "gravity":self.r().gravity,"wind_factor":self.r().wind_factor,
                   "blast":self.r().blast,"crater":self.r().crater}),
        );
    }

    pub(crate) fn joker_exchange(&self) -> bool {
        self.joker_pair().is_some_and(|(a, _)| {
            self.units[a].status("joker_rule") == 4
                && !self.data.expedition.as_ref().unwrap().jokers.converting
        })
    }

    pub(crate) fn joker_reverse_heal(&mut self, i: usize, hp: i32) -> bool {
        if self.data.expedition.is_none() || self.map().name != "last_laugh" {
            return false;
        }
        if !self.units[i].alive() || hp <= 0 || self.units[i].status("joker_ghost") > 0 {
            return true;
        }
        if self.joker_exchange() {
            self.data.expedition.as_mut().unwrap().jokers.converting = true;
            self.hurt(i, f64::from(hp), self.units[i].feet());
            self.data.expedition.as_mut().unwrap().jokers.converting = false;
            return true;
        }
        if !joker(&self.units[i]) {
            return false;
        }
        // No healing can restore a spent segment or put colour back into
        // the final nose. Do not award healing XP for repairing an enemy.
        if let Some((a, b)) = self.joker_pair() {
            let u = &self.units[i];
            let bars = u.status("segments").max(1);
            let phase = u.status("phase").clamp(1, bars);
            let ceiling = (i64::from(u.hp_max) * (bars - phase + 1) / bars) as i32;
            let gain = hp.min(ceiling - u.hp);
            if gain > 0 && u.hp > 1 {
                let total = u.hp + gain;
                self.units[a].hp = total;
                self.units[b].hp = total;
                self.effect("heal", i, json!({"value":gain,"hp":total,"shared":true}));
            }
        }
        true
    }

    pub(crate) fn joker_hit(&mut self, i: usize, amount: i32, impact: Point) -> i32 {
        if amount <= 0 || self.data.expedition.is_none() || self.map().name != "last_laugh" {
            return amount;
        }
        if self.units[i].status("joker_ghost") > 0 {
            return 0;
        }
        if self.joker_exchange() {
            self.data.expedition.as_mut().unwrap().jokers.converting = true;
            self.heal(i, amount);
            self.data.expedition.as_mut().unwrap().jokers.converting = false;
            return 0;
        }
        let u = &self.units[i];
        if !joker(u) {
            return amount;
        }
        if u.hp > 1 {
            return amount.min((u.hp - 1).saturating_add(u.shield));
        }
        let spec = &self.data.expedition.as_ref().unwrap().jokers.spec;
        if u.status(COLOR) > 0
            && self.current < self.seats
            && u.value("bar_lock") != self.action_id as i64
            && distance(impact, self.joker_nose(i)) <= spec.nose_radius
        {
            1
        } else {
            0
        }
    }

    /// Called after absorption and the normal phase cap, before any chained
    /// blast. In particular a pellet that hits *both* bodies sees one lock.
    pub(crate) fn joker_sync(&mut self, i: usize, damage: i32) {
        if !joker(&self.units[i]) {
            return;
        }
        let Some((a, b)) = self.joker_pair() else {
            return;
        };
        let other = if i == a { b } else { a };
        let hp = self.units[i].hp;
        let phase = self.units[i].status("phase");
        let changed = self.units[other].status("phase") != phase;
        let lock = self.units[i].value("bar_lock");
        self.units[other].hp = hp;
        self.units[other].shield = self.units[i].shield;
        self.units[other].counters.insert("bar_lock".into(), lock);
        if changed {
            self.status(other, "phase", phase);
        }
        if damage <= 0 && !changed {
            return;
        }
        if hp == 0 {
            // The ordinary damage path handles the struck unit's death. Its
            // partner disappears with it, without a second kill or XP award.
            self.units[other].state = "down".into();
            self.effect("down", other, json!({"hp":0, "cause":"joker_last"}));
            self.emit(
                "joker_last",
                Some(i),
                Some(other),
                self.joker_nose(i),
                json!({"burst":true, "cards":54, "saturation":1.}),
            );
            self.mark("joker_last");
            return;
        }
        let half = f64::from(damage) * 0.5;
        self.emit(
            "joker_splash",
            Some(a),
            Some(b),
            self.units[i].feet(),
            json!({"lost":half, "transfer":half, "shared_hp":hp,
                   "saturation":f64::from(hp - 1) / f64::from((self.units[i].hp_max - 1).max(1))}),
        );
        if (i == b || changed || hp == 1)
            && let Some(old) = mask(&self.units[b])
        {
            self.joker_mask(b, None);
            self.effect(
                "joker_wild",
                b,
                json!({"broken":true,"form":mask_name(Some(old))}),
            );
        }
        if hp == 1 {
            self.joker_rules(0, 0);
            for j in [a, b] {
                self.units[j]
                    .counters
                    .insert("bar_lock".into(), self.action_id as i64);
                self.units[j].warnings.clear();
                self.units[j].shadows.clear();
                self.units[j].shield = 0;
            }
            self.status(a, "joker_nose", 1);
            let radius = self
                .data
                .expedition
                .as_ref()
                .unwrap()
                .jokers
                .spec
                .nose_radius;
            self.emit(
                "joker_last",
                Some(a),
                None,
                self.joker_nose(a),
                json!({"burst":false, "saturation":0., "radius":radius}),
            );
        } else if changed {
            self.joker_swap(a, b, phase);
        }
    }

    fn joker_swap(&mut self, a: usize, b: usize, phase: i64) {
        let from = self.units[a].feet();
        let to = self.units[b].feet();
        let faster = self
            .data
            .expedition
            .as_ref()
            .unwrap()
            .jokers
            .spec
            .swap_speed;
        let deals = self.units[b].value("joker_deals");
        self.status(a, COLOR, 0);
        self.status(b, COLOR, 1);
        for i in [a, b] {
            self.joker_mask(i, None);
            self.units[i].speed *= faster;
            self.units[i].warnings.clear();
            self.units[i].shadows.clear();
            self.units[i].counters.insert("joker_deals".into(), deals);
            self.units[i].facing = Facing::toward(-self.units[i].facing.sign());
        }
        // Only the new colour holder gets the extra phase action.
        if self.units[a].status("immediate") > 0 {
            self.status(a, "immediate", 0);
        }
        self.status(b, "immediate", 1);
        self.emit(
            "joker_swap",
            Some(a),
            Some(b),
            from,
            json!({"from":from, "to":to, "phase":phase, "speed":self.units[b].speed}),
        );
        self.teleport(a, to);
        self.teleport(b, from);
        self.mark("joker_swap");
    }

    fn joker_targets(&self, i: usize, count: usize) -> Vec<Point> {
        let u = &self.units[i];
        // A player walking out of a warning should never move the warning.
        if u.warnings.len() == count {
            return u.warnings.clone();
        }
        let party: Vec<_> = self.units[..self.seats]
            .iter()
            .filter(|p| p.alive())
            .collect();
        if party.is_empty() {
            return vec![];
        }
        (0..count)
            .map(|n| party[(n + u.times) % party.len()].feet())
            .collect()
    }

    pub(crate) fn joker_intent(&mut self, i: usize) -> bool {
        let u = &self.units[i];
        if !joker(u) || !u.alive() || self.joker_pair().is_none() {
            return false;
        }
        let moves = &self.data.monsters[&u.kind].moves;
        let shape = if u.status(COLOR) == 0 {
            self.joker_next_mask(i)
        } else {
            None
        };
        let (name, action, points) = if u.hp == 1 {
            (MOVES[4], moves[4].clone(), vec![])
        } else if u.status(COLOR) > 0 {
            (MOVES[0], moves[0].clone(), vec![])
        } else if let Some((suit, rank)) = shape {
            let action = self.court_wild_plan(i, suit, rank);
            let targets = self.court_shadows(i, &action);
            (MOVES[2], action, targets)
        } else {
            (
                MOVES[1],
                moves[1].clone(),
                self.joker_targets(i, moves[1].count),
            )
        };
        let count = action.count.max(1);
        let value = self.incoming(i, action.damage).round() as i32;
        let card = if name == MOVES[0] {
            u.status("joker_next")
        } else {
            0
        };
        let forecast = shape.map_or(card, |(s, r)| (s * 16 + r) as i64);
        if u.next_move != name
            || u.next_value != value
            || u.next_count != count
            || u.shadows != points
            || u.value("joker_forecast") != forecast
        {
            let u = &mut self.units[i];
            u.next_move = name.into();
            u.next_value = value;
            u.next_count = count;
            u.shadows.clone_from(&points);
            u.counters.insert("joker_forecast".into(), forecast);
            if name == MOVES[1] {
                u.warnings.clone_from(&points);
            }
            self.emit(
                "intent",
                Some(i),
                None,
                self.units[i].feet(),
                json!({"move":name, "attack":action.id, "shadows":points, "value":value,
                       "count":count, "rule":rule_name(card), "form":mask_name(shape)}),
            );
        }
        true
    }

    pub(crate) fn joker_turn(&mut self, i: usize) -> bool {
        if !self.joker_intent(i) {
            return false;
        }
        let name = self.units[i].next_move.clone();
        let from = self.units[i].feet();
        self.emit("move", Some(i), None, from, json!({"move":name}));
        self.units[i].times += 1;
        self.units[i].previous.clone_from(&name);
        self.mark(&name);
        match name.as_str() {
            "joker_rule" => {
                let rule = self.units[i].status("joker_next");
                self.joker_rules(rule, rule % 4 + 1);
            }
            "joker_wild" => {
                if let Some((suit, rank)) = self.joker_next_mask(i) {
                    let form = Some((suit, rank));
                    self.joker_mask(i, form);
                    self.effect(
                        "joker_wild",
                        i,
                        json!({"form":mask_name(form),"broken":false}),
                    );
                    *self.units[i]
                        .counters
                        .entry("joker_deals".into())
                        .or_default() += 1;
                    self.court_wild(i, suit, rank);
                    if self.units[i].alive() && self.units[i].feet() != from {
                        self.teleport(i, from);
                    }
                }
            }
            "joker_juggle" => self.joker_juggle(i),
            _ => (),
        }
        self.units[i].warnings.clear();
        self.units[i].shadows.clear();
        self.settle();
        true
    }

    fn joker_juggle(&mut self, i: usize) {
        let balls = self.units[i].shadows.clone();
        let spec = &self.data.expedition.as_ref().unwrap().jokers.spec;
        let interval = spec.ball_interval;
        let m = &self.data.monsters[&self.units[i].kind].moves[1];
        let damage = m.damage;
        let radius = m.radius
            * if self.units[i].status("joker_rule") == 3 {
                2.
            } else {
                1.
            };
        for (ball, p) in balls.into_iter().enumerate() {
            self.tick += interval;
            let target = (0..self.seats)
                .filter(|&j| self.units[j].alive() && self.units[j].rect().gap(p) <= radius)
                .min_by(|&j, &k| {
                    distance(p, self.units[j].feet()).total_cmp(&distance(p, self.units[k].feet()))
                });
            self.emit(
                "joker_juggle",
                Some(i),
                target,
                p,
                json!({"ball":ball+1,"radius":radius,"from":self.units[i].feet(),
                       "start":self.tick-interval}),
            );
            if let Some(j) = target {
                self.hurt(j, damage, p);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(crowns: u8) -> Game {
        let pool = ExpeditionPool::load("suits", &[])
            .unwrap()
            .with_boss_rule("none")
            .unwrap();
        let mut g = Game::new(pool.draw(43).unwrap(), false, 3, 43);
        let e = g.data.expedition.as_mut().unwrap();
        e.position = e.route.len() - 1;
        e.lane = 0;
        e.deck.crowns = crowns;
        e.draft.opening = false;
        e.choice.clear();
        let stage = e.node().map.clone().unwrap();
        *g.data.dungeon.stages.last_mut().unwrap() = e.card_stage(stage, 3).unwrap();
        g.stage = g.data.dungeon.stages.len() - 1;
        g.options.clear();
        g.reset_stage();
        assert_eq!(g.map().name, "last_laugh");
        g.start_action();
        g
    }

    #[test]
    fn double_hits_share_the_lock_and_the_last_target_needs_a_fresh_shot() {
        let mut g = table(15);
        let (a, b) = g.joker_pair().unwrap();
        let max = g.units[a].hp_max;
        let mut speed = g.units[a].speed;
        let mut saturation = 1.;
        assert_eq!(g.units[a].status("segments"), 3);
        assert_eq!(g.units[b].hp, max);
        for phase in 2..=3 {
            let (active, plain) = g.joker_pair().unwrap();
            let from = g.units[active].feet();
            let to = g.units[plain].feet();
            g.start_action();
            g.hurt(active, 1e6, from);
            assert_eq!(g.joker_pair(), Some((plain, active)));
            assert_eq!(g.units[plain].feet(), from);
            assert_eq!(g.units[active].feet(), to);
            assert_eq!(g.units[plain].status("immediate"), 1);
            assert_eq!(g.units[active].status("immediate"), 0);
            // A transformed partner can be hit by the same explosion.
            g.joker_mask(active, Some((1, 12)));
            g.hurt(active, 1e6, to);
            g.hurt(plain, 1e6, from);
            for j in [a, b] {
                assert_eq!(g.units[j].hp, max * (4 - phase) / 3);
                assert_eq!(g.units[j].status("phase"), i64::from(phase));
                assert!(g.units[j].speed > speed);
            }
            speed = g.units[a].speed;
            let view = g.joker_view();
            let now = view["saturation"].as_f64().unwrap();
            assert!(now < saturation);
            assert_eq!(view["warning_saturation"], 1.);
            saturation = now;
        }
        g.start_action();
        let nose = g.joker_nose(a);
        g.hurt(a, 1e6, nose);
        assert_eq!(g.joker_view()["nose"], json!(nose));
        assert_eq!(g.joker_view()["saturation"], 0.);
        g.hurt(a, 1e6, nose);
        assert_eq!((g.units[a].hp, g.units[b].hp), (1, 1));
        g.start_action();
        g.hurt(a, 1e6, g.units[a].feet());
        assert!(!g.cleared());
        g.pellet(a, 1., nose);
        assert!(g.cleared());
        assert_eq!(g.joker_view()["saturation"], 1.);
        assert!([a, b].iter().all(|&i| g.units[i].state == "down"));
        assert!(
            g.events
                .iter()
                .any(|v| v["kind"] == "joker_last" && v["cards"] == 54)
        );
    }

    #[test]
    fn an_exchanged_healing_shell_cannot_shield_the_last_nose() {
        let mut g = table(15);
        let (a, b) = g.joker_pair().unwrap();
        g.current = 0;
        for i in [a, b] {
            g.units[i].hp = 2;
            g.status(i, "phase", 3);
        }
        g.joker_rules(4, 1);
        g.data.expedition.as_mut().unwrap().add("ward", 350);
        g.units[0].x = g.units[a].x + 1.7;
        g.units[0].y = g.units[a].y + 0.6;
        g.units[0].facing = Facing::Left;
        g.units[0].items.push("heal".into());
        g.start_action();
        g.fire(0, 95, false);
        assert!(!g.joker_exchange());
        for i in [a, b] {
            assert_eq!((g.units[i].hp, g.units[i].shield), (1, 0));
        }
        g.start_action();
        g.hurt(a, 1., g.joker_nose(a));
        assert_eq!(g.units[b].hp, 0);
    }

    #[test]
    fn rule_preview_applies_once_and_exchange_operates_in_both_directions() {
        let mut g = table(15);
        let (a, b) = g.joker_pair().unwrap();
        g.current = a;
        let r = g.r().clone();
        g.joker_rules(0, 1);
        for card in 1..=4 {
            let preview = g.joker_view()["next_rule"].clone();
            g.monster_turn();
            assert_eq!(g.joker_view()["rule"], preview);
            assert_eq!(
                g.r().wind_factor,
                if card == 1 {
                    -r.wind_factor
                } else {
                    r.wind_factor
                }
            );
            assert_eq!(
                g.r().gravity,
                if card == 2 {
                    r.gravity * 0.5
                } else {
                    r.gravity
                }
            );
            assert_eq!(g.r().blast, if card == 3 { r.blast * 2. } else { r.blast });
            assert_eq!(
                g.r().crater,
                if card == 3 { r.crater * 2. } else { r.crater }
            );
        }
        assert!(g.joker_exchange());
        g.units[0].hp -= 500;
        let start = g.units[0].hp;
        let points = g.incoming(a, 50.).round() as i32;
        g.hurt(0, 50., g.units[0].feet());
        assert_eq!(g.units[0].hp, start + points);
        g.heal(0, 50);
        assert_eq!(g.units[0].hp, start);
        g.current = 0;
        let hp = g.units[a].hp;
        g.heal(a, 100);
        g.hurt(a, 30., g.units[a].feet());
        assert_eq!((g.units[a].hp, g.units[b].hp), (hp - 70, hp - 70));
    }

    #[test]
    fn only_a_borrowed_mask_stops_a_shell_and_one_hit_breaks_it() {
        let mut g = table(0b1010);
        let (a, b) = g.joker_pair().unwrap();
        let stops = |g: &Game| {
            let p = g.joker_nose(b);
            matches!(
                trace(&g.ground, &g.units, &[], 0, p, p, g.r()),
                Some((_, Hit::Body(j))) if j == b
            )
        };
        let hp = g.units[a].hp;
        assert!(!stops(&g));
        g.hurt(b, 200., g.units[b].feet());
        assert_eq!(g.units[b].hp, hp);
        let mut forms = std::collections::BTreeSet::new();
        for _ in 0..6 {
            let expected = g.joker_view()["next_wild"].clone();
            g.current = b;
            g.start_action();
            g.monster_turn();
            assert!(stops(&g));
            assert_eq!(g.joker_view()["wild"], expected);
            let (suit, rank) = mask(&g.units[b]).unwrap();
            assert!(suit == 0 || suit == 2);
            forms.insert((suit, rank));
            g.current = 0;
            g.start_action();
            g.hurt(b, 10., g.units[b].feet());
            assert!(!stops(&g));
        }
        assert_eq!(forms.len(), 6);
        assert_eq!((g.units[a].hp, g.units[b].hp), (hp - 60, hp - 60));
    }

    #[test]
    fn four_crowns_leave_three_dodgeable_balls_and_no_mask() {
        let mut g = table(15);
        let (_, b) = g.joker_pair().unwrap();
        assert_eq!(g.units[b].next_move, "joker_juggle");
        assert_eq!(g.units[b].next_count, 3);
        assert_eq!(g.units[b].next_value, g.incoming(b, 80.).round() as i32);
        let targets = g.units[b].shadows.clone();
        assert_eq!(targets.len(), 3);
        g.units[0].x += 3.;
        g.current = b;
        g.intents();
        assert_eq!(g.units[b].shadows, targets);
        g.monster_turn();
        assert!(g.units[b].scenery());
        assert_eq!(g.joker_view()["wild"], "");
        let balls: Vec<_> = g
            .events
            .iter()
            .filter(|v| v["kind"] == "joker_juggle")
            .collect();
        assert_eq!(balls.len(), 3);
        for (event, target) in balls.iter().zip(targets) {
            assert_eq!(event["at"], json!(target));
        }
    }
}

impl Jokers {
    pub(super) fn public_copy(&self, v: &Value) -> Result<Self, String> {
        // Body positions, masks, bars and rule statuses are supplied by the
        // visible units. The caller already has the modified live physics.
        let mut spec = self.spec.clone();
        if !v.is_null() {
            let radius = v["nose_radius"]
                .as_f64()
                .filter(|r| (spec.body.width * 0.5..spec.nose_height).contains(r))
                .ok_or("invalid public joker nose radius")?;
            if spec.nose_radius != radius {
                Arc::make_mut(&mut spec).nose_radius = radius;
            }
        }
        Ok(Self {
            spec,
            converting: false,
        })
    }
}
