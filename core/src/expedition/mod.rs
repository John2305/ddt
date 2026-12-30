//! A run lives in the match. New games never read a previous inventory.
mod battle;
mod biomes;
mod cage;
mod choices;
mod court;
mod curses;
mod darkness;
mod deck;
mod draft;
mod hand;
mod hoist;
mod house;
mod jokers;
mod public;
mod rings;
mod route;
mod shots;
mod simulation;
mod strata;
#[cfg(test)]
mod table_tests;
#[cfg(test)]
mod tests;
mod themes;
mod trenches;
mod variants;
mod wisps;

use crate::catalog::{Catalog, Perk, SCHOOLS};
use crate::*;
use route::{Node, RoutePool};
use std::sync::Arc;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Curse {
    pub title: String,
    pub description: String,
    pub points: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Light {
    pub points: Vec<Point>,
    pub rounds: usize,
    pub radius: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    health: i32,
    growth: i32,
    recovery: f64,
    revive: f64,
    rest: f64,
    cost: f64,
    floor: f64,
    spread_power: f64,
    mark_limit: i64,
    mark_pct: i64,
    boss_mark_pct: i64,
    mark_cap: i64,
    boss_mark_cap: i64,
    extra_hit_cap: i64,
    middle_segments: i64,
    rare: usize,
    uncommon: usize,
    elite_rare: usize,
    pity: usize,
    rerolls: usize,
    hazards: Vec<String>,
    segments: i64,
    xp_per_level: i64,
    xp_for_room: i64,
    xp_cap: i64,
    xp_unit: i64,
    boss_pressure: f64,
    pressure: [f64; 8],
    #[serde(default)]
    theme_pressure: BTreeMap<String, [f64; 3]>,
    elite_pressure: f64,
    upgrade_heal: i32,
    upgrade_landing: i32,
    upgrade_ice: i32,
    wild_angle: i32,
    curse_speed: f64,
    curse_damage: f64,
    curse_life: f64,
    curse_limit: usize,
    flare_radius: f64,
    vision: [f64; 9],
    amulet_light: f64,
    escape_x: f64,
    curse_bite: i32,
    misfire_cost: i32,
    bleed_cost: i32,
    overtime_step: i32,
    volatile_radius: f64,
    volatile_damage: i32,
    calamity_damage: i32,
    calamity_monster_damage: Option<i32>,
    trench_thresholds: [(f64, f64); 3],
    trench_boards: i64,
    trench_stops: i64,
    platform_height: f64,
    shadow_radius: f64,
}

impl Settings {
    fn monster_damage(&self) -> i32 {
        self.calamity_monster_damage
            .unwrap_or(self.calamity_damage * 3)
    }

    fn check_overrides(&self, routes: &RoutePool) -> Result<(), String> {
        if !(self.calamity_damage + 1..=1200).contains(&self.monster_damage()) {
            return Err("config/expedition/settings.toml: calamity_monster_damage must exceed calamity_damage and be at most 1200".into());
        }
        let rules = routes.rules();
        for (id, row) in &self.theme_pressure {
            if (id != "suits" && !rules.contains_key(id))
                || !row.iter().all(|v| (0.1..=5.).contains(v))
            {
                return Err(format!(
                    "config/expedition/settings.toml: invalid theme_pressure.{id}"
                ));
            }
        }
        Ok(())
    }

    fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("settings.toml");
        let s: Self = crate::config::read(&path)?;
        if !(1..=100000).contains(&s.health)
            || !(0..=10000).contains(&s.growth)
            || !(2..=6).contains(&s.segments)
            || !(1..=100).contains(&s.mark_limit)
            || !(1..=50).contains(&s.mark_pct)
            || !(1..=50).contains(&s.boss_mark_pct)
            || [s.mark_cap, s.boss_mark_cap, s.extra_hit_cap]
                .iter()
                .any(|v| !(1..=100).contains(v))
            || !(1..=s.segments).contains(&s.middle_segments)
            || s.rare > 100
            || s.elite_rare > 100
            || s.uncommon > 100
            || s.rare.max(s.elite_rare) + s.uncommon > 100
            || s.rerolls > 10
            || s.pity > 50
            || s.hazards.is_empty()
            || s.hazards.iter().any(|id| {
                !matches!(
                    id.as_str(),
                    "misfire"
                        | "volatile"
                        | "bleed"
                        | "calamity"
                        | "plated"
                        | "closing"
                        | "strain"
                        | "teeth"
                        | "storm"
                )
            })
            || !(1..=10000).contains(&s.xp_per_level)
            || !(1..=10000).contains(&s.xp_unit)
            || !(1..=s.xp_cap).contains(&s.xp_for_room)
            || s.xp_cap > 2 * s.xp_per_level
            || ![s.spread_power, s.recovery, s.revive, s.rest, s.curse_life]
                .iter()
                .all(|v| (0.0..=1.0).contains(v))
            || !(1.0..=100.).contains(&s.floor)
            || !(s.floor..=100.).contains(&s.cost)
            || !s
                .pressure
                .iter()
                .chain([
                    &s.elite_pressure,
                    &s.boss_pressure,
                    &s.curse_speed,
                    &s.curse_damage,
                ])
                .all(|v| (0.1..=5.).contains(v))
            || !(1..=100).contains(&s.curse_limit)
            || !(0..=45).contains(&s.wild_angle)
            || !s
                .vision
                .iter()
                .chain([&s.flare_radius, &s.amulet_light, &s.escape_x])
                .all(|v| (0.1..=100.).contains(v))
            || !(0..=400).contains(&s.curse_bite)
            || [
                s.misfire_cost,
                s.bleed_cost,
                s.overtime_step,
                s.volatile_damage,
                s.calamity_damage,
            ]
            .iter()
            .any(|n| !(1..=400).contains(n))
            || [s.volatile_radius, s.shadow_radius, s.platform_height]
                .iter()
                .any(|n| !(0.1..=8.).contains(n))
            || s.trench_thresholds
                .iter()
                .any(|(d, w)| !(0.1..=8.).contains(d) || !(0.0..=8.).contains(w))
            || !(1..=12).contains(&s.trench_boards)
            || !(1..=8).contains(&s.trench_stops)
            || [s.upgrade_heal, s.upgrade_landing, s.upgrade_ice]
                .iter()
                .any(|v| !(0..=10000).contains(v))
        {
            return Err(format!(
                "{}: invalid expedition balance setting",
                path.display()
            ));
        }
        Ok(s)
    }
}

pub struct ExpeditionPool {
    rings: rings::Rings,
    hoist: hoist::Hoist,
    wisps: wisps::Wisps,
    house: Arc<house::House>,
    court: Arc<court::Court>,
    jokers: jokers::Jokers,
    hand: hand::Hand,
    points: usize,
    strata: strata::Strata,
    bosses: Arc<variants::Bosses>,
    routes: RoutePool,
    cage: Arc<cage::Prison>,
    biomes: Arc<biomes::Biomes>,
    catalog: Arc<Catalog>,
    settings: Arc<Settings>,
    theme: String,
    curses: Vec<String>,
}

/// A run's public inventory is team-wide. Drawing cards and fighting use
/// separate streams so an extra walk or ice shell cannot reroll an offer.
#[derive(Clone, Debug)]
pub struct Expedition {
    rings: rings::Rings,
    hoist: hoist::Hoist,
    wisps: wisps::Wisps,
    house: Arc<house::House>,
    deck: deck::Deck,
    court: Arc<court::Court>,
    jokers: jokers::Jokers,
    hand: hand::Hand,
    points_total: usize,
    draft: draft::Draft,
    variants: variants::Variants,
    strata: strata::Strata,
    ditch: trenches::Ditch,
    pub theme: String,
    pub curses: Vec<String>,
    pub lights: Vec<Light>,
    cage: Arc<cage::Prison>,
    biomes: Arc<biomes::Biomes>,
    mines: Vec<trenches::Mine>,
    pub carrier: String,
    pub outcomes: Vec<String>,
    pub identified: BTreeMap<String, String>,
    disguises: BTreeMap<String, String>,
    pending_perk: String,
    thrown: Vec<String>,
    chase: Vec<String>,
    pub level: i64,
    pub xp: i64,
    pub position: usize,
    pub schools: Vec<String>,
    pub cards: Vec<String>,
    pub relics: Vec<String>,
    pub usage: BTreeMap<String, usize>,
    pub upgrades: Vec<String>,
    pub history: Vec<String>,
    pub effects: BTreeMap<String, i32>,
    pub choice: String,
    pub encounter: String,
    pub school_counts: BTreeMap<String, usize>,
    pub catalog: Arc<Catalog>,
    settings: Arc<Settings>,
    base: Arc<Rules>,
    route: Arc<Vec<Vec<Node>>>,
    lane: usize,
    rng: u64,
    points: i64,
    gained: i64,
    pending: usize,
    reward: bool,
    soil: Vec<[usize; 4]>,
    guarding: bool,
    wave: usize,
}

impl ExpeditionPool {
    pub fn load(theme: &str, curses: &[String]) -> Result<Self, String> {
        let allowed = Data::curses()?;
        let mut selected = curses.to_vec();
        selected.sort();
        for (i, c) in selected.iter().enumerate() {
            if !allowed.contains_key(c) || (i > 0 && c == &selected[i - 1]) {
                return Err(format!("unknown or repeated expedition curse: {c}"));
            }
        }
        let routes = RoutePool::load(if theme == "suits" { "mixed" } else { theme })?;
        let settings = Arc::new(Settings::load()?);
        settings.check_overrides(&routes)?;
        let catalog = Arc::new(Catalog::for_theme(theme)?);
        if catalog.relics.len() < 10
            || catalog.encounters.is_empty()
            || SCHOOLS.iter().any(|school| {
                catalog
                    .cards
                    .iter()
                    .filter(|p| !p.major && p.school == *school)
                    .count()
                    < 8
                    || !catalog.cards.iter().any(|p| p.major && p.school == *school)
            })
        {
            return Err("expedition requires seven complete schools, relics and encounters".into());
        }
        Ok(Self {
            routes,
            catalog,
            rings: rings::Rings::load()?,
            hoist: hoist::Hoist::load()?,
            wisps: wisps::Wisps::load()?,
            house: Arc::new(house::House::load()?),
            court: Arc::new(court::Court::load()?),
            jokers: jokers::Jokers::load()?,
            hand: hand::Hand::load()?,
            cage: Arc::new(cage::Prison::load()?),
            biomes: Arc::new(biomes::Biomes::load()?),
            settings,
            theme: theme.into(),
            points: selected.iter().map(|c| allowed[c].points).sum(),
            strata: strata::Strata::load()?,
            bosses: Arc::new(variants::Bosses::load()?),
            curses: selected,
        })
    }

    pub fn draw(&self, seed: u64) -> Result<Data, String> {
        let mut data = self.routes.base().clone();
        let suits = self.theme == "suits";
        let route = if suits {
            self.court.install(&mut data)?;
            self.jokers.install(&mut data)?;
            deck::route(&self.house)
        } else {
            let mut route = self.routes.draw(seed)?;
            self.cage.install(&mut data, &mut route, &self.theme)?;
            route
        };
        let stages: Vec<_> = route
            .iter()
            .filter_map(|row| row.first()?.map.clone())
            .collect();
        if (!suits
            && (stages.len() != 8 + usize::from(self.theme == "letters")
                || route.len() != 12 + usize::from(self.theme == "letters")))
            || (suits && (route.len() != 13 || stages.len() != 10))
            || route.iter().any(Vec::is_empty)
        {
            return Err("expedition has an invalid route".into());
        }
        let mut run = Expedition {
            rings: self.rings.clone(),
            hoist: self.hoist.clone(),
            wisps: self.wisps.clone(),
            house: self.house.clone(),
            court: self.court.clone(),
            hand: self.hand.clone(),
            jokers: self.jokers.clone(),
            deck: if suits {
                deck::Deck::new(seed)
            } else {
                Default::default()
            },
            theme: self.theme.clone(),
            points_total: self.points,
            draft: draft::Draft::new(self.settings.rerolls),
            variants: self.bosses.draw(seed),
            strata: self.strata.clone(),
            ditch: Default::default(),
            curses: self.curses.clone(),
            lights: vec![],
            cage: self.cage.clone(),
            biomes: self.biomes.clone(),
            mines: vec![],
            carrier: String::new(),
            outcomes: vec![],
            identified: BTreeMap::new(),
            disguises: BTreeMap::new(),
            pending_perk: String::new(),
            thrown: vec![],
            chase: vec![],
            level: 0,
            xp: 0,
            position: 0,
            schools: vec![],
            cards: vec![],
            relics: vec![],
            usage: BTreeMap::new(),
            upgrades: vec![],
            history: vec![route[0][0].id.clone()],
            effects: BTreeMap::new(),
            school_counts: BTreeMap::new(),
            choice: String::new(),
            encounter: String::new(),
            catalog: self.catalog.clone(),
            settings: self.settings.clone(),
            base: Arc::new(data.r.clone()),
            route: Arc::new(route),
            lane: 0,
            rng: seed ^ 0x57d74c5ae19df623,
            points: 0,
            gained: 0,
            pending: 0,
            reward: false,
            soil: vec![],
            guarding: false,
            wave: 0,
        };
        run.schools = run.draw(
            SCHOOLS
                .iter()
                .filter(|s| !run.cursed("wither") || **s != "heal")
                .map(|s| s.to_string())
                .collect(),
            4,
        );
        data.dungeon = Dungeon {
            order: 0,
            title: "Expedition".into(),
            hard: vec![],
            stages,
        };
        run.disguise();
        let hp = if run.cursed("hefty") { 1.3 } else { 1. };
        let damage = if run.cursed("fury") {
            self.settings.curse_damage
        } else {
            1.
        };
        data.scale_enemies(hp, damage);
        data.expedition = Some(Box::new(run));
        Ok(data)
    }
}
impl Data {
    pub fn expedition(seed: u64, theme: &str, curses: &[String]) -> Result<Self, String> {
        ExpeditionPool::load(theme, curses)?.draw(seed)
    }
    pub fn curses() -> Result<BTreeMap<String, Curse>, String> {
        let path = crate::config::expedition_dir().join("curses.toml");
        let curses: BTreeMap<String, Curse> = crate::config::read(&path)?;
        let keys = [
            "dim", "hefty", "storm", "wither", "twins", "blind", "endure", "teeth", "swift",
            "misfire", "narrow", "toll", "volatile", "nameless", "shadow", "bleed", "calamity",
            "frail", "strain", "fury", "scar", "plated", "closing", "heavy",
        ];
        if curses.len() != keys.len()
            || keys.iter().any(|key| !curses.contains_key(*key))
            || curses.values().any(|c| {
                !(1..=3).contains(&c.points)
                    || c.title.trim().is_empty()
                    || c.description.trim().is_empty()
            })
        {
            return Err(format!("{}: missing or unknown curse", path.display()));
        }
        Ok(curses)
    }
    pub fn expedition_themes() -> Result<Vec<String>, String> {
        Ok(RoutePool::load("mixed")?
            .rules()
            .into_keys()
            .chain(std::iter::once("suits".into()))
            .collect())
    }
}

impl Expedition {
    fn draw(&mut self, mut pool: Vec<String>, count: usize) -> Vec<String> {
        (0..count.min(pool.len()))
            .map(|_| {
                self.rng = self.rng.wrapping_add(0x9e3779b97f4a7c15);
                let i = (crate::mix(self.rng) % pool.len() as u64) as usize;
                pool.swap_remove(i)
            })
            .collect()
    }
    fn cursed(&self, id: &str) -> bool {
        (self.draft.wager && self.draft.elite_curse == id) || self.curses.iter().any(|c| c == id)
    }
    fn node(&self) -> &Node {
        &self.route[self.position][self.lane]
    }
    fn value(&self, key: &str) -> i32 {
        self.effects.get(key).copied().unwrap_or_default()
    }
    fn add(&mut self, key: &str, v: i32) {
        *self.effects.entry(key.to_owned()).or_default() += v;
    }
    fn apply(&mut self, p: &Perk) {
        for (key, value) in &p.effects {
            if matches!(key.as_str(), "lob" | "wild" | "reverse") {
                let v = self.value(key).max(*value);
                self.effects.insert(key.clone(), v);
            } else {
                self.add(key, *value);
            }
        }
    }
    fn perks(&self, ids: &[String]) -> Vec<&Perk> {
        ids.iter()
            .filter_map(|id| match self.choice.as_str() {
                "card" => self.catalog.card(id),
                "relic" | "toll" => self.catalog.relic(id),
                "event" => self
                    .catalog
                    .encounter(&self.encounter)?
                    .options
                    .iter()
                    .find(|p| p.id == *id),
                _ => None,
            })
            .collect()
    }
}
impl Game {
    pub(crate) fn expedition_effect(&self, key: &str) -> i32 {
        self.data.expedition.as_ref().map_or(0, |e| e.value(key))
    }
    pub fn expedition_view(&self) -> Value {
        let Some(e) = self.data.expedition.as_deref() else {
            return Value::Null;
        };
        let mut view = json!({
            "theme":e.theme,"curses":e.curses,"score":self.expedition_score(),"schools":e.schools,"position":e.position,"history":e.history,
            "points":e.points_total,"opening":e.draft.opening,"rerolls":e.draft.rerolls,
            "elite_curse":e.draft.elite_curse,"wager":e.draft.wager,"boss_rule":e.boss_rule_view(),
            "choice":e.choice,"level":e.level,"xp":e.xp,"need":e.settings.xp_per_level,
            "usage":e.usage,"cards":e.cards,"relics":e.relics,"upgrades":e.upgrades,"effects":e.effects,
            "mines":e.mines,"biome":self.biome_view(),"identified":e.identified,"modifier":e.node().modifier,"kind":e.node().kind,"dungeon":e.node().dungeon,
            "school_counts":e.school_counts,"wave":e.wave,"mark_limit":e.settings.mark_limit,
            "health":self.units.iter().take(self.seats).map(|u|u.hp as f64 / u.hp_max.max(1) as f64).sum::<f64>()/self.seats as f64,
            "perks":e.public_perks(&self.options),"encounter":e.catalog.encounter(&e.encounter),
            "party":self.units.iter().take(self.seats).map(|u|json!({"hp":u.hp,"hp_max":u.hp_max,"shield":u.shield})).collect::<Vec<_>>(),
        });
        view["route"] = Value::Array(
            e.route
                .iter()
                .enumerate()
                .map(|(i, row)| {
                    if i <= e.position || (i <= e.position + 3 && !e.cursed("blind")) {
                        if e.theme == "suits" && i == e.position + 1 {
                            json!(row.iter().filter(|n| e.path_open(n)).collect::<Vec<_>>())
                        } else {
                            json!(row)
                        }
                    } else {
                        json!([{"kind":"hidden","id":"","modifier":"","dungeon":"","name":""}])
                    }
                })
                .collect(),
        );
        if e.theme == "suits" {
            view["deck"] = e.deck_view();
            view["hand"] = self.hand_view();
            view["jokers"] = self.joker_view();
        }
        self.light_view(&mut view);
        self.ring_view(&mut view);
        self.strata_view(&mut view);
        view["ditch"] = self.ditch_view();
        self.burden_view(&mut view);
        view
    }

    pub fn expedition_score(&self) -> usize {
        self.data.expedition.as_ref().map_or(0, |e| {
            let base = e.position * 100
                + e.level as usize * 25
                + e.relics.len() * 40
                + usize::from(self.result == Some(0)) * 1000;
            base * (10 + e.points_total) / 10
        })
    }
}
