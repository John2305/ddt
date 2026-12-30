//! Reads the text models of `assets/voxel` and turns them into meshes.
//!
//! Only faces that can be seen are kept. Every corner carries how much of the
//! sky it sees within its own model, so that folds and undersides are darker.
//! The formats are described in `assets/voxel/README.md`.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexFormat},
    prelude::*,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

mod smooth;
pub use smooth::smooth_meshes;

/// Cubes along one distance unit, which is one unit of the world.
pub const TILE: f32 = 40.;

pub const FACING: MeshVertexAttribute =
    MeshVertexAttribute::new("Facing", 7_301_177, VertexFormat::Snorm8x4);
/// Color of the cube as sRGB.
pub const TINT: MeshVertexAttribute =
    MeshVertexAttribute::new("Tint", 7_301_178, VertexFormat::Unorm8x4);
/// Sky seen from here, own light (halved), how far it sways in the wind.
pub const TRAIT: MeshVertexAttribute =
    MeshVertexAttribute::new("Trait", 7_301_179, VertexFormat::Unorm8x4);

/// Which faces a mesh needs. The camera always looks along the same direction
/// from above the lower edge of the field and the sun stands on the upper left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Faces {
    /// Everything, for whatever turns.
    All,
    /// Upright things: faces turned toward the camera or the sun.
    Upright,
    /// Upright things without a shadow: only what the camera sees.
    Front,
}
impl Faces {
    fn keep(self, side: usize) -> bool {
        match self {
            Faces::All => true,
            Faces::Upright => matches!(side, LEFT | TOP | FRONT),
            Faces::Front => matches!(side, TOP | FRONT),
        }
    }
}
const LEFT: usize = 0;
const TOP: usize = 3;
const FRONT: usize = 5;
/// Left, right, bottom, top, back, front.
const SIDES: [[i32; 3]; 6] = [
    [-1, 0, 0],
    [1, 0, 0],
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
];

pub struct Palette {
    ink: [[u8; 3]; 128],
    glow: [f32; 128],
    known: [bool; 128],
}
impl Palette {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut p = Self {
            ink: [[0; 3]; 128],
            glow: [0.; 128],
            known: [false; 128],
        };
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let mut word = line.split_whitespace();
            let Some(sign) = word.next() else { continue };
            let (_, code) = (word.next(), word.next().ok_or("color missing")?);
            if sign.len() != 1 || !sign.is_ascii() {
                return Err(format!("invalid palette character: {sign}"));
            }
            let i = sign.as_bytes()[0] as usize;
            let hex = u32::from_str_radix(code.trim_start_matches('#'), 16)
                .map_err(|e| format!("{line}: {e}"))?;
            p.ink[i] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
            p.glow[i] = word
                .next()
                .map_or(Ok(0.), str::parse)
                .map_err(|_| "invalid glow")?;
            if !p.glow[i].is_finite() {
                return Err("invalid glow".into());
            }
            p.known[i] = true;
        }
        Ok(p)
    }
    /// Color of a palette character, for everything drawn outside the models.
    pub fn ink(&self, sign: u8) -> [u8; 3] {
        self.ink.get(sign as usize).copied().unwrap_or_default()
    }
}

#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub parent: Option<usize>,
    /// Where the pivot sits, counted from the parent's pivot.
    pub joint: Vec3,
    /// The pivot inside the grid.
    pub pivot: Vec3,
    pub size: [i32; 3],
    /// Palette characters, 0 is empty. x runs fastest, then z, then y.
    pub cells: Vec<u8>,
    /// Drawn only while a clip gives it a scale.
    pub hidden: bool,
}
impl Part {
    pub fn cell(&self, [x, y, z]: [i32; 3]) -> u8 {
        let [w, h, d] = self.size;
        if x < 0 || y < 0 || z < 0 || x >= w || y >= h || z >= d {
            return 0;
        }
        self.cells[(x + w * (z + d * y)) as usize]
    }
}
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub name: String,
    pub parts: Vec<Part>,
}
fn vector(words: &[&str]) -> Result<Vec3, String> {
    let v: Vec<f32> = words
        .iter()
        .take(3)
        .map(|w| w.parse().map_err(|_| format!("{w} is not a number")))
        .collect::<Result<_, _>>()?;
    match v[..] {
        [x, y, z] if v.iter().all(|n| n.is_finite() && n.abs() <= 8192.) => Ok(Vec3::new(x, y, z)),
        _ => Err("three numbers wanted".into()),
    }
}
impl Model {
    pub fn parse(text: &str, palette: &Palette) -> Result<Self, String> {
        let mut m = Model::default();
        // Bound model space before allocating grids, even for sparse files.
        const MAX_CELLS: usize = 4 * 1024 * 1024;
        let mut remaining = MAX_CELLS;
        // Floors that the coming rows belong to, and how many rows are read.
        let mut rows: Option<([i32; 2], i32)> = None;
        for (i, line) in text.lines().enumerate() {
            let fail = |why: String| format!("line {}: {why}", i + 1);
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            if let (Some((span, z)), Some(p)) = (&mut rows, m.parts.last_mut())
                && *z < p.size[2]
            {
                let [w, _, d] = p.size;
                if line.len() != w as usize {
                    return Err(fail(format!("{w} characters wanted")));
                }
                for (x, c) in line.bytes().enumerate() {
                    if c == b'.' {
                        continue;
                    }
                    if !palette.known.get(c as usize).copied().unwrap_or(false) {
                        return Err(fail(format!("{} is not in the palette", c as char)));
                    }
                    for y in span[0]..=span[1] {
                        p.cells[x + (w * (*z + d * y)) as usize] = c;
                    }
                }
                *z += 1;
                continue;
            }
            let word: Vec<_> = line.split_whitespace().collect();
            let name = word.get(1).copied().unwrap_or_default();
            if word[0] == "model" {
                m.name = name.into();
                continue;
            }
            if word[0] == "part" {
                if name.is_empty() || m.parts.len() >= 256 || m.parts.iter().any(|p| p.name == name)
                {
                    return Err(fail("missing, duplicate or excessive part".into()));
                }
                rows = None;
                m.parts.push(Part {
                    name: name.into(),
                    parent: None,
                    joint: Vec3::ZERO,
                    pivot: Vec3::ZERO,
                    size: [0; 3],
                    cells: vec![],
                    hidden: false,
                });
                continue;
            }
            let at = m
                .parts
                .iter()
                .take(m.parts.len().saturating_sub(1))
                .position(|p| p.name == name);
            let p = m
                .parts
                .last_mut()
                .ok_or_else(|| fail("no part yet".into()))?;
            match word[0] {
                "parent" => p.parent = Some(at.ok_or_else(|| fail(format!("no part {name}")))?),
                "hidden" => p.hidden = true,
                "joint" => p.joint = vector(&word[1..]).map_err(fail)?,
                "pivot" => p.pivot = vector(&word[1..]).map_err(fail)?,
                "size" => {
                    let dims = vector(&word[1..]).map_err(fail)?.to_array();
                    if !p.cells.is_empty()
                        || dims
                            .iter()
                            .any(|n| n.fract() != 0. || !(1.0..=1024.).contains(n))
                    {
                        return Err(fail("invalid part dimensions".into()));
                    }
                    p.size = dims.map(|n| n as i32);
                    let len = p.size.map(|d| d as usize).into_iter().product::<usize>();
                    remaining = remaining
                        .checked_sub(len)
                        .ok_or_else(|| fail("model too large".into()))?;
                    p.cells = vec![0; len];
                }
                "layer" => {
                    let mut ends = name.split('-').map(str::parse);
                    let Some(Ok(low)) = ends.next() else {
                        return Err(fail("which layer?".into()));
                    };
                    let high = ends
                        .next()
                        .unwrap_or(Ok(low))
                        .map_err(|_| fail("bad layer range".into()))?;
                    if low < 0 || high >= p.size[1] || low > high || ends.next().is_some() {
                        return Err(fail(format!("no layer {name}")));
                    }
                    rows = Some(([low, high], 0));
                }
                other => return Err(fail(format!("unknown word {other}"))),
            }
        }
        if m.parts.is_empty()
            || m.parts.iter().all(|p| p.hidden)
            || m.parts.iter().any(|p| p.cells.is_empty())
        {
            return Err("empty model or part".into());
        }
        if let (Some((_, rows)), Some(p)) = (rows, m.parts.last())
            && rows != p.size[2]
        {
            return Err("incomplete final layer".into());
        }
        let (low, high) = m.bounds();
        // A rotation plus rounding can expose an extra cell on either side.
        let span = (high - low + IVec3::splat(2)).to_array();
        if span
            .iter()
            .try_fold(1usize, |v, &n| v.checked_mul(n as usize))
            .is_none_or(|n| n > MAX_CELLS * 4)
        {
            return Err("resting grid too large".into());
        }
        Ok(m)
    }
    fn bounds(&self) -> (IVec3, IVec3) {
        let (mut low, mut high) = (IVec3::MAX, IVec3::MIN);
        for (i, p) in self.parts.iter().enumerate().filter(|(_, p)| !p.hidden) {
            let origin = (self.rest(i) - p.pivot + 0.01).round().as_ivec3();
            low = low.min(origin);
            high = high.max(origin + IVec3::from(p.size));
        }
        if low == IVec3::MAX {
            (IVec3::ZERO, IVec3::ZERO)
        } else {
            (low, high)
        }
    }
    /// The same model after some quarter turns to the left, seen from above.
    pub fn turned(&self, quarters: i32) -> Self {
        let mut m = self.clone();
        for _ in 0..quarters.rem_euclid(4) {
            for p in &mut m.parts {
                let [w, h, d] = p.size;
                let mut cells = vec![0; p.cells.len()];
                for y in 0..h {
                    for z in 0..w {
                        for x in 0..d {
                            cells[(x + d * (z + w * y)) as usize] = p.cell([w - 1 - z, y, x]);
                        }
                    }
                }
                p.cells = cells;
                p.size = [d, h, w];
                p.pivot = Vec3::new(p.pivot.z, p.pivot.y, w as f32 - p.pivot.x);
                p.joint = Vec3::new(p.joint.z, p.joint.y, -p.joint.x);
            }
        }
        m
    }
    /// Pivot of a part in the resting model.
    pub fn rest(&self, i: usize) -> Vec3 {
        let p = &self.parts[i];
        p.joint + p.parent.map_or(Vec3::ZERO, |j| self.rest(j))
    }
    /// Middle of the highest cube of a part, counted from its pivot.
    pub fn tip(&self, i: usize) -> Vec3 {
        let p = &self.parts[i];
        let [w, h, d] = p.size;
        for y in (0..h).rev() {
            for z in 0..d {
                for x in 0..w {
                    if p.cell([x, y, z]) != 0 {
                        return Vec3::new(x as f32, y as f32, z as f32) + 0.5 - p.pivot;
                    }
                }
            }
        }
        Vec3::ZERO
    }
}

/// All parts of a resting model in one grid, to find out what covers what.
struct Block {
    low: IVec3,
    size: IVec3,
    full: Vec<bool>,
    /// Whether the ground hides everything below zero.
    grounded: bool,
}
impl Block {
    fn new(m: &Model, grounded: bool) -> Self {
        let origin = |i: usize| (m.rest(i) - m.parts[i].pivot + 0.01).round().as_ivec3();
        let shown = || (0..m.parts.len()).filter(|&i| !m.parts[i].hidden);
        let (low, high) = m.bounds();
        let size = high - low;
        let mut b = Self {
            low,
            size,
            full: vec![false; (size.x * size.y * size.z) as usize],
            grounded,
        };
        for i in shown() {
            let [w, h, d] = m.parts[i].size;
            for y in 0..h {
                for z in 0..d {
                    for x in 0..w {
                        if m.parts[i].cell([x, y, z]) != 0 {
                            let at = b.index(origin(i) + IVec3::new(x, y, z)).unwrap();
                            b.full[at] = true;
                        }
                    }
                }
            }
        }
        b
    }
    fn index(&self, p: IVec3) -> Option<usize> {
        let q = p - self.low;
        (q.cmpge(IVec3::ZERO).all() && q.cmplt(self.size).all())
            .then(|| (q.x + self.size.x * (q.z + self.size.z * q.y)) as usize)
    }
    /// Share of the light from this direction that is kept away.
    fn shade(&self, from: Vec3, way: Vec3) -> f32 {
        const REACH: i32 = 15;
        for step in 1..=REACH {
            let p = from + way * step as f32;
            if self.grounded && p.y < 0. {
                return 0.8 - 0.4 * step as f32 / REACH as f32;
            }
            let cell = p.floor().as_ivec3();
            if self.index(cell).is_some_and(|i| self.full[i]) {
                return 1. - 0.6 * step as f32 / REACH as f32;
            }
        }
        0.
    }
}
/// Directions spread over the half sphere above each side, denser toward its
/// middle the way light counts.
fn rays(side: usize) -> Vec<Vec3> {
    const COUNT: usize = 26;
    let n = Vec3::from(SIDES[side].map(|v| v as f32));
    let (u, v) = n.any_orthonormal_pair();
    (0..COUNT)
        .map(|i| {
            let r = ((i as f32 + 0.5) / COUNT as f32).sqrt();
            let a = i as f32 * 2.399_963;
            u * r * a.cos() + v * r * a.sin() + n * (1. - r * r).max(0.).sqrt()
        })
        .collect()
}
/// Neighbouring cubes differ by up to three percent, or flat areas would not
/// look built from cubes any more.
fn grain([x, y, z]: [i32; 3], c: u8) -> f32 {
    let mut h = (x * 73_856_093 ^ y * 19_349_663 ^ z * 83_492_791) as u32 ^ (c as u32) << 7;
    h = (h ^ h >> 15).wrapping_mul(2_654_435_761);
    1. + 0.03 * ((h >> 8 & 255) as f32 / 127.5 - 1.)
}

/// How a model is meant to be used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub faces: Faces,
    /// Stands on the ground, which darkens its foot.
    pub grounded: bool,
    /// Sway in the wind at the height of one tile.
    pub sway: f32,
}
impl Cut {
    pub const ALL: Self = Self {
        faces: Faces::All,
        grounded: false,
        sway: 0.,
    };
}

/// One mesh per part, with the pivot in the origin and one tile as the unit.
pub fn meshes(m: &Model, palette: &Palette, cut: Cut) -> Vec<Mesh> {
    let block = Block::new(m, cut.grounded);
    let rays: [Vec<Vec3>; 6] = std::array::from_fn(rays);
    (0..m.parts.len())
        .map(|i| {
            let p = &m.parts[i];
            let origin = (m.rest(i) - p.pivot + 0.01).round();
            let mut out = Builder::default();
            for side in (0..6).filter(|&s| cut.faces.keep(s)) {
                out.side(p, side, palette, cut, |at| {
                    let n = Vec3::from(SIDES[side].map(|v| v as f32));
                    let from = origin + Vec3::from(at.map(|v| v as f32)) + 0.5 + n * 0.51;
                    let dark: f32 = rays[side].iter().map(|&r| block.shade(from, r)).sum();
                    1. - 0.78 * dark / rays[side].len() as f32
                });
            }
            out.build()
        })
        .collect()
}
#[derive(Default)]
struct Builder {
    places: Vec<[f32; 3]>,
    facing: Vec<[i8; 4]>,
    tints: Vec<[u8; 4]>,
    traits: Vec<[u8; 4]>,
    order: Vec<u32>,
}
impl Builder {
    fn side(
        &mut self,
        p: &Part,
        side: usize,
        palette: &Palette,
        cut: Cut,
        sky: impl Fn([i32; 3]) -> f32,
    ) {
        let n = SIDES[side];
        let add = |a: [i32; 3], b: [i32; 3], k: i32| [0, 1, 2].map(|i| a[i] + b[i] * k);
        let bare = |at: [i32; 3]| p.cell(at) != 0 && p.cell(add(at, n, 1)) == 0;
        let [w, h, d] = p.size;
        let index = |[x, y, z]: [i32; 3]| (x + w * (z + d * y)) as usize;
        let mut light = vec![-1f32; p.cells.len()];
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    if bare([x, y, z]) {
                        light[index([x, y, z])] = sky([x, y, z]);
                    }
                }
            }
        }
        let axis = side / 2;
        // Two directions in the plane whose cross product points outward.
        let mut u = [0; 3];
        let mut v = [0; 3];
        u[(axis + 1) % 3] = 1;
        v[(axis + 2) % 3] = 1;
        if side % 2 == 0 {
            std::mem::swap(&mut u, &mut v);
        }
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let at = [x, y, z];
                    if light[index(at)] < 0. {
                        continue;
                    }
                    let c = p.cell(at);
                    let k = grain(at, c);
                    let ink = palette.ink(c).map(|v| (v as f32 * k.powf(0.45)) as u8);
                    let glow = (palette.glow[c as usize] * 127.5) as u8;
                    // Average over the faces of the same plane that share a corner.
                    let corner = |a: i32, b: i32| {
                        let near = [[0, 0], [a, 0], [0, b], [a, b]].map(|[i, j]| {
                            let q = add(add(at, u, i), v, j);
                            if (0..3).all(|i| q[i] >= 0 && q[i] < p.size[i]) {
                                light[index(q)]
                            } else {
                                -1.
                            }
                        });
                        let (sum, count) = near
                            .iter()
                            .filter(|v| **v >= 0.)
                            .fold((0., 0.), |s, v| (s.0 + v, s.1 + 1.));
                        sum / count
                    };
                    let shades = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)];
                    let base = self.places.len() as u32;
                    let rise = i32::from(side % 2 == 1);
                    for (j, [a, b]) in [[0, 0], [1, 0], [1, 1], [0, 1]].into_iter().enumerate() {
                        let mut q = add(add(at, u, a), v, b);
                        q[axis] += rise;
                        let q = Vec3::from(q.map(|v| v as f32)) - p.pivot;
                        self.places.push((q / TILE).to_array());
                        let [i, j_, k] = n.map(|v| v as i8 * 127);
                        self.facing.push([i, j_, k, 0]);
                        self.tints.push([ink[0], ink[1], ink[2], 255]);
                        let sway = cut.sway * (q.y / TILE).max(0.);
                        self.traits.push([
                            (shades[j] * 255.) as u8,
                            glow,
                            (sway * 255.).min(255.) as u8,
                            0,
                        ]);
                    }
                    // Split along the diagonal that keeps the shading smooth.
                    let order = if shades[0] + shades[2] >= shades[1] + shades[3] {
                        [0, 1, 2, 0, 2, 3]
                    } else {
                        [1, 2, 3, 1, 3, 0]
                    };
                    self.order.extend(order.map(|i| base + i));
                }
            }
        }
    }
    fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places)
        .with_inserted_attribute(
            FACING,
            bevy::mesh::VertexAttributeValues::Snorm8x4(self.facing),
        )
        .with_inserted_attribute(
            TINT,
            bevy::mesh::VertexAttributeValues::Unorm8x4(self.tints),
        )
        .with_inserted_attribute(
            TRAIT,
            bevy::mesh::VertexAttributeValues::Unorm8x4(self.traits),
        )
        .with_inserted_indices(Indices::U32(self.order))
    }
}

/// The folder with models, sounds and pictures: beside the working directory
/// or the program. Tests start one level deeper.
pub fn assets() -> PathBuf {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|p| Some(p.parent()?.join("assets")));
    ["assets".into(), "../assets".into()]
        .into_iter()
        .chain(beside)
        .find(|p: &PathBuf| p.join("voxel/palette.txt").is_file())
        .unwrap_or_else(|| "assets".into())
}

/// Every model file of the game.
pub struct Library {
    pub palette: Palette,
    pub models: HashMap<String, Arc<Model>>,
}
impl Library {
    pub fn load(root: &Path) -> Result<Self, String> {
        let folder = root.join("voxel");
        let read =
            |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
        let palette = Palette::parse(&read(&folder.join("palette.txt"))?)?;
        let mut models = HashMap::new();
        let files = std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for file in files.flatten().map(|f| f.path()) {
            let name = file.file_stem().unwrap_or_default().to_string_lossy();
            if file.extension().is_none_or(|e| e != "txt") || name == "palette" {
                continue;
            }
            let model = Model::parse(&read(&file)?, &palette)
                .map_err(|e| format!("{}: {e}", file.display()))?;
            models.insert(name.into_owned(), Arc::new(model));
        }
        Ok(Self { palette, models })
    }
    pub fn model(&self, name: &str) -> &Arc<Model> {
        self.models
            .get(name)
            .unwrap_or_else(|| panic!("assets/voxel/{name}.txt is missing"))
    }
}

#[cfg(test)]
mod invalid_input {
    use super::*;

    #[test]
    fn malformed_voxels_do_not_recurse_or_allocate_unbounded_grids() {
        assert!(Palette::parse("字 ink #001122").is_err());
        let palette = Palette::parse("a ink #001122").unwrap();
        for broken in [
            "part p\nparent p\nsize 1 1 1",
            "part p\nsize -1 2 3",
            "part p\nsize 1.5 1 1",
            "part p\nsize 1024 1024 1024",
            "part p\nsize 1 1 1\nlayer 0-a\na",
            "part p\nsize 1 1 1\nlayer 0",
            "part p\nsize 1 1 1\npart p\nsize 1 1 1",
            "part p\nsize 1 1 1\npart q\nsize 1 1 1\njoint 6000 6000 6000",
            "part p\nhidden\nsize 1 1 1",
            "part p\npivot NaN 0 0\nsize 1 1 1",
        ] {
            assert!(Model::parse(broken, &palette).is_err(), "{broken}");
        }
        let model = Model::parse(
            "part p\nsize 1 1 1\nlayer 0\na\npart q\nparent p\njoint 0 1 0\nsize 1 1 1",
            &palette,
        )
        .unwrap();
        assert_eq!(model.rest(1), Vec3::Y);
    }
}
