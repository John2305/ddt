use crate::enemies::Phase;
use crate::*;
impl Game {
    pub fn goal(&self, key: &str) -> i64 {
        self.goals.get(key).copied().unwrap_or_default()
    }
    pub(crate) fn add_goal(&mut self, key: &str, n: i64) {
        *self.goals.entry(key.into()).or_default() += n;
    }
    pub(crate) fn end_activation(&mut self, i: usize) {
        if self.reached_door() {
            return;
        }
        self.notify(Phase::OtherEnd(i), Some(i));
        if self.duel {
            return;
        }
        if i < self.seats {
            self.acted[i] = true
        }
        if self.units[..self.seats]
            .iter()
            .enumerate()
            .all(|(n, u)| (!self.retries() && !u.alive()) || self.acted[n])
            && (self.retries() || self.units[..self.seats].iter().any(Unit::alive))
        {
            self.notify(Phase::Round, None);
            self.acted.fill(false);
            self.round += 1;
            for wave in self.map().waves.clone() {
                let repeats = wave.repeats[self.seats - 1];
                if self.round >= wave.start
                    && (self.round - wave.start).is_multiple_of(wave.every)
                    && (repeats < 0 || (self.round - wave.start) / wave.every < repeats as usize)
                {
                    for x in wave.x {
                        self.spawn(&wave.kind, x, String::new());
                        if repeats > 0 {
                            self.add_goal("pending", -1);
                        }
                        self.mark("reinforcement");
                    }
                }
            }
        }
    }
    fn objective(&self) -> (i64, i64) {
        if self.duel {
            return (i64::from(self.units.iter().any(|u| !u.alive())), 1);
        }
        let s = self.map();
        let units = &self.units[self.seats..];
        let goals = units.iter().filter(|a| s.targets.contains(&a.id));
        match s.clear.as_str() {
            "all" | "empty" => {
                let foes = units.iter().filter(|a| a.role == "monster");
                let n = foes.clone().count() as i64;
                let remaining = self.goal("pending");
                (
                    foes.filter(|a| !a.alive() && (s.clear == "empty" || a.state != "escaped"))
                        .count() as i64,
                    n + remaining,
                )
            }
            "together" => (
                goals.filter(|a| !a.alive()).count() as i64,
                s.targets.len() as i64,
            ),
            "full" => (
                goals.clone().map(|a| a.hp as i64).sum(),
                goals.map(|a| a.hp_max as i64).sum(),
            ),
            "ram" | "reach" => (self.goal(&s.clear), s.required),
            id => (i64::from(units.iter().any(|u| u.id == id && !u.alive())), 1),
        }
    }
    pub fn progress(&self) -> Value {
        let (done, total) = self.objective();
        let s = self.map();
        let mut v = json!({"hard":self.data.hard,"goal":if self.duel{"duel"}else{&s.clear},"done":done,"total":total,
        "fail":s.fail,"lost":self.goal(&s.fail),"limit":s.limit,"round":self.round,"counts":self.goals,"plane_power":self.plane_power_limit(),"plane_locked":self.plane_locked(),"pits":self.pit_markers()});
        if self.data.expedition.is_some() {
            v["expedition"] = self.expedition_view();
        }
        v
    }
    pub(crate) fn failed(&self) -> bool {
        let s = self.map();
        (!self.retries() && !self.units[..self.seats].iter().any(Unit::alive))
            || (s.limit > 0 && self.goal(&s.fail) >= s.limit)
    }
    pub(crate) fn cleared(&self) -> bool {
        let (done, total) = self.objective();
        done >= total
    }
}
