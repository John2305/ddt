mod battle;
mod cards;
mod expedition;
pub(crate) fn journal_pages(g: &Game) -> usize {
    expedition::pages(g).max(1)
}
mod duel;
mod hand;
mod info;
mod journey;
#[cfg(test)]
mod layout_tests;
mod skin;
pub mod sound;
pub mod tactics;
pub mod tags;
mod ui;
use super::*;
use crate::front::{self, Hit};
use crate::lens::{Lens, xy};
use bevy::{
    prelude::{
        Assets, BackgroundColor, BorderRadius, Color, Entity, Font, GlobalZIndex, Image, ImageNode,
        Node, PositionType, Rot2, Text, TextColor, TextFont, TextLayout, UiTargetCamera,
        UiTransform, default, vh, vw,
    },
    text::{FontSize, FontWeight, LineBreak},
};
use std::collections::BTreeMap;
pub const W: i32 = 1280;
pub const H: i32 = 720;
type Ink = u32;
const INK: Ink = 0x172928;
const LIGHT: Ink = 0xf1f5f8;
const MUTED: Ink = 0xb5c4d3;
const GOLD: Ink = 0xffda61;
const TEAM: [Ink; 3] = [0x37c47c, 0xff922f, 0x6fdcff];

/// Keep steady panels in their own draw lists. A change in the length
/// of a trajectory or a new damage number should not rebuild the deck.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Layer {
    Grid,
    #[default]
    World,
    Names,
    Hits,
    Objective,
    Queue,
    Map,
    Wind,
    Role,
    Aim,
    Items,
    Details,
    Overlay,
    Alert,
}
const LAYERS: usize = Layer::Alert as usize + 1;
#[derive(Clone, PartialEq)]
struct Mark {
    layer: Layer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    ink: u32,
    text: Option<String>,
    sprite: Option<String>,
    round: i32,
    opacity: u8,
    rot: i32,
}
pub struct Canvas {
    pub pads: pad::Hints,
    pub hot: Vec<([i32; 4], Hit)>,
    marks: Vec<Mark>,
    pub(crate) layer: Layer,
    old: [Vec<(Entity, Mark)>; LAYERS],
    art: BTreeMap<String, Option<Handle<Image>>>,
    pub language: Language,
    words: crate::language::Words,
    metrics: Option<fontdue::Font>,
    pub scale: f64,
    pub lens: Lens,
    hud: battle::Interface,
    terrain: skin::Profile,
}
impl Canvas {
    pub fn new() -> Self {
        Self {
            pads: default(),
            hot: vec![],
            marks: vec![],
            layer: default(),
            old: default(),
            art: default(),
            language: Language::Zh,
            words: Language::Zh.load(),
            metrics: std::fs::read(crate::voxel::assets().join("font/NotoSansSC.ttf"))
                .ok()
                .and_then(|data| {
                    fontdue::Font::from_bytes(data, fontdue::FontSettings::default()).ok()
                }),
            scale: 75.,
            lens: default(),
            hud: default(),
            terrain: default(),
        }
    }
    pub fn hit(&self, p: Vec2) -> Option<Hit> {
        self.hot.iter().rev().find_map(|&([x, y, w, h], hit)| {
            (p.x >= x as f32 && p.x < (x + w) as f32 && p.y >= y as f32 && p.y < (y + h) as f32)
                .then_some(hit)
        })
    }
    pub fn zone(&mut self, x: i32, y: i32, w: i32, h: i32, hit: Hit) {
        self.hot.push(([x, y, w, h], hit))
    }
    pub fn change_language(&mut self, language: Language) {
        if self.language != language {
            self.language = language;
            self.words = language.load();
        }
    }
    pub fn title(&self) -> Option<&str> {
        self.words.get("title").map(String::as_str)
    }
    /// Leave names and tips from user-added levels intact when a catalog
    /// predates the level.
    pub fn localized(&self, key: &str, original: &str) -> String {
        self.words
            .get(key)
            .cloned()
            .unwrap_or_else(|| original.to_owned())
    }
    pub fn local_player(&self, rank: usize) -> String {
        if self.pads.active && self.pads.connected.get(rank) == Some(&true) {
            self.word("pad_player")
                .replace("{0}", &(rank + 1).to_string())
        } else {
            self.word("keyboard")
        }
    }
    pub fn word(&self, id: &str) -> String {
        if self.pads.active
            && let Some(s) = self.words.get(&format!("pad_tip_{id}"))
        {
            return s.clone();
        }
        self.words.get(id).cloned().unwrap_or_else(|| id.into())
    }
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, ink: u32) {
        self.round(x, y, w, h, 0, ink)
    }
    pub fn round(&mut self, x: i32, y: i32, w: i32, h: i32, round: i32, ink: u32) {
        if w <= 0 || h <= 0 || x >= W || y >= H || x + w <= 0 || y + h <= 0 {
            return;
        }
        self.marks.push(Mark {
            layer: self.layer,
            x,
            y,
            w,
            h,
            ink,
            text: None,
            round,
            sprite: None,
            opacity: 255,
            rot: 0,
        });
    }
    pub fn text(&mut self, x: i32, y: i32, size: i32, ink: u32, s: &str) {
        if !s.is_empty() {
            self.marks.push(Mark {
                layer: self.layer,
                x,
                y,
                w: 0,
                h: size,
                ink,
                text: Some(s.into()),
                round: 0,
                sprite: None,
                opacity: 255,
                rot: 0,
            });
        }
    }
    pub fn icon(&mut self, x: i32, y: i32, size: i32, key: &str) {
        self.picture(x, y, size, size, key, 0xffffff, 255)
    }
    pub fn picture(&mut self, x: i32, y: i32, w: i32, h: i32, key: &str, ink: u32, opacity: u8) {
        if w <= 0 || h <= 0 || x >= W || y >= H || x + w <= 0 || y + h <= 0 {
            return;
        }
        self.marks.push(Mark {
            layer: self.layer,
            x,
            y,
            w,
            h,
            ink,
            opacity,
            rot: 0,
            round: 0,
            text: None,
            sprite: Some(key.to_string()),
        })
    }
    // Fontdue measures the base instance of the variable font. The UI uses
    // the wider semibold instance. Reserve its extra Latin advance before
    // fitting panels, including in mixed-language labels.
    fn advance(&self, ch: char, size: i32) -> f32 {
        let em = size as f32;
        let Some(font) = self.metrics.as_ref() else {
            return if ch.is_ascii() { em * 0.64 } else { em };
        };
        let base = font.metrics(ch, em).advance_width;
        let extra = if ch.is_ascii_alphabetic() {
            0.065
        } else if ch.is_ascii_digit() {
            0.027
        } else if ch.is_ascii_punctuation() || ch == ' ' {
            0.021
        } else {
            0.
        };
        base + extra * em
    }
    pub fn width(&self, s: &str, size: i32) -> i32 {
        s.chars().map(|c| self.advance(c, size)).sum::<f32>().ceil() as i32
    }
    pub fn center(&mut self, x: i32, y: i32, size: i32, ink: u32, s: &str) {
        self.text(x - self.width(s, size) / 2, y, size, ink, s)
    }
    pub fn finish(
        &mut self,
        commands: &mut Commands,
        camera: Entity,
        font: &Handle<Font>,
        images: &mut Assets<Image>,
    ) {
        let vw = |x: i32| vw(x as f32 * 100. / W as f32);
        let vh = |y: i32| vh(y as f32 * 100. / H as f32);
        self.terrain.update(&mut self.art, images);
        self.layer = Layer::World;
        let mut counts = [0usize; LAYERS];
        for m in self.marks.drain(..) {
            let section = m.layer as usize;
            let batch = &mut self.old[section];
            let j = counts[section];
            counts[section] += 1;
            if batch.get(j).is_some_and(|(_, prev)| *prev == m) {
                continue;
            }
            let color = Color::srgb_u8((m.ink >> 16) as u8, (m.ink >> 8) as u8, m.ink as u8);
            let mut node = Node {
                position_type: PositionType::Absolute,
                left: vw(m.x),
                top: vh(m.y),
                border_radius: BorderRadius::all(vh(m.round)),
                ..default()
            };
            let entity = if let Some((id, old)) = batch.get(j) {
                if old.text.is_some() == m.text.is_some()
                    && old.sprite.is_some() == m.sprite.is_some()
                {
                    *id
                } else {
                    commands.entity(*id).despawn();
                    commands.spawn_empty().id()
                }
            } else {
                commands.spawn_empty().id()
            };
            let mut e = commands.entity(entity);
            if m.rot != 0 || batch.get(j).is_some_and(|(_, mark)| mark.rot != 0) {
                e.insert(UiTransform {
                    rotation: Rot2::radians(m.rot as f32 / 10000.),
                    ..default()
                });
            }
            let same = batch.get(j).is_some_and(|(_, old)| {
                old.text == m.text
                    && old.sprite == m.sprite
                    && old.opacity == m.opacity
                    && old.ink == m.ink
                    && old.h == m.h
                    && old.w == m.w
            });
            if same {
                if m.text.is_none() {
                    node.width = vw(m.w);
                    node.height = vh(m.h);
                }
                e.insert(node);
                batch[j] = (entity, m);
                continue;
            }
            e.insert((
                UiTargetCamera(camera),
                GlobalZIndex(((section as i32) << 20) + j as i32),
            ));
            if let Some(key) = &m.sprite {
                node.width = vw(m.w);
                node.height = vh(m.h);
                let handle = self.art.entry(key.clone()).or_insert_with(|| {
                    use bevy::{
                        asset::RenderAssetUsages,
                        image::{ImageSampler, ImageType},
                    };
                    if key.starts_with('@') {
                        return skin::texture(key).map(|tex| images.add(tex));
                    }
                    if key.contains("..") || key.contains([':', '\\']) || key.starts_with('/') {
                        return None;
                    }
                    let dir = crate::voxel::assets();
                    let path = if let Some(name) = key.strip_prefix("cover/") {
                        dir.join("themes/covers").join(format!("{name}.png"))
                    } else if let Some(name) = key.strip_prefix("cards/") {
                        dir.join("themes/cards").join(format!("{name}.png"))
                    } else {
                        dir.join("icons").join(format!("{key}.png"))
                    };
                    let bytes = std::fs::read(path).ok()?;
                    let image = Image::from_buffer(
                        &bytes,
                        ImageType::Extension("png"),
                        default(),
                        true,
                        ImageSampler::linear(),
                        RenderAssetUsages::RENDER_WORLD,
                    )
                    .ok()?;
                    Some(images.add(image))
                });
                let mut art = ImageNode::new(handle.clone().unwrap_or_default());
                art.color = color.with_alpha(if handle.is_some() {
                    m.opacity as f32 / 255.
                } else {
                    0.
                });
                e.insert((node, art));
            } else if let Some(value) = &m.text {
                e.insert((
                    node,
                    Text::new(value),
                    TextFont {
                        font: font.clone().into(),
                        weight: FontWeight::SEMIBOLD,
                        font_size: FontSize::Vh(m.h as f32 * 100. / H as f32),
                        ..default()
                    },
                    TextColor(color),
                    TextLayout::new(bevy::prelude::Justify::Left, LineBreak::NoWrap),
                ));
            } else {
                node.width = vw(m.w);
                node.height = vh(m.h);
                e.insert((
                    node,
                    BackgroundColor(color.with_alpha(if m.opacity < 255 {
                        m.opacity as f32 / 255.
                    } else if m.ink == INK {
                        if m.w >= W { 1. } else { 0.94 }
                    } else {
                        1.
                    })),
                ));
            }
            if j >= batch.len() {
                batch.push((entity, m));
            } else {
                batch[j] = (entity, m);
            }
        }
        for (batch, keep) in self.old.iter_mut().zip(counts) {
            for (id, _) in batch.drain(keep..) {
                commands.entity(id).despawn();
            }
        }
    }
    pub fn pos(&self, p: Point) -> (i32, i32) {
        let v = self.lens.project(xy(p)).round();
        (v.x as i32, v.y as i32)
    }
    pub fn label(&mut self, x: i32, y: i32, text: &str, color: Ink) {
        let w = text
            .chars()
            .map(|c| {
                self.metrics
                    .as_ref()
                    .map(|f| f.metrics(c, 16.).advance_width.ceil() as i32)
                    .unwrap_or(if c.is_ascii() { 10 } else { 17 })
            })
            .sum::<i32>()
            + 10;
        let left = (x - w / 2).clamp(2, (W - w - 2).max(2));
        if x < 0 || x > W {
            return;
        }
        self.fill(left, y, w, 23, INK);
        self.text(left + 5, y + 1, 16, color, text)
    }
    pub fn menu(&mut self, m: &Menu, clock: f32) {
        ui::menu(self, m, clock)
    }
    pub fn result(&mut self, m: &Menu, g: &Game, h: &Hud, report: &Report) {
        if g.data.expedition.is_some() && h.tribute > 0. {
            self.hot.clear();
            self.layer = Layer::Overlay;
            self.fill(0, 0, W, H, 0x08121c);
            self.center(640, 337, 26, 0xffebbc, &self.word("xp_tribute"));
            self.panel("slot", 1020, 642, 222, 46);
            self.key(1034, 653, if self.pads.active { "A" } else { "Enter" });
            self.centered(1162, 653, 134, 16, LIGHT, &self.word("xp_summary"));
            self.zone(0, 0, W, H, Hit::Key(KeyCode::Enter));
        } else if g.data.expedition.is_some() && h.journal {
            expedition::journal(self, g, h, 0.);
        } else {
            ui::result(self, m, g, h, report);
        }
    }
    pub fn battle(&mut self, g: &Game, h: &Hud, play: Option<&Playback>, dt: f32, clock: f32) {
        let mut hud = std::mem::take(&mut self.hud);
        hud.draw(self, g, h, play, dt, clock);
        self.hud = hud;
    }
    pub fn notice(&mut self, error: Option<&str>, h: &Hud, g: Option<&Game>) {
        self.layer = Layer::Alert;
        if let Some((message, _)) = &h.toast
            && !g
                .and_then(|g| h.signal.and_then(|i| g.units.get(i)))
                .is_some_and(|u| {
                    let (x, y) = self.pos(u.feet());
                    (20..W - 20).contains(&x) && (168..H - 104).contains(&y)
                })
        {
            let body = if message == "xp_save_done" {
                self.word(message)
            } else {
                format!("{}  {}", self.word("sent"), self.word(message))
            };
            self.label(
                W / 2,
                if h.signal.is_none() { 169 } else { 95 },
                &body,
                GOLD,
            );
        }
        if let Some(e) = error {
            self.hot.clear();
            info::error(self, e);
            self.zone(0, 0, W, H, Hit::Key(KeyCode::Enter));
        }
    }
}

use bevy::color::Alpha;
