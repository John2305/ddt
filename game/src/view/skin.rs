//! Raised wood, mortised stone and enamel. All sizes are logical units.
//! The retained image cache distinguishes a plate's native size from its
//! displayed size so a card can turn without allocating a texture each frame.
use super::{Canvas, Ink};
use crate::geo::blend;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::Image,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

fn rgba(c: Ink, a: u8) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, a]
}
fn distance(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let a = (x - w / 2.).abs() - w / 2. + r;
    let b = (y - h / 2.).abs() - h / 2. + r;
    r - a.max(b).min(0.) - (a.max(0.).powi(2) + b.max(0.).powi(2)).sqrt()
}
fn noise(x: i32, y: i32) -> f32 {
    let mut a = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
    a = (a ^ (a >> 13)).wrapping_mul(1_274_126_177);
    ((a ^ (a >> 16)) & 1023) as f32 / 1023.
}
struct Surface {
    dots: Vec<u8>,
    scale: usize,
    width: usize,
    height: usize,
}
impl Surface {
    fn new(w: usize, h: usize) -> Self {
        let scale = if w * h > 80000 { 2 } else { 3 };
        Self {
            width: w * scale,
            height: h * scale,
            scale,
            dots: vec![0; w * h * scale * scale * 4],
        }
    }
    fn paint(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        mut pen: impl FnMut(f32, f32) -> Option<[u8; 4]>,
    ) {
        let z = self.scale as f32;
        let sx = (x * z) as usize;
        let sy = (y * z) as usize;
        for j in sy..(((y + h) * z).ceil() as usize).min(self.height) {
            for i in sx..(((x + w) * z).ceil() as usize).min(self.width) {
                if let Some(p) = pen((i as f32 + 0.5) / z - x, (j as f32 + 0.5) / z - y) {
                    let k = (i + j * self.width) * 4;
                    self.dots[k..k + 4].copy_from_slice(&p)
                }
            }
        }
    }
    fn oval(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, a: Ink, b: Ink) {
        let r = w.max(h) + 1.;
        let (s, c) = t.sin_cos();
        self.paint(x - r, y - r, 2. * r, 2. * r, |i, j| {
            let dx = ((i - r) * c + (j - r) * s) / w;
            let dy = ((j - r) * c - (i - r) * s) / h;
            (dx * dx + dy * dy <= 1.)
                .then(|| rgba(blend(a, b, (0.5 + 0.5 * dy).clamp(0., 1.)), 255))
        })
    }
    fn screw(&mut self, x: f32, y: f32) {
        self.oval(x, y + 0.5, 3.5, 3.5, 0., 0x3d231d, 0xb96c37);
        self.oval(x, y, 2.45, 2.45, 0., 0xffec9a, 0x9f512e);
        self.oval(x - 0.45, y - 0.85, 1.2, 0.8, 0., 0xfff8cc, 0xffcc6b);
    }
    fn leaves(&mut self, x: f32, y: f32, dir: f32) {
        for (dx, dy, tilt, len) in [
            (0., 5., 1., 9.),
            (6., -1., -0.6, 10.),
            (13., 3., 0.67, 8.5),
            (21., 0., 0.2, 6.),
            (4., 10., 1.46, 6.),
        ] {
            let x = x + dir * dx;
            let y = y + dy;
            self.oval(
                x,
                y + 1.,
                len + 0.6,
                len * 0.5,
                dir * tilt,
                0x295634,
                0x132e26,
            );
            self.oval(x, y, len, len * 0.44, dir * tilt, 0xbce55f, 0x2e7a39);
            self.oval(x, y - 0.4, len * 0.77, 0.5, dir * tilt, 0xe0e858, 0x668f31);
        }
    }
    fn image(self) -> Image {
        let mut out = Image::new(
            Extent3d {
                width: self.width as u32,
                height: self.height as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.dots,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        out.sampler = ImageSampler::linear();
        out
    }
}

pub(super) fn texture(key: &str) -> Option<Image> {
    let mut v = key.strip_prefix('@')?.split('/');
    let material = v.next()?;
    let w: usize = v.next()?.parse().ok()?;
    let h: usize = v.next()?.parse().ok()?;
    if w == 0 || h == 0 || w > 1400 || h > 768 {
        return None;
    }
    let mut p = Surface::new(w, h);
    let (w, h) = (w as f32, h as f32);
    let r = match material {
        "dial" | "coin" | "seal" => h.min(w) / 2.,
        "wood" | "slate" | "card" | "back" => 16.,
        "key" => 5.,
        _ => 10.,
    }
    .min(w * 0.5)
    .min(h * 0.5);
    p.paint(0., 0., w, h, |x, y| {
        let d = distance(x, y, w, h, r);
        if d < 0. {
            return None;
        }
        let glow = if x.min(y) < (w - x).min(h - y) {
            1.
        } else {
            0.
        };
        let grain = noise(x as i32, y as i32);
        let t = (y / h).clamp(0., 1.);
        let c = match material {
            "wood" => {
                let plank = h / (h / 39.).round().max(1.);
                let m = y + 0.52 * (x * 0.019).sin();
                let seam = m.rem_euclid(plank);
                if d < 1.6 {
                    0x301923
                } else if d < 3.5 {
                    blend(0x492123, 0xe39e57, glow)
                } else if d < 5.3 {
                    blend(0x69322c, 0x995436, glow)
                } else if seam < 1.2 {
                    0x50252a
                } else if seam < 2.15 {
                    0xb26c3b
                } else {
                    let fibre = (m * 1.72 + (x * 0.061 + y * 0.13).sin() * 1.3).sin() * 0.094;
                    let hue = 0.34
                        + 0.13 * (1. - t)
                        + fibre
                        + 0.12 * grain
                        + 0.23 * noise((x / 19.) as i32, (m / 3.) as i32);
                    blend(0x542b27, 0xa96336, hue)
                }
            }
            "slate" | "back" => {
                if d < 1.65 {
                    0x16252b
                } else if d < 3.15 {
                    blend(0x26303b, 0xbbc6b4, glow)
                } else if d < 6. {
                    let join = if x.min(w - x) < y.min(h - y) { y } else { x };
                    let l = join + 0.4 * d;
                    if l.rem_euclid(38.) < 1. && join > 14. {
                        0x313c44
                    } else {
                        blend(
                            0x41505b,
                            0xa9b9ad,
                            0.14 + 0.48 * noise((l / 38.) as i32, 3) + 0.12 * grain,
                        )
                    }
                } else if d < 7.6 {
                    blend(0x546465, 0x0c1b21, glow)
                } else if material == "back" {
                    let mesh = (x + y).rem_euclid(22.).min((x - y).rem_euclid(22.));
                    if mesh < 1.2 {
                        0x3d7972
                    } else {
                        blend(0x136360, 0x1a3942, t)
                    }
                } else {
                    return Some(rgba(blend(0x203b3a, 0x101f26, t), 243));
                }
            }
            "card" => {
                if d < 2. {
                    0x392129
                } else if d < 4. {
                    blend(0xbc6633, 0xffdf86, glow)
                } else if d < 7. {
                    0x8b4924
                } else if (10. ..11.5).contains(&d) {
                    0xd6a763
                } else {
                    blend(
                        0xfff5d6,
                        0xe5b671,
                        (0.35 * t + 0.43 * (1. - d / 68.).max(0.) + grain * 0.07).min(1.),
                    )
                }
            }
            "seal" => {
                let u = x / w * 2. - 1.;
                let v = y / h * 2. - 1.;
                let r = u.hypot(v);
                let a = v.atan2(u);
                let gilded = blend(0xffed9a, 0xe49432, t);
                let dark = 0x522732;
                if r > 0.95 {
                    dark
                } else if r > 0.86 {
                    blend(0x934424, 0xffe296, (0.5 - 0.43 * (u + v)).clamp(0., 1.))
                } else if r > 0.81 {
                    dark
                } else if r > 0.64 {
                    if r < 0.778 && (12. * a).cos() > 0.69 {
                        gilded
                    } else {
                        0x1d4244
                    }
                } else if r > 0.57 {
                    gilded
                } else if r > 0.53 {
                    dark
                } else if (u.abs().sqrt() + v.abs().sqrt()) < 0.679 {
                    0xffeb8a
                } else if (u.abs().sqrt() + v.abs().sqrt()) < 0.782 {
                    0xb02e26
                } else {
                    blend(0xff8151, 0xa71f32, t)
                }
            }
            "dial" => {
                let (dx, dy) = (x - w / 2., y - h / 2.);
                let angle = dy.atan2(dx).to_degrees();
                let major = (angle + 15.).rem_euclid(30.) - 15.;
                let minor = (angle + 2.5).rem_euclid(5.) - 2.5;
                if d < 1.7 {
                    0x351d20
                } else if d < 3.1 {
                    blend(0x874932, 0xffeda1, glow)
                } else if d < 6. {
                    blend(0xf1ad43, 0x96512c, t)
                } else if d < 8. {
                    0x392c27
                } else if d < 9. {
                    0xf0d48a
                } else if dy < 1. && d < 20. && major.abs() < 1.28 {
                    0xffdf87
                } else if dy < 1. && d < 14. && minor.abs() < 0.82 {
                    0xb9ced1
                } else if dy.abs() < 0.55 && d < 28. {
                    0xcb9f54
                } else {
                    blend(0x255054, 0x101d29, t)
                }
            }
            "key" => {
                if d < 1.1 {
                    0x302020
                } else if y > h - 4. {
                    0xc19062
                } else if d < 2.5 {
                    0xffffe1
                } else {
                    blend(0xffedc1, 0xe4be8b, t)
                }
            }
            "sun" | "coin" => {
                if d < 1.6 {
                    0x422526
                } else if d < 3.4 {
                    blend(0x97412c, 0xffec98, glow)
                } else if y > h - 6. {
                    0xc06228
                } else {
                    blend(0xffdb69, 0xec8929, t)
                }
            }
            "active" | "slot" | "disabled" => {
                if d < 1.45 {
                    0x271921
                } else if d < 3.3 {
                    if material == "active" {
                        0xffda58
                    } else {
                        blend(0xb5774c, 0x4f302e, glow)
                    }
                } else if material == "active" {
                    blend(0x98431e, 0x632928, t)
                } else if material == "disabled" {
                    blend(0x3d3436, 0x2c262a, t)
                } else {
                    blend(0x3c2422, 0x6f3930, t)
                }
            }
            _ => 0x18232a,
        };
        Some(rgba(c, 255))
    });
    if material == "wood" && w > 90. && h > 34. {
        for x in [10., w - 10.] {
            for y in [10., h - 10.] {
                p.screw(x, y)
            }
        }
    }
    if matches!(material, "slate" | "wood" | "card" | "back") && w > 110. && h > 54. {
        p.leaves(13., 6., 1.);
        p.leaves(w - 13., 6., -1.);
    }
    Some(p.image())
}

impl Canvas {
    pub fn panel(&mut self, key: &str, x: i32, y: i32, w: i32, h: i32) {
        self.panel_scaled(key, x, y, w, h, w, h);
    }
    pub fn panel_scaled(
        &mut self,
        key: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        native_w: i32,
        native_h: i32,
    ) {
        self.picture(
            x,
            y,
            w,
            h,
            &format!("@{key}/{native_w}/{native_h}"),
            0xffffff,
            255,
        )
    }
    pub fn key(&mut self, x: i32, y: i32, label: &str) -> i32 {
        let w = (self.width(label, 14) + 12).max(23);
        self.panel("key", x, y, w, 24);
        self.center(x + w / 2, y + 1, 14, 0x43251f, label);
        w
    }
    pub fn centered(&mut self, x: i32, y: i32, w: i32, mut size: i32, ink: Ink, s: &str) {
        while self.width(s, size) > w && size > 12 {
            size -= 1;
        }
        if self.width(s, size) > w {
            self.words_fit(x - w / 2, y, w, size, ink, s);
        } else {
            self.center(x, y, size, ink, s);
        }
    }

    /// Split the line near its optical midpoint. Prefer English word boundaries
    /// and keep punctuation with the phrase it closes.
    pub fn pair<'s>(&self, text: &'s str, width: i32, size: i32) -> (&'s str, &'s str) {
        let full = self.width(text, size);
        if full <= width {
            return (text, "");
        }
        let stop = |ch| "，。、！：？；,.!?：）」』】)]".contains(ch);
        let mut best = (i32::MAX, text.len());
        let mut extent = 0.0_f32;
        let mut prev = ' ';
        for (at, ch) in text.char_indices() {
            if at > 0 && !stop(ch) && !"「『【（([".contains(prev) {
                let word = prev.is_ascii_alphanumeric()
                    && (ch.is_ascii_alphanumeric() || matches!(ch, '\'' | '%'));
                let penalty = if word || prev == '\'' {
                    full
                } else if stop(prev) || ch.is_whitespace() {
                    0
                } else {
                    size
                };
                let cost = ((extent * 2.).round() as i32 - full).abs() + penalty;
                if cost < best.0 {
                    best = (cost, at);
                }
            }
            extent += self.advance(ch, size);
            prev = ch;
        }
        let (a, b) = text.split_at(best.1);
        (a.trim_end(), b.trim_start())
    }
    pub fn words_fit(&mut self, x: i32, y: i32, w: i32, size: i32, ink: Ink, words: &str) {
        let mut size = size;
        while self.width(words, size) > w && size > 12 {
            size -= 1;
        }
        let mut line = words.to_owned();
        if self.width(&line, size) > w {
            while !line.is_empty() && self.width(&line, size) + size > w {
                line.pop();
            }
            line.push('…')
        }
        self.text(x, y, size, ink, &line);
    }
    pub fn line(&mut self, x: f32, y: f32, dx: f32, dy: f32, thick: i32, col: Ink) {
        let w = dx.hypot(dy).round() as i32;
        if w <= 0 {
            return;
        }
        let old = self.marks.len();
        self.round(
            (x + dx * 0.5).round() as i32 - w / 2,
            (y + dy * 0.5).round() as i32 - thick / 2,
            w,
            thick,
            thick / 2,
            col,
        );
        if self.marks.len() > old {
            self.marks[old].rot = (dy.atan2(dx) * 10000.).round() as i32;
        }
    }
    pub fn dim(&mut self, amount: u8) {
        self.fill(0, 0, super::W, super::H, 0x0e1b26);
        self.marks.last_mut().unwrap().opacity = amount;
    }
}

/// Sample the collision grid into a single reusable strip. Empty columns
/// stay transparent, including the gap between islands and excavations.
#[derive(Default)]
pub(super) struct Profile {
    tiles: Vec<u8>,
    width: usize,
    base: f32,
    extent: f32,
    image: Option<Image>,
}
impl Profile {
    pub fn projection(&self, world_top: f32) -> impl Fn(f32) -> i32 + use<> {
        let (base, extent) = (self.base, self.extent);
        move |height| {
            let offset = (height / world_top - base) / extent;
            95 - (offset * 18.).round().clamp(2., 16.) as i32
        }
    }
    pub fn sample(&mut self, ground: &ddt_core::Ground) {
        if ground.width == self.width && self.tiles == ground.tiles {
            return;
        }
        self.width = ground.width;
        self.tiles.clone_from(&ground.tiles);
        let floor = ground.tiles.iter().position(|&v| v != 0).unwrap_or(0) / ground.width;
        let roof = 1 + ground.tiles.iter().rposition(|&v| v != 0).unwrap_or(0) / ground.width;
        let low = floor.saturating_sub(10);
        let high = (roof + 22.max((roof - low) / 3)).min(ground.height);
        self.base = low as f32 / ground.height as f32;
        self.extent = (high - low) as f32 / ground.height as f32;
        let mut strip = Surface::new(530, 18);
        let rows = strip.height;
        for x in 0..strip.width {
            let col = x * ground.width / strip.width;
            let tile = |y: usize| ground.tiles[y * ground.width + col];
            let mut rim = 3;
            for row in 0..rows {
                let y = low + (rows - 1 - row) * (high - low) / rows;
                let v = tile(y);
                if v == 0 {
                    rim = 3;
                    continue;
                }
                let i = (row * strip.width + x) * 4;
                let tint = if rim > 0 {
                    0xcde3a5
                } else if v == 2 {
                    0x859fae
                } else {
                    0xa5815e
                };
                strip.dots[i..i + 4].copy_from_slice(&rgba(tint, if rim > 0 { 248 } else { 215 }));
                rim = (rim - 1).max(0);
            }
        }
        self.image = Some(strip.image());
    }
    pub fn update(
        &mut self,
        art: &mut std::collections::BTreeMap<String, Option<bevy::prelude::Handle<Image>>>,
        images: &mut bevy::prelude::Assets<Image>,
    ) {
        if let Some(mut image) = self.image.take() {
            image.asset_usage = RenderAssetUsages::all();
            if let Some(Some(handle)) = art.get("@terrain")
                && let Some(mut old) = images.get_mut(handle)
            {
                *old = image;
            } else {
                art.insert("@terrain".into(), Some(images.add(image)));
            }
        }
    }
}
