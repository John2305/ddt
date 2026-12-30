use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

#[path = "difficulty.rs"]
mod difficulty;
#[path = "duels.rs"]
mod duels;
pub use difficulty::*;
#[path = "validation.rs"]
mod validation;

pub type Values = BTreeMap<String, f64>;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub cell: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
    pub origin: f64,
    pub angle: [i32; 2],
    pub power: [i32; 2],
    pub initial_angle: i32,
    pub velocity: f64,
    pub gravity: f64,
    pub drag: f64,
    pub wind_factor: f64,
    pub wind_limit: f64,
    pub wind_change: f64,
    pub crater: f64,
    pub full_range: f64,
    pub blast: f64,
    pub edge: f64,
    pub damage: f64,
    pub hp: i32,
    pub friendly_fire: bool,
    pub friendly_ice: bool,
    pub walk: f64,
    pub stairs: i32,
    pub climb_cells: i32,
    pub speed: f64,
    pub delay: f64,
    pub early: f64,
    pub queue: usize,
    pub stamina: f64,
    pub move_cost: f64,
    pub min_item_cost: f64,
    pub turn_seconds: Vec<u32>,
    pub default_seconds: u32,
    pub angle_rate: f64,
    pub charge_time: f64,
    pub double_delay: f64,
    pub double_scale: f64,
    pub fork_angle: f64,
    pub fork_scale: f64,
    pub power_bonus: f64,
    pub power_limit: usize,
    pub heal: f64,
    pub plane_interval: i32,
    pub plane_limit: i32,
    pub landing: f64,
    pub preview: f64,
    pub recovery: f64,
    pub revive: f64,
    pub options: usize,
    pub box_period: usize,
    pub box_limit: usize,
    pub box_size: f64,
    pub ghost_range: f64,
    pub hp_scale: [f64; 3],
    #[serde(default = "difficulty::hp_scale")]
    pub hard_hp: f64,
    #[serde(default = "difficulty::damage_scale")]
    pub hard_damage: f64,
    pub ready_ms: u64,
    pub think_ms: u64,
    pub batch_ms: u64,
    pub errors: u32,
    pub note_length: usize,
    pub bot_heal_ratio: f64,
    pub bot_pickup: f64,
    pub bot_angle_error: i32,
    pub bot_power_error: i32,
    #[serde(default)]
    pub bot_lob_range: f64,
    #[serde(default)]
    pub bot_lob_angle: i32,
    pub view_width: f64,
    pub impact_pause: f64,
    pub bot_pause: f64,
    pub items: Values,
    pub boxes: Values,
    pub boosts: BTreeMap<String, Values>,
    pub duel: Stage,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    #[serde(default)]
    pub waves: Vec<Wave>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub surface: String,
    #[serde(default)]
    pub shapes: Vec<crate::Shape>,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default)]
    pub required: i64,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub params: Values,
    #[serde(default)]
    pub duo_spawns: Vec<Spawn>,
    #[serde(default)]
    pub name: String,
    pub size: [f64; 2],
    pub ground: f64,
    pub players: Vec<f64>,
    #[serde(default)]
    pub blocks: Vec<[f64; 5]>,
    #[serde(default)]
    pub spawns: Vec<Spawn>,
    #[serde(default)]
    pub solo_spawns: Vec<Spawn>,
    #[serde(default)]
    pub clear: String,
    #[serde(default)]
    pub fail: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    pub kind: String,
    pub x: Vec<f64>,
    pub start: usize,
    pub every: usize,
    pub repeats: [i32; 3],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    pub kind: String,
    pub x: f64,
    #[serde(default)]
    pub id: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Monster {
    #[serde(default)]
    pub title: String,
    #[serde(default = "monster_role")]
    pub role: String,
    #[serde(default)]
    pub hover: f64,
    #[serde(default)]
    pub fixed_hp: bool,
    #[serde(default)]
    pub initial_hp: Option<i32>,
    #[serde(default)]
    pub passive: bool,
    #[serde(default)]
    pub passable: bool,
    pub hp: i32,
    pub speed: f64,
    pub width: f64,
    pub height: f64,
    pub model: String,
    pub weak: [f64; 3],
    #[serde(default)]
    pub boss: bool,
    pub traits: Vec<Move>,
    pub moves: Vec<Move>,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Move {
    pub title: String,
    pub description: String,
    pub activation: usize,
    pub allies: Option<usize>,
    pub status: String,
    pub previous: String,
    pub id: String,
    pub effect: String,
    pub kind: String,
    pub fallback: String,
    pub every: usize,
    pub near: f64,
    pub below: f64,
    pub min_players: usize,
    pub damage: f64,
    pub range: f64,
    pub distance: f64,
    pub error: f64,
    pub radius: f64,
    pub hp: i32,
    pub count: usize,
    pub scale: f64,
    pub speed: f64,
    pub duration: usize,
    #[serde(default)]
    pub params: BTreeMap<String, serde_json::Value>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dungeon {
    #[serde(default)]
    pub hard: Vec<HardMove>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub order: usize,
    pub stages: Vec<Stage>,
}
#[derive(Clone, Debug)]
pub struct Data {
    pub hard: bool,
    pub expedition: Option<Box<crate::Expedition>>,
    pub r: Rules,
    pub monsters: BTreeMap<String, Monster>,
    pub dungeon: Dungeon,
}
impl Default for Rules {
    fn default() -> Self {
        toml::from_str(include_str!("../../config/rules.toml")).unwrap()
    }
}

/// Cargo starts each test inside its package, one level below the shared data.
/// Prefer the entire local directory, even if an individual file is missing.
pub(crate) fn folder() -> &'static Path {
    let (here, above) = (Path::new("config"), Path::new("../config"));
    if matches!(here.try_exists(), Ok(false))
        && Path::new("Cargo.toml").is_file()
        && Path::new("../Cargo.toml").is_file()
        && above.is_dir()
    {
        above
    } else {
        here
    }
}

pub(crate) fn expedition_dir() -> std::path::PathBuf {
    folder().join("expedition")
}

fn parse<T: serde::de::DeserializeOwned>(path: &Path, text: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|e| {
        let message = e.message();
        // Avoid dumping the full list of rule keys into the in-game error dialog.
        if message.starts_with("unknown field") || message.starts_with("missing field") {
            let reason = message.split(", expected ").next().unwrap_or(message);
            let line = e
                .span()
                .and_then(|s| text.get(..s.start))
                .map(|prefix| prefix.bytes().filter(|b| *b == b'\n').count() + 1);
            if let Some(n) = line {
                return format!("{}:{n}: {reason}", path.display());
            }
            return format!("{}: {reason}", path.display());
        }
        format!("{}: {e}", path.display())
    })
}
pub(crate) fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(path, &text)
}

fn monster_role() -> String {
    "monster".into()
}
impl Move {
    pub fn conditional(&self) -> bool {
        self.activation > 0
            || self.every > 0
            || self.near > 0.
            || self.below > 0.
            || self.allies.is_some()
            || !self.status.is_empty()
            || !self.previous.is_empty()
    }
}
impl Data {
    pub(crate) fn check_stage(&self, map: &Stage) -> Result<(), String> {
        validation::stage(self, map, false)
    }
    pub fn isolate(&mut self, n: usize) -> Result<(), String> {
        if n > 0 {
            if self.expedition.is_some() {
                return Err("cannot isolate one room of an expedition".into());
            }
            let s = self
                .dungeon
                .stages
                .get(n - 1)
                .ok_or("stage outside dungeon")?
                .clone();
            self.dungeon.stages = vec![s];
        }
        Ok(())
    }
    pub fn dungeons() -> Result<Vec<String>, String> {
        let dir = folder().join("dungeons");
        let mut entries = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.extension().is_some_and(|e| e == "toml") {
                let dungeon: Dungeon = read(&p)?;
                entries.push((
                    dungeon.order,
                    p.file_stem().unwrap().to_string_lossy().into_owned(),
                ));
            }
        }
        entries.sort();
        if entries.is_empty() {
            return Err(format!("{}: no dungeons", dir.display()));
        }
        Ok(entries.into_iter().map(|(_, s)| s).collect())
    }
    pub fn load(name: &str) -> Result<Self, String> {
        Self::load_from(folder(), name)
    }
    fn load_from(root: &Path, name: &str) -> Result<Self, String> {
        if name.trim().is_empty() || name.contains(['/', '\\', ':']) || matches!(name, "." | "..") {
            return Err(format!("{}: invalid dungeon name {name:?}", root.display()));
        }
        let rules = root.join("rules.toml");
        let r = if rules
            .try_exists()
            .map_err(|e| format!("{}: {e}", rules.display()))?
        {
            read(&rules)?
        } else {
            parse(&rules, include_str!("../../config/rules.toml"))?
        };
        let dir = root.join("monsters");
        let failed = |e| format!("{}: {e}", dir.display());
        let mut paths = fs::read_dir(&dir)
            .map_err(failed)?
            .map(|e| e.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(failed)?;
        paths.sort();
        let mut monsters = BTreeMap::new();
        for p in paths {
            if p.extension().is_some_and(|e| e == "toml") {
                let kind = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or_else(|| format!("{}: invalid monster name", p.display()))?;
                monsters.insert(kind.to_owned(), read(&p)?);
            }
        }
        let dungeon = root.join("dungeons").join(format!("{name}.toml"));
        let data = Self {
            hard: false,
            expedition: None,
            r,
            monsters,
            dungeon: read(&dungeon)?,
        };
        validation::check(&data, root, &dungeon)?;
        Ok(data)
    }
}
