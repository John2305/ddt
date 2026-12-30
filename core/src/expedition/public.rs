//! Attach just the public combat state to a local shot simulation.
use super::*;
use std::sync::Mutex;

#[derive(Deserialize)]
struct ShotView<'a> {
    theme: &'a str,
    dungeon: &'a str,
    rule: &'a str,
    kind: &'a str,
    modifier: &'a str,
    position: usize,
    choice: &'a str,
    effects: BTreeMap<String, i32>,
    curses: Vec<String>,
    mark_limit: i64,
    #[serde(default)]
    carrier: String,
    #[serde(default)]
    lights: Vec<Beam>,
    strata: Option<Layers>,
}

#[derive(Deserialize)]
struct Layers {
    deep: bool,
    layer: Option<f64>,
}

#[derive(Deserialize)]
struct Beam {
    points: Vec<Point>,
    rounds: usize,
    radius: f64,
}

struct Template {
    run: Expedition,
    floors: usize,
    card_kinds: BTreeMap<String, Monster>,
    rules: BTreeMap<String, String>,
    curses: BTreeMap<String, Curse>,
}

impl Template {
    fn for_theme(theme: &str) -> Result<Arc<Self>, String> {
        static CACHE: Mutex<BTreeMap<String, Arc<Template>>> = Mutex::new(BTreeMap::new());
        let mut cache = CACHE.lock().map_err(|_| "expedition cache unavailable")?;
        if let Some(template) = cache.get(theme) {
            return Ok(template.clone());
        }
        let pool = ExpeditionPool::load(theme, &[])?.with_boss_rule("none")?;
        // Reuse the normal constructor once for immutable settings. Discard
        // every draw, including item identities, before caching the template.
        let data = pool.draw(0)?;
        let mut run = *data.expedition.ok_or("missing expedition")?;
        // The normal constructor checks for duplicate definitions. Cache only
        // the generated card roster, never species from unrelated rooms.
        let card_kinds = if theme == "suits" {
            let mut kinds = data.monsters;
            kinds.retain(|id, _| !pool.routes.base().monsters.contains_key(id));
            kinds
        } else {
            BTreeMap::new()
        };
        let floors = run.route.len();
        run.route = Arc::default();
        run.deck = deck::Deck::default();
        run.history.clear();
        run.schools.clear();
        run.disguises.clear();
        run.draft = draft::Draft::new(0);
        run.draft.opening = false;
        run.rng = 0;
        // A shot evaluation must not award cards or speculative level-up HP.
        run.gained = run.settings.xp_cap;
        let template = Arc::new(Self {
            run,
            floors,
            card_kinds,
            rules: pool.routes.rules(),
            curses: Data::curses()?,
        });
        cache.insert(theme.to_owned(), template.clone());
        Ok(template)
    }

    fn restore(&self, mut view: ShotView<'_>, room: &Stage) -> Result<Expedition, String> {
        view.curses.sort_unstable();
        let known = if view.theme == "suits" {
            view.dungeon == "suits"
                && view.rule == "cardhouse"
                && ((matches!(view.kind, "battle" | "elite" | "court")
                    && deck::SUITS.contains(&view.modifier))
                    || (view.kind == "boss" && view.modifier == "jokers"))
        } else {
            matches!(view.kind, "battle" | "elite" | "boss" | "escape")
                && matches!(view.modifier, "" | "calm" | "light" | "grace" | "crates")
                && !view.rule.is_empty()
                && self.rules.get(view.dungeon).map(String::as_str) == Some(view.rule)
                && (view.theme == "mixed" || view.theme == view.dungeon)
        };
        if view.position >= self.floors
            || !view.choice.is_empty()
            || !known
            || !(1..=100).contains(&view.mark_limit)
            || view.curses.iter().any(|c| !self.curses.contains_key(c))
            || view.curses.windows(2).any(|w| w[0] == w[1])
        {
            return Err("invalid public expedition room".into());
        }
        // These are accumulated effects, not single-card values. Bound the
        // multipliers that determine allocation and per-projectile work.
        for (key, &n) in &view.effects {
            let valid = match key.as_str() {
                "double_extra" | "fork_extra" | "bounce" => (0..=32).contains(&n),
                "wild" => (0..=10).contains(&n),
                _ => !key.is_empty() && (-100_000..=100_000).contains(&n),
            };
            if !valid {
                return Err("invalid public expedition effect".into());
            }
        }
        let mut run = self.run.clone();
        for light in view.lights {
            if light.points.is_empty()
                || light.rounds == 0
                || !light.radius.is_finite()
                || light.radius <= 0.
                || light.points.iter().flatten().any(|v| !v.is_finite())
            {
                return Err("invalid public expedition light".into());
            }
            run.lights.push(Light {
                points: light.points,
                rounds: light.rounds,
                radius: light.radius,
            });
        }
        run.position = view.position;
        // A clearing shot may ask for the next set of offers. An empty
        // successor ends the simulation without loading a future room.
        let mut route = vec![vec![]; view.position + 2];
        route[view.position].push(Node {
            id: String::new(),
            kind: view.kind.into(),
            dungeon: view.dungeon.into(),
            rule: view.rule.into(),
            modifier: view.modifier.into(),
            name: room.name.clone(),
            map: None,
        });
        run.route = Arc::new(route);
        run.lane = 0;
        // Only the layer thickness affects digging. Do not generate buried
        // finds or infer their positions from glints.
        if let Some(strata) = view.strata {
            // Older messages omit layer. Their caller supplied the original ground height.
            let fallback = if strata.deep { room.ground / 4. } else { 0. };
            let layer = strata.layer.unwrap_or(fallback);
            if !layer.is_finite()
                || layer < 0.
                || (layer > 0.) != strata.deep
                || !(4. * layer).is_finite()
            {
                return Err("invalid public expedition layer".into());
            }
            run.strata.layer = layer;
        }
        run.curses = view.curses;
        run.effects = view.effects;
        run.carrier = view.carrier;
        if run.settings.mark_limit != view.mark_limit {
            Arc::make_mut(&mut run.settings).mark_limit = view.mark_limit;
        }
        Ok(run)
    }
}

impl Game {
    /// Restore current-shot modifiers from `progress.expedition`. The caller
    /// supplies the public stage rules, terrain and visible units first.
    /// Clone the resulting game for each aim. The simulation ends on clear.
    pub fn public_expedition(&mut self, view: &Value) -> Result<(), String> {
        let room = self
            .data
            .dungeon
            .stages
            .get(self.stage)
            .ok_or("missing stage")?;
        if self.duel {
            return Err("expedition requires a cooperative stage".into());
        }
        let parsed = ShotView::deserialize(view).map_err(|e| format!("invalid expedition: {e}"))?;
        let template = Template::for_theme(parsed.theme)?;
        let mut run = template.restore(parsed, room)?;
        run.restore_challenge(&view["boss_rule"])?;
        if view["wager"].as_bool().unwrap_or(false) {
            let curse = view["elite_curse"].as_str().ok_or("missing elite curse")?;
            if run.node().kind != "elite"
                || !run.settings.hazards.iter().any(|c| c == curse)
                || run.cursed(curse)
            {
                return Err("invalid elite curse".into());
            }
            run.draft.wager = true;
            run.draft.elite_curse = curse.to_owned();
        }
        if run.theme == "suits" {
            run.restore_table(view)?;
            // stage.kinds can be any subset. Preserve the host's live values
            // and supply only missing definitions for summons and wild cards.
            for (id, kind) in &template.card_kinds {
                if !self.data.monsters.contains_key(id) {
                    self.data.monsters.insert(id.clone(), kind.clone());
                }
            }
        }
        // Stage rules already include HP, costs, radius and gravity changes.
        // No room setup, enemy spawning or deck operations belong here.
        self.data.expedition = Some(Box::new(run));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battle() -> Game {
        let mut data = Data::expedition(73, "letters", &["blind".into(), "heavy".into()]).unwrap();
        data.dungeon.stages[0].params.remove("deep");
        data.dungeon.stages[0].params.remove("pedestal");
        let mut g = Game::new(data, false, 1, 73);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        g
    }

    #[test]
    fn public_salvo_matches_real_paths_without_applying_room_bonuses_twice() {
        let mut host = battle();
        let run = host.data.expedition.as_mut().unwrap();
        run.effects = BTreeMap::from([
            ("hp_pct".into(), 15),
            ("blast".into(), 45),
            ("crater".into(), 30),
            ("damage_pct".into(), 35),
            ("double_extra".into(), 1),
            ("fork_extra".into(), 1),
            ("wild".into(), 5),
        ]);
        host.prepare_expedition_room();
        host.units[0].items = vec!["double".into(), "fork".into()];
        host.units[0].counters.insert("cannon".into(), 2);
        host.units[0].counters.insert("return".into(), 90);
        let progress = host.progress();
        let mut sim = host.clone();
        sim.data.expedition = None;
        for _ in 0..2 {
            sim.public_expedition(&progress["expedition"]).unwrap();
            assert_eq!(json!(sim.r()), json!(host.r()));
            assert_eq!(json!(sim.units), json!(host.units));
        }
        let a = host.clone().artillery(40, false);
        let b = sim.clone().artillery(40, false);
        assert_eq!((b.volley, b.pair), (2, 2));
        assert_eq!(
            (a.angle, a.power, a.extra_damage),
            (b.angle, b.power, b.extra_damage)
        );
        for game in [&mut host, &mut sim] {
            game.start_action();
            game.fire(40, 45, false);
        }
        assert_eq!(sim.motion.paths.len(), 15);
        assert_eq!(sim.motion.paths.len(), host.motion.paths.len());
        for (a, b) in host.motion.paths.iter().zip(&sim.motion.paths) {
            assert_eq!(a.delay, b.delay);
            assert_eq!(a.points, b.points);
        }
        assert_eq!(sim.ground.tiles, host.ground.tiles);
    }

    #[test]
    fn a_dark_room_needs_no_route_seed_monster_or_item_identity() {
        let mut sim = battle();
        let mut view = sim.expedition_view();
        view["position"] = json!(1);
        view["strata"] = json!({"deep":true,"glints":[[1.,2.]]});
        view["lights"] = json!([{"points":[[2.,3.]],"rounds":2,"radius":1.5}]);
        view.as_object_mut().unwrap().remove("route");
        sim.stage = 1;
        sim.units.truncate(sim.seats);
        sim.data.expedition = None;
        sim.public_expedition(&view).unwrap();
        assert!(sim.dark() && sim.cursed("blind"));
        assert_eq!(sim.units.len(), sim.seats);
        let e = sim.data.expedition.as_ref().unwrap();
        assert_eq!(e.route.iter().flatten().count(), 1);
        assert!(e.node().map.is_none());
        assert!(e.disguises.is_empty() && e.identified.is_empty());
        assert_eq!(e.strata.layer, sim.map().ground / 4.);
        assert_eq!(sim.expedition_view()["strata"]["glints"], json!([]));
        assert_eq!(json!(e.lights), view["lights"]);
        let hp = sim.r().hp;
        sim.expedition_clear();
        assert_eq!(sim.r().hp, hp);
    }

    #[test]
    fn public_layer_takes_precedence_over_a_placeholder_map_height() {
        let mut sim = battle();
        let mut view = sim.expedition_view();
        view["strata"] = json!({"deep":true,"layer":3.0,"glints":[[4.,3.]]});
        sim.data.dungeon.stages[sim.stage].ground = 1.;
        sim.public_expedition(&view).unwrap();
        let shown = sim.expedition_view();
        assert_eq!(shown["strata"]["layer"], 3.);
        assert_eq!(shown["strata"]["glints"], json!([]));
        for (deep, layer) in [(true, -1.), (true, 0.), (false, 3.), (true, f64::MAX)] {
            view["strata"] = json!({"deep":deep,"layer":layer});
            assert!(sim.public_expedition(&view).is_err());
            assert_eq!(sim.expedition_view(), shown);
        }
    }

    #[test]
    fn marks_and_effects_are_private_to_each_simulation() {
        let mut g = battle();
        let original = g.expedition_view();
        let mut view = original.clone();
        view["mark_limit"] = json!(3);
        view["effects"] = json!({"mark":2,"hit":15});
        g.public_expedition(&view).unwrap();
        let mut other = g.clone();
        other.public_expedition(&original).unwrap();
        assert_eq!(
            other.expedition_view()["mark_limit"],
            original["mark_limit"]
        );
        assert_eq!(other.expedition_view()["effects"], original["effects"]);
        let target = &mut g.units[g.seats];
        target.hp = 5000;
        target.hp_max = 5000;
        target.shield = 0;
        target.statuses.clear();
        let at = target.feet();
        g.start_action();
        g.pellet(g.seats, 10., at);
        assert!(!g.units[g.seats].alive());
        assert_eq!(g.counts["mark_burst"], 1);
    }

    #[test]
    fn public_combat_uses_only_disclosed_wagers_and_practice_rules() {
        let mut g = battle();
        let mut view = g.expedition_view();
        view["position"] = json!(3);
        view["kind"] = json!("elite");
        view["wager"] = json!(true);
        view["elite_curse"] = json!("misfire");
        view["boss_rule"] = json!({"id":"duet","next_high":false});
        g.public_expedition(&view).unwrap();
        assert!(g.cursed("misfire"));
        let shown = g.expedition_view();
        assert_eq!(shown["boss_rule"]["id"], "duet");
        assert_eq!(shown["boss_rule"]["next_high"], false);
        view["boss_rule"] = json!({"id":"rime","footprints":[3.0,null,6.0]});
        g.public_expedition(&view).unwrap();
        assert_eq!(
            g.expedition_view()["boss_rule"]["footprints"],
            view["boss_rule"]["footprints"]
        );
        view["elite_curse"] = json!("unlisted");
        assert!(g.public_expedition(&view).is_err());
    }

    #[test]
    fn malformed_views_do_not_partially_replace_the_previous_run() {
        let mut g = battle();
        let original = g.expedition_view();
        assert!(g.public_expedition(&Value::Null).is_err());
        for (key, value) in [
            ("position", json!(u64::MAX)),
            ("rule", json!("unknown")),
            ("choice", json!("card")),
            ("mark_limit", json!(0)),
            ("curses", json!(["blind", "blind"])),
            ("effects", json!({"fork_extra":i32::MAX})),
            ("effects", json!({"hit":"bad"})),
            ("lights", json!([{"points":[],"rounds":0,"radius":1.}])),
        ] {
            let mut invalid = original.clone();
            invalid[key] = value;
            assert!(g.public_expedition(&invalid).is_err(), "{key}");
            assert_eq!(g.expedition_view(), original);
        }
    }
}
