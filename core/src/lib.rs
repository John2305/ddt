mod boosts;
pub mod catalog;
mod expedition;
pub use expedition::{Curse, Expedition, ExpeditionPool, Light};
mod boxes;
mod shell_tiles;
pub use shell_tiles::*;
mod combat;
mod config;
mod enemies;
mod events;
#[cfg(test)]
mod extensions;
mod motion;
mod objectives;
mod orchard;
#[cfg(test)]
mod original_boosts;
mod physics;
mod turns;
pub use combat::{Hit, trace};
pub use config::*;
pub use enemies::Phase;
pub use physics::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Facing {
    Left,
    Right,
}
impl Facing {
    pub fn sign(self) -> f64 {
        if self == Self::Left { -1. } else { 1. }
    }
    pub fn toward(dx: f64) -> Self {
        if dx < 0. { Self::Left } else { Self::Right }
    }
}
impl Default for Facing {
    fn default() -> Self {
        Self::Right
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Hand {
        command: String,
        #[serde(default)]
        index: usize,
    },
    Walk {
        dx: f64,
    },
    Float {
        x: f64,
        y: f64,
    },
    Item {
        id: String,
    },
    Plane {
        facing: Facing,
        angle: i32,
        power: i32,
    },
    Flare {
        facing: Facing,
        angle: i32,
        power: i32,
    },
    Shoot {
        facing: Facing,
        angle: i32,
        power: i32,
    },
    Turn,
    Skip,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Stats {
    pub damage: i32,
    pub healing: i32,
    pub downs: usize,
    pub timeouts: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Unit {
    pub role: String,
    pub statuses: BTreeMap<String, i64>,
    pub previous: String,
    pub passive: bool,
    pub passable: bool,
    pub hover: f64,
    pub id: String,
    pub team: usize,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub facing: Facing,
    pub hp: i32,
    pub hp_max: i32,
    pub speed: f64,
    pub state: String,
    pub frozen: bool,
    pub thaw_guard: bool,
    #[serde(skip)]
    turn_pending: Option<Facing>,
    pub stamina: f64,
    /// Unused distance allowance, shared by all walk commands in a turn.
    pub free_walk: f64,
    pub stubborn_used: bool,
    pub stamina_max: f64,
    pub plane_left: i32,
    pub plane_wait: i32,
    pub boosts: Vec<String>,
    /// A stolen boost cannot reappear in a later draft.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stolen: Vec<String>,
    pub next_move: String,
    pub next_value: i32,
    pub next_count: usize,
    pub weak: [f64; 3],
    pub boss: bool,
    pub shield: i32,
    pub extra: f64,
    pub bonus: f64,
    pub cage: i32,
    pub charging: bool,
    pub tired: f64,
    pub items: Vec<String>,
    pub due: f64,
    pub counters: BTreeMap<String, i64>,
    pub shadows: Vec<Point>,
    #[serde(skip)]
    warnings: Vec<Point>,
    pub times: usize,
    #[serde(skip)]
    pub cursor: usize,
    pub turns_left: usize,
    pub interrupted: bool,
    #[serde(skip)]
    pub captured: Option<usize>,
    #[serde(skip)]
    pub last: Vec<Vec<Point>>,
}
impl Unit {
    pub fn value(&self, key: &str) -> i64 {
        self.counters.get(key).copied().unwrap_or_default()
    }
    pub fn status(&self, key: &str) -> i64 {
        self.statuses.get(key).copied().unwrap_or_default()
    }
    pub fn angle_limits(&self, r: &Rules) -> [i32; 2] {
        let min_angle = r.angle[0].max(self.status("lob") as i32).min(r.angle[1]);
        let last = self.status("last_angle");
        let lock = self.status("angle_lock");
        if last == 0 || lock == 0 {
            return [min_angle, r.angle[1]];
        }
        [
            min_angle.max((last - 1 - lock) as i32),
            r.angle[1].min((last - 1 + lock) as i32).max(min_angle),
        ]
    }
    pub fn feet(&self) -> Point {
        [self.x, self.y]
    }
    pub fn at(&self, x: f64, y: f64) -> Rect {
        Rect(
            [x - self.width / 2., y],
            [x + self.width / 2., y + self.height],
        )
    }
    pub fn rect(&self) -> Rect {
        self.at(self.x, self.y)
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    pub fn visible(&self) -> bool {
        self.status("hidden") == 0
    }
    pub fn scenery(&self) -> bool {
        (self.passable && self.status("joker_ghost") > 0)
            || self.role == "object"
                && self.passable
                && matches!(
                    self.kind.as_str(),
                    "flag"
                        | "flag_false"
                        | "door"
                        | "thorn_wall"
                        | "spike"
                        | "fruit_up"
                        | "harbor_lamp"
                )
    }
    pub fn human(&self) -> bool {
        self.kind == "player"
    }
    pub fn bonus(&self, r: &Rules, key: &str) -> f64 {
        self.boosts
            .iter()
            .filter_map(|id| r.boosts[id].get(key))
            .sum()
    }
    pub fn count(&self, key: &str) -> usize {
        self.items.iter().filter(|id| *id == key).count()
    }
    pub fn walk_cost(&self, r: &Rules, dx: f64) -> f64 {
        (dx.abs() - self.free_walk).max(0.) * r.move_cost
    }
    pub fn cost(&self, r: &Rules, key: &str) -> f64 {
        (r.items[key] + self.bonus(r, &format!("{key}_cost"))).max(r.min_item_cost)
    }
    pub fn wind(&self, r: &Rules, value: f64) -> f64 {
        let value = if self.status("reverse") > 0 {
            -value
        } else {
            value
        };
        value
            * self
                .boosts
                .iter()
                .map(|id| 1. + r.boosts[id].get("wind").copied().unwrap_or_default())
                .product::<f64>()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pickup {
    /// Older recordings only contained genuine pickups.
    #[serde(default = "genuine")]
    pub rotating: bool,
    pub x: f64,
    pub y: f64,
    pub kind: String,
}
fn genuine() -> bool {
    true
}
impl Pickup {
    pub fn rect(&self, r: &Rules) -> Rect {
        let h = r.box_size / 2.;
        Rect([self.x - h, self.y - h], [self.x + h, self.y + h])
    }
}
#[derive(Clone, Debug, Default)]
pub struct Path {
    pub delay: usize,
    pub points: Vec<Point>,
    pub impact: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Motion {
    pub paths: Vec<Path>,
    pub walk: Vec<Point>,
    pub plane: bool,
}
#[derive(Clone, Debug)]
pub struct Game {
    pub record_events: bool,
    warned: Vec<bool>,
    cause: String,
    pub round: usize,
    pub goals: BTreeMap<String, i64>,
    acted: Vec<bool>,
    map_seed: u64,
    pending_damage: f64,
    hook_owner: Option<usize>,
    pub data: Data,
    pub duel: bool,
    pub seats: usize,
    pub stage: usize,
    pub ground: Ground,
    pub units: Vec<Unit>,
    pub boxes: Vec<Pickup>,
    pub current: usize,
    pub turn: u64,
    pub step: u32,
    pub wind: f64,
    pub wind_prev: f64,
    forecast: Option<f64>,
    pub options: Vec<String>,
    pub chosen: Vec<String>,
    pub result: Option<usize>,
    pub stats: Vec<Stats>,
    pub events: Vec<Value>,
    pub tick: usize,
    pub action_id: u64,
    pub motion: Motion,
    pub signals: BTreeMap<usize, Value>,
    pub notes: BTreeMap<usize, String>,
    pub counts: BTreeMap<String, usize>,
    pub ghost_left: f64,
    pub elapsed: f64,
    rng: u64,
    team_actions: usize,
    initializing: bool,
}
fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
impl Game {
    fn random(&mut self) -> u64 {
        self.rng = self.rng.wrapping_add(0x9e3779b97f4a7c15);
        mix(self.rng)
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.random() % n as u64) as usize
    }
    fn rand(&mut self) -> f64 {
        (self.random() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&self) -> &Rules {
        &self.data.r
    }
    pub fn map(&self) -> &Stage {
        if self.duel {
            &self.r().duel
        } else {
            &self.data.dungeon.stages[self.stage]
        }
    }
    pub fn actor(&self) -> &Unit {
        &self.units[self.current]
    }
    pub fn selecting(&self) -> bool {
        !self.options.is_empty()
    }
    fn mark(&mut self, name: &str) {
        *self.counts.entry(name.into()).or_default() += 1;
    }
}
#[cfg(test)]
mod harbor;
#[cfg(test)]
mod kiln;
#[cfg(test)]
mod letters;
#[cfg(test)]
mod regressions;
#[cfg(test)]
mod temple;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tower;
