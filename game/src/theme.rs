//! Atmosphere palettes and local model finish.
use bevy::prelude::*;

/// Keep attachments in the run's school order, even after several drafts.
pub fn schools(g: &ddt_core::Game) -> Vec<&str> {
    let Some(e) = g.data.expedition.as_deref() else {
        return Vec::new();
    };
    e.schools
        .iter()
        .filter(|s| e.school_counts.get(*s).copied().unwrap_or(0) > 0)
        .map(String::as_str)
        .take(4)
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum WorldStyle {
    #[default]
    Jungle,
    Temple,
    Letters,
    Tower,
    Orchard,
    Harbor,
    Kiln,
}
#[derive(Clone, Copy, Default)]
pub struct Palette {
    pub zenith: u32,
    pub horizon: u32,
    pub far: u32,
    pub hills: u32,
    pub foliage: u32,
    pub grass: u32,
    pub tips: u32,
    pub root: u32,
    pub clay: u32,
    pub deep: u32,
    pub rock: u32,
    pub fruit: u32,
}
#[derive(Clone, Copy, Default)]
pub struct Light {
    pub sun: Vec3,
    pub warm: Vec3,
    pub sky: Vec3,
    pub below: Vec3,
    pub clouds: f32,
    pub wind: f32,
    pub night: f32,
    pub bleach: f32,
    pub transfer: f32,
    pub pendant: Vec4,
    pub lamplight: Vec4,
    pub beacon: Vec4,
}

#[derive(Clone, Copy)]
pub struct Table {
    pub glow: u32,
    pub felt: u32,
    pub wood: u32,
    pub lamp_drop: f32,
    pub level: f32,
}
impl WorldStyle {
    pub fn of(name: &str) -> Self {
        match name {
            "temple" => Self::Temple,
            "letters" => Self::Letters,
            "tower" => Self::Tower,
            "orchard" => Self::Orchard,
            "harbor" => Self::Harbor,
            "kiln" => Self::Kiln,
            _ => Self::Jungle,
        }
    }
    pub fn palette(self) -> Palette {
        let [
            zenith,
            horizon,
            far,
            hills,
            foliage,
            grass,
            tips,
            root,
            clay,
            deep,
            rock,
            fruit,
        ] = match self {
            Self::Jungle => [
                0x64bad2, 0xfff2c8, 0x9bcac0, 0x529795, 0x23665b, 0x639738, 0xb6dd61, 0xa4672e,
                0x9a5433, 0x502637, 0x53516b, 0xff8336,
            ],
            Self::Temple => [
                0x9d87be, 0xffcd9c, 0xc48d92, 0x895e74, 0x394853, 0x989638, 0xffd56d, 0x975331,
                0xaf7052, 0x4f3540, 0x747081, 0xff5031,
            ],
            Self::Letters => [
                0x151532, 0x56447a, 0x3c3058, 0x30264b, 0x201c37, 0x8a76ac, 0xdfb079, 0x715784,
                0x694368, 0x322339, 0x393c55, 0xff9d43,
            ],
            Self::Tower => [
                0x314581, 0xffab87, 0xb77f97, 0x67477c, 0x403361, 0x7e7fa2, 0xf6ba59, 0x816667,
                0x65506a, 0x27223d, 0x435075, 0xffcc58,
            ],
            Self::Harbor => [
                0x162b55, 0x83ddd4, 0x5988a3, 0x396982, 0x183558, 0x428583, 0x97dcc7, 0x3b6575,
                0x45506a, 0x202340, 0x39435b, 0xffc159,
            ],
            Self::Kiln => [
                0x281537, 0xff9962, 0xaa5954, 0x753846, 0x401e34, 0x992e27, 0xffcf61, 0xaf5835,
                0x8d443c, 0x351826, 0x593145, 0xffc159,
            ],
            Self::Orchard => [
                0x50b9f4, 0xfff9bd, 0xbcd986, 0x97bd67, 0x5e9346, 0xb9db45, 0xfff277, 0xc17a39,
                0xcd7441, 0x7d3844, 0x766782, 0xff4647,
            ],
        };
        Palette {
            zenith,
            horizon,
            far,
            hills,
            foliage,
            grass,
            tips,
            root,
            clay,
            deep,
            rock,
            fruit,
        }
    }
    pub fn light(self, wind: f32) -> Light {
        let warm = match self {
            Self::Jungle => Vec3::new(1.18, 0.99, 0.73),
            Self::Harbor => Vec3::new(1.09, 0.98, 0.87),
            Self::Kiln => Vec3::new(1.29, 0.88, 0.64),
            Self::Orchard => Vec3::new(1.25, 1.1, 0.85),
            Self::Temple => Vec3::new(1.16, 0.74, 0.44),
            Self::Letters => Vec3::new(0.56, 0.48, 0.88),
            Self::Tower => Vec3::new(0.95, 0.75, 0.87),
        };
        Light {
            sun: Vec3::new(-0.52, 0.86, 0.46).normalize(),
            warm,
            sky: Vec3::new(0.63, 0.78, 0.93),
            below: Vec3::new(0.39, 0.29, 0.38),
            clouds: 0.14,
            wind: wind * 0.025,
            night: 0.,
            bleach: 0.,
            transfer: 0.,
            pendant: Vec4::ZERO,
            lamplight: Vec4::ZERO,
            beacon: Vec4::ZERO,
        }
    }
}

#[cfg(test)]
mod table_tests {
    use super::*;

    #[test]
    fn harbor_keeps_the_water_under_the_moon_and_the_lamps_in_the_mist() {
        crate::tests::duel();
        let mut room = Theme::open("harbor", WorldStyle::of("harbor"));
        let level = room.layers.iter().find_map(|l| l.waterline).unwrap();
        let moon = room
            .layers
            .iter()
            .flat_map(|l| &l.items)
            .find(|(name, _)| name == "crescent")
            .unwrap()
            .1;
        assert!(moon.y > level && level > 0.);
        let sky = room.palette.zenith;
        room.arrange("harbor_mist");
        assert_ne!(sky, room.palette.zenith);
        assert!(room.smooth && room.table.is_none());
        assert!(WorldStyle::of("kiln") != WorldStyle::Jungle);
    }

    #[test]
    fn only_house_of_cards_loads_the_pendant_and_keeps_the_chips() {
        crate::tests::duel();
        let mut room = Theme::open("suits", WorldStyle::of("suits"));
        let data = ddt_core::Data::expedition(71, "suits", &[]).unwrap();
        let g = ddt_core::Game::new(data, false, 3, 71);
        let buried = room.buried.clone();
        room.expedition(&g);
        assert_eq!(room.buried, buried);
        assert!(buried.iter().any(|name| name == "card_chips"));
        let finish = room.table.unwrap();
        assert_ne!(finish.wood, finish.felt);
        assert_ne!(finish.glow, 0);
        assert_eq!(finish.level, g.map().ground as f32);
        let lamp = room
            .layers
            .iter()
            .flat_map(|l| &l.items)
            .find(|(name, _)| name == "card_lamp")
            .unwrap()
            .1;
        assert!(lamp.y - lamp.z * finish.lamp_drop > 0.);
        for name in ["jungle", "orchard", "temple", "tower", "letters"] {
            assert!(Theme::open(name, WorldStyle::of(name)).table.is_none());
        }
    }
}

#[derive(Default)]
pub struct Layer {
    pub z: f32,
    pub scroll: f32,
    pub waterline: Option<f32>,
    pub tone: u32,
    pub fog: f32,
    pub items: Vec<(String, Vec3)>,
}
#[derive(Default)]
pub struct Theme {
    pub world: String,
    pub surface: String,
    pub sky: String,
    pub palette: Palette,
    pub light: Light,
    pub smooth: bool,
    pub layers: Vec<Layer>,
    pub grass: Vec<String>,
    pub buried: Vec<String>,
    pub table: Option<Table>,
    pub mote: String,
    pub density: f32,
    pub fog: u32,
    pub deep_room: bool,
    pub strata: Strata,
}

#[derive(Clone, Copy)]
pub struct Strata {
    pub soil: [u32; 4],
    pub seam: [u32; 4],
}
impl Default for Strata {
    fn default() -> Self {
        Self {
            soil: [0x955b43, 0x694553, 0x47435c, 0x283654],
            seam: [0xc19059, 0x975d51, 0x685774, 0x375777],
        }
    }
}
impl Strata {
    fn load() -> Self {
        let mut palette = Self::default();
        let path = crate::voxel::assets().join("themes/expedition.toml");
        if let Some(data) = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| s.parse::<toml::Table>().ok())
            && let Some(depth) = data.get("depth")
        {
            for (key, row) in [("soil", &mut palette.soil), ("seam", &mut palette.seam)] {
                if let Some(colors) = depth.get(key).and_then(|v| v.as_array()) {
                    for (dst, src) in row.iter_mut().zip(colors) {
                        if let Some(c) = src.as_integer() {
                            *dst = c as u32;
                        }
                    }
                }
            }
        }
        palette
    }
}
fn real(n: &toml::Value) -> Option<f32> {
    n.as_float()
        .map(|v| v as f32)
        .or_else(|| n.as_integer().map(|v| v as f32))
        .filter(|v| v.is_finite())
}
fn triple(a: &[toml::Value]) -> Option<Vec3> {
    Some(Vec3::new(
        real(a.first()?)?,
        real(a.get(1)?)?,
        real(a.get(2)?)?,
    ))
}
fn names(v: Option<&toml::Value>) -> Vec<String> {
    v.and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string))
        .collect()
}
impl Theme {
    pub fn open(key: &str, style: WorldStyle) -> Self {
        let data = std::fs::read_to_string(
            crate::voxel::assets()
                .join("themes")
                .join(format!("{key}.toml")),
        )
        .ok()
        .and_then(|s| s.parse::<toml::Table>().ok())
        .unwrap_or_default();
        let mut p = style.palette();
        let mut light = style.light(1.);
        let palette = data.get("palette");
        macro_rules! colors {
            ($($field:ident),+) => {
                $(if let Some(c)=palette.and_then(|v|v.get(stringify!($field))).and_then(|v|v.as_integer()){
                    p.$field=c as u32;
                })+
            }
        }
        colors!(
            zenith, horizon, far, hills, foliage, grass, tips, root, clay, deep, rock, fruit
        );
        let controls = |name: &str| data.get("light").and_then(|v| v.get(name));
        for (k, target) in [
            ("sun", &mut light.sun),
            ("warm", &mut light.warm),
            ("sky", &mut light.sky),
            ("below", &mut light.below),
        ] {
            if let Some(triad) = controls(k)
                .and_then(|v| v.as_array())
                .and_then(|a| triple(a))
                && (k != "sun" || triad.length_squared() > 0.00001)
            {
                *target = triad;
            }
        }
        light.clouds = controls("clouds").and_then(real).unwrap_or(light.clouds);
        light.wind = controls("wind").and_then(real).unwrap_or(light.wind);
        let ground = |name: &str| data.get("ground").and_then(|v| v.get(name));
        let air = |name: &str| data.get("air").and_then(|v| v.get(name));
        let mut layers = vec![];
        for d in data
            .get("layers")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
        {
            let models = names(d.get("models"));
            let Some(z) = d.get("depth").and_then(real) else {
                continue;
            };
            let mut layer = Layer {
                z: z.clamp(-80., -2.),
                waterline: d.get("waterline").and_then(real),
                scroll: d.get("scroll").and_then(real).unwrap_or(1.).clamp(0., 1.),
                tone: match d.get("tone").and_then(|t| t.as_str()).unwrap_or("") {
                    "far" => p.far,
                    "hills" => p.hills,
                    "foliage" => p.foliage,
                    "zenith" => p.zenith,
                    _ => p.horizon,
                },
                fog: d
                    .get("fog")
                    .and_then(real)
                    .unwrap_or_default()
                    .clamp(0., 1.),
                items: vec![],
            };
            for item in d
                .get("layout")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
            {
                if let Some(a) = item.as_array()
                    && let Some(i) = a.first().and_then(|v| v.as_integer())
                    && let Some(name) = models.get(i as usize)
                    && let Some(tr) = triple(&a[1..])
                {
                    layer.items.push((name.clone(), tr));
                }
            }
            layers.push(layer);
        }
        Self {
            world: data
                .get("world")
                .and_then(|v| v.as_str())
                .unwrap_or(key)
                .to_owned(),
            surface: ground("surface")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_owned(),
            sky: data
                .get("sky")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_owned(),
            palette: p,
            light,
            smooth: data.get("style").and_then(|v| v.as_str()) != Some("pixel"),
            layers,
            grass: names(ground("grass")),
            buried: names(ground("embedded")),
            table: data.get("table").filter(|_| key == "suits").map(|table| {
                let color = |key: &str, fallback: u32| {
                    table
                        .get(key)
                        .and_then(|v| v.as_integer())
                        .and_then(|v| u32::try_from(v).ok())
                        .unwrap_or(fallback)
                };
                Table {
                    glow: color("glow", p.fruit),
                    felt: color("felt", p.grass),
                    wood: color("wood", p.clay),
                    lamp_drop: table
                        .get("lamp_drop")
                        .and_then(real)
                        .unwrap_or(0.88)
                        .clamp(0., 1.),
                    level: 0.,
                }
            }),
            mote: air("particle")
                .and_then(|a| a.as_str())
                .unwrap_or_default()
                .to_owned(),
            density: air("density")
                .and_then(real)
                .unwrap_or_default()
                .clamp(0., 2.),
            fog: air("fog")
                .and_then(|v| v.as_integer())
                .unwrap_or(p.hills as i64) as u32,
            deep_room: false,
            strata: default(),
        }
    }
    pub fn expedition(&mut self, g: &ddt_core::Game) {
        self.deep_room = g.map().params.get("deep") == Some(&1.);
        if self.deep_room {
            self.strata = Strata::load();
        }
        if let Some(table) = self.table.as_mut() {
            table.level = g.map().ground as f32;
            self.light.pendant.w = table.level;
            self.grass.clear();
            let royal = g.units.iter().find_map(|u| u.kind.strip_prefix("king_"));
            for layer in &mut self.layers {
                for (name, p) in &mut layer.items {
                    if let Some(suit) = royal
                        && name == "card_house"
                        && (p.x - 12.).abs() < 3.
                    {
                        *name = format!("card_palace_{suit}");
                        p.z = 3.58;
                    }
                    // The painted layout spans 24 units at the table. Undo
                    // perspective shrink so the curtains frame the full lane.
                    let depth = 1. - layer.z / crate::lens::DIST;
                    p.x = 12.
                        + (p.x - 12.) * depth * g.ground.span() as f32 / 24.
                        + (g.ground.span() as f32 * 0.5 - 12.) * layer.scroll;
                    if name == "card_skyline" {
                        p.z *= depth;
                        p.y -= 2.85;
                    } else if name != "card_lamp" {
                        p.z *= depth.sqrt();
                        if name == "card_cabinet" {
                            p.y -= 0.74;
                        } else if layer.z > -10. {
                            p.y -= 0.31;
                        }
                    }
                }
            }
        }
        if self.world == "letters" {
            let escape = g.map().name == "escape";
            let wide = g.ground.span() as f32 / 24.;
            for layer in &mut self.layers {
                layer.items.retain_mut(|(name, p)| {
                    // The escape has its own lit stair. Keep the alcoves
                    // dark there, and spread the piers across the wider vault.
                    if name == "stairs_gt" || escape && name == "torch" {
                        return false;
                    }
                    if layer.z > -20. && wide > 1. {
                        p.x *= wide;
                    }
                    true
                });
            }
            if escape {
                self.density = 0.;
                self.palette.zenith = 0x090d21;
                self.palette.horizon = 0x202a47;
            }
        }
    }
    // Open the view beyond the tree's rows of marked lanes. The final
    // track is farther downhill, in long light with the mill on its ridge.
    fn orchard(&mut self, map: &str) {
        let course = map == "gate";
        let track = map == "roller";
        if !course {
            if track {
                self.palette.zenith = 0x687ed9;
                self.palette.horizon = 0xffad80;
                self.palette.rock = 0x996a6c;
                self.palette.grass = 0xd18a54;
                self.palette.tips = 0xe2a467;
                self.palette.root = 0xb16749;
                self.palette.clay = 0x9a5141;
                self.palette.deep = 0x743738;
                self.grass.clear();
                self.palette.foliage = 0x884648;
                self.fog = 0xffca89;
                self.light.warm = Vec3::new(1.36, 0.85, 0.54);
                self.light.sky = Vec3::new(0.73, 0.57, 0.86);
                self.light.sun = Vec3::new(0.67, 0.48, 0.41);
                self.light.clouds = 0.17;
            } else {
                self.palette.zenith = 0x2995cb;
                self.palette.horizon = 0xb8f4fb;
                self.palette.rock = 0x629798;
                self.palette.foliage = 0x286960;
                self.fog = 0xb5e8e5;
                self.light.sky = Vec3::new(0.64, 0.93, 1.07);
                self.light.clouds = 0.51;
            }
        }
        for l in &mut self.layers {
            if !course {
                l.tone = if track {
                    if l.z < -20. {
                        0xff996f
                    } else if l.z < -10. {
                        0xba6560
                    } else {
                        0x8e4647
                    }
                } else if l.z < -20. {
                    0x9ae2e4
                } else if l.z < -10. {
                    0x4fabb1
                } else {
                    0x387b6f
                };
            }
            if l.z > -7. {
                l.fog = if course { 0.29 } else { 0.46 };
            }
            if l.z > -20. && l.z < -15. {
                l.fog = 0.32;
            }
            if l.z < -20. && l.z > -40. {
                l.fog = 0.78;
            }
            l.items.retain_mut(|(model, pos)| {
                match model.as_str() {
                    "pickets" => {
                        pos.z *= if course { 0.68 } else { 0.53 };
                        pos.y -= 0.21;
                        if track {
                            return false;
                        }
                    }
                    "pippin" if l.z > -7. => {
                        if track {
                            if pos.x > 1. {
                                return false;
                            }
                            pos.x = -2.;
                            pos.z = 4.7;
                        } else if !course {
                            if pos.x > 2. {
                                return false;
                            }
                            pos.x = -0.7;
                            pos.z = 6.35;
                        } else {
                            pos.z *= 0.88;
                        }
                    }
                    "pippin" if track => {
                        if pos.x > 6. && pos.x < 16. {
                            return false;
                        }
                        pos.z *= 0.79;
                        pos.y -= 0.23;
                    }
                    "pippin" if !course => {
                        pos.z *= 0.72;
                    }
                    "windmill" => {
                        pos.z = if track { 6.9 } else { 5.32 };
                        if track {
                            pos.y -= 0.54;
                        }
                        pos.x = if track {
                            14.1
                        } else if course {
                            19.2
                        } else {
                            9.3
                        };
                    }
                    "terrace" if !course => {
                        pos.z *= if track { 0.54 } else { 0.76 };
                    }
                    "bushel" if !course => return false,
                    _ => (),
                }
                true
            });
        }
    }
    // Keep the same set of landmarks through each temple room. The light,
    // plant cover and spacing of the ruins change along the route.
    pub fn arrange(&mut self, map: &str) {
        if self.world == "harbor" || self.world == "kiln" {
            match map {
                "harbor_melody" => {
                    self.palette.horizon = 0xa0e8e6;
                    self.palette.zenith = 0x363373;
                    self.light.sky = Vec3::new(0.67, 0.8, 1.1);
                }
                "harbor_mist" => {
                    self.palette.horizon = 0x80a8bd;
                    self.palette.zenith = 0x091b36;
                    for layer in &mut self.layers {
                        if layer.z < -10. && layer.z > -50. {
                            layer.tone = 0x758ca5;
                            layer.fog = (layer.fog + 0.15).min(0.93);
                        }
                    }
                }
                "kiln_glaze" => {
                    self.palette.horizon = 0x9a7193;
                    self.palette.zenith = 0x161d48;
                    self.light.sky = Vec3::new(0.58, 0.76, 1.06);
                }
                "kiln_fire" => {
                    self.palette.horizon = 0xff8132;
                    self.light.below = Vec3::new(0.73, 0.29, 0.18);
                    self.density *= 1.45;
                }
                _ => (),
            }
            return;
        }
        if matches!(map, "mound" | "bowl" | "isles" | "steps" | "pillars") {
            for layer in &mut self.layers {
                for (name, p) in &mut layer.items {
                    match (map, name.as_str()) {
                        ("mound", "terrace") => {
                            p.y -= 1.12;
                            p.z *= 0.72;
                        }
                        ("mound", "sail_mill") => {
                            p.z *= 0.9;
                            p.y -= 0.38;
                        }
                        ("isles", "snow_fir") => {
                            p.x = if p.x < 12. {
                                p.x.min(7.22)
                            } else {
                                p.x.max(16.78)
                            };
                            p.y = 5.18;
                            p.z *= 0.69;
                        }
                        ("isles", "snowpeak") => {
                            p.y += 0.66;
                            p.z *= 1.25;
                        }
                        ("bowl", "hoodoo") if layer.z < -18. => {
                            p.y -= 3.1;
                            p.z += 3.1;
                        }
                        ("bowl", "hoodoo") => {
                            p.y -= 1.85;
                            p.z += 1.85;
                        }
                        ("bowl", "cactus") if p.x > 5. && p.x < 19. => {
                            p.y -= 1.65;
                        }
                        ("steps", "sanctuary") => p.z *= 1.25,
                        _ => (),
                    }
                }
            }
            return;
        }
        if matches!(map, "gate" | "crown" | "roller") {
            self.orchard(map);
            return;
        }
        let (sky, mid, shades, warm, fill) = match map {
            "ambush" => (
                0x111024,
                0x562739,
                [0x2c203d, 0x49324a, 0x6b4757],
                Vec3::new(0.88, 0.68, 0.55),
                Vec3::new(0.44, 0.38, 0.61),
            ),
            "thieves" => (
                0x251422,
                0x8c4e2c,
                [0x412236, 0x764342, 0x98643e],
                Vec3::new(0.98, 0.67, 0.42),
                Vec3::new(0.56, 0.46, 0.48),
            ),
            "medusa" => (
                0x081629,
                0x155949,
                [0x123044, 0x185157, 0x30665c],
                Vec3::new(0.75, 0.72, 0.51),
                Vec3::new(0.38, 0.61, 0.63),
            ),
            "mirror" => (
                0x101430,
                0x333c78,
                [0x262349, 0x464780, 0x6f568f],
                Vec3::new(0.77, 0.63, 0.81),
                Vec3::new(0.43, 0.46, 0.83),
            ),
            "nursery" => (
                0x4499b2,
                0xf6ecc2,
                [0x93c4b2, 0x579583, 0x255965],
                Vec3::new(1.04, 0.91, 0.65),
                Vec3::new(0.55, 0.69, 0.76),
            ),
            "brothers" => (
                0x262049,
                0xc393ce,
                [0x705d99, 0x584880, 0x302d50],
                Vec3::new(0.99, 0.76, 0.69),
                Vec3::new(0.53, 0.56, 0.88),
            ),
            "drake" => (
                0x672744,
                0xffb15c,
                [0xb65852, 0x83394a, 0x40263e],
                Vec3::new(1.26, 0.69, 0.49),
                Vec3::new(0.53, 0.44, 0.61),
            ),
            _ => return,
        };
        self.palette.zenith = sky;
        self.palette.horizon = mid;
        self.palette.foliage = shades[2];
        self.light.warm = warm;
        self.light.sky = fill;
        self.fog = mid;
        if map == "nursery" {
            self.palette.rock = 0x667f82;
            self.light.clouds = 0.33;
        }
        for layer in &mut self.layers {
            layer.tone = if layer.z < -35. {
                shades[0]
            } else if layer.z < -17. {
                shades[1]
            } else {
                shades[2]
            };
            if matches!(map, "ambush" | "thieves" | "medusa" | "mirror") {
                if layer.z < -45. {
                    layer.fog = 0.66;
                }
                if layer.z > -15. && layer.z < -7. {
                    layer.fog = 0.34;
                }
                for (name, p) in &mut layer.items {
                    if name == "stairs_gt" {
                        p.x = 22.;
                        p.y = 0.3;
                    }
                    if name == "torch" && map == "thieves" && p.x > 21. {
                        p.x -= 1.25;
                    }
                }
                continue;
            }
            if layer.z < -7. {
                layer.fog = (layer.fog + 0.12).min(0.88);
            }
            layer.items.retain_mut(|(name, p)| {
                match (map, name.as_str()) {
                    ("nursery", "lamp_post" | "watch_lion") => return false,
                    ("nursery", "grove") => {
                        p.z *= 1.18;
                    }
                    ("nursery", "karst") => {
                        p.z *= 0.66;
                    }
                    ("nursery", "sanctuary") if layer.z > -17. || (p.x - 12.).abs() < 2. => {
                        return false;
                    }
                    ("nursery", "fern" | "thicket") => {
                        p.z *= 1.35;
                    }
                    ("brothers", "karst") => {
                        p.z *= 0.52;
                    }
                    ("brothers", "watch_lion") => {
                        p.z *= 1.30;
                    }
                    ("brothers", "sanctuary" | "lamp_post" | "grove") => return false,
                    ("drake", "karst") if (p.x - 12.).abs() < 7. => return false,
                    ("drake", "sanctuary" | "lamp_post" | "grove" | "watch_lion" | "thicket") => {
                        return false;
                    }
                    ("drake", "ruin_wall") => {
                        p.z *= 1.45;
                    }
                    _ => (),
                }
                true
            });
        }
    }
    pub fn weather(&self, wind: f32) -> Light {
        Light {
            wind: self.light.wind * wind,
            ..self.light
        }
    }
}
