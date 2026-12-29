mod battle;
mod cards;
mod duel;
mod info;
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

#[derive(Clone, PartialEq)]
struct Mark {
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
    pub hot: Vec<([i32; 4], Hit)>,
    marks: Vec<Mark>,
    old: Vec<(Entity, Mark)>,
    art: BTreeMap<String, Option<Handle<Image>>>,
    words: BTreeMap<String, String>,
    metrics: Option<fontdue::Font>,
    pub scale: f64,
    pub lens: Lens,
    hud: battle::Interface,
}
impl Canvas {
    pub fn new() -> Self {
        let mut words: BTreeMap<String, String> =
            toml::from_str(include_str!("../../../config/zh.toml")).unwrap();
        if let Ok(s) = std::fs::read_to_string("config/zh.toml")
            && let Ok(custom) = toml::from_str::<BTreeMap<String, String>>(&s)
        {
            words.extend(custom)
        }
        Self {
            hot: vec![],
            marks: vec![],
            old: vec![],
            art: default(),
            words,
            metrics: std::fs::read(crate::voxel::assets().join("font/NotoSansSC.ttf"))
                .ok()
                .and_then(|data| {
                    fontdue::Font::from_bytes(data, fontdue::FontSettings::default()).ok()
                }),
            scale: 75.,
            lens: default(),
            hud: default(),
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
    pub fn word(&self, id: &str) -> String {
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
    pub fn width(&self, s: &str, size: i32) -> i32 {
        s.chars()
            .map(|c| {
                self.metrics
                    .as_ref()
                    .map(|f| f.metrics(c, size as f32).advance_width)
                    .unwrap_or(if c.is_ascii() {
                        size as f32 * 0.61
                    } else {
                        size as f32
                    })
            })
            .sum::<f32>()
            .ceil() as i32
    }
    pub fn center(&mut self, x: i32, y: i32, size: i32, ink: u32, s: &str) {
        self.text(x - self.width(s, size) / 2, y, size, ink, s)
    }
    pub fn flush(
        &mut self,
        commands: &mut Commands,
        camera: Entity,
        font: &Handle<Font>,
        images: &mut Assets<Image>,
    ) {
        let vw = |x: i32| vw(x as f32 * 100. / W as f32);
        let vh = |y: i32| vh(y as f32 * 100. / H as f32);
        for (j, m) in self.marks.drain(..).enumerate() {
            if self.old.get(j).is_some_and(|(_, prev)| *prev == m) {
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
            let entity = if let Some((id, old)) = self.old.get(j) {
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
            if m.rot != 0 || self.old.get(j).is_some_and(|(_, mark)| mark.rot != 0) {
                e.insert(UiTransform {
                    rotation: Rot2::radians(m.rot as f32 / 10000.),
                    ..default()
                });
            }
            let same = self.old.get(j).is_some_and(|(_, old)| {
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
                self.old[j] = (entity, m);
                continue;
            }
            e.insert((UiTargetCamera(camera), GlobalZIndex(j as i32)));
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
            if j >= self.old.len() {
                self.old.push((entity, m));
            } else {
                self.old[j] = (entity, m);
            }
        }
    }
    pub fn finish(
        &mut self,
        commands: &mut Commands,
        camera: Entity,
        font: &Handle<Font>,
        images: &mut Assets<Image>,
    ) {
        let n = self.marks.len();
        self.flush(commands, camera, font, images);
        while self.old.len() > n {
            commands.entity(self.old.pop().unwrap().0).despawn();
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
        ui::result(self, m, g, h, report);
    }
    pub fn battle(&mut self, g: &Game, h: &Hud, play: Option<&Playback>, dt: f32, clock: f32) {
        let mut hud = std::mem::take(&mut self.hud);
        hud.draw(self, g, h, play, dt, clock);
        self.hud = hud;
    }
    pub fn notice(&mut self, error: Option<&str>, h: &Hud, g: Option<&Game>) {
        if let Some((message, _)) = &h.toast
            && !g
                .and_then(|g| h.signal.and_then(|i| g.units.get(i)))
                .is_some_and(|u| {
                    let (x, y) = self.pos(u.feet());
                    (20..W - 20).contains(&x) && (168..H - 104).contains(&y)
                })
        {
            self.label(
                W / 2,
                95,
                &format!("{}  {}", self.word("sent"), self.word(message)),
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
