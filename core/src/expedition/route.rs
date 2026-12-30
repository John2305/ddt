//! A route is drawn before the first turn. Combat, rewards and the choices a
//! party actually makes never advance the generator for another room.
use crate::*;

const FIGHTS: [usize; 6] = [1, 2, 3, 7, 9, 10];

#[derive(Clone, Debug, Serialize)]
pub struct Node {
    pub id: String,
    pub kind: String,
    pub dungeon: String,
    pub rule: String,
    pub modifier: String,
    pub name: String,
    #[serde(skip)]
    pub map: Option<Stage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    themes: BTreeMap<String, Theme>,
    variants: BTreeMap<String, Variant>,
    width: f64,
    headroom: f64,
    layers: [String; 3],
    bedrock: f64,
    pedestal_percent: usize,
    trench: Vec<u8>,
    modifiers: Vec<String>,
    players: [f64; 3],
    opening_x: Vec<f64>,
    wave_x: Vec<Vec<f64>>,
    battle: [Encounter; 6],
    elite: [Encounter; 5],
    arenas: Vec<Arena>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Theme {
    rule: String,
    source: String,
    middle: Vec<String>,
    last: Vec<String>,
    pools: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Variant {
    base: String,
    skin: String,
    title: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Encounter {
    counts: [usize; 3],
    line: Vec<String>,
    per_wave: [usize; 3],
    waves: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arena {
    ground: f64,
    #[serde(default)]
    deep: bool,
    name: String,
    title: String,
    hint: String,
    #[serde(default)]
    blocks: Vec<[f64; 5]>,
    #[serde(default)]
    shapes: Vec<Shape>,
}

struct Draw(u64);

impl Draw {
    fn index(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        (mix(self.0) % n as u64) as usize
    }

    fn pick<'a, T>(&mut self, entries: &'a [T]) -> &'a T {
        &entries[self.index(entries.len())]
    }
}

pub struct RoutePool {
    data: Data,
    settings: Settings,
    rooms: BTreeMap<String, Stage>,
    themes: Vec<String>,
    pools: BTreeMap<String, Vec<String>>,
    middle: Vec<String>,
    last: Vec<String>,
}

impl RoutePool {
    pub fn load(theme: &str) -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("route.toml");
        let settings: Settings = crate::config::read(&path)?;
        let mut rooms = BTreeMap::new();
        let mut base = None;
        for id in Data::dungeons()? {
            let mut data = Data::load(&id)?;
            for map in data.dungeon.stages.drain(..) {
                rooms.insert(format!("{id}/{}", map.name), map);
            }
            base.get_or_insert(data);
        }
        let mut data = base.ok_or("no dungeons installed")?;
        data.dungeon.hard.clear();
        data.dungeon.title.clear();
        data.dungeon.order = 0;
        let mut pool = Self {
            data,
            settings,
            rooms,
            themes: vec![],
            pools: BTreeMap::new(),
            middle: vec![],
            last: vec![],
        };
        pool.prepare(theme)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        pool.check()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(pool)
    }

    pub fn base(&self) -> &Data {
        &self.data
    }

    pub fn rules(&self) -> BTreeMap<String, String> {
        let mut names: BTreeMap<_, _> = self
            .settings
            .themes
            .iter()
            .map(|(id, t)| (id.clone(), t.rule.clone()))
            .collect();
        names.insert("mixed".into(), String::new());
        names
    }

    fn prepare(&mut self, theme: &str) -> Result<(), String> {
        let c = &self.settings;
        let monsters = &mut self.data.monsters;
        for (name, v) in &c.variants {
            if monsters.contains_key(name) || v.title.trim().is_empty() {
                return Err(format!("variants.{name}: duplicate ID or missing title"));
            }
            let get = |id: &str| {
                monsters
                    .get(id)
                    .ok_or_else(|| format!("variants.{name}: missing monster {id}"))
            };
            let mut spec = get(&v.base)?.clone();
            spec.model = get(&v.skin)?.model.clone();
            spec.title = v.title.clone();
            monsters.insert(name.clone(), spec);
        }
        for (id, t) in &c.themes {
            if theme != "mixed" && id != theme {
                continue;
            }
            if id == "mixed"
                || t.rule.trim().is_empty()
                || !self.rooms.contains_key(&format!("{id}/{}", t.source))
            {
                return Err(format!("themes.{id}: invalid theme, rule or source"));
            }
            for e in c.battle.iter().chain(&c.elite) {
                for group in e.line.iter().chain(&e.waves) {
                    if t.pools.get(group).is_none_or(Vec::is_empty) {
                        return Err(format!("themes.{id}: missing or empty pool {group}"));
                    }
                }
            }
            self.themes.push(id.clone());
            self.middle
                .extend(t.middle.iter().map(|name| format!("{id}/{name}")));
            self.last
                .extend(t.last.iter().map(|name| format!("{id}/{name}")));
            for (group, entries) in &t.pools {
                self.pools
                    .entry(group.clone())
                    .or_default()
                    .extend(entries.iter().cloned());
            }
        }
        if self.themes.is_empty() {
            return Err(format!("unknown theme {theme:?}"));
        }
        Ok(())
    }

    fn check(&self) -> Result<(), String> {
        let c = &self.settings;
        if !(0.1..=2.).contains(&c.bedrock) || c.pedestal_percent > 100 {
            return Err("invalid bedrock depth or pedestal chance".into());
        }
        if self.middle.is_empty() || self.middle.iter().any(|m| self.last.iter().all(|f| f == m)) {
            return Err("expected two distinct boss rooms for every draw".into());
        }
        for id in self.middle.iter().chain(&self.last) {
            let stage = self.boss(id)?;
            self.data
                .check_stage(&stage)
                .map_err(|e| format!("{id}: {e}"))?;
        }
        if c.trench.is_empty() || c.trench.iter().any(|v| !matches!(v, 0 | 2..=4)) {
            return Err("trench: expected at least one of 0, 2, 3, 4".into());
        }
        if c.modifiers.is_empty()
            || c.modifiers
                .iter()
                .any(|m| !matches!(m.as_str(), "" | "calm" | "light" | "grace" | "crates"))
        {
            return Err("modifiers: missing or unknown modifier".into());
        }
        let mut width = 0_f64;
        for (name, pool) in &self.pools {
            if pool.is_empty() {
                return Err(format!("pools.{name}: empty monster pool"));
            }
            for kind in pool {
                let spec = self
                    .data
                    .monsters
                    .get(kind)
                    .ok_or_else(|| format!("pools.{name}: unknown monster {kind}"))?;
                if spec.boss
                    || spec.passive
                    || spec.role != "monster"
                    || spec.moves.iter().chain(&spec.traits).any(|m| {
                        matches!(
                            m.effect.as_str(),
                            "escort" | "gauntlet" | "steal" | "ambush"
                        ) || (m.effect == "throw" && !m.kind.is_empty())
                    })
                {
                    return Err(format!("pools.{name}: {kind} requires its own room"));
                }
                width = width.max(spec.width);
            }
        }
        for (i, e) in c.battle.iter().chain(&c.elite).enumerate() {
            if e.counts[0] == 0
                || !e.counts.is_sorted()
                || e.counts[2] != e.line.len()
                || e.line.len() > c.opening_x.len()
                || !c.opening_x.len().is_multiple_of(2)
                || e.per_wave[0] == 0
                || !e.per_wave.is_sorted()
                || e.waves.is_empty()
                || e.waves.len() > c.wave_x.len()
                || c.wave_x[..e.waves.len()]
                    .iter()
                    .any(|row| row.len() < e.per_wave[2].max(2))
            {
                return Err(format!(
                    "encounter {i}: invalid party sizes or wave positions"
                ));
            }
        }
        if c.arenas.len() < FIGHTS.len() {
            return Err("arenas: one distinct arena per normal battle required".into());
        }
        let mut names = std::collections::BTreeSet::new();
        for a in &c.arenas {
            if !names.insert(&a.name) {
                return Err(format!("arenas: duplicate name {}", a.name));
            }
            let map = self.battle(&self.themes[0], a, &c.battle[0], &mut Draw(0));
            self.data
                .check_stage(&map)
                .map_err(|e| format!("{}: {e}", a.name))?;
            let ground = Ground::new(&self.data.r, &map);
            let half = width / 2.;
            let bounds = half..=ground.span() - half;
            for row in std::iter::once(&c.opening_x).chain(&c.wave_x) {
                for (i, &x) in row.iter().enumerate() {
                    let room = (self.data.r.width + width) / 2.;
                    if !bounds.contains(&x)
                        || ground.surface(x, ground.top(), width).is_none()
                        || row[..i].iter().any(|other| (x - other).abs() < width)
                        || c.players.iter().any(|p| (x - p).abs() < room)
                    {
                        return Err(format!("{}: unsafe spawn at {x}", a.name));
                    }
                }
            }
        }
        Ok(())
    }

    fn boss(&self, id: &str) -> Result<Stage, String> {
        let mut map = self
            .rooms
            .get(id)
            .ok_or_else(|| format!("missing room {id}"))?
            .clone();
        // Orchard checkpoints only have meaning in a room with retries.
        if map.fail == "lives" {
            map.fail = "party_down".into();
            map.limit = 0;
            map.params.remove("solo_limit");
            map.params.remove("duo_limit");
            for list in [&mut map.spawns, &mut map.solo_spawns, &mut map.duo_spawns] {
                list.retain(|s| s.kind != "flag");
            }
        }
        for list in [&map.spawns, &map.solo_spawns, &map.duo_spawns] {
            if !list.is_empty()
                && !list.iter().any(|s| {
                    let m = &self.data.monsters[&s.kind];
                    m.role == "monster"
                        && m.boss
                        && !m.passive
                        && (s.id == map.clear
                            || (map.clear == "together" && map.targets.contains(&s.id)))
                })
            {
                return Err(format!("{id}: missing boss as victory target"));
            }
        }
        Ok(map)
    }

    fn battle(&self, id: &str, arena: &Arena, e: &Encounter, rng: &mut Draw) -> Stage {
        let c = &self.settings;
        let t = &c.themes[id];
        let source = &self.rooms[&format!("{id}/{}", t.source)];
        let reverse = rng.index(2);
        let line: Vec<_> = e
            .line
            .iter()
            .enumerate()
            .map(|(i, pool)| Spawn {
                id: String::new(),
                kind: rng.pick(&self.pools[pool]).clone(),
                x: c.opening_x[i ^ reverse],
            })
            .collect();
        let mut waves = Vec::new();
        for (round, pool) in e.waves.iter().enumerate() {
            let row = &c.wave_x[round];
            for i in 0..e.per_wave[2] {
                let entry = if i < 2 {
                    i ^ ((round + reverse) % 2)
                } else {
                    i
                };
                waves.push(Wave {
                    kind: rng.pick(&self.pools[pool]).clone(),
                    x: vec![row[entry]],
                    start: round + 2,
                    every: 1,
                    repeats: e.per_wave.map(|count| i32::from(i < count)),
                });
            }
        }
        let flying = line
            .iter()
            .map(|s| &s.kind)
            .chain(waves.iter().map(|w| &w.kind))
            .any(|kind| self.data.monsters[kind].hover > 0.);
        let trench = if flying { 1 } else { *rng.pick(&c.trench) };
        let mut params = Values::from([("trench".into(), f64::from(trench))]);
        let mut shapes = Vec::new();
        if arena.deep {
            params.insert("deep".into(), 1.);
            let height = arena.ground / 4.;
            for (n, label) in c.layers.iter().enumerate() {
                shapes.push(Shape {
                    kind: "rect".into(),
                    y: n as f64 * height,
                    width: c.width,
                    height,
                    surface: label.clone(),
                    ..Shape::default()
                });
            }
            shapes.push(Shape {
                kind: "rect".into(),
                height: c.bedrock,
                width: c.width,
                tile: 2,
                surface: "rock".into(),
                ..Shape::default()
            });
        }
        shapes.extend(arena.shapes.iter().cloned());
        // Start with a blank stage so old quest targets, damage multipliers,
        // endless reinforcements and revive rules cannot leak into a fight.
        Stage {
            name: arena.name.clone(),
            title: arena.title.clone(),
            hint: arena.hint.clone(),
            surface: source.surface.clone(),
            size: [c.width, arena.ground + c.headroom],
            ground: arena.ground,
            blocks: arena.blocks.clone(),
            shapes,
            params,
            players: c.players.to_vec(),
            clear: "all".into(),
            fail: "party_down".into(),
            solo_spawns: line[..e.counts[0]].to_vec(),
            duo_spawns: line[..e.counts[1]].to_vec(),
            spawns: line,
            waves,
            ..Stage::default()
        }
    }

    pub fn draw(&self, seed: u64) -> Result<Vec<Vec<Node>>, String> {
        let c = &self.settings;
        let mut rng = Draw(seed ^ 0x998bfa5fe846ea9b);
        let middle = rng.pick(&self.middle);
        let finals: Vec<_> = self.last.iter().filter(|key| *key != middle).collect();
        let last = *rng.pick(&finals);
        // One guaranteed camp and one guaranteed event. Both boss approaches
        // offer rest, and two stops still let the party choose either option.
        let camp = *rng.pick(&[4, 11]);
        let event = *rng.pick(&[6, 8]);
        let mut arenas: Vec<_> = c.arenas.iter().collect();
        for i in (1..arenas.len()).rev() {
            arenas.swap(i, rng.index(i + 1));
        }
        // Offset the second lane so even switching paths never gives the
        // same arena in adjacent ordinary fights.
        let offset = 2 + rng.index(arenas.len() - 3);
        let mut themes: Vec<_> = self.themes.iter().collect();
        for i in (1..themes.len()).rev() {
            themes.swap(i, rng.index(i + 1));
        }
        let mut route = Vec::new();
        for floor in 1..=12 {
            let kinds: &[&str] = match floor {
                1 => &["battle"],
                2 => &["battle", "battle"],
                5 | 12 => &["boss"],
                n if n == camp => &["rest"],
                n if n == event => &["event"],
                4 | 6 | 8 | 11 => &["rest", "event"],
                _ => &["battle", "elite"],
            };
            let mut row = Vec::new();
            for (lane, &kind) in kinds.iter().enumerate() {
                let key = (floor * 2 + lane) as u64;
                let mut room_rng = Draw(mix(seed ^ 0x61c8864680b583eb ^ key));
                let (dungeon, map) = match kind {
                    "boss" => {
                        let id = if floor == 5 { middle } else { last };
                        {
                            let mut stage = self.boss(id)?;
                            if room_rng.index(100) < c.pedestal_percent {
                                stage.params.insert("pedestal".into(), 1.);
                            }
                            (id.split_once('/').unwrap().0, Some(stage))
                        }
                    }
                    "battle" | "elite" => {
                        let i = FIGHTS.iter().position(|&n| n == floor).unwrap();
                        let a = arenas[(i + lane * offset) % arenas.len()];
                        let e = if kind == "battle" {
                            &c.battle[i]
                        } else {
                            &c.elite[i - 1]
                        };
                        let id = themes[(i + lane) % themes.len()];
                        (id.as_str(), Some(self.battle(id, a, e, &mut room_rng)))
                    }
                    _ => ("", None),
                };
                let modifier = if floor > 1 && map.is_some() {
                    room_rng.pick(&c.modifiers).clone()
                } else {
                    String::new()
                };
                row.push(Node {
                    id: format!("{floor}_{}", lane + 1),
                    kind: kind.into(),
                    dungeon: dungeon.into(),
                    rule: c
                        .themes
                        .get(dungeon)
                        .map(|t| t.rule.clone())
                        .unwrap_or_default(),
                    name: map.as_ref().map(|s| s.name.clone()).unwrap_or_default(),
                    modifier,
                    map,
                });
            }
            route.push(row);
        }
        Ok(route)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn population(s: &Stage, seat: usize) -> usize {
        let line = [&s.solo_spawns, &s.duo_spawns, &s.spawns][seat];
        line.len()
            + s.waves
                .iter()
                .map(|w| w.repeats[seat] as usize * w.x.len())
                .sum::<usize>()
    }

    #[test]
    fn stable_forks_and_private_encounters() {
        let pool = RoutePool::load("mixed").unwrap();
        let mut signatures = BTreeSet::new();
        for seed in [0, 1, 13, 777, u64::MAX] {
            let rows = pool.draw(seed).unwrap();
            let again = pool.draw(seed).unwrap();
            assert_eq!(json!(rows), json!(again));
            assert_eq!(rows.len(), 12);
            assert_eq!(rows.iter().filter(|r| r[0].map.is_some()).count(), 8);
            for kind in ["rest", "event"] {
                assert!(rows.iter().any(|r| r.len() == 1 && r[0].kind == kind));
            }
            for i in [3, 10] {
                assert!(rows[i].iter().any(|n| n.kind == "rest"));
            }
            let mut ids = BTreeSet::new();
            let mut layouts = BTreeSet::new();
            let mut themes = BTreeSet::new();
            for (i, row) in rows.iter().enumerate() {
                let kinds: Vec<_> = row.iter().map(|n| n.kind.as_str()).collect();
                match i + 1 {
                    1 => assert_eq!(kinds, ["battle"]),
                    2 => assert_eq!(kinds, ["battle", "battle"]),
                    5 | 12 => assert_eq!(kinds, ["boss"]),
                    4 | 6 | 8 | 11 => assert!(row.iter().all(|n| n.map.is_none())),
                    _ => {
                        assert_eq!(kinds, ["battle", "elite"]);
                        assert_ne!(row[0].name, row[1].name);
                        for seat in 0..3 {
                            let count = |k: usize| population(row[k].map.as_ref().unwrap(), seat);
                            assert!(count(1) > count(0));
                        }
                    }
                }
                if row[0].kind == "battle" {
                    assert!(layouts.insert(&row[0].name));
                    themes.insert(&row[0].dungeon);
                }
                for (j, node) in row.iter().enumerate() {
                    assert!(ids.insert(&node.id));
                    assert!(json!(node).get("map").is_none());
                    assert_eq!(json!(node.map), json!(again[i][j].map));
                    if let Some(s) = &node.map {
                        pool.base().check_stage(s).unwrap();
                        assert_eq!(node.rule, pool.settings.themes[&node.dungeon].rule);
                    }
                }
            }
            assert_eq!(themes.len(), pool.themes.len().min(FIGHTS.len()));
            signatures.insert(serde_json::to_string(&rows).unwrap());
        }
        assert_eq!(signatures.len(), 5);
    }

    #[test]
    fn themed_rooms_keep_local_models_and_real_bosses_for_every_party_size() {
        for (theme, rule) in [
            ("letters", "darkness"),
            ("jungle", "growth"),
            ("temple", "gravity"),
            ("tower", "clock"),
            ("orchard", "rebirth"),
        ] {
            let pool = RoutePool::load(theme).unwrap();
            assert_eq!(pool.rules()[theme], rule);
            let data = pool.base();
            for (id, variant) in &pool.settings.variants {
                let v = &data.monsters[id];
                assert_eq!(v.model, data.monsters[&variant.skin].model);
                assert_eq!(v.hp, data.monsters[&variant.base].hp);
                assert_eq!(v.speed, data.monsters[&variant.base].speed);
            }
            let rows = pool.draw(921).unwrap();
            for node in rows.iter().flatten().filter(|n| n.map.is_some()) {
                assert_eq!(node.dungeon, theme);
                assert_eq!(node.rule, rule);
                let s = node.map.as_ref().unwrap();
                assert_eq!(s.fail, "party_down");
                if node.kind == "boss" {
                    for seats in 1..=3 {
                        let mut d = data.clone();
                        d.dungeon.stages.push(s.clone());
                        let g = Game::new(d, false, seats, 921);
                        assert!(g.units.iter().any(|u| u.boss && u.alive() && !u.passive));
                        assert!(!g.cleared() && !g.failed());
                    }
                    continue;
                }
                let local = &pool.settings.themes[theme].pools;
                let mut air = false;
                for kind in s
                    .spawns
                    .iter()
                    .map(|a| &a.kind)
                    .chain(s.waves.iter().map(|w| &w.kind))
                {
                    assert!(local.values().any(|p| p.contains(kind)));
                    let spec = &data.monsters[kind];
                    air |= spec.hover > 0.;
                    assert!(spec.role == "monster" && !spec.boss && !spec.passive);
                }
                assert_eq!(s.params["trench"] == 1., air);
                assert!(s.waves.iter().all(|w| w.start >= 2 && w.repeats[2] == 1));
            }
        }
    }

    #[test]
    fn deep_strata_leave_a_rock_bed_but_shallow_soil_still_opens_to_the_void() {
        let pool = RoutePool::load("letters").unwrap();
        let rows = pool.draw(14).unwrap();
        let mut depths = BTreeSet::new();
        for row in rows.iter().filter(|r| r[0].kind == "battle") {
            let s = row[0].map.as_ref().unwrap();
            let mut g = Ground::seeded(&pool.base().r, s, 14);
            let x = g.span() / 2.;
            if s.params.get("deep") == Some(&1.) {
                assert_eq!(s.ground, 12.);
                depths.insert((s.ground * 10.) as usize);
                for (i, label) in ["ore", "bone", "stone", "brick"].iter().enumerate() {
                    let y = s.ground * (i as f64 + 0.5) / 4.;
                    assert_eq!(g.surface_name(g.width / 2, (y / g.cell) as usize), *label);
                }
            }
            for step in 0..=32 {
                g.crater([x, step as f64 * 0.5], 0.75);
            }
            let y = g.surface(x, g.top(), pool.base().r.width);
            if s.params.get("deep") == Some(&1.) {
                assert_eq!(y, Some(1.));
            } else {
                assert!(y.is_none());
            }
        }
        assert_eq!(depths.len(), 1);
    }

    #[test]
    fn removing_initial_foes_does_not_skip_later_waves() {
        let pool = RoutePool::load("letters").unwrap();
        let rows = pool.draw(42).unwrap();
        let stage = rows[9][1].map.as_ref().unwrap();
        for seats in 1..=3 {
            let mut d = pool.base().clone();
            d.dungeon.stages.push(stage.clone());
            let mut g = Game::new(d, false, seats, 42);
            while g.selecting() {
                g.choose(0).unwrap();
            }
            for _ in 0..=stage.waves.len() {
                for i in seats..g.units.len() {
                    if g.units[i].alive() {
                        g.down(i);
                    }
                }
                if g.goal("pending") == 0 {
                    break;
                }
                assert!(!g.cleared());
                for i in 0..seats {
                    g.end_activation(i);
                }
            }
            assert_eq!(g.goal("pending"), 0);
            assert_eq!(g.units.len(), seats + population(stage, seats - 1));
            assert!(g.cleared());
        }
    }
}
