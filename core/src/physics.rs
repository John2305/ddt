use crate::*;
#[path = "shapes.rs"]
mod shapes;
pub use shapes::*;

pub type Point = [f64; 2];
pub const DT: f64 = 1.0 / 120.0;
pub fn distance([x, y]: Point, [u, v]: Point) -> f64 {
    ((x - u).powi(2) + (y - v).powi(2)).sqrt()
}
pub fn lerp(a: Point, b: Point, t: f64) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

pub struct Flight {
    pub p: Point,
    pub(crate) v: Point,
    acc: Point,
    k: f64,
    e: f64,
}
impl Flight {
    pub fn new(r: &Rules, p: Point, dir: f64, angle: f64, power: f64, wind: f64) -> Self {
        let theta = angle.to_radians();
        let speed = r.velocity * power;
        let k = r.drag;
        Self {
            p,
            v: [dir * speed * libm::cos(theta), speed * libm::sin(theta)],
            acc: [wind * r.wind_factor, -r.gravity],
            k,
            e: libm::exp(-k * DT),
        }
    }
    pub fn advance(&mut self) -> Point {
        let t = if self.k == 0.0 {
            DT
        } else {
            (1.0 - self.e) / self.k
        };
        let h = if self.k == 0.0 {
            DT * DT / 2.0
        } else {
            (DT - t) / self.k
        };
        for i in 0..2 {
            self.p[i] += self.v[i] * t + self.acc[i] * h;
            self.v[i] = self.v[i] * self.e + self.acc[i] * t;
        }
        self.p
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rect(pub Point, pub Point);
impl Rect {
    pub fn gap(self, [x, y]: Point) -> f64 {
        distance(
            [x, y],
            [x.clamp(self.0[0], self.1[0]), y.clamp(self.0[1], self.1[1])],
        )
    }
    pub fn overlaps(self, b: Self) -> bool {
        (0..2).all(|i| self.0[i] + 1e-9 < b.1[i] && self.1[i] > b.0[i] + 1e-9)
    }
    // Intersect the segment with the two strips and four rounded corners
    // of the rectangle expanded by the projectile radius.
    pub fn hit(self, p: Point, q: Point, r: f64) -> Option<f64> {
        if (0..2).any(|i| p[i].max(q[i]) + r < self.0[i] || p[i].min(q[i]) - r > self.1[i]) {
            return None;
        }
        if self.gap(p) <= r {
            return Some(0.0);
        }
        let d = [q[0] - p[0], q[1] - p[1]];
        let mut best = 2.0_f64;
        for i in 0..2 {
            if d[i] == 0.0 {
                continue;
            }
            let edge = if d[i] > 0.0 {
                self.0[i] - r
            } else {
                self.1[i] + r
            };
            let t = (edge - p[i]) / d[i];
            let v = p[1 - i] + t * d[1 - i];
            if t >= 0.0 && v >= self.0[1 - i] && v <= self.1[1 - i] {
                best = best.min(t)
            }
        }
        let a = d[0] * d[0] + d[1] * d[1];
        for x in [self.0[0], self.1[0]] {
            for y in [self.0[1], self.1[1]] {
                let u = p[0] - x;
                let v = p[1] - y;
                let b = u * d[0] + v * d[1];
                let det = b * b - a * (u * u + v * v - r * r);
                if b < 0.0 && det >= 0.0 {
                    best = best.min((-b - det.sqrt()) / a)
                }
            }
        }
        (best <= 1.0).then_some(best.max(0.0))
    }
}

#[derive(Clone, Debug)]
pub struct Ground {
    pub cell: f64,
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<u8>,
    surfaces: std::sync::Arc<shapes::Surfaces>,
}
impl Ground {
    pub fn new(r: &Rules, s: &Stage) -> Self {
        Self::seeded(r, s, 0)
    }
    pub fn seeded(r: &Rules, s: &Stage, seed: u64) -> Self {
        let c = r.cell;
        let [width, height] = s.size.map(|v| (v / c).round() as usize);
        let mut g = Self {
            width,
            height,
            cell: c,
            tiles: vec![0; width * height],
            surfaces: Default::default(),
        };
        g.fill([0., 0., s.size[0], s.ground, 1.]);
        for b in &s.blocks {
            g.fill(*b)
        }
        g.apply_shapes(s, seed);
        g
    }
    fn fill(&mut self, [x, y, w, h, k]: [f64; 5]) {
        for j in self.index(y)..self.index(y + h).min(self.height) {
            for i in self.index(x)..self.index(x + w).min(self.width) {
                self.tiles[j * self.width + i] = k as u8
            }
        }
    }
    fn index(&self, v: f64) -> usize {
        (v / self.cell + 1e-8).floor() as usize
    }
    pub fn cols(&self, v: f64, end: f64) -> std::ops::Range<usize> {
        self.index(v)..(self.index(end) + 1).min(self.width)
    }
    pub fn rows(&self, v: f64, end: f64) -> std::ops::Range<usize> {
        self.index(v)..(self.index(end) + 1).min(self.height)
    }
    pub fn span(&self) -> f64 {
        self.width as f64 * self.cell
    }
    pub fn top(&self) -> f64 {
        self.height as f64 * self.cell
    }
    pub fn out(&self, p: Point) -> bool {
        p[0] < 0.0 || p[0] > self.span() || p[1] < 0.0
    }
    pub fn rect(&self, i: usize, j: usize) -> Rect {
        let c = self.cell;
        let x = i as f64 * c;
        let y = j as f64 * c;
        Rect([x, y], [x + c, y + c])
    }
    pub fn crater(&mut self, p: Point, r: f64) {
        self.excavate(p, r);
    }
    pub(crate) fn excavate(&mut self, p: Point, r: f64) -> Vec<[usize; 4]> {
        let mut cells = vec![];
        for j in self.rows(p[1] - r, p[1] + r) {
            for i in self.cols(p[0] - r, p[0] + r) {
                let index = j * self.width + i;
                if self.tiles[index] == 1
                    && distance(
                        p,
                        [(i as f64 + 0.5) * self.cell, (j as f64 + 0.5) * self.cell],
                    ) <= r
                {
                    cells.push([i, j, 1, 0]);
                    self.tiles[index] = 0
                }
            }
        }
        cells
    }
    pub fn hit(&self, p: Point, q: Point, r: f64) -> Option<f64> {
        let mut best = 2.0_f64;
        for j in self.rows(p[1].min(q[1]) - r, p[1].max(q[1]) + r) {
            for i in self.cols(p[0].min(q[0]) - r, p[0].max(q[0]) + r) {
                if self.tiles[j * self.width + i] != 0
                    && let Some(t) = self.rect(i, j).hit(p, q, r)
                {
                    best = best.min(t)
                }
            }
        }
        (best <= 1.0).then_some(best)
    }
    pub fn surface(&self, x: f64, y: f64, w: f64) -> Option<f64> {
        let cols = self.cols(x - w / 2., x + w / 2. - 1e-7);
        for j in (0..self.index(y).min(self.height)).rev() {
            if cols.clone().any(|i| self.tiles[j * self.width + i] != 0) {
                return Some((j + 1) as f64 * self.cell);
            }
        }
        None
    }
    pub fn free(&self, b: Rect) -> bool {
        b.0[0] >= 0.
            && b.1[0] <= self.span()
            && b.0[1] >= 0.
            && self.rows(b.0[1], b.1[1] - 1e-7).all(|j| {
                self.cols(b.0[0], b.1[0] - 1e-7)
                    .all(|i| self.tiles[j * self.width + i] == 0)
            })
    }
    pub fn encode(&self) -> Terrain {
        let rows = self
            .tiles
            .chunks(self.width)
            .rev()
            .map(|row| {
                let mut runs: Vec<(u8, usize)> = Vec::new();
                for &k in row {
                    if let Some(pair) = runs.last_mut().filter(|p| p.0 == k) {
                        pair.1 += 1
                    } else {
                        runs.push((k, 1))
                    }
                }
                runs
            })
            .collect();
        Terrain {
            cell: self.cell,
            width: self.width,
            height: self.height,
            rows,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Terrain {
    pub cell: f64,
    pub width: usize,
    pub height: usize,
    pub rows: Vec<Vec<(u8, usize)>>,
}
impl Terrain {
    pub fn decode(&self) -> Ground {
        Ground {
            cell: self.cell,
            width: self.width,
            height: self.height,
            surfaces: Default::default(),
            tiles: self
                .rows
                .iter()
                .rev()
                .flatten()
                .flat_map(|&(k, n)| std::iter::repeat_n(k, n))
                .collect(),
        }
    }
}
