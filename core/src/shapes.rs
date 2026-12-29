use super::{Ground, Stage};
use serde::{Deserialize, Serialize};

/// One ordered operation in a stage's shapes array. All lengths are world units.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shape {
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub tile: u8,
    pub surface: String,
    pub reverse: bool,
    pub count: usize,
    pub wavelength: f64,
    pub mirror: bool,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            kind: String::new(),
            x: 0.,
            y: 0.,
            width: 0.,
            height: 0.,
            tile: 1,
            surface: String::new(),
            reverse: false,
            count: 0,
            wavelength: 0.,
            mirror: false,
        }
    }
}

impl Shape {
    pub fn validate(&self) -> Result<(), String> {
        let kind = self.kind.as_str();
        if !matches!(
            kind,
            "rect" | "slope" | "hill" | "pit" | "steps" | "island" | "noise"
        ) {
            return Err(format!("kind: unknown shape {kind:?}"));
        }
        for (field, n) in [
            ("x", self.x),
            ("y", self.y),
            ("width", self.width),
            ("height", self.height),
            ("wavelength", self.wavelength),
        ] {
            if !n.is_finite() {
                return Err(format!("{field}: expected a finite number"));
            }
        }
        if self.width <= 0. || !(self.x + self.width).is_finite() {
            return Err("width: expected a positive, finite span".into());
        }
        if self.height <= 0. || !(self.y.abs() + self.height).is_finite() {
            return Err("height: expected a positive, finite span".into());
        }
        if !matches!(self.tile, 1 | 2) || (matches!(kind, "pit" | "noise") && self.tile != 1) {
            return Err(format!("tile: invalid value {} for {kind}", self.tile));
        }
        if !self.surface.is_empty() && (self.surface.trim().is_empty() || kind == "pit") {
            return Err(format!(
                "surface: invalid label {:?} for {kind}",
                self.surface
            ));
        }
        if self.reverse && !matches!(kind, "slope" | "steps") {
            return Err("reverse: only supported on slope and steps".into());
        }
        if kind == "steps" {
            if self.count < 2 {
                return Err("count: steps require at least two treads".into());
            }
        } else if self.count != 0 {
            return Err("count: only supported on steps".into());
        }
        if kind == "noise" {
            if self.wavelength <= 0. || self.width / self.wavelength >= u64::MAX as f64 {
                return Err("wavelength: expected a positive interval for noise".into());
            }
            if self.y != 0. {
                return Err("y: noise follows the existing surface".into());
            }
        } else if self.wavelength != 0. || self.mirror {
            return Err("wavelength and mirror: only supported on noise".into());
        }
        Ok(())
    }

    // The quartic profile has level tangents at both
    // ends and the center, so the shoulders of a low hill are walkable.
    fn profile(&self, t: f64) -> f64 {
        match self.kind.as_str() {
            "slope" => t,
            "steps" => {
                let n = self.count as f64;
                ((t * n).floor() + 1.).min(n) / n
            }
            "hill" | "pit" => (4. * t * (1. - t)).powi(2),
            "island" => (4. * t * (1. - t)).sqrt(),
            _ => 1.,
        }
    }

    fn noise(&self, t: f64, seed: u64) -> f64 {
        let position = t * self.width / self.wavelength;
        let k = position.floor() as u64;
        let u = position.fract();
        let blend = u * u * (3. - 2. * u);
        let a = knot(seed, k);
        let b = knot(seed, k.wrapping_add(1));
        (a + (b - a) * blend) * self.height
    }
}

// SplitMix64 at a knot index. Drawing or clipping a map never advances the
// combat generator and never changes a later column's sample.
fn knot(seed: u64, index: u64) -> f64 {
    let mut x = seed.wrapping_add(index.wrapping_add(1).wrapping_mul(0x9e3779b97f4a7c15));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 52) as f64 - 1.
}

// Zero means the default material. Only maps with local overrides need the
// extra array, which is shared across snapshots of a running game.
#[derive(Debug, Default)]
pub(super) struct Surfaces {
    soil: String,
    labels: Vec<(u8, String)>,
    ids: Vec<u32>,
}

impl Surfaces {
    fn register(&mut self, shape: &Shape, cells: usize) -> u32 {
        if shape.surface.is_empty() {
            return 0;
        }
        if self.ids.is_empty() {
            self.ids.resize(cells, 0);
        }
        self.labels.push((shape.tile, shape.surface.clone()));
        self.labels.len() as u32
    }

    fn paint(&mut self, index: usize, id: u32) {
        if let Some(cell) = self.ids.get_mut(index) {
            *cell = id;
        }
    }
}

impl Ground {
    /// Read a local rendering label. Rows count up from the bottom.
    pub fn surface_name(&self, col: usize, row: usize) -> &str {
        if col >= self.width || row >= self.height {
            return "";
        }
        let index = row * self.width + col;
        let tile = self.tiles[index];
        let names = &self.surfaces;
        if let Some(&id) = names.ids.get(index)
            && id != 0
        {
            let (kind, label) = &names.labels[id as usize - 1];
            if *kind == tile {
                return label;
            }
        }
        match tile {
            1 if !names.soil.is_empty() => &names.soil,
            1 => "soil",
            2 => "rock",
            _ => "",
        }
    }

    pub(super) fn apply_shapes(&mut self, stage: &Stage, seed: u64) {
        let mut names = Surfaces {
            soil: stage.surface.clone(),
            ..Default::default()
        };
        let mut layer = seed;
        for shape in &stage.shapes {
            let id = names.register(shape, self.tiles.len());
            let left = (shape.x / self.cell).round();
            let right = ((shape.x + shape.width) / self.cell).round();
            let kind = shape.kind.as_str();
            let anchor = ((shape.y / self.cell).round() as usize).min(self.height);
            let symmetric = shape.mirror || matches!(kind, "hill" | "pit" | "island");
            for col in (left as usize)..(right as usize).min(self.width) {
                // Reflect before division so opposite cells use identical
                // samples even at a rounding boundary.
                let center = col as f64 + 0.5;
                let offset = if symmetric {
                    (center - left).min(right - center)
                } else if shape.reverse {
                    right - center
                } else {
                    center - left
                };
                let t = offset / (right - left);
                if kind == "noise" {
                    self.adjust_soil(col, shape.noise(t, layer), id, &mut names);
                    continue;
                }
                let delta = shape.height * shape.profile(t);
                let (bottom, top) = if matches!(kind, "pit" | "island") {
                    (((shape.y - delta) / self.cell).round() as usize, anchor)
                } else {
                    (anchor, ((shape.y + delta) / self.cell).round() as usize)
                };
                for row in bottom..top.min(self.height) {
                    let index = row * self.width + col;
                    if kind == "pit" {
                        if self.tiles[index] == 1 {
                            self.tiles[index] = 0;
                        }
                    } else {
                        self.tiles[index] = shape.tile;
                        names.paint(index, id);
                    }
                }
            }
            if kind == "noise" {
                layer = layer.wrapping_add(1);
            }
        }
        self.surfaces = names.into();
    }

    fn adjust_soil(&mut self, col: usize, dy: f64, id: u32, names: &mut Surfaces) {
        let index = |row| row * self.width + col;
        let Some(top) = (0..self.height)
            .rev()
            .find(|&row| self.tiles[index(row)] != 0)
        else {
            return;
        };
        if self.tiles[index(top)] != 1 {
            return;
        }
        let label = if id == 0 {
            names.ids.get(index(top)).copied().unwrap_or(0)
        } else {
            id
        };
        let mut edge = top + 1;
        let target = ((edge as f64 + (dy / self.cell).round()) as usize).min(self.height);
        while edge > target && self.tiles[index(edge - 1)] == 1 {
            edge -= 1;
            self.tiles[index(edge)] = 0;
        }
        while edge < target {
            self.tiles[index(edge)] = 1;
            names.paint(index(edge), label);
            edge += 1;
        }
        if id != 0 && edge > 0 && self.tiles[index(edge - 1)] == 1 {
            names.paint(index(edge - 1), id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rules;

    fn stage(text: &str) -> Stage {
        let map: Stage = toml::from_str(text).unwrap();
        for shape in &map.shapes {
            shape.validate().unwrap();
        }
        map
    }

    fn example(n: usize) -> &'static str {
        include_str!("../../docs/terrain.md")
            .split("```toml")
            .nth(n)
            .unwrap()
            .split("```")
            .next()
            .unwrap()
    }

    fn elevation(g: &Ground, x: f64, expected: f64) {
        let y = g.surface(x, g.top(), 0.05).unwrap();
        assert!((y - expected).abs() < 1e-8, "at {x}: {y} != {expected}");
    }

    #[test]
    fn seeded_hills_are_reproducible_and_mirrored_cell_for_cell() {
        let mut s = stage(example(1));
        let rules = Rules::default();
        let a = Ground::seeded(&rules, &s, 7);
        assert_eq!(a.tiles, Ground::seeded(&rules, &s, 7).tiles);
        assert_ne!(a.tiles, Ground::seeded(&rules, &s, 8).tiles);
        assert_eq!(
            Ground::new(&rules, &s).tiles,
            Ground::seeded(&rules, &s, 0).tiles
        );
        for row in a.tiles.chunks(a.width) {
            assert!(row.iter().eq(row.iter().rev()));
        }
        s.shapes.pop();
        let hill = Ground::new(&rules, &s);
        elevation(&hill, 12., 5.5);
        elevation(&hill, 9., 3.);
        for x in 0..hill.width {
            let index = |row: usize| row * hill.width + x;
            let changes = (0..hill.height)
                .filter(|&row| a.tiles[index(row)] != hill.tiles[index(row)])
                .count();
            assert!(changes as f64 * hill.cell <= 0.1);
        }
    }

    #[test]
    fn ramps_stairs_and_a_platform_above_a_scoop() {
        let s = stage(&format!(
            "size=[24,12]\nplayers=[4,20]\nground=3\n{}",
            example(2)
        ));
        let g = Ground::new(&Rules::default(), &s);
        elevation(&g, 0.05, 3.6);
        elevation(&g, 2., 3.3);
        elevation(&g, 3.95, 3.);
        for (k, y) in [3.15, 3.30, 3.45, 3.60].into_iter().enumerate() {
            elevation(&g, 4.5 + k as f64, y);
        }
        assert_eq!(g.surface_name(90, 60), "rock");
        assert_eq!(g.surface_name(170, 60), "brick");
        elevation(&g, 12., 5.);
        assert_eq!(g.surface_name(240, 99), "turf");
        assert_eq!(g.surface_name(240, 83), "");
        assert_eq!(g.surface(12., 4., 0.05), Some(1.));
    }

    #[test]
    fn clipping_pits_and_noise_keep_rock_and_empty_gaps() {
        let s = stage(
            r#"
            size = [6,6]
            players = [1,5]
            ground = 2
            blocks = [[0,0,6,0.5,2], [4,0,2,2,0]]
            shapes = [
                {kind="pit", x=-2, y=2, width=6, height=4},
                {kind="noise", x=-1, width=10, height=2, wavelength=1},
            ]
        "#,
        );
        let g = Ground::seeded(&Rules::default(), &s, u64::MAX);
        elevation(&g, 1., 0.5);
        assert_eq!(g.surface(5., g.top(), 0.5), None);
        assert_eq!(g.surface_name(20, 9), "rock");
    }

    #[test]
    fn local_labels_survive_refill_and_do_not_change_collision_rows() {
        let mut s = stage(
            r#"
            size = [6,6]
            players = [1,5]
            surface = "loam"
            ground = 2
            shapes = [
                {kind="rect", x=2, y=1, width=2, height=1, surface="moss"},
                {kind="rect", x=3, y=1, width=2, height=1},
            ]
        "#,
        );
        let r = Rules::default();
        let mut g = Ground::new(&r, &s);
        assert_eq!(g.surface_name(50, 30), "moss");
        assert_eq!(g.surface_name(70, 30), "loam");
        assert_eq!(g.surface_name(g.width, 0), "");
        assert_eq!(g.surface_name(0, usize::MAX), "");
        s.shapes.clear();
        s.surface.clear();
        let plain = Ground::new(&r, &s);
        assert_eq!(g.encode().rows, plain.encode().rows);
        let decoded = g.encode().decode();
        assert_eq!(decoded.tiles, g.tiles);
        assert_eq!(decoded.surface_name(50, 30), "soil");
        g.crater([2.525, 1.525], 0.02);
        assert_eq!(g.surface_name(50, 30), "");
        g.tiles[30 * g.width + 50] = 1;
        assert_eq!(g.surface_name(50, 30), "moss");
        assert_eq!(g.tiles, plain.tiles);
    }

    #[test]
    fn reject_invalid_shape_fields() {
        assert!(
            toml::from_str::<Shape>("widht=4")
                .unwrap_err()
                .to_string()
                .contains("widht")
        );
        for (kind, extra, key) in [
            ("isle", "", "kind"),
            ("hill", "x=nan", "x"),
            ("slope", "tile=3", "tile"),
            ("steps", "count=1", "count"),
            ("noise", "wavelength=0", "wavelength"),
            ("pit", "surface='peat'", "surface"),
            ("island", "reverse=true", "reverse"),
        ] {
            let text = format!("kind='{kind}'\nwidth=4\nheight=2\n{extra}");
            let shape: Shape = toml::from_str(&text).unwrap();
            let error = shape.validate().unwrap_err();
            assert!(error.contains(key), "{error}");
        }
    }
}
