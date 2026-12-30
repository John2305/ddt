//! Paper and felt use the terrain grid, so a shot through a support,
//! craters under its foot, and repairs all have the same collision rules.
use super::*;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct House {
    width: f64,
    headroom: f64,
    felt: f64,
    players: [f64; 3],
    pub(super) soldiers: Vec<f64>,
    pub(super) counts: [usize; 3],
    pub(super) elite: [usize; 3],
    pub(super) court: [f64; 3],
    pub(super) jokers: [f64; 2],
    safe_drop: f64,
    fall_damage: f64,
    layouts: [Vec<[f64; 4]>; 4],
}
impl House {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("suits.toml");
        let h: Self = crate::config::read(&path)?;
        if !(18.0..=40.).contains(&h.width)
            || !(2.0..=8.).contains(&h.felt)
            || !(8.0..=25.).contains(&h.headroom)
            || !(0.0..=2.).contains(&h.safe_drop)
            || !(1.0..=500.).contains(&h.fall_damage)
            || h.players
                .iter()
                .chain(&h.court)
                .chain(&h.soldiers)
                .chain(&h.jokers)
                .any(|x| !(1.0..=h.width - 1.).contains(x))
            || h.counts
                .iter()
                .chain(&h.elite)
                .any(|&n| n == 0 || n >= h.soldiers.len())
            || h.layouts.iter().any(|l| {
                l.is_empty()
                    || l.iter().any(|&[x, y, w, d]| {
                        !(0.0..=h.width).contains(&x)
                            || !(0.0..=h.headroom).contains(&y)
                            || !(0.1..=h.width - x).contains(&w)
                            || !(0.1..=h.headroom - y - 3.).contains(&d)
                    })
            })
        {
            return Err(format!("invalid {} layout or damage", path.display()));
        }
        Ok(h)
    }
    pub(super) fn stage(&self, i: usize, id: &str) -> Stage {
        let style = match i {
            1 | 5 => 0,
            2 | 3 | 6 => 1,
            8..=11 => 2,
            _ => 3,
        };
        let mirror = matches!(i, 5 | 6 | 9 | 11);
        let shapes = self.layouts[style]
            .iter()
            .map(|&[x, y, width, height]| Shape {
                kind: "rect".into(),
                surface: "cardhouse".into(),
                x: if mirror { self.width - x - width } else { x },
                y: self.felt + y,
                width,
                height,
                ..Default::default()
            })
            .collect();
        let name = if i == 12 { "last_laugh" } else { id };
        Stage {
            name: name.into(),
            title: name.into(),
            surface: "felt".into(),
            clear: "all".into(),
            fail: "party_down".into(),
            size: [self.width, self.felt + self.headroom],
            ground: self.felt,
            shapes,
            players: self.players.to_vec(),
            params: BTreeMap::from([("mirror".into(), if mirror { 1. } else { 0. })]),
            ..Default::default()
        }
    }
}

impl Game {
    /// Flood only above the table. An upright paper edge must be touching
    /// solid felt or another connected piece. Corner contact is insufficient.
    pub(crate) fn card_collapse(&mut self, cells: &mut Vec<[usize; 4]>) {
        if cells.is_empty()
            || !self
                .data
                .expedition
                .as_ref()
                .is_some_and(|e| e.theme == "suits")
        {
            return;
        }
        let g = &mut self.ground;
        let w = g.width;
        let floor = (self.data.expedition.as_ref().unwrap().house.felt / g.cell).round() as usize;
        if floor == 0 || floor >= g.height || cells.iter().all(|c| c[1] + 1 < floor) {
            return;
        }
        let start = w * floor;
        let Some(n) = g.tiles[start..].iter().rposition(|&v| v != 0) else {
            return;
        };
        let mut reached = vec![false; n + 1];
        let mut todo = vec![];
        for x in 0..w.min(n + 1) {
            if g.tiles[start + x - w] != 0 && g.tiles[start + x] != 0 {
                reached[x] = true;
                todo.push(x);
            }
        }
        while let Some(i) = todo.pop() {
            let mut visit = |j: usize| {
                if j <= n && !reached[j] && g.tiles[start + j] != 0 {
                    reached[j] = true;
                    todo.push(j);
                }
            };
            if i >= w {
                visit(i - w);
            }
            if i % w != 0 {
                visit(i - 1);
            }
            if (i + 1) % w != 0 {
                visit(i + 1);
            }
            visit(i + w);
        }
        let before = cells.len();
        for (i, &solid) in reached.iter().enumerate() {
            let k = start + i;
            if !solid && g.tiles[k] == 1 && g.surface_name(k % w, k / w) == "cardhouse" {
                g.tiles[k] = 0;
                cells.push([k % w, k / w, 1, 0]);
            }
        }
        if cells.len() > before {
            let c = cells[before];
            let p = [(c[0] as f64 + 0.5) * g.cell, (c[1] as f64 + 0.5) * g.cell];
            self.emit(
                "card_collapse",
                Some(self.current),
                None,
                p,
                json!({"start":before,"count":cells.len()-before}),
            );
            self.mark("card_collapse");
        }
    }
    pub(super) fn paper_fall(&mut self, i: usize, drop: f64) {
        let Some(e) = self.data.expedition.as_ref().filter(|e| e.theme == "suits") else {
            return;
        };
        let h = &e.house;
        if drop <= h.safe_drop || !self.units[i].alive() || self.units[i].scenery() {
            return;
        }
        let amount = ((drop - h.safe_drop) * h.fall_damage).round();
        if amount > 0. {
            self.effect("paper_fall", i, json!({"drop":drop,"damage":amount}));
            self.hurt(i, amount, self.units[i].feet());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Game {
        let d = Data::expedition(17, "suits", &[]).unwrap();
        let mut g = Game::new(d, false, 3, 17);
        g.options.clear();
        g.current = 0;
        g.start_action();
        g
    }
    #[test]
    fn a_single_cut_drops_the_load_and_preserves_the_other_tower() {
        let mut g = table();
        let floor = g.map().ground;
        let standing = g
            .ground
            .surface(6., g.ground.top(), g.units[0].width)
            .unwrap();
        assert!(standing > floor + 1.75);
        g.units[0].x = 6.;
        g.units[0].y = standing;
        let hp = g.units[0].hp;
        // Cut at the foot. A higher hit leaves a connected stump.
        g.dig([6., floor + 0.45], 0.45);
        assert!(g.events.iter().any(|v| v["kind"] == "card_collapse"));
        assert_eq!(g.ground.surface(22., g.ground.top(), 0.9), Some(standing));
        g.settle_one(0);
        assert!((g.units[0].y - floor).abs() < 1e-8);
        assert!(g.units[0].hp < hp);
        assert!(g.events.iter().any(|v| v["kind"] == "paper_fall"));
        assert!(g.ground.tiles.contains(&1));
        g.dig([6., floor * 0.5], floor);
        assert!(g.ground.surface(6., g.ground.top(), 0.9).is_none());
    }
    #[test]
    fn the_bridge_only_drops_after_both_supports_are_cut() {
        let mut g = table();
        let e = g.data.expedition.as_ref().unwrap();
        let map = e.house.stage(8, "bridge");
        let floor = map.ground;
        g.ground = Ground::new(g.r(), &map);
        g.dig([2.5, floor + 0.75], 0.50);
        let y = g.ground.surface(6., g.ground.top(), 0.9).unwrap();
        assert!(y > floor + 4.);
        g.dig([9.4, floor + 0.75], 0.50);
        assert_eq!(g.ground.surface(6., g.ground.top(), 0.9), Some(floor));
    }
    #[test]
    fn fall_damage_is_proportional_above_the_safe_height() {
        let mut g = table();
        let hp = g.units[0].hp;
        g.paper_fall(0, 0.5);
        assert_eq!(g.units[0].hp, hp);
        g.paper_fall(0, 1.75);
        let light = hp - g.units[0].hp;
        assert!(light > 0);
        let before = g.units[0].hp;
        g.paper_fall(0, 2.75);
        assert_eq!(before - g.units[0].hp, 2 * light);
    }
}
