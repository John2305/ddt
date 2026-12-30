//! One independent roll per boss room. Each room owns its volley state, even
//! when several units share a boss encounter or a single health bar.
use super::*;

const IDS: [&str; 13] = [
    "tether",
    "fury",
    "brood",
    "rime",
    "duet",
    "reprisal",
    "plates",
    "fuse",
    "ring_guard",
    "floor_raid",
    "hoist",
    "dazzle",
    "wisps",
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    id: String,
    title: String,
    description: String,
    #[serde(default, skip_serializing)]
    practice: String,
    #[serde(default)]
    percent: i32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Bosses {
    escort_hp: i32,
    escorts: BTreeMap<String, String>,
    stride: f64,
    shells: BTreeMap<String, String>,
    shell_damage: i32,
    plates: i64,
    restore_after: usize,
    rules: [Rule; IDS.len()],
    #[serde(skip)]
    forced: Option<String>,
}

impl Bosses {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("bosses.toml");
        let mut config: Self = crate::config::read(&path)?;
        if !(1..=10000).contains(&config.escort_hp)
            || !(0.1..=3.).contains(&config.stride)
            || !(1..=2000).contains(&config.shell_damage)
            || !(2..=24).contains(&config.plates)
            || !(1..=8).contains(&config.restore_after)
            || config.escorts.is_empty()
            || config.shells.is_empty()
            || config.shells.values().any(|v| v.trim().is_empty())
            || config.escorts.values().any(|v| v.trim().is_empty())
            || IDS
                .iter()
                .any(|id| !config.rules.iter().any(|r| r.id == *id))
        {
            return Err(format!(
                "{}: invalid boss roster or scout settings",
                path.display()
            ));
        }
        for r in &mut config.rules {
            if r.title.trim().is_empty()
                || r.description.trim().is_empty()
                || (matches!(
                    r.id.as_str(),
                    "tether" | "fury" | "rime" | "duet" | "reprisal"
                ) && !(1..=90).contains(&r.percent))
            {
                return Err(format!("{}: invalid rule {}", path.display(), r.id));
            }
            let format = |s: &str| {
                s.replace("{pct}", &r.percent.to_string())
                    .replace("{stride}", &config.stride.to_string())
                    .replace("{plates}", &config.plates.to_string())
                    .replace("{turns}", &config.restore_after.to_string())
            };
            r.description = format(&r.description);
            r.practice = if r.practice.is_empty() {
                r.description
                    .replace("小怪", "其他小怪")
                    .replace("首领", "领头怪")
            } else {
                format(&r.practice)
            };
        }
        Ok(config)
    }

    pub(super) fn draw(self: &Arc<Self>, seed: u64) -> Variants {
        Variants {
            deck: self.clone(),
            seed: mix(seed ^ 0x4732_aa31_0d76_48b9),
            room: Room::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Room {
    transferring: bool,
    projected: bool,
    // Dropped shells stay in this room only. The kill may have happened
    // through a mark, so recheck the original fuse at the end of the turn.
    shell: Option<(Point, usize, usize)>,
    fuse: Option<usize>,
    released_phase: i64,
    footprints: [Option<f64>; 3],
    last_high: Option<bool>,
    // Freeze the modifier for every pellet of the same action.
    volley: Option<(u64, i32)>,
}

#[derive(Clone, Debug)]
pub(super) struct Variants {
    deck: Arc<Bosses>,
    seed: u64,
    room: Room,
}

impl ExpeditionPool {
    /// Pin a rule for paired simulations without rerolling any other option.
    pub fn with_boss_rule(mut self, id: &str) -> Result<Self, String> {
        if !matches!(id, "auto" | "none") && !IDS.contains(&id) {
            return Err(format!("unknown boss rule: {id}"));
        }
        Arc::make_mut(&mut self.bosses).forced = (id != "auto").then(|| id.to_owned());
        Ok(self)
    }
}

impl Expedition {
    pub(super) fn restore_challenge(&mut self, shown: &Value) -> Result<(), String> {
        if shown.is_null() {
            return Ok(());
        }
        let id = shown["id"].as_str().ok_or("missing challenge")?;
        if !IDS.contains(&id)
            || self.theme == "suits"
            || !matches!(self.node().kind.as_str(), "elite" | "battle" | "boss")
        {
            return Err("invalid challenge".into());
        }
        let room = &mut self.variants.room;
        room.projected = true;
        if id == "rime" {
            room.footprints = serde_json::from_value(shown["footprints"].clone())
                .map_err(|_| "invalid footprints")?;
        }
        if id == "duet" {
            room.last_high = shown["next_high"].as_bool().map(|v| !v);
        }
        Arc::make_mut(&mut self.variants.deck).forced = Some(id.into());
        Ok(())
    }
    fn boss_rule(&self) -> Option<&Rule> {
        if self.theme == "suits" {
            return None;
        }
        // Normal and elite rooms foreshadow the next boss, including in
        // mixed runs. The opening tutorial and the return trip are exempt.
        let floor = match self.node().kind.as_str() {
            _ if self.variants.room.projected => self.position,
            "boss" => self.position,
            "battle" | "elite" if self.position > 0 => {
                self.route[self.position..]
                    .iter()
                    .position(|row| row.iter().any(|n| n.kind == "boss"))?
                    + self.position
            }
            _ => return None,
        };
        let deck = &self.variants.deck;
        if let Some(id) = &deck.forced {
            // No entry named "none": that selection disables all variants.
            return deck.rules.iter().find(|r| r.id == *id);
        }
        let index = mix(self.variants.seed ^ floor as u64);
        // Leave a moving prison free to stalk the party. Alternate attacks
        // and platforms would obscure its binding and release cycle.
        let count = if self.route[floor]
            .iter()
            .any(|n| n.dungeon == "letters" && floor == 11)
        {
            8
        } else {
            deck.rules.len()
        };
        Some(&deck.rules[(index % count as u64) as usize])
    }

    pub(super) fn boss_rule_view(&self) -> Value {
        let Some(rule) = self.boss_rule() else {
            return Value::Null;
        };
        let mut view = json!(rule);
        if self.node().kind != "boss" {
            view["practice"] = json!(true);
            view["description"] = json!(rule.practice);
        }
        if let Some((p, _, _)) = self.variants.room.shell {
            view["shell"] = json!(p);
        }
        match rule.id.as_str() {
            "rime" => {
                view["stride"] = json!(self.variants.deck.stride);
                view["footprints"] = json!(self.variants.room.footprints);
            }
            "duet" => view["next_high"] = json!(self.variants.room.last_high.map(|high| !high)),
            _ => (),
        }
        view
    }
}

fn minion(u: &Unit) -> bool {
    u.role == "monster" && !u.boss && !u.passive
}

impl Game {
    pub(crate) fn challenge(&self, i: usize) -> &str {
        if !self.rule_target(i) {
            return "";
        }
        if self.units[i].boss && self.units[self.seats..i].iter().any(|a| a.boss) {
            return "";
        }
        self.active_boss_rule().map_or("", |r| r.id.as_str())
    }

    fn active_boss_rule(&self) -> Option<&Rule> {
        self.data.expedition.as_deref()?.boss_rule()
    }

    fn rule_target(&self, i: usize) -> bool {
        self.units[i].boss || self.units[i].status("apprentice") > 0
    }

    pub(super) fn boss_rule_start(&mut self) {
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        e.variants.room = Room::default();
        let Some(rule) = e.boss_rule() else {
            return;
        };
        let practice = e.node().kind != "boss";
        let description = if practice {
            &rule.practice
        } else {
            &rule.description
        };
        let original = e.node().map.as_ref().map_or("", |s| s.hint.as_str());
        self.data.dungeon.stages[self.stage].hint = format!("{description} {original}");
        let name = if practice {
            "boss_practice"
        } else {
            "boss_rule"
        };
        let marker = format!("{name}_{}", rule.id);
        // Announce on the party, never on the hidden boss's coordinates.
        let event = json!({"rule":rule.id,"title":rule.title,"description":description});
        let id = rule.id.clone();
        let plates = e.variants.deck.plates;
        let dazzle_bars = 5 + i64::from(e.cursed("endure"));
        self.effect(name, 0, event);
        self.mark(&marker);
        if practice
            && let Some(i) = (self.seats..self.units.len())
                .filter(|&i| minion(&self.units[i]) && self.units[i].alive())
                .max_by_key(|&i| self.units[i].hp_max)
        {
            self.status(i, "apprentice", 1);
        }
        match id.as_str() {
            "tether" | "fury" if !self.has_minions() => self.rule_scout(false),
            "hoist" | "dazzle" => {
                if id == "dazzle" {
                    for i in self.seats..self.units.len() {
                        if self.units[i].boss {
                            self.status(i, "segments", dazzle_bars);
                        }
                    }
                }
                self.hoist_start();
            }

            "plates" => {
                for i in self.seats..self.units.len() {
                    if self.rule_target(i) {
                        self.status(i, "plates", if practice { 2 } else { plates });
                    }
                }
            }
            "fuse" => {
                // Prefer a local fuse that was already going to spawn.
                let fuse = (self.seats..self.units.len()).find(|&i| {
                    let u = &self.units[i];
                    u.alive()
                        && minion(u)
                        && !self.rule_target(i)
                        && self.data.monsters[&u.kind]
                            .moves
                            .iter()
                            .any(|m| m.effect == "approach" && m.radius > 0.)
                });
                if let Some(i) = fuse {
                    self.arm_fuse(i);
                } else {
                    self.rule_scout(true);
                }
            }
            _ => (),
        }
    }

    fn has_minions(&self) -> bool {
        self.units
            .iter()
            .any(|u| minion(u) && u.alive() && u.status("apprentice") == 0)
    }

    fn arm_fuse(&mut self, i: usize) {
        self.data.expedition.as_mut().unwrap().variants.room.fuse = Some(i);
        self.status(i, "fuse", 1);
    }

    // Never add a unit in the middle of tracing a pellet. Shared bars summon
    // a single scout even if both bodies cross the threshold together.
    pub(super) fn boss_rule_after_turn(&mut self) {
        self.hoist_after_turn();
        let Some(rule) = self.active_boss_rule() else {
            return;
        };
        match rule.id.as_str() {
            "fuse" => self.resolve_shell(),
            "plates" => {
                let i = self.current;
                let deck = &self.data.expedition.as_ref().unwrap().variants.deck;
                let plates = deck.plates;
                if self.units[i].alive()
                    && self.units[i].boss
                    && self.units[i].status("plates") == 0
                    && self.units[i].times as i64 - self.units[i].value("shed")
                        >= deck.restore_after as i64
                {
                    self.status(i, "plates", plates / 2);
                }
            }
            "brood" => {
                let Some(phase) = self.units[self.seats..]
                    .iter()
                    .filter(|u| u.alive() && (u.boss || u.status("apprentice") > 0))
                    .map(|u| {
                        if u.boss {
                            u.status("phase")
                        } else {
                            1 + i64::from(u.hp <= u.hp_max / 2)
                        }
                    })
                    .max()
                else {
                    return;
                };
                let room = &mut self.data.expedition.as_mut().unwrap().variants.room;
                if phase > room.released_phase.max(1) {
                    room.released_phase = phase;
                    self.rule_scout(false);
                }
            }
            _ => (),
        }
    }

    fn rule_scout(&mut self, explosive: bool) {
        let Some(boss) = self
            .units
            .iter()
            .find(|a| (a.boss || a.status("apprentice") > 0) && a.alive())
        else {
            return;
        };
        let e = self.data.expedition.as_ref().unwrap();
        let deck = &e.variants.deck;
        let (pool, fallback) = if explosive {
            (&deck.shells, "spark")
        } else {
            (&deck.escorts, "crawler")
        };
        let kind = pool
            .get(&e.node().dungeon)
            .filter(|id| self.data.monsters.contains_key(*id))
            .map_or(fallback, String::as_str);
        let m = &self.data.monsters[kind];
        if m.role != "monster" || m.boss || m.passive || m.speed <= 0. {
            return;
        }
        // Search outwards from the inward flank. Avoid holes and occupied tiles.
        let g = &self.ground;
        let half = m.width * 0.5;
        let desired = boss.x + (g.span() / 2. - boss.x).signum() * (boss.width * 0.5 + half + 1.);
        let x = (0..g.width)
            .flat_map(|step| {
                let dx = step as f64 * g.cell;
                [desired - dx, desired + dx]
            })
            .find(|&x| {
                if !(half..=g.span() - half).contains(&x) {
                    return false;
                }
                let Some(y) = g.surface(x, g.top(), m.width) else {
                    return false;
                };
                let y = y + m.hover;
                let area = Rect([x - half, y], [x + half, y + m.height]);
                g.free(area)
                    && !self
                        .units
                        .iter()
                        .any(|u| u.alive() && u.rect().overlaps(area))
            });
        if let Some(x) = x {
            let kind = kind.to_owned();
            let hp = deck.escort_hp.min(m.hp);
            let i = self.units.len();
            self.spawn_hp(&kind, x, String::new(), Some(hp));
            self.mark("boss_scout");
            if explosive {
                self.arm_fuse(i);
            }
        }
    }

    fn resolve_shell(&mut self) {
        let e = self.data.expedition.as_mut().unwrap();
        let room = &mut e.variants.room;
        if let Some(i) = room.fuse
            && !self.units[i].alive()
        {
            room.fuse = None;
            // Its own detonation is not an interception.
            if self.current < self.seats {
                let p = self.units[i].feet();
                room.shell = Some((p, self.current, self.round));
                self.emit("shell_drop", Some(self.current), None, p, json!({}));
            }
            return;
        }
        if let Some((p, owner, round)) = room.shell
            && self.round > round
        {
            room.shell = None;
            let damage = e.variants.deck.shell_damage;
            if let Some(j) = self.nearest_rule_target(p) {
                let to = self.units[j].feet();
                self.emit(
                    "fragment",
                    Some(owner),
                    Some(j),
                    p,
                    json!({"ammo":"fuse","points":[p,to]}),
                );
                let old = self.hook_owner.replace(owner);
                self.hurt(j, damage as f64, to);
                self.hook_owner = old;
                self.mark("boss_fuse");
            }
        }
    }

    pub(crate) fn boss_rule_power(&self, source: usize) -> f64 {
        if let Some(rule) = self.active_boss_rule()
            && rule.id == "fury"
            && self.rule_target(source)
            && !self.has_minions()
        {
            return 1. + rule.percent as f64 / 100.;
        }
        1.
    }

    fn volley_bonus(&self, source: usize, rule: &Rule) -> i32 {
        let e = self.data.expedition.as_ref().unwrap();
        let room = &e.variants.room;
        if let Some((action, percent)) = room.volley
            && action == self.action_id
        {
            return percent;
        }
        let hero = &self.units[source];
        match rule.id.as_str() {
            "rime"
                if hero.status("bound") == 0
                    && hero.status("trapped") == 0
                    && room.footprints[source]
                        .is_some_and(|x| (x - hero.x).abs() + 1e-7 < e.variants.deck.stride) =>
            {
                -rule.percent
            }
            "duet"
                if hero.status("last_angle") > 0
                    && room
                        .last_high
                        .is_some_and(|high| high != (hero.status("last_angle") > 46)) =>
            {
                rule.percent
            }
            "reprisal" if hero.status("reprisal") > 0 => rule.percent,
            _ => 0,
        }
    }

    pub(crate) fn boss_rule_hit(&mut self, i: usize, source: usize, scaled: f64) -> f64 {
        if source < self.seats
            && scaled > 0.
            && let Some(rule) = self.active_boss_rule()
            && self.rule_target(i)
        {
            if rule.id == "plates" && self.units[i].status("plates") > 0 {
                let reduced = 0.;
                let left = self.units[i].status("plates") - 1;
                self.status(i, "plates", left);
                if left == 0 {
                    let turns = self.units[i].times as i64;
                    self.units[i].counters.insert("shed".into(), turns);
                    self.mark("plates_break");
                }
                return reduced;
            }
            let bonus = self.volley_bonus(source, rule);
            if bonus != 0 {
                return scaled * (1. + bonus as f64 / 100.);
            }
        }
        scaled
    }

    pub(super) fn boss_rule_damage(&mut self, i: usize, source: usize, hp: i32) {
        if hp <= 0 {
            return;
        }
        let Some(rule) = self.active_boss_rule() else {
            return;
        };
        if source >= self.seats {
            if rule.id == "reprisal"
                && self.rule_target(source)
                && i < self.seats
                && self.units[i].alive()
                && self.units[i].status("reprisal") == 0
            {
                self.status(i, "reprisal", 1);
            }
            return;
        }
        if rule.id == "tether" && !self.rule_target(i) && minion(&self.units[i]) {
            let amount = hp as f64 * rule.percent as f64 / 100.;
            self.transfer_to_boss(i, amount);
            return;
        }
        if !self.rule_target(i) || !matches!(rule.id.as_str(), "rime" | "duet" | "reprisal") {
            return;
        }
        let frost = rule.id == "rime";
        let duet = rule.id == "duet";
        let bonus = self.volley_bonus(source, rule);
        let e = self.data.expedition.as_mut().unwrap();
        let room = &mut e.variants.room;
        if room
            .volley
            .is_some_and(|(action, _)| action == self.action_id)
        {
            return;
        }
        room.volley = Some((self.action_id, bonus));
        if frost {
            room.footprints[source] = Some(self.units[source].x);
        } else if duet {
            // Zero means "no shot". Actual angles are stored as angle + 1.
            let angle = self.units[source].status("last_angle");
            if angle > 0 {
                room.last_high = Some(angle > 46);
            }
        } else if bonus > 0 {
            self.status(source, "reprisal", 0);
        }
        if bonus != 0 {
            self.effect("boss_volley", source, json!({"percent":bonus}));
            self.mark("boss_volley");
        }
    }

    fn nearest_rule_target(&self, point: Point) -> Option<usize> {
        (self.seats..self.units.len())
            .filter(|&j| self.rule_target(j) && self.units[j].alive() && !self.units[j].passive)
            .min_by(|&a, &b| {
                distance(self.units[a].feet(), point)
                    .total_cmp(&distance(self.units[b].feet(), point))
            })
    }

    fn transfer_to_boss(&mut self, i: usize, amount: f64) {
        if self
            .data
            .expedition
            .as_ref()
            .unwrap()
            .variants
            .room
            .transferring
        {
            return;
        }
        if let Some(j) = self.nearest_rule_target(self.units[i].feet()) {
            // Use normal defenses, on-hit mechanics, shared bars and phase caps.
            // A death burst triggered here must not feed another transfer.
            self.data
                .expedition
                .as_mut()
                .unwrap()
                .variants
                .room
                .transferring = true;
            self.hurt(j, amount, self.units[j].feet());
            self.data
                .expedition
                .as_mut()
                .unwrap()
                .variants
                .room
                .transferring = false;
            self.mark("boss_tether");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enter(g: &mut Game, position: usize) {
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
    }

    fn cage(id: &str) -> Game {
        let pool = ExpeditionPool::load("letters", &[])
            .unwrap()
            .with_boss_rule(id)
            .unwrap();
        let mut g = draft::arena(pool.draw(3).unwrap(), false, 3, 3);
        enter(&mut g, 11);
        assert_eq!(g.units[g.seats].kind, "eclipse");
        g.start_action();
        g
    }

    #[test]
    fn both_halves_rehearse_the_next_draw_without_spending_reward_rng() {
        let pool = ExpeditionPool::load("mixed", &[]).unwrap();
        let mut e = pool.draw(17).unwrap().expedition.unwrap();
        let rng = e.rng;
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..128 {
            e.variants = pool.bosses.draw(seed);
            for (preview, boss) in [(1, 4), (9, 11)] {
                e.position = preview;
                let id = e.boss_rule().unwrap().id.clone();
                assert_eq!(e.boss_rule_view()["practice"], true);
                e.position = boss;
                assert_eq!(e.boss_rule().unwrap().id, id);
                seen.insert(id);
            }
        }
        assert_eq!(seen.len(), IDS.len());
        assert_eq!(rng, e.rng);
        assert!(pool.with_boss_rule("unknown").is_err());
    }

    #[test]
    fn each_theme_announces_one_rule_and_one_apprentice() {
        for theme in ["letters", "jungle", "temple", "tower", "orchard"] {
            let mut pool = ExpeditionPool::load(theme, &[]).unwrap();
            for id in IDS {
                pool = pool.with_boss_rule(id).unwrap();
                let mut g = draft::arena(pool.draw(11).unwrap(), false, 3, 11);
                assert!(g.active_boss_rule().is_none());
                for p in [1, 4, 9, 11] {
                    enter(&mut g, p);
                    let preview = matches!(p, 1 | 9);
                    let kind = if preview {
                        "boss_practice"
                    } else {
                        "boss_rule"
                    };
                    let events: Vec<_> = g.events.iter().filter(|e| e["kind"] == kind).collect();
                    assert_eq!(events.len(), 1);
                    assert_eq!(events[0]["rule"], id);
                    assert!(
                        g.map()
                            .hint
                            .contains(events[0]["description"].as_str().unwrap())
                    );
                    assert_eq!(
                        g.units
                            .iter()
                            .filter(|u| u.status("apprentice") != 0)
                            .count(),
                        usize::from(preview)
                    );
                    assert!(!g.cleared());
                    if id == "fuse" {
                        assert!(g.units.iter().any(|u| u.status("fuse") == 1));
                    }
                }
            }
        }
    }

    #[test]
    fn baseline_and_fixed_rooms_never_add_variants() {
        let mut g = cage("none");
        assert!(g.active_boss_rule().is_none());
        assert!(g.expedition_view()["boss_rule"].is_null());
        assert_eq!(g.units.len(), g.seats + 1);
        enter(&mut g, 1);
        assert!(g.units.iter().all(|u| u.status("apprentice") == 0));
        let mut d = Data::load("jungle").unwrap();
        d.isolate(2).unwrap();
        let mut fixed = Game::new(d, false, 1, 3);
        let hint = fixed.map().hint.clone();
        fixed.boss_rule_start();
        assert_eq!(fixed.map().hint, hint);
        assert_eq!(fixed.boss_rule_hit(1, 0, 120.), 120.);
        assert_eq!(fixed.boss_rule_power(1), 1.);
    }

    #[test]
    fn linked_damage_obeys_the_bar_lock_and_the_helper_is_optional() {
        let mut g = cage("tether");
        let (i, scout) = (g.seats, g.seats + 1);
        let hp = g.units[i].hp;
        g.hurt(scout, 80., g.units[scout].feet());
        let expected = (0.8 * g.active_boss_rule().unwrap().percent as f64).round() as i32;
        assert_eq!(hp - g.units[i].hp, expected);
        for _ in 0..3 {
            g.start_action();
            g.hurt(i, 100000., g.units[i].feet());
            let left = g.units[i].hp;
            g.hurt(scout, 5., g.units[scout].feet());
            assert_eq!(g.units[i].hp, left);
        }
        assert!(g.units[scout].alive() && g.cleared());

        let mut g = cage("fury");
        assert_eq!(g.boss_rule_power(g.seats), 1.);
        g.down(g.seats + 1);
        assert!(g.boss_rule_power(g.seats) > 1.);
    }

    #[test]
    fn shared_phase_releases_only_one_scout_and_nothing_on_defeat() {
        let mut g = cage("brood");
        let i = g.seats;
        let count = g.units.len();
        for phase in [2, 3, 3] {
            g.start_action();
            g.hurt(i, 100000., g.units[i].feet());
            g.boss_rule_after_turn();
            g.boss_rule_after_turn();
            assert_eq!(g.units.len(), count + phase - 1);
        }
        assert!(g.cleared());

        let pool = ExpeditionPool::load("temple", &[])
            .unwrap()
            .with_boss_rule("brood")
            .unwrap();
        let mut pair = draft::arena(pool.draw(3).unwrap(), false, 3, 3);
        enter(&mut pair, 4);
        let count = pair.units.len();
        for j in pair.seats..count {
            if pair.units[j].boss {
                pair.status(j, "phase", 2);
            }
        }
        pair.boss_rule_after_turn();
        assert_eq!(pair.units.len(), count + 1);
    }

    #[test]
    fn movement_arcs_and_retaliation_are_locked_per_volley() {
        let mut g = cage("rime");
        let i = g.seats;
        let p = g.units[i].feet();
        g.hurt(i, 10., p);
        assert_eq!(g.boss_rule_hit(i, 0, 100.), 100.);
        g.start_action();
        assert!(g.boss_rule_hit(i, 0, 100.) < 100.);
        g.status(0, "bound", 1);
        assert_eq!(g.boss_rule_hit(i, 0, 100.), 100.);
        g.status(0, "bound", 0);
        g.units[0].x += g.data.expedition.as_ref().unwrap().variants.deck.stride;
        assert_eq!(g.boss_rule_hit(i, 0, 100.), 100.);

        let mut g = cage("duet");
        g.status(0, "last_angle", 46);
        g.hurt(i, 10., p);
        g.current = 1;
        g.start_action();
        g.status(1, "last_angle", 47);
        let hp = g.units[i].hp;
        g.hurt(i, 100., p);
        g.hurt(i, 100., p);
        assert_eq!(
            hp - g.units[i].hp,
            2 * (100 + g.active_boss_rule().unwrap().percent)
        );
        assert_eq!(g.expedition_view()["boss_rule"]["next_high"], false);
        g.start_action();
        assert_eq!(g.boss_rule_hit(i, 1, 100.), 100.);

        let mut g = cage("reprisal");
        g.current = i;
        g.hurt(0, 100., g.units[0].feet());
        assert_eq!(g.units[0].status("reprisal"), 1);
        g.current = 0;
        g.start_action();
        g.hurt(i, 100., p);
        assert_eq!(g.units[0].status("reprisal"), 0);
        assert!(g.boss_rule_hit(i, 0, 100.) > 100.);
        g.start_action();
        assert_eq!(g.boss_rule_hit(i, 0, 100.), 100.);
    }

    #[test]
    fn broken_plates_regrow_after_three_boss_actions() {
        let mut g = cage("plates");
        let i = g.seats;
        let hp = g.units[i].hp;
        for left in (0..12).rev() {
            g.hurt(i, 10., g.units[i].feet());
            assert_eq!(g.units[i].status("plates"), left);
        }
        assert_eq!(hp, g.units[i].hp);
        g.hurt(i, 10., g.units[i].feet());
        assert_eq!(g.units[i].hp, hp - 10);
        g.current = i;
        for action in 1..=3 {
            g.units[i].times = action;
            g.boss_rule_after_turn();
            let plates = if action == 3 { 6 } else { 0 };
            assert_eq!(g.units[i].status("plates"), plates);
        }
    }

    #[test]
    fn only_an_intercepted_fuse_leaves_one_delayed_shell() {
        let mut g = cage("fuse");
        let i = g.seats;
        let fuse = g.units.iter().position(|u| u.status("fuse") == 1).unwrap();
        let hp = g.units[i].hp;
        let mut exploded = g.clone();
        exploded.current = fuse;
        exploded.down(fuse);
        exploded.boss_rule_after_turn();
        assert!(exploded.expedition_view()["boss_rule"]["shell"].is_null());

        g.hurt(fuse, 10000., g.units[fuse].feet());
        g.boss_rule_after_turn();
        assert!(g.expedition_view()["boss_rule"]["shell"].is_array());
        assert_eq!(hp, g.units[i].hp);
        g.round += 1;
        g.start_action();
        g.boss_rule_after_turn();
        g.boss_rule_after_turn();
        assert_eq!(
            hp - g.units[i].hp,
            g.data
                .expedition
                .as_ref()
                .unwrap()
                .variants
                .deck
                .shell_damage
        );
        assert!(g.expedition_view()["boss_rule"]["shell"].is_null());
    }
}
