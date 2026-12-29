//! Reads the movements of `assets/voxel/anim` and works out where every part
//! of a model goes. The format is described in `assets/voxel/README.md`.
use crate::voxel::{Model, TILE};
use bevy::prelude::*;
use std::{collections::HashMap, f32::consts::PI, path::Path};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ease {
    Smooth,
    Linear,
    In,
    Out,
    Step,
}
#[derive(Clone, Copy, Debug)]
struct Key {
    tick: f32,
    value: Vec3,
    ease: Ease,
}
const ROT: usize = 0;
const POS: usize = 1;
const SCALE: usize = 2;
fn rest(channel: usize) -> Vec3 {
    if channel == SCALE {
        Vec3::ONE
    } else {
        Vec3::ZERO
    }
}
#[derive(Clone, Debug)]
struct Track {
    /// 0 is the whole model, then its parts in order.
    part: usize,
    channel: usize,
    keys: Vec<Key>,
}
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub length: f32,
    pub release: Option<f32>,
    pub looped: bool,
    /// Replaces only the parts it names.
    pub over: bool,
    /// Cubes covered on foot in one loop.
    pub stride: f32,
    tracks: Vec<Track>,
}
/// Rotation in degrees, shift in cubes and scale of every part. Index 0 moves
/// the whole model. Empty means at rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose(Vec<[Option<Vec3>; 3]>);

impl Clip {
    pub fn sample(&self, tick: f32) -> Pose {
        let tick = if self.looped {
            tick.rem_euclid(self.length)
        } else {
            tick.clamp(0., self.length)
        };
        let mut pose = Pose::default();
        for t in &self.tracks {
            pose.entry(t.part)[t.channel] = Some(self.value(&t.keys, tick));
        }
        pose
    }
    fn value(&self, keys: &[Key], mut tick: f32) -> Vec3 {
        let last = keys.len() - 1;
        let (a, b, span) = match keys.iter().position(|k| k.tick > tick) {
            None if !self.looped => return keys[last].value,
            Some(0) if !self.looped => return keys[0].value,
            None => (last, 0, self.length - keys[last].tick + keys[0].tick),
            Some(0) => {
                tick += self.length;
                (last, 0, self.length - keys[last].tick + keys[0].tick)
            }
            Some(i) => (i - 1, i, keys[i].tick - keys[i - 1].tick),
        };
        let t = if span > 0. {
            (tick - keys[a].tick) / span
        } else {
            1.
        };
        let t = match keys[b].ease {
            Ease::Smooth => t * t * (3. - 2. * t),
            Ease::Linear => t,
            Ease::In => t * t,
            Ease::Out => 1. - (1. - t) * (1. - t),
            Ease::Step => 0.,
        };
        keys[a].value.lerp(keys[b].value, t)
    }
}
impl Pose {
    fn entry(&mut self, part: usize) -> &mut [Option<Vec3>; 3] {
        if self.0.len() <= part {
            self.0.resize(part + 1, [None; 3])
        }
        &mut self.0[part]
    }
    fn get(&self, part: usize) -> [Option<Vec3>; 3] {
        self.0.get(part).copied().unwrap_or_default()
    }
    /// Transfer one channel group without disturbing root motion.
    pub fn replace_part(&mut self, part: usize, pose: &Pose) {
        *self.entry(part) = pose.get(part);
    }
    /// Take over every part that the other pose mentions.
    pub fn cover(&mut self, over: &Pose) {
        for (i, move_) in over.0.iter().enumerate() {
            if move_.iter().any(Option::is_some) {
                *self.entry(i) = *move_;
            }
        }
    }
    /// From this pose (share 0) to the other one (share 1), for the moment
    /// between two clips. Hidden parts are never blended.
    pub fn blend(&self, to: &Pose, share: f32, model: &Model) -> Pose {
        let mut out = Pose::default();
        for i in 0..self.0.len().max(to.0.len()) {
            let (a, b) = (self.get(i), to.get(i));
            // A clip may name parts that this model does not have.
            if i > 0 && model.parts.get(i - 1).is_some_and(|p| p.hidden) {
                *out.entry(i) = b;
                continue;
            }
            for channel in 0..3 {
                if a[channel].is_none() && b[channel].is_none() {
                    continue;
                }
                let mut p = a[channel].unwrap_or(rest(channel));
                let q = b[channel].unwrap_or(rest(channel));
                if channel == ROT {
                    // Whole turns do not count.
                    p += ((q - p) / 360.).round() * 360.;
                }
                out.entry(i)[channel] = Some(p.lerp(q, share));
            }
        }
        out
    }
    pub fn add_delta(&mut self, high: &Pose, base: &Pose, gain: f32) {
        for i in 1..high.0.len().max(base.0.len()) {
            let (a, b) = (high.get(i), base.get(i));
            for j in 0..2 {
                if a[j].is_none() && b[j].is_none() {
                    continue;
                }
                let d = a[j].unwrap_or_default() - b[j].unwrap_or_default();
                let v = &mut self.entry(i)[j];
                *v = Some(v.unwrap_or_default() + d * gain);
            }
        }
    }
    /// Add to the rotation of a part, in degrees.
    pub fn turn(&mut self, part: usize, by: Vec3) {
        let v = &mut self.entry(part)[ROT];
        *v = Some(v.unwrap_or_default() + by);
    }
    /// Apply an additional local joint rotation in the parent's frame.
    pub fn swing(&mut self, part: usize, rotation: Quat) {
        let v = &mut self.entry(part)[ROT];
        let r = v.unwrap_or_default() * PI / 180.;
        let (y, x, z) =
            (rotation * Quat::from_euler(EulerRot::YXZ, r.y, r.x, r.z)).to_euler(EulerRot::YXZ);
        *v = Some(Vec3::new(x, y, z) * 180. / PI);
    }
    pub fn shift(&mut self, part: usize, by: Vec3) {
        let v = &mut self.entry(part)[POS];
        *v = Some(v.unwrap_or_default() + by);
    }
    pub fn stretch(&mut self, part: usize, by: Vec3) {
        let v = &mut self.entry(part)[SCALE];
        *v = Some(v.unwrap_or(Vec3::ONE) * by);
    }
    /// Keep a part at least as wide as at rest along x, and along z if asked.
    pub fn fill(&mut self, part: usize, both: bool) {
        let v = &mut self.entry(part)[SCALE];
        let mut s = v.unwrap_or(Vec3::ONE);
        s.x = s.x.max(1.02);
        if both {
            s.z = s.z.max(1.02);
        }
        *v = Some(s);
    }
    /// Placement of the whole model around its foot.
    pub fn root(&self) -> Transform {
        self.place(0, Vec3::ZERO)
    }
    /// Placement of a part relative to its parent. None while it is hidden.
    pub fn part(&self, model: &Model, i: usize) -> Option<Transform> {
        let p = &model.parts[i];
        if p.hidden && self.get(i + 1)[SCALE].is_none() {
            return None;
        }
        Some(self.place(i + 1, p.joint))
    }
    fn place(&self, i: usize, joint: Vec3) -> Transform {
        let [rot, pos, scale] = self.get(i);
        let r = rot.unwrap_or_default() * PI / 180.;
        Transform {
            translation: (joint + pos.unwrap_or_default()) / TILE,
            rotation: Quat::from_euler(EulerRot::YXZ, r.y, r.x, r.z),
            // A scale of zero has no inverse.
            scale: scale.unwrap_or(Vec3::ONE).max(Vec3::splat(1e-4)),
        }
    }
}

/// All clips of one file, for models whose parts have these names.
pub struct Clips(HashMap<String, Clip>);
impl Clips {
    pub fn load(root: &Path, file: &str, parts: &[&str]) -> Result<Self, String> {
        let path = root.join("voxel/anim").join(file);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text, parts).map_err(|e| format!("{}: {e}", path.display()))
    }
    pub fn parse(text: &str, parts: &[&str]) -> Result<Self, String> {
        let mut clips = HashMap::new();
        let mut name = String::new();
        let (mut tick, mut ease) = (0., Ease::Smooth);
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap();
            let word: Vec<_> = line.split_whitespace().collect();
            let Some(&head) = word.first() else { continue };
            let fail = |why: &str| format!("line {}: {why}", i + 1);
            let number = |i: usize| -> Result<f32, String> {
                word.get(i)
                    .and_then(|w| w.parse().ok())
                    .ok_or_else(|| fail("number wanted"))
            };
            if head == "note" {
                continue;
            }
            if head == "clip" {
                name = word.get(1).copied().unwrap_or_default().to_owned();
                clips.insert(name.clone(), Clip::default());
                continue;
            }
            let clip: &mut Clip = clips.get_mut(&name).ok_or_else(|| fail("no clip yet"))?;
            match head {
                "event" if word.get(1) == Some(&"release") => clip.release = Some(number(2)?),
                "event" => (),
                "length" => clip.length = number(1)?,
                "stride" => clip.stride = number(1)?,
                "loop" => clip.looped = true,
                "over" => clip.over = true,
                "key" => {
                    tick = number(1)?;
                    ease = match word.get(2) {
                        None | Some(&"smooth") => Ease::Smooth,
                        Some(&"linear") => Ease::Linear,
                        Some(&"in") => Ease::In,
                        Some(&"out") => Ease::Out,
                        Some(&"step") => Ease::Step,
                        _ => return Err(fail("unknown ease")),
                    };
                }
                _ => {
                    let part = if head == "root" {
                        0
                    } else {
                        1 + parts
                            .iter()
                            .position(|p| *p == head)
                            .ok_or_else(|| fail(&format!("no part {head}")))?
                    };
                    let mut at = 1;
                    while at < word.len() {
                        let channel = match word[at] {
                            "rot" => ROT,
                            "pos" => POS,
                            "scale" => SCALE,
                            _ => return Err(fail("rot, pos or scale wanted")),
                        };
                        let count = word[at + 1..]
                            .iter()
                            .take_while(|w| w.parse::<f32>().is_ok())
                            .count();
                        let value = match count {
                            1 if channel == SCALE => Vec3::splat(number(at + 1)?),
                            3 => Vec3::new(number(at + 1)?, number(at + 2)?, number(at + 3)?),
                            _ => return Err(fail("three numbers wanted")),
                        };
                        at += count + 1;
                        let old = clip
                            .tracks
                            .iter()
                            .position(|t| (t.part, t.channel) == (part, channel));
                        let track = old.unwrap_or_else(|| {
                            clip.tracks.push(Track {
                                part,
                                channel,
                                keys: vec![],
                            });
                            clip.tracks.len() - 1
                        });
                        let keys = &mut clip.tracks[track].keys;
                        keys.retain(|k| k.tick != tick);
                        keys.push(Key { tick, value, ease });
                        keys.sort_by(|a, b| a.tick.total_cmp(&b.tick));
                    }
                }
            }
        }
        Ok(Self(clips))
    }
    pub fn find(&self, key: &str) -> Option<&Clip> {
        self.0.get(key)
    }
    pub fn get(&self, name: &str) -> &Clip {
        self.0
            .get(name)
            .unwrap_or_else(|| panic!("clip {name} is missing"))
    }
}
