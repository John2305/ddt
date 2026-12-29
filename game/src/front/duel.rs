//! Match presentation. Each round is still an independent protocol tape.
use super::*;
use serde_json::{Value, json};

pub struct Arena {
    pub id: String,
    pub title: String,
    pub hint: String,
    pub profile: Vec<(u8, u8, u8)>,
}
impl Arena {
    pub fn load(dungeon: &str) -> Result<Vec<Self>, String> {
        let mut data = Data::load(dungeon)?;
        let mut maps = vec![Self {
            id: "random".into(),
            title: String::new(),
            hint: String::new(),
            profile: vec![],
        }];
        let mut ids = Data::duel_maps()?;
        let order = ["mound", "steps", "bowl", "isles", "pillars"];
        ids.sort_by_key(|k| order.iter().position(|id| *id == k).unwrap_or(order.len()));
        for id in ids {
            data.select_duel(&id, 0)?;
            let map = &data.r.duel;
            let terrain = Ground::new(&data.r, map);
            // Sample solid and destructible strata from the real collision map.
            let profile = (0..92)
                .map(|n| {
                    let x = (n * 2 + 1) * terrain.width / 184;
                    let level = |tile| {
                        (0..terrain.height)
                            .rev()
                            .find(|&y| {
                                let t = terrain.tiles[y * terrain.width + x];
                                if tile == 0 { t != 0 } else { t == tile }
                            })
                            .map_or(0, |y| ((y + 1) * 105 / terrain.height).max(1) as u8)
                    };
                    let surface = level(0);
                    let base = (0..terrain.height)
                        .find(|&y| terrain.tiles[y * terrain.width + x] != 0)
                        .map_or(0, |y| (y * 105 / terrain.height) as u8);
                    (surface, base, level(2))
                })
                .collect();
            maps.push(Self {
                title: map.title.clone(),
                hint: map.hint.clone(),
                id,
                profile,
            });
        }
        Ok(maps)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Series {
    pub goal: u8,
    pub wins: [u8; 2],
    pub draws: u32,
}
impl Default for Series {
    fn default() -> Self {
        Self::new(1)
    }
}
impl Series {
    pub fn new(goal: u8) -> Self {
        Self {
            goal,
            wins: [0; 2],
            draws: 0,
        }
    }
    pub fn round(self) -> u64 {
        1 + self.wins[0] as u64 + self.wins[1] as u64 + self.draws as u64
    }
    pub fn key(self) -> &'static str {
        match self.goal {
            2 => "best_three",
            3 => "best_five",
            _ => "one_game",
        }
    }
    pub fn scored(mut self, outcome: usize) -> Self {
        if let Some(wins) = self.wins.get_mut(outcome) {
            *wins += 1;
        } else {
            self.draws = self.draws.saturating_add(1);
        }
        self
    }
    pub fn finished(self) -> bool {
        self.goal == 1 || self.wins.contains(&self.goal)
    }
    pub fn record(self) -> Value {
        json!({"goal":self.goal, "wins":self.wins, "draws":self.draws})
    }
    pub fn load(v: &Value) -> Option<Self> {
        let goal = u8::try_from(v["goal"].as_u64()?).ok()?;
        let wins = serde_json::from_value::<[u8; 2]>(v["wins"].clone()).ok()?;
        let draws = u32::try_from(v["draws"].as_u64()?).ok()?;
        ((1..=3).contains(&goal) && wins.iter().all(|&n| n < goal)).then_some(Self {
            goal,
            wins,
            draws,
        })
    }
}

pub const ENTRANCE: f64 = 2.18;

impl Hud {
    pub fn enter_duel(&mut self, g: &Game) {
        if g.duel && !g.map().name.is_empty() {
            self.entry = Some(0.);
        }
    }
    // Never send these positions to the simulator, a bot or the tape.
    pub fn entering(&self, g: &Game) -> Option<Game> {
        let t = self.entry?;
        let mut scene = g.clone();
        let k = ((t - 0.06) / 1.60).clamp(0., 1.);
        let distance =
            (1. - k * k * (3. - 2. * k)) * if g.map().name == "steps" { 1.33 } else { 2.24 };
        for (i, u) in scene.units[..2].iter_mut().enumerate() {
            let x = u.x + if i == 0 { -distance } else { distance };
            if let Some(y) = g.ground.surface(x, g.ground.top(), u.width) {
                u.x = x;
                u.y = y;
                u.facing = if i == 0 { Facing::Right } else { Facing::Left };
            }
        }
        Some(scene)
    }
}
