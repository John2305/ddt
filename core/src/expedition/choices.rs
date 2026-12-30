use super::*;

const ITEMS: [&str; 6] = ["double", "fork", "damage", "ice", "heal", "plane"];

impl Expedition {
    // Level rewards and loot are resolved before advancing along the route.
    fn next_offer(&mut self) -> Option<(&'static str, Vec<String>)> {
        if self.draft.toll {
            self.draft.toll = false;
            if !self.relics.is_empty() {
                return Some(("toll", self.relics.clone()));
            }
        }
        if self.pending > 0 {
            self.pending -= 1;
            let cards = self.draft_cards(false);
            if !cards.is_empty() {
                return Some(("card", cards));
            }
        }
        if self.reward || self.strata.redeem() {
            let relics = self.draft_relics();
            self.reward = false;
            if !relics.is_empty() {
                return Some(("relic", relics));
            }
        }
        self.route.get(self.position + 1).map(|row| {
            (
                "route",
                row.iter()
                    .filter(|n| self.path_open(n))
                    .map(|n| n.id.clone())
                    .collect(),
            )
        })
    }

    fn gain(&mut self, points: i64, clear: bool) -> i64 {
        let settings = &self.settings;
        self.points += points;
        // Repeatedly healing an easy room cannot buy the whole deck.
        let target = (self.points / settings.xp_unit)
            .min(settings.xp_cap)
            .max(if clear { settings.xp_for_room } else { 0 });
        let add = (target - self.gained).max(0);
        self.gained += add;
        self.xp += add;
        let levels = self.xp / settings.xp_per_level;
        self.xp %= settings.xp_per_level;
        self.level += levels;
        self.pending += levels as usize;
        levels
    }

    fn take_card(&mut self, p: &Perk) -> Option<String> {
        self.apply(p);
        self.cards.push(p.id.clone());
        let count = self.school_counts.entry(p.school.clone()).or_default();
        *count += 1;
        if *count == 3 {
            let major = self
                .catalog
                .cards
                .iter()
                .find(|q| q.major && q.school == p.school)?
                .clone();
            self.apply(&major);
            self.cards.push(major.id.clone());
            Some(major.id)
        } else {
            None
        }
    }

    fn upgrade(&mut self, id: &str) {
        match id {
            "double" => self.add("double_extra", 1),
            "fork" => self.add("fork_extra", 1),
            "ice" => self.add("ice_radius", self.settings.upgrade_ice),
            "heal" => self.add("ward", self.settings.upgrade_heal),
            "plane" => self.add("landing", self.settings.upgrade_landing),
            "damage" => self.add("power_extra", 1),
            _ => unreachable!("validated upgrade"),
        }
        self.upgrades.push(id.into());
    }
}

impl Game {
    pub(crate) fn expedition_xp(&mut self, action: &str, amount: i32) {
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        if amount <= 0 && action != "clear" {
            return;
        }
        let old = e.gained;
        let levels = e.gain(i64::from(amount), action == "clear");
        let add = e.gained - old;
        if add > 0 {
            let (level, xp, growth) = (e.level, e.xp, e.settings.growth * levels as i32);
            *self.counts.entry(format!("xp_{action}")).or_default() += add as usize;
            self.effect(
                "experience",
                self.current,
                json!({"reason":action,"amount":add,"xp":xp,"level":level}),
            );
            if growth > 0 {
                self.data.r.hp += growth;
                for i in 0..self.seats {
                    let u = &mut self.units[i];
                    u.hp_max += growth;
                    if u.alive() {
                        u.hp += growth;
                    }
                    self.effect(
                        "level_up",
                        i,
                        json!({"level":level,"hp":self.units[i].hp,"hp_max":self.units[i].hp_max}),
                    );
                }
            }
        }
    }

    pub(crate) fn expedition_clear(&mut self) {
        self.remember_pursuit();
        if self.data.expedition.as_ref().unwrap().node().kind != "escape" {
            self.expedition_xp("clear", 0);
        }
        self.signals.clear();
        self.notes.clear();
        let e = self.data.expedition.as_deref_mut().unwrap();
        if e.draft.wager {
            e.level += 1;
            e.pending += 1;
        }
        e.draft.toll = e.cursed("toll") && e.position == 4 && e.node().kind == "boss";
        e.complete_court();
        e.reward = matches!(e.node().kind.as_str(), "elite" | "boss" | "court");
        if e.position + 1 == e.route.len()
            && (e.theme == "suits" || self.stage + 1 == self.data.dungeon.stages.len())
            && (e.theme != "letters" || e.node().kind == "escape")
        {
            // The letters boss grants a reward before the final escape.
            e.pending = 0;
            if let Some(("relic", options)) = e.next_offer()
                && let Some(id) = options.first()
            {
                let p = e.catalog.relic(id).unwrap().clone();
                e.apply(&p);
                e.relics.push(id.clone());
                self.effect("relic", self.current, json!({"relic":id}));
            }
            self.result = Some(0);
            self.effect("result", self.current, json!({"winner":0}));
        } else {
            self.offer_expedition();
        }
    }

    fn expedition_prompt(&mut self, choice: &str, options: Vec<String>) {
        self.current = 0;
        self.step = 0;
        self.options = options;
        self.elapsed = 0.;
        let e = self.data.expedition.as_mut().unwrap();
        e.choice = choice.into();
        if matches!(choice, "card" | "relic") {
            for id in &self.options {
                *self.counts.entry(format!("offered_{id}")).or_default() += 1;
            }
        }
        // Statistics use the catalog ID. Every public path, including events,
        // uses the shuffled label until the party commits to a use.
        if choice == "card" {
            e.mask_offer(&mut self.options);
            if e.draft.rerolls > 0 && self.options.len() >= 2 {
                self.options.push("redraw".into());
            }
        }
        self.effect(
            "expedition_choice",
            0,
            json!({"choice":choice,"options":self.options}),
        );
    }

    pub(super) fn offer_expedition(&mut self) {
        let e = self.data.expedition.as_deref_mut().unwrap();
        if e.draft.opening && !e.reward && e.pending == 0 {
            e.draft.opening = false;
            if e.theme != "suits" {
                self.units.clear();
                self.reset_stage();
                return;
            }
        }
        let (kind, options) = self
            .data
            .expedition
            .as_mut()
            .unwrap()
            .next_offer()
            .expect("nonfinal room has a successor");
        self.expedition_prompt(kind, options)
    }

    pub(crate) fn expedition_choose(&mut self, id: String) -> Result<(), String> {
        let choice = self.data.expedition.as_ref().unwrap().choice.clone();
        self.effect("choose", 0, json!({"choice":choice,"option":id}));
        let e = self.data.expedition.as_deref_mut().unwrap();
        e.choice.clear();
        self.options.clear();
        match choice.as_str() {
            "route" => {
                e.draft.wager = false;
                e.draft.elite_curse.clear();
                if !e.route[e.position + 1]
                    .iter()
                    .any(|n| n.id == id && e.path_open(n))
                {
                    return Err("unavailable route".into());
                }
                e.position += 1;
                e.lane = e.route[e.position]
                    .iter()
                    .position(|n| n.id == id)
                    .ok_or("unknown node")?;
                e.history.push(id.clone());
                let node = e.node().clone();
                match node.kind.as_str() {
                    "rest" => {
                        let mut options = vec!["recover".to_owned()];
                        if e.upgrades.len() < ITEMS.len() {
                            options.push("upgrade".to_owned());
                        }
                        self.expedition_prompt("rest", options);
                    }
                    "event" => {
                        let pool = e.catalog.encounters.iter().map(|c| c.id.clone()).collect();
                        e.encounter = e.draw(pool, 1).remove(0);
                        let options = e
                            .catalog
                            .encounter(&e.encounter)
                            .unwrap()
                            .options
                            .iter()
                            .map(|p| p.id.clone())
                            .collect();
                        self.expedition_prompt("event", options);
                    }
                    "elite" if e.draw_hazard() => {
                        self.expedition_prompt("elite", vec!["plain".into(), "gamble".into()]);
                    }
                    _ => self.enter_battle()?,
                }
                return Ok(());
            }
            "elite" => {
                e.draft.wager = id == "gamble";
                if !e.draft.wager {
                    e.draft.elite_curse.clear();
                }
                return self.enter_battle();
            }
            "toll" => {
                e.pay_toll(&id)?;
                self.effect("relic_lost", 0, json!({"relic":id}));
            }
            "card" if id == "redraw" && e.draft.rerolls > 0 => {
                e.draft.rerolls -= 1;
                let cards = e.draft_cards(true);
                self.expedition_prompt("card", cards);
                return Ok(());
            }
            "rest" if id == "upgrade" => {
                let options = ITEMS
                    .iter()
                    .filter(|item| !e.upgrades.iter().any(|v| v == **item))
                    .map(|s| s.to_string())
                    .collect();
                self.expedition_prompt("upgrade", options);
                return Ok(());
            }
            "rest" => {
                let fraction = e.settings.rest;
                for i in 0..self.seats {
                    let a = &mut self.units[i];
                    if !a.alive() {
                        a.state = "alive".into();
                    }
                    a.hp = (a.hp + (fraction * a.hp_max as f64).round() as i32).clamp(1, a.hp_max);
                    self.effect("rest", i, json!({"hp":self.units[i].hp}));
                }
            }
            "upgrade" => {
                e.upgrade(&id);
                self.effect("upgrade", 0, json!({"item":id}));
            }
            "event" => {
                let p = e
                    .catalog
                    .encounter(&e.encounter)
                    .and_then(|v| v.options.iter().find(|p| p.id == id))
                    .ok_or("unknown event option")?
                    .clone();
                e.apply(&p);
                e.encounter.clear();
                self.mark(&format!("encounter_{id}"));
            }
            "card" if e.contents(&id).is_some() => {
                e.pending_perk = id;
                self.expedition_prompt("use", vec!["drink".into(), "throw".into()]);
                return Ok(());
            }
            "card" | "use" => {
                let label = std::mem::take(&mut e.pending_perk);
                let perk = if choice == "use" {
                    let p = e.contents(&label).ok_or("unknown mystery item")?.clone();
                    e.identified.insert(label.clone(), p.id.clone());
                    p
                } else {
                    e.catalog
                        .card(&id)
                        .ok_or("unknown expedition card")?
                        .clone()
                };
                let major = if choice == "use" && id == "throw" {
                    e.thrown.push(perk.id.clone());
                    None
                } else {
                    e.take_card(&perk)
                };
                if choice == "use" {
                    self.effect(
                        "identify",
                        0,
                        json!({"item":label,"card":perk.id,"method":id,
                        "title":perk.title,"description":perk.description,"school":perk.school}),
                    );
                    self.mark(&format!("{id}_{}", perk.id));
                }
                if let Some(major) = major {
                    self.effect("major", 0, json!({"card":major,"school":perk.school}));
                    self.mark(&format!("major_{}", perk.school));
                }
                self.mark(&format!("picked_{}", perk.id));
            }
            "relic" => {
                let p = e.catalog.relic(&id).ok_or("unknown relic")?.clone();
                e.apply(&p);
                e.relics.push(id.clone());
                self.effect("relic", 0, json!({"relic":id}));
                self.mark(&format!("picked_{id}"));
            }
            _ => return Err("unknown expedition choice".into()),
        }
        self.offer_expedition();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        draft::arena(Data::expedition(43, "letters", &[]).unwrap(), false, 1, 43)
    }

    #[test]
    fn unknown_items_cannot_be_identified_from_an_offer_or_the_use_prompt() {
        let mut g = game();
        let ids = [
            "letters_potion_tar",
            "letters_potion_numb",
            "letters_scroll_owl",
        ];
        g.expedition_prompt("card", ids.map(String::from).to_vec());
        let label = g.options[0].clone();
        assert!(label.starts_with("potion_"));
        assert!(g.options[2].starts_with("scroll_"));
        let view = g.expedition_view();
        for (index, id) in ids.iter().enumerate() {
            let item = &view["perks"][index];
            assert_eq!(item["id"], g.options[index]);
            assert_eq!(item["identified"], false);
            assert!(!g.options[index].chars().any(|c| c.is_ascii_digit()));
            assert!(item.get("school").is_none() && item.get("effects").is_none());
            assert!(!view.to_string().contains(*id));
            assert!(!json!(g.events).to_string().contains(*id));
            assert_eq!(g.counts[&format!("offered_{id}")], 1);
        }
        g.choose(0).unwrap();
        let prompt = g.expedition_view();
        assert_eq!(prompt["choice"], "use");
        assert_eq!(g.options, ["drink", "throw"]);
        assert_eq!(prompt["mystery"]["id"], label);
        assert!(prompt["mystery"].get("school").is_none());
        assert!(prompt["mystery"].get("effects").is_none());
        assert!(!prompt.to_string().contains(ids[0]));
        assert!(!json!(g.events).to_string().contains(ids[0]));
        g.choose(0).unwrap();
        let after = g.expedition_view();
        assert_eq!(after["identified"][label.as_str()], ids[0]);
        assert_eq!(after["journal"][0]["card"], ids[0]);
        assert_eq!(after["journal"][0]["school"], "flight");
        let tar = g
            .data
            .expedition
            .as_ref()
            .unwrap()
            .catalog
            .card(ids[0])
            .unwrap();
        assert!(tar.effects["stamina"] < 0);
        assert_eq!(after["effects"]["stamina"], tar.effects["stamina"]);
        assert_eq!(after["school_counts"]["flight"], 1);
        assert_eq!(g.counts["picked_letters_potion_tar"], 1);
        assert!(after["mystery"].is_null());
    }

    #[test]
    fn throwing_identifies_the_color_and_does_not_consume_a_boss_phase() {
        let mut g = game();
        let id = "letters_potion_numb";
        g.expedition_prompt("card", vec![id.into()]);
        let label = g.options[0].clone();
        g.choose(0).unwrap();
        g.choose(1).unwrap();
        let run = g.data.expedition.as_ref().unwrap();
        assert_eq!(run.thrown, [id]);
        assert!(run.cards.is_empty() && run.effects.is_empty());
        let mut boss = g.units[1].clone();
        boss.boss = true;
        boss.id = "test_boss".into();
        boss.hp = 1;
        boss.statuses.insert("phase".into(), 1);
        let i = g.units.len();
        g.units.push(boss);
        g.throw_bottles();
        g.throw_bottles();
        assert_eq!(g.units[i].hp, 1);
        assert_eq!(g.units[i].status("phase"), 1);
        assert_eq!(g.units[i].status("attack_pct"), -25);
        assert!(!g.units[i].frozen);
        let run = g.data.expedition.as_ref().unwrap();
        assert!(run.thrown.is_empty());
        assert_eq!(run.lights.len(), 1);
        g.expedition_prompt("card", vec![id.into()]);
        let known = g.expedition_view();
        assert_eq!(known["perks"][0]["id"], label);
        assert_eq!(known["perks"][0]["card"], id);
        let numb = g
            .data
            .expedition
            .as_ref()
            .unwrap()
            .catalog
            .card(id)
            .unwrap();
        assert_eq!(known["perks"][0]["effects"], json!(numb.effects));
        assert_eq!(known["perks"][0]["identified"], true);
    }

    #[test]
    fn thrown_scroll_waits_for_the_next_battle() {
        let mut g = game();
        g.expedition_prompt("card", vec!["letters_scroll_moth".into()]);
        g.choose(0).unwrap();
        assert_eq!(g.expedition_view()["mystery"]["form"], "scroll");
        g.choose(1).unwrap();
        assert_eq!(g.expedition_view()["choice"], "route");
        assert!(g.units.iter().all(|u| u.status("mark") == 0));
        g.choose(0).unwrap();
        assert_eq!(g.stage, 1);
        let marked = g.units[g.seats..]
            .iter()
            .filter(|u| u.status("mark") > 0)
            .count();
        assert_eq!(marked, 1);
        assert!(g.data.expedition.as_ref().unwrap().thrown.is_empty());
    }

    #[test]
    fn letters_boss_still_requires_the_escape() {
        let mut g = game();
        g.stage = 7;
        g.data.expedition.as_mut().unwrap().position = 11;
        assert_eq!(g.expedition_view()["kind"], "boss");
        g.expedition_clear();
        assert!(g.result.is_none());
        assert!(!g.data.expedition.as_ref().unwrap().chase.is_empty());
        for _ in 0..10 {
            if !g.selecting() {
                break;
            }
            g.choose(0).unwrap();
        }
        assert_eq!(g.stage, 8);
        assert_eq!(g.expedition_view()["kind"], "escape");
        assert_eq!(g.expedition_view()["carrier"], "p0");
        assert!(g.result.is_none());
        g.units[0].x = g.data.expedition.as_ref().unwrap().settings.escape_x;
        g.expedition_gate();
        g.expedition_clear();
        assert_eq!(g.result, Some(0));
    }
}
