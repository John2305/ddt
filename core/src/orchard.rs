//! Checkpoints and the shared life pool. A downed player keeps their
//! initiative slot so that even a party wipe cannot strand a live run.
use crate::*;

impl Game {
    pub fn retries(&self) -> bool {
        !self.duel && self.map().fail == "lives"
    }
    pub(crate) fn reached_door(&self) -> bool {
        !self.duel && self.map().clear == "reach" && self.goal("reach") >= self.map().required
    }
    pub fn pit_markers(&self) -> Vec<Point> {
        let params = &self.map().params;
        let Some(&y) = params.get("pit_y") else {
            return vec![];
        };
        ["pit_left", "pit_right"]
            .iter()
            .filter_map(|&key| params.get(key).map(|&x| [x, y]))
            .collect()
    }
    pub fn plane_power_limit(&self) -> i32 {
        self.map()
            .params
            .get("plane_max")
            .map_or(self.r().power[1], |n| *n as i32)
    }
    pub fn plane_locked(&self) -> bool {
        self.units[self.seats..]
            .iter()
            .any(|u| u.alive() && u.status("plane_lock") > 0)
    }
    pub(crate) fn checkpoint(&self, i: usize) -> Point {
        let a = &self.units[i];
        let flag = self
            .units
            .iter()
            .filter(|u| u.alive() && u.kind == "flag" && u.status("active") > 0)
            .min_by(|u, v| (u.x - a.x).abs().total_cmp(&(v.x - a.x).abs()));
        let mut x = flag.map_or(self.map().players[i], |u| u.x);
        let wall = self
            .units
            .iter()
            .find(|u| u.alive() && u.kind == "thorn_wall");
        let front = wall.map_or(0., |u| u.x + u.width * 0.5);
        if let Some(w) = wall
            && x <= front + a.width * 0.5
        {
            x = front + w.value("return_gap") as f64 / 1000.;
        }
        let span = self.ground.span();
        let cell = self.ground.cell;
        x = x.clamp(a.width * 0.5, span - a.width * 0.5);
        for crowded in [false, true] {
            for k in 0..=self.ground.width {
                for dx in [k as f64, -(k as f64)] {
                    let xx = x + dx * cell;
                    if xx < front + a.width * 0.5 || xx > span - a.width * 0.5 {
                        continue;
                    }
                    let Some(y) = self.ground.surface(xx, self.ground.top(), a.width) else {
                        continue;
                    };
                    let body = a.at(xx, y);
                    if self.ground.free(body)
                        && !self.units.iter().any(|u| {
                            u.alive()
                                && (matches!(
                                    u.kind.as_str(),
                                    "spike" | "fruit_down" | "flag_false"
                                ) && (u.x - xx).abs()
                                    <= u.value("trigger_radius") as f64 / 1000. + self.r().cell
                                    || !u.passable
                                        && (!crowded || !u.human())
                                        && body.overlaps(u.rect()))
                        })
                    {
                        return [xx, y];
                    }
                }
            }
        }
        [
            x,
            self.ground
                .surface(x, self.ground.top(), a.width)
                .unwrap_or(0.),
        ]
    }
    pub(crate) fn respawn(&mut self, i: usize) {
        let pos = self.checkpoint(i);
        let u = &mut self.units[i];
        [u.x, u.y] = pos;
        u.state = "alive".into();
        u.hp = u.hp_max;
        u.bonus = 0.;
        u.extra = 0.;
        u.shield = 0;
        u.statuses.clear();
        u.thaw_guard = false;
        u.plane_wait = 0;
        self.mark("checkpoint_revive");
        self.effect(
            "revive",
            i,
            json!({"unit":"player","hp":self.units[i].hp,"checkpoint":true}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(n: usize) -> Game {
        let mut g = Game::new(Data::load("orchard").unwrap(), false, n, 412);
        while g.selecting() {
            g.choose(0).unwrap()
        }
        g
    }
    fn idx(g: &Game, kind: &str) -> usize {
        g.units.iter().position(|u| u.kind == kind).unwrap()
    }

    #[test]
    fn the_wall_crosses_the_start_and_the_party_can_return_together() {
        let mut g = run(3);
        let warning = g.units[idx(&g, "thorn_wall")].shadows[0];
        for j in 0..3 {
            g.units[j].x = 2.;
            g.act(&Action::Skip).unwrap()
        }
        assert_eq!(g.goal("lives"), 3);
        assert_eq!(g.progress()["lost"], 3);
        assert_eq!(g.progress()["limit"], 12);
        assert_eq!(g.units[idx(&g, "flag")].status("covered"), 1);
        assert_eq!(g.counts["wall_step"], 1);
        let next = g.current;
        assert_eq!(g.units[next].hp, g.units[next].hp_max);
        let x = g.units[next].x;
        // A trap can obstruct the exact three-unit return point.
        let w = &g.units[idx(&g, "thorn_wall")];
        let target = w.x + w.width * 0.5 + 3.;
        assert!((warning[0] - (target - 3.)).abs() < 1e-6);
        assert!((x - target).abs() <= 1. && (x - 5.1).abs() > 0.5 && (x - 6.).abs() > 0.44);
        for j in g.seats..g.units.len() {
            if matches!(g.units[j].kind.as_str(), "fruit_down" | "spike") {
                g.down(j)
            }
        }
        assert!((g.checkpoint(next)[0] - target).abs() < 1e-6);
        assert!(g.ground.free(g.units[next].rect()));
        assert_eq!(g.units.iter().filter(|u| u.state == "respawn").count(), 2);
        assert!(!g.failed());
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "revive" && e["checkpoint"] == true)
        );
    }
    #[test]
    fn shared_lives_follow_the_party_size_when_entering_a_later_room_directly() {
        for n in 1..=3 {
            let full = run(n);
            assert_eq!(full.progress()["limit"], [4, 7, 12][n - 1]);
            for stage in 1..=3 {
                let mut d = Data::load_difficulty("orchard", true).unwrap();
                d.isolate(stage).unwrap();
                let mut g = Game::new(d.clone(), false, n, 1234);
                assert_eq!(g.progress()["limit"], full.progress()["limit"]);
                g.reload(d);
                assert_eq!(g.map().limit, full.map().limit);
            }
        }
    }
    #[test]
    fn door_runs_once_and_the_last_death_across_rooms_ends_the_run() {
        let mut g = run(1);
        let limit = g.map().limit;
        g.add_goal("lives", limit - 1);
        g.teleport(0, [24.95, 3.]);
        let door = idx(&g, "door");
        g.pass(0, g.units[0].feet());
        assert_eq!(g.units[door].status("ran"), 1);
        assert!((g.units[door].x - 28.9).abs() < 1e-6);
        g.act(&Action::Walk { dx: 4. }).unwrap();
        assert_eq!(g.counts["door_run"], 1);
        assert_eq!(g.counts["door_reached"], 1);
        assert_eq!(g.stage, 1);
        assert_eq!(g.goal("lives"), limit - 1);
        g.choose(0).unwrap();
        let boss = idx(&g, "crown");
        g.down(boss);
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.stage, 2);
        g.choose(0).unwrap();
        assert_eq!(g.goal("lives"), limit - 1);
        g.down(0);
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.result, Some(1));
        assert_eq!(g.goal("lives"), limit);
        assert!(!g.units[0].alive());
    }
    #[test]
    fn the_nearest_lit_flag_is_shared_and_a_false_flag_bites_only_once() {
        let mut g = run(2);
        let false_flag = idx(&g, "flag_false");
        assert_eq!(g.units[false_flag].status("against_wind"), 1);
        g.teleport(0, [10.7, 3.]);
        g.pass(0, [10.7, 3.]);
        assert_eq!(g.counts["checkpoint"], 1);
        g.teleport(1, [12.65, 3.]);
        g.pass(1, [12.65, 3.]);
        assert_eq!(g.units[1].state, "respawn");
        assert!(!g.units[false_flag].alive());
        g.act(&Action::Skip).unwrap();
        assert_eq!(g.current, 1);
        assert!((g.units[1].x - 10.7).abs() < 1.);
        g.teleport(1, [12.65, 3.]);
        g.pass(1, [12.65, 3.]);
        assert_eq!(g.goal("lives"), 1);
        assert!(g.units[1].alive());
    }
    #[test]
    fn shoot_down_fruit_or_lose_a_life_and_reveal_spikes_only_on_contact() {
        let mut g = run(2);
        g.teleport(0, [3.5, 3.]);
        let fruit = idx(&g, "fruit_down");
        let spike = idx(&g, "spike");
        assert!(!g.units[spike].visible());
        g.act(&Action::Walk { dx: 1.5 }).unwrap();
        assert_eq!(g.counts["hit_fruit_down"], 1);
        assert!(!g.units[fruit].alive());
        assert!(!g.units[spike].visible());
        g.teleport(1, [5.4, 3.]);
        g.act(&Action::Walk { dx: 0.4 }).unwrap();
        assert!(g.units[spike].visible());
        assert!(g.events.iter().any(|e| e["kind"] == "reveal"
            && e["unit"] == "spike"
            && e["spec"]["model"] == "spike"));
        assert_eq!(g.counts["hit_spike"], 1);
        assert_eq!(g.counts["spike_reveal"], 1);
        let mut g = run(1);
        g.act(&Action::Walk { dx: 0.9 }).unwrap();
        g.wind = 0.;
        g.act(&Action::Shoot {
            facing: Facing::Right,
            angle: 67,
            power: 40,
        })
        .unwrap();
        assert_eq!(g.counts["fruit_shot"], 1);
        assert_eq!(g.goal("lives"), 0);
    }
    #[test]
    fn fly_from_a_new_checkpoint_to_the_false_flag_and_return() {
        let mut g = run(1);
        let plane = |g: &Game, target: f64| {
            for power in 10..=g.plane_power_limit() {
                for angle in (32..=65).step_by(3) {
                    let a = g.actor();
                    let mut f = Flight::new(
                        g.r(),
                        [a.x, a.y + g.r().origin],
                        1.,
                        angle as f64,
                        power as f64,
                        a.wind(g.r(), g.wind),
                    );
                    let hit = loop {
                        let from = f.p;
                        let to = f.advance();
                        if let Some((p, _)) =
                            trace(&g.ground, &g.units, &[], g.current, from, to, g.r())
                        {
                            break p;
                        }
                    };
                    if (hit[0] - target).abs() < 0.16 {
                        return Action::Plane {
                            facing: Facing::Right,
                            angle,
                            power,
                        };
                    }
                }
            }
            panic!("no safe flight to {target}");
        };
        g.act(&Action::Walk { dx: 0.9 }).unwrap();
        g.act(&Action::Shoot {
            facing: Facing::Right,
            angle: 67,
            power: 40,
        })
        .unwrap();
        assert_eq!(g.goal("lives"), 0);
        g.act(&plane(&g, 8.)).unwrap();
        g.act(&Action::Walk { dx: 3.5 }).unwrap();
        assert_eq!(g.counts.get("checkpoint"), Some(&1));
        assert_eq!(g.counts.get("hit_spike"), Some(&1));
        assert!((g.actor().x - 10.7).abs() < 1e-6);
        g.act(&plane(&g, 12.65)).unwrap();
        assert_eq!(g.counts.get("hit_flag_false"), Some(&1));
        assert_eq!(g.goal("lives"), 2);
        assert_eq!(g.actor().hp, g.actor().hp_max);
        assert!((g.actor().x - 10.7).abs() < 1e-6);
    }
    #[test]
    fn waiting_cannot_cut_off_the_exit_or_respawn_inside_the_wall() {
        let mut g = run(1);
        // Let a solo tester spend the full party budget to inspect the
        // wall at its end stop; the normal solo pool runs out sooner.
        g.data.dungeon.stages[0].limit = 12;
        for _ in 0..18 {
            g.act(&Action::Skip).unwrap();
        }
        assert!(g.result.is_none());
        let w = idx(&g, "thorn_wall");
        assert!(g.actor().x - g.actor().width * 0.5 > g.units[w].x + g.units[w].width * 0.5);
        let door = idx(&g, "door");
        assert!(g.units[w].x + g.units[w].width * 0.5 < g.units[door].x - 1.5);
        g.down(0);
        g.act(&Action::Skip).unwrap();
        assert!(g.ground.free(g.actor().rect()));
        g.act(&Action::Walk { dx: 4.5 }).unwrap();
        assert_eq!(g.stage, 1);
        assert_eq!(g.counts["door_run"], 1);
    }
    #[test]
    fn capped_plane_crosses_ground_fruit_and_stops_where_it_was_hit() {
        let mut g = run(2);
        g.teleport(0, [7.7, 3.]);
        g.wind = 0.;
        let plane = |power| Action::Plane {
            facing: Facing::Right,
            angle: 45,
            power,
        };
        assert_eq!(g.plane_power_limit(), 40);
        assert_eq!(g.act(&plane(41)).unwrap_err(), "plane_power");
        assert_eq!(
            g.units[0].plane_left,
            g.r().plane_limit + g.units[0].bonus(g.r(), "planes") as i32
        );
        let mut saved = g.clone();
        saved.units[0].boosts = vec!["stubborn".into()];
        let safe = saved.checkpoint(0);
        saved.act(&plane(40)).unwrap();
        assert_eq!(saved.units[0].feet(), safe);
        assert_eq!(saved.goal("lives"), 0);
        assert_eq!(saved.units[0].hp, 1);
        assert!(
            saved
                .events
                .iter()
                .any(|e| e["kind"] == "land" && e["aborted"] == true)
        );
        g.act(&plane(40)).unwrap();
        assert_eq!(g.counts["hit_fruit_up"], 1);
        assert_eq!(g.units[0].state, "respawn");
        let point = *g.motion.paths[0].points.last().unwrap();
        assert_eq!(point, g.units[0].feet());
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "land" && e["aborted"] == true)
        );
        assert_eq!(g.current, 1);
    }
}
