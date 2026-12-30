use super::*;
use crate::Ground;

fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s != "random"
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
}

impl Data {
    /// File IDs only. Menus can add a separate random choice.
    pub fn duel_maps() -> Result<Vec<String>, String> {
        let dir = folder().join("duels");
        let mut ids = vec![];
        for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.extension().is_some_and(|e| e == "toml") {
                let id = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .filter(|s| valid_id(s))
                    .ok_or_else(|| format!("{}: invalid duel map ID", p.display()))?;
                ids.push(id.to_owned());
            }
        }
        if ids.is_empty() {
            return Err(format!("{}: no maps", dir.display()));
        }
        ids.sort();
        Ok(ids)
    }

    /// Resolve the choice before starting the session. Map selection does
    /// not consume any draws from the combat or terrain generators.
    pub fn select_duel(&mut self, name: &str, seed: u64) -> Result<(), String> {
        let dir = folder().join("duels");
        let id = if name == "random" {
            let ids = Self::duel_maps()?;
            let index = crate::mix(seed ^ 0xd1b54a32d192ed03) % ids.len() as u64;
            ids[index as usize].clone()
        } else if valid_id(name) {
            name.to_owned()
        } else {
            return Err(format!("{}: invalid map name {name:?}", dir.display()));
        };
        let file = dir.join(format!("{id}.toml"));
        let map: Stage = read(&file)?;
        let bad = |msg: String| format!("{}: {msg}", file.display());
        if map.name != id {
            return Err(bad(format!("name: expected {id}")));
        }
        validation::stage(self, &map, true).map_err(bad)?;
        if map.players.len() != 2
            || (map.players[0] + map.players[1] - map.size[0]).abs() > 1e-7
            || map.players[1] - map.players[0] < self.r.width
        {
            return Err(bad(
                "players: expected two mirrored starts, left then right".into(),
            ));
        }
        let ground = Ground::seeded(&self.r, &map, seed);
        for (k, x) in map.players.iter().enumerate() {
            if ground.surface(*x, ground.top(), self.r.width).is_none() {
                return Err(bad(format!("players[{k}]: missing ground")));
            }
        }
        if !ground
            .tiles
            .chunks_exact(ground.width)
            .all(|row| row.iter().eq(row.iter().rev()))
        {
            return Err(bad("terrain: expected left-right symmetry".into()));
        }
        self.r.duel = map;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Hit, trace};

    fn game(name: &str) -> Game {
        let mut data = Data::load("jungle").unwrap();
        data.select_duel(name, 11).unwrap();
        Game::new(data, true, 2, 11)
    }

    #[test]
    fn each_arena_is_mirrored_and_the_opening_shot_has_cover() {
        let maps = Data::duel_maps().unwrap();
        for name in ["mound", "steps", "bowl", "isles", "pillars"] {
            assert!(maps.iter().any(|s| s == name));
            let g = game(name);
            let m = g.map();
            assert_eq!(m.name, name);
            assert!(!m.title.is_empty() && !m.hint.is_empty() && !m.surface.is_empty());
            assert_eq!(g.units[0].y, g.units[1].y);
            assert!(g.units.iter().all(|a| g.ground.free(a.rect())));
            let a = &g.units[0];
            let b = &g.units[1];
            let y = a.y + g.r().origin;
            let (_, hit) = trace(&g.ground, &g.units, &[], 0, [a.x, y], [b.x, y], g.r()).unwrap();
            assert_eq!(
                matches!(hit, Hit::Tile),
                matches!(name, "mound" | "steps" | "pillars"),
                "{name}"
            );
            let center = g.ground.span() / 2.;
            let mid = g.ground.surface(center, g.ground.top(), g.r().cell);
            match name {
                "mound" => assert!((mid.unwrap() - m.ground - 2.5).abs() < 1e-8),
                "bowl" => assert!(mid.unwrap() + 3. < a.y),
                "isles" => assert!(mid.is_none()),
                "steps" => {
                    let mut exposed = g.ground.clone();
                    for cell in &mut exposed.tiles {
                        if *cell == 1 {
                            *cell = 0;
                        }
                    }
                    let stone = exposed.surface(a.x, exposed.top(), a.width).unwrap();
                    assert!(stone < a.y && stone > 0.);
                }
                "pillars" => assert!(mid.unwrap() < a.y + g.r().cell),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn punching_through_an_island_drops_the_player() {
        let mut g = game("isles");
        for _ in 0..20 {
            let a = &g.units[0];
            if !a.alive() {
                break;
            }
            g.dig(a.feet(), g.r().crater);
            g.settle_one(0);
        }
        assert!(!g.units[0].alive());
        assert!(g.units[1].alive());
    }

    #[test]
    fn seeded_random_varies_by_seed_and_invalid_choices_are_atomic() {
        let mut data = Data::load("jungle").unwrap();
        let mut selected = std::collections::BTreeSet::new();
        for seed in 1..=48 {
            data.select_duel("random", seed).unwrap();
            let name = data.r.duel.name.clone();
            selected.insert(name.clone());
            data.select_duel("random", seed).unwrap();
            assert_eq!(data.r.duel.name, name);
        }
        assert_eq!(selected.len(), Data::duel_maps().unwrap().len());
        let prior = data.r.duel.name.clone();
        for bad in ["", "../rules", "isles.toml", "made_up"] {
            assert!(data.select_duel(bad, 1).is_err());
            assert_eq!(data.r.duel.name, prior);
        }
    }
}
