use super::*;

#[derive(Clone, Debug)]
pub(super) struct Draft {
    pub(super) opening: bool,
    pub(super) rerolls: usize,
    pub(super) elite_curse: String,
    pub(super) wager: bool,
    pub(super) toll: bool,
    last: Vec<String>,
    dry: usize,
}

impl Draft {
    pub(super) fn new(rerolls: usize) -> Self {
        Self {
            opening: true,
            rerolls,
            elite_curse: String::new(),
            wager: false,
            toll: false,
            last: vec![],
            dry: 0,
        }
    }
}

impl Expedition {
    fn roll(&mut self, n: usize) -> usize {
        self.rng = self.rng.wrapping_add(0x9e3779b97f4a7c15);
        (crate::mix(self.rng) % n as u64) as usize
    }

    // Rerolls remove the previous offer before drawing, never the whole school.
    pub(super) fn draft_cards(&mut self, reroll: bool) -> Vec<String> {
        let elite = self.node().kind == "elite";
        let amount = if self.cursed("narrow") { 2 } else { 3 };
        let mut buckets: [Vec<String>; 3] = Default::default();
        for p in &self.catalog.cards {
            if p.major
                || !self.schools.contains(&p.school)
                || self.cards.contains(&p.id)
                || (reroll && self.draft.last.contains(&p.id))
            {
                continue;
            }
            let rank = match p.rarity.as_str() {
                "uncommon" => 1,
                "rare" => 2,
                _ => 0,
            };
            buckets[rank].push(p.id.clone());
        }
        let rare = if elite {
            self.settings.elite_rare
        } else {
            self.settings.rare
        };
        let mut picked = Vec::with_capacity(amount);
        let mut found = false;
        for n in 0..amount {
            let roll = self.roll(100);
            let rank = if (self.draft.dry >= self.settings.pity && n == 0) || roll < rare {
                2
            } else if roll < rare + self.settings.uncommon {
                1
            } else {
                0
            };
            let Some(rank) = [rank, 0, 1, 2]
                .into_iter()
                .find(|&j| !buckets[j].is_empty())
            else {
                break;
            };
            let i = self.roll(buckets[rank].len());
            picked.push(buckets[rank].swap_remove(i));
            found |= rank == 2;
        }
        self.draft.dry = if found { 0 } else { self.draft.dry + 1 };
        self.draft.last = picked.clone();
        picked
    }

    pub(super) fn draft_relics(&mut self) -> Vec<String> {
        let short = self.cursed("narrow")
            || (self.reward && self.node().kind == "elite" && !self.draft.wager);
        let n = if short { 2 } else { 3 };
        let candidates = self
            .catalog
            .relics
            .iter()
            .filter(|p| !self.relics.contains(&p.id) && (!self.draft.opening || !p.risky))
            .map(|p| p.id.clone())
            .collect();
        if !self.draft.opening {
            return self.draw(candidates, n);
        }
        let risky = self
            .catalog
            .relics
            .iter()
            .filter(|p| p.risky)
            .map(|p| p.id.clone())
            .collect();
        let mut offer = self.draw(candidates, n - 1);
        offer.extend(self.draw(risky, 1));
        offer
    }

    pub(super) fn draw_hazard(&mut self) -> bool {
        let ids = self
            .settings
            .hazards
            .iter()
            .filter(|id| !self.cursed(id))
            .cloned()
            .collect();
        let Some(curse) = self.draw(ids, 1).pop() else {
            return false;
        };
        self.draft.elite_curse = curse;
        true
    }

    pub(super) fn pay_toll(&mut self, id: &str) -> Result<(), String> {
        let index = self
            .relics
            .iter()
            .position(|i| i == id)
            .ok_or("unknown relic")?;
        let perk = self.catalog.relic(id).ok_or("unknown relic")?.clone();
        self.relics.remove(index);
        for (k, &n) in &perk.effects {
            if matches!(k.as_str(), "lob" | "wild" | "reverse") {
                let best = self
                    .cards
                    .iter()
                    .filter_map(|c| self.catalog.card(c))
                    .chain(self.relics.iter().filter_map(|r| self.catalog.relic(r)))
                    .filter_map(|p| p.effects.get(k))
                    .copied()
                    .max()
                    .unwrap_or(0);
                self.effects.insert(k.clone(), best);
            } else {
                self.add(k, -n);
            }
        }
        self.effects.retain(|_, v| *v != 0);
        Ok(())
    }
}

impl Game {
    // Opening choices precede all initiative rolls and enemy spawns.
    pub(crate) fn opening_draft(&mut self) -> bool {
        let Some(e) = self
            .data
            .expedition
            .as_deref_mut()
            .filter(|e| e.draft.opening)
        else {
            return false;
        };
        e.level = 1;
        e.pending = 1;
        e.reward = true;
        self.initializing = false;
        self.offer_expedition();
        true
    }

    pub(super) fn enter_battle(&mut self) -> Result<(), String> {
        let e = self.data.expedition.as_mut().unwrap();
        let stage = e.node().map.clone().ok_or("missing battle")?;
        let stage = if e.theme == "suits" {
            let map = e.card_stage(stage, self.seats)?;
            if e.position > 1 {
                self.stage += 1;
            } else {
                self.units.clear();
            }
            if e.node().kind == "boss" {
                self.data.dungeon.stages.truncate(self.stage + 1);
            }
            map
        } else {
            self.stage += 1;
            stage
        };
        self.data.dungeon.stages[self.stage] = stage;
        self.reset_stage();
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn arena(mut data: Data, duel: bool, seats: usize, seed: u64) -> Game {
    data.expedition.as_mut().unwrap().draft.opening = false;
    Game::new(data, duel, seats, seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_opening_draft_finishes_before_spawn_and_uses_exactly_two_redraws() {
        let mut g = Game::new(Data::expedition(74, "jungle", &[]).unwrap(), false, 3, 74);
        for remaining in (0..=2).rev() {
            assert!(g.selecting());
            assert_eq!(g.units.len(), 3);
            let v = g.expedition_view();
            assert_eq!(v["choice"], "card");
            assert_eq!(v["rerolls"], remaining);
            assert_eq!(v["level"], 1);
            if remaining > 0 {
                let first = g.options[..3].to_vec();
                assert_eq!(g.options.last().unwrap(), "redraw");
                g.choose(3).unwrap();
                assert!(first.iter().all(|id| !g.options.contains(id)));
            }
        }
        assert_eq!(g.options.len(), 3);
        g.choose(0).unwrap();
        let v = g.expedition_view();
        assert_eq!(v["choice"], "relic");
        let offers = v["perks"].as_array().unwrap();
        assert_eq!(offers.len(), 3);
        assert_eq!(offers.iter().filter(|o| o["risky"] == true).count(), 1);
        g.choose(0).unwrap();
        assert!(!g.selecting());
        assert_eq!(g.counts["played_1"], 1);
        assert!(g.units.len() > 3);
        assert!(g.units[..3].iter().all(|u| u.hp == u.hp_max));
    }

    #[test]
    fn a_fourth_offer_guarantees_a_rare_and_a_curse_can_narrow_it() {
        let pool = ExpeditionPool::load("mixed", &["narrow".into(), "wither".into()]).unwrap();
        for seed in 0..40 {
            let mut e = pool.draw(seed).unwrap().expedition.unwrap();
            assert_eq!(e.schools.len(), 4);
            assert!(e.schools.iter().all(|s| s != "heal"));
            e.draft.dry = 3;
            let cards = e.draft_cards(false);
            assert_eq!(cards.len(), 2);
            assert!(
                cards
                    .iter()
                    .any(|id| e.catalog.card(id).unwrap().rarity == "rare")
            );
            assert_eq!(e.draft.dry, 0);
            let relics = e.draft_relics();
            assert_eq!(relics.len(), 2);
            assert!(e.catalog.relic(&relics[1]).unwrap().risky);
        }
    }

    #[test]
    fn elite_wager_is_local_and_a_toll_removes_only_the_chosen_relic() {
        let mut g = arena(Data::expedition(74, "jungle", &[]).unwrap(), false, 3, 74);
        {
            let e = g.data.expedition.as_deref_mut().unwrap();
            e.position = 1;
            e.lane = 0;
            let a = e.catalog.relic("ballast").unwrap().clone();
            e.apply(&a);
            e.relics.push(a.id.clone());
            e.pay_toll(&a.id).unwrap();
            assert!(e.relics.is_empty() && e.effects.is_empty());
        }
        g.stage = 1;
        g.offer_expedition();
        g.choose(1).unwrap();
        assert_eq!(g.options, ["plain", "gamble"]);
        let hazard = g.expedition_view()["elite_curse"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(!g.cursed(&hazard));
        g.choose(1).unwrap();
        assert!(g.cursed(&hazard));
        assert_eq!(g.stage, 2);
        g.expedition_clear();
        let e = g.data.expedition.as_ref().unwrap();
        assert!(e.level >= 2);
        for _ in 0..8 {
            let kind = g.expedition_view()["choice"].as_str().unwrap().to_owned();
            if kind == "relic" {
                assert_eq!(g.options.len(), 3);
            }
            g.choose(0).unwrap();
            if kind == "route" {
                break;
            }
        }
        assert!(!g.cursed(&hazard));
    }
}
