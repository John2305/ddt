//! Deep rooms use the regular terrain grid. Only the party's fragments
//! survive a room transition. Buried finds never enter the turn order.
use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    hard_radius: f64,
    glint_range: f64,
    ore_radius: f64,
    ore_rounds: usize,
    nest_size: usize,
    fragments_per_relic: usize,
    sites: [[f64; 3]; 3],
}

#[derive(Clone, Copy, Debug)]
struct Buried {
    x: usize,
    y: usize,
    find: &'static str,
}

fn center(g: &Ground, x: usize, y: usize) -> Point {
    [(x as f64 + 0.5) * g.cell, (y as f64 + 0.5) * g.cell]
}

impl Buried {
    // Project the glint onto the nearest exposed face. A tunnel wall
    // counts too. Reading the live grid makes backfill hide it again.
    fn glint(&self, g: &Ground, range: f64) -> Option<Point> {
        let [x, y] = center(g, self.x, self.y);
        let mut nearest = None;
        let mut best = range + 1e-8;
        for row in g.rows(y - range - g.cell, y + range) {
            for col in g.cols(x - range - g.cell, x + range) {
                if g.tiles[row * g.width + col] != 0 {
                    continue;
                }
                let Rect(lo, hi) = g.rect(col, row);
                let p = [x.clamp(lo[0], hi[0]), y.clamp(lo[1], hi[1])];
                let d = distance([x, y], p);
                if d < best {
                    best = d;
                    nearest = Some(p);
                }
            }
        }
        nearest
    }
}

#[derive(Clone, Debug)]
pub(super) struct Strata {
    settings: Arc<Settings>,
    pub(super) layer: f64,
    buried: Vec<Buried>,
    fragments: usize,
}

impl Strata {
    pub(super) fn hard_radius(&self) -> f64 {
        self.settings.hard_radius
    }

    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("strata.toml");
        let s: Settings = crate::config::read(&path)?;
        if !(0.1..=1.).contains(&s.hard_radius)
            || !(0.1..=5.).contains(&s.glint_range)
            || !(0.1..=10.).contains(&s.ore_radius)
            || !(1..=20).contains(&s.ore_rounds)
            || !(1..=6).contains(&s.nest_size)
            || !(1..=6).contains(&s.fragments_per_relic)
            || s.sites.iter().any(|&[a, b, depth]| {
                !(0.05..=0.95).contains(&a)
                    || !(a..=0.95).contains(&b)
                    || !(0.1..=9.).contains(&depth)
            })
            || s.sites.windows(2).any(|w| w[1][0] - w[0][1] < 0.05)
        {
            return Err(format!(
                "{}: invalid strata settings or burial sites",
                path.display()
            ));
        }
        Ok(Self {
            settings: Arc::new(s),
            layer: 0.,
            buried: vec![],
            fragments: 0,
        })
    }

    // Called only when offering loot, after any ordinary elite reward.
    pub(super) fn redeem(&mut self) -> bool {
        if self.fragments < self.settings.fragments_per_relic {
            return false;
        }
        self.fragments -= self.settings.fragments_per_relic;
        true
    }
}

impl Game {
    pub(super) fn strata_start(&mut self) {
        let map = self.map();
        let deep = map.params.get("deep") == Some(&1.);
        let height = map.ground;
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        let strata = &mut e.strata;
        strata.buried.clear();
        strata.layer = if deep { height / 4. } else { 0. };
        if !deep {
            return;
        }
        // An independent stream keeps a room's sites stable across different
        // shots, card draws and monster actions on the way here.
        let mut seed = mix(self.map_seed ^ self.stage as u64 ^ 0x97338e8c02308287);
        let mirror = seed & 1 != 0;
        let mut finds = ["box", "nest", "fragment"];
        let g = &self.ground;
        for (i, [a, b, depth]) in strata.settings.sites.iter().copied().enumerate() {
            seed = mix(seed.wrapping_add(0x9e3779b97f4a7c15));
            let u = a + (b - a) * ((seed >> 11) as f64 / (1u64 << 53) as f64);
            let x = (u * g.width as f64) as usize;
            let x = if mirror { g.width - 1 - x } else { x };
            let top = g
                .surface((x as f64 + 0.5) * g.cell, g.top(), g.cell)
                .unwrap_or(height);
            let y = ((top - depth) / g.cell).floor() as usize;
            finds.swap(i, i + (seed % (3 - i) as u64) as usize);
            strata.buried.push(Buried {
                x,
                y,
                find: finds[i],
            });
        }
    }

    pub(super) fn strata_view(&self, view: &mut Value) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        let s = &e.strata;
        let glints = s
            .buried
            .iter()
            .filter_map(|b| b.glint(&self.ground, s.settings.glint_range))
            .collect::<Vec<_>>();
        view["strata"] = json!({
            "deep":s.layer > 0., "layer":s.layer, "glints":glints,
            "fragments":s.fragments, "required":s.settings.fragments_per_relic,
        });
    }

    pub(crate) fn expedition_dig(&mut self, p: Point, r: f64) -> Vec<[usize; 4]> {
        self.ditch_impact(p, r);
        let mut cells = self.ground.excavate(p, r);
        let Some(e) = self.data.expedition.as_deref() else {
            return cells;
        };
        let layer = e.strata.layer;
        let hard = r * e.strata.hard_radius();
        // Keep the exact grid sampling and row order used by normal dig
        // events. Restore the outer ring before any terrain hooks observe it.
        cells.retain(|&[x, y, old, _]| {
            let at = center(&self.ground, x, y);
            if ((2. * layer..3. * layer).contains(&at[1]) || self.ditch_hard(x, y))
                && distance(p, at) > hard
            {
                self.ground.tiles[y * self.ground.width + x] = old as u8;
                return false;
            }
            true
        });
        cells
    }

    // Called after the dig event, so a replay opens the soil before it
    // shows the pickup or the newly awakened monsters.
    pub(crate) fn strata_reveal(&mut self, cells: &[[usize; 4]]) {
        let Some(e) = self.data.expedition.as_deref_mut() else {
            return;
        };
        let s = &mut e.strata;
        if s.layer == 0. || cells.is_empty() {
            return;
        }
        let mut found = vec![];
        s.buried.retain(|b| {
            if cells.iter().any(|&[x, y, _, _]| (x, y) == (b.x, b.y)) {
                found.push(*b);
                return false;
            }
            true
        });
        // Cells are row-major, bottom first. Rock never appears in this
        // list, so an impact on exposed bedrock cannot renew a light.
        let ore = cells.partition_point(|c| (c[1] as f64 + 0.5) * self.ground.cell < s.layer);
        if ore > 0 {
            let [x, y, _, _] = cells[ore / 2];
            let at = center(&self.ground, x, y);
            let (radius, rounds) = (s.settings.ore_radius, s.settings.ore_rounds);
            e.lights.push(Light {
                points: vec![at],
                radius,
                rounds,
            });
            self.emit(
                "ore_light",
                Some(self.current),
                None,
                at,
                json!({"radius":radius,"rounds":rounds}),
            );
        }
        for b in found {
            let at = center(&self.ground, b.x, b.y);
            let s = &mut self.data.expedition.as_mut().unwrap().strata;
            s.fragments += usize::from(b.find == "fragment");
            let (fragments, required, count) = (
                s.fragments,
                s.settings.fragments_per_relic,
                s.settings.nest_size,
            );
            self.emit(
                "unearth",
                Some(self.current),
                None,
                at,
                json!({"find":b.find,"fragments":fragments,"required":required}),
            );
            match b.find {
                "box" => {
                    let size = self.r().box_size;
                    let [x, y] = self.strata_opening(at[0], size, size);
                    let keys = &self.r().boxes;
                    let seed = mix(self.map_seed ^ self.stage as u64 ^ b.x as u64);
                    let kind = keys
                        .keys()
                        .nth((seed % keys.len() as u64) as usize)
                        .unwrap()
                        .clone();
                    self.place_box(Pickup {
                        x,
                        y: y + size / 2.,
                        rotating: true,
                        kind,
                    });
                }
                "nest" => self.wake_nest(at[0], count),
                _ => (),
            }
        }
    }

    // Search outwards from the broken cell. A narrow shaft may not fit
    // the whole nest, and an occupied rim must not hide the pickup.
    fn strata_opening(&self, origin: f64, width: f64, height: f64) -> Point {
        let g = &self.ground;
        let h = width / 2.;
        for n in 0..=g.width {
            let dx = n as f64 * g.cell;
            for x in [origin - dx, origin + dx] {
                if !(h..=g.span() - h).contains(&x) {
                    continue;
                }
                let Some(y) = g.surface(x, g.top(), width) else {
                    continue;
                };
                let rect = Rect([x - h, y], [x + h, y + height]);
                if y + height <= g.top()
                    && !self
                        .units
                        .iter()
                        .any(|u| u.alive() && u.rect().overlaps(rect))
                    && !self.boxes.iter().any(|b| b.rect(self.r()).overlaps(rect))
                {
                    return [x, y];
                }
            }
        }
        [origin, g.surface(origin, g.top(), width).unwrap_or(0.)]
    }

    fn wake_nest(&mut self, x: f64, count: usize) {
        // Reuse a small walking monster from this room. A nest must not
        // introduce a second trench counter, such as a new flying species.
        let Some(kind) = self
            .map()
            .spawns
            .iter()
            .map(|p| &p.kind)
            .chain(self.map().waves.iter().map(|w| &w.kind))
            .filter(|id| {
                let m = &self.data.monsters[*id];
                m.role == "monster" && !m.boss && !m.passive
            })
            .min_by_key(|id| {
                let m = &self.data.monsters[*id];
                (m.hover > 0., m.hp)
            })
            .cloned()
        else {
            return;
        };
        let spec = &self.data.monsters[&kind];
        let (w, h) = (spec.width, spec.height + spec.hover);
        for _ in 0..count {
            let [here, _] = self.strata_opening(x, w, h);
            self.spawn(&kind, here, String::new());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(deep: bool) -> Game {
        let pool = ExpeditionPool::load("jungle", &[]).unwrap();
        for seed in 0..64 {
            let data = pool.draw(seed).unwrap();
            if data.dungeon.stages[0].params.contains_key("deep") == deep {
                return draft::arena(data, false, 1, seed);
            }
        }
        panic!("missing test room");
    }

    fn strata(g: &Game) -> &Strata {
        &g.data.expedition.as_ref().unwrap().strata
    }

    fn fragment(g: &Game) -> Buried {
        *strata(g)
            .buried
            .iter()
            .find(|b| b.find == "fragment")
            .unwrap()
    }

    #[test]
    fn hard_layer_shrinks_the_radius_and_the_last_unit_is_rock() {
        let mut g = room(true);
        assert_eq!(strata(&g).layer, 3.);
        assert_eq!(g.expedition_view()["strata"]["layer"], 3.);
        for (y, radius) in [(10.5, 1.), (7.5, 0.7), (4.5, 1.), (2., 1.)] {
            let p = [1.2, y];
            let mut ordinary = g.ground.clone();
            let expected = ordinary.excavate(p, radius);
            assert_eq!(g.expedition_dig(p, 1.), expected);
            assert_eq!(g.ground.tiles, ordinary.tiles);
        }
        for n in (0..=28).rev() {
            g.dig([1.2, n as f64 * 0.5], 1.);
        }
        assert_eq!(g.ground.surface(1.2, g.ground.top(), g.r().width), Some(1.));
        assert!(g.expedition_dig([1.2, 0.5], 0.49).is_empty());
        let mut shallow = room(false);
        assert!(strata(&shallow).buried.is_empty());
        assert_eq!(shallow.expedition_view()["strata"]["layer"], 0.);
        let mut ordinary = shallow.ground.clone();
        let p = [12., 2.];
        assert_eq!(shallow.expedition_dig(p, 3.), ordinary.excavate(p, 3.));
        assert!(
            shallow
                .ground
                .surface(12., shallow.ground.top(), shallow.r().width)
                .is_none()
        );
    }

    #[test]
    fn glints_follow_the_nearest_face_and_vanish_on_backfill() {
        let mut g = room(true);
        let initial = g.expedition_view()["strata"].clone();
        let visible = initial["glints"].as_array().unwrap();
        assert!(!visible.is_empty() && visible.len() < 3);
        assert!(visible.iter().all(|p| p.as_array().unwrap().len() == 2));
        let b = Buried {
            x: g.ground.width / 2,
            y: g.ground.height / 3,
            find: "box",
        };
        let reach = strata(&g).settings.glint_range;
        let x = b.x + (reach / g.ground.cell).round() as usize;
        let p = center(&g.ground, x, b.y);
        let r = g.ground.cell * 0.5;
        g.dig(center(&g.ground, x + 1, b.y), r);
        assert_eq!(b.glint(&g.ground, reach), None);
        g.dig(p, r);
        assert_eq!(
            b.glint(&g.ground, reach),
            Some([x as f64 * g.ground.cell, p[1]])
        );
        g.fill_soil(p, r);
        assert_eq!(b.glint(&g.ground, reach), None);
    }

    #[test]
    fn only_newly_excavated_ore_casts_light() {
        let mut g = room(true);
        let p = [1.2, 2.];
        g.dig([1.2, 0.6], 0.3);
        g.dig([1.2, 3.5], 0.3);
        assert!(!g.events.iter().any(|v| v["kind"] == "ore_light"));
        g.dig(p, 0.3);
        g.dig(p, 0.3);
        assert_eq!(
            g.events.iter().filter(|v| v["kind"] == "ore_light").count(),
            1
        );
        let lights = &g.data.expedition.as_ref().unwrap().lights;
        assert!(lights.iter().any(|l| l.rounds == 3
            && l.radius == 1.8
            && l.points.len() == 1
            && distance(l.points[0], p) <= 0.3));
    }

    #[test]
    fn buried_finds_are_seeded_and_released_once_as_live_objects() {
        let mut g = room(true);
        let sites = strata(&g).buried.clone();
        let rng = (g.rng, g.data.expedition.as_ref().unwrap().rng);
        g.strata_start();
        assert_eq!(rng, (g.rng, g.data.expedition.as_ref().unwrap().rng));
        assert_eq!(sites.len(), 3);
        let boxes = g.boxes.len();
        let units = g.units.len();
        g.start_action();
        for b in sites {
            let p = center(&g.ground, b.x, b.y);
            assert_eq!(g.ground.tiles[b.y * g.ground.width + b.x], 1);
            g.dig(p, 0.75);
            g.dig(p, 0.75);
            assert!(
                g.events
                    .iter()
                    .any(|v| v["kind"] == "unearth" && v["at"] == json!(p) && v["find"] == b.find)
            );
        }
        assert_eq!(
            g.events.iter().filter(|v| v["kind"] == "unearth").count(),
            3
        );
        assert!(strata(&g).buried.is_empty());
        assert_eq!(strata(&g).fragments, 1);
        assert_eq!(g.boxes.len(), boxes + 1);
        let item = &g.boxes[boxes];
        assert!(item.rotating && g.ground.free(item.rect(g.r())));
        assert_eq!(g.units.len(), units + 2);
        for (i, a) in g.units.iter().enumerate().skip(units) {
            assert!(a.alive() && a.role == "monster" && g.ground.free(a.rect()));
            assert!(
                !g.units[..i]
                    .iter()
                    .any(|u| u.alive() && u.rect().overlaps(a.rect()))
            );
        }
    }

    #[test]
    fn fragments_survive_rooms_and_award_a_choice_in_addition_to_elite_loot() {
        let mut g = room(true);
        let e = g.data.expedition.as_mut().unwrap();
        Arc::make_mut(&mut e.route)[0][0].modifier = "grace".into();
        let b = fragment(&g);
        let p = center(&g.ground, b.x, b.y);
        let r = g.ground.cell * 0.5;
        g.dig(p, r);
        g.round += 2;
        g.trench_round();
        assert_eq!(g.ground.tiles[b.y * g.ground.width + b.x], 1);
        g.dig(p, r);
        assert_eq!(strata(&g).fragments, 1);
        g.stage = g
            .data
            .dungeon
            .stages
            .iter()
            .enumerate()
            .find(|(i, m)| *i > 0 && m.params.contains_key("deep"))
            .unwrap()
            .0;
        g.reset_stage();
        assert_eq!(strata(&g).fragments, 1);
        let b = fragment(&g);
        g.dig(center(&g.ground, b.x, b.y), r);
        assert_eq!(g.expedition_view()["strata"]["fragments"], 2);
        let e = g.data.expedition.as_mut().unwrap();
        Arc::make_mut(&mut e.route)[0][0].kind = "elite".into();
        g.expedition_clear();
        while g.data.expedition.as_ref().unwrap().choice == "card" {
            g.choose(0).unwrap();
        }
        for offers in [2, 3] {
            assert_eq!(g.data.expedition.as_ref().unwrap().choice, "relic");
            assert_eq!(g.options.len(), offers);
            g.choose(0).unwrap();
        }
        let e = g.data.expedition.unwrap();
        assert_eq!(e.strata.fragments, 0);
        assert_eq!(e.relics.len(), 2);
        assert_ne!(e.relics[0], e.relics[1]);
        assert_eq!(e.choice, "route");
    }
}
