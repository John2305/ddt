//! Frame-accurate stereo mix. Capture and live play use the same PCM stream.
//! A capture never opens an output device.
use crate::{Client, State, scene::Target, timeline::tag, voxel};
use bevy::prelude::*;
use ddt_core::DT;
use std::{collections::HashMap, io::Write, path::Path, sync::Arc};
mod chambers;
#[cfg(windows)]
mod device;
mod expedition;
mod orchard;
pub const RATE: u32 = 24000;
type Frame = [f32; 2];
#[derive(Clone)]
struct Clip {
    data: Arc<Vec<Frame>>,
    speed: f64,
}
fn decode(bytes: &[u8]) -> Option<Clip> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let num = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap());
    let mut i = 12;
    let mut spec = None;
    while let Some(h) = bytes.get(i..i + 8) {
        let n = num(&h[4..]) as usize;
        let chunk = bytes.get(i + 8..i + 8 + n)?;
        if &h[..4] == b"fmt " && n >= 16 && chunk[..2] == [1, 0] && chunk[14..16] == [16, 0] {
            let channels = u16::from_le_bytes(chunk[2..4].try_into().ok()?) as usize;
            let hz = num(&chunk[4..8]);
            if !(1..=2).contains(&channels) || !(8000..=192000).contains(&hz) {
                return None;
            }
            spec = Some((channels, hz));
        }
        if &h[..4] == b"data" {
            let (nc, hz) = spec?;
            let read = |s: &[u8]| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.;
            let data: Vec<Frame> = chunk
                .chunks_exact(nc * 2)
                .map(|s| [read(s), read(&s[(nc - 1) * 2..])])
                .collect();
            if data.len() < 2 {
                return None;
            }
            return Some(Clip {
                data: Arc::new(data),
                speed: hz as f64 / RATE as f64,
            });
        }
        i += 8 + n + n % 2;
    }
    None
}
struct Voice {
    key: String,
    clip: Clip,
    at: f64,
    gain: f32,
    target: f32,
    rate: f64,
    pan: f32,
    looped: bool,
    music: bool,
    active: bool,
    fade_out: Option<f64>,
}
#[derive(Resource, Default)]
pub struct Mixer {
    library: HashMap<String, Clip>,
    voices: Vec<Voice>,
    captured: Vec<i16>,
    offline: bool,
    rest: f64,
    frames: u64,
    journey: expedition::Journey,
    turn: Option<u64>,
    actor: Option<(usize, f64)>,
    walk: f32,
    full: bool,
    diving: bool,
    last_note: f64,
    entering: Option<usize>,
    finished: bool,
    last_id: Option<(u64, usize)>,
    menu: Option<usize>,
    choice: Option<(usize, usize, usize)>,
    picked: Option<(u64, usize)>,
    countdown: Option<(usize, u64, u32)>,
    paused: bool,
    was_playing: bool,
    last_fall: bool,
    quick_volley: bool,
    #[cfg(windows)]
    output: Option<std::sync::mpsc::SyncSender<Vec<i16>>>,
}
impl Mixer {
    pub(crate) fn load() -> Self {
        let mut m = Mixer {
            offline: true,
            ..default()
        };
        for file in std::fs::read_dir(voxel::assets().join("sound"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = file.path();
            if path.extension().is_none_or(|s| s != "wav") {
                continue;
            }
            if let Some(key) = path.file_stem().and_then(|s| s.to_str())
                && let Some(clip) = std::fs::read(&path).ok().and_then(|b| decode(&b))
            {
                m.library.insert(key.to_owned(), clip);
            }
        }
        if let Some(plane) = m.library.get("plane") {
            // Keep the chest latch clear on a short pass over the box.
            let end = (plane.speed * RATE as f64 * 23. / 60.) as usize;
            let mut data = plane.data[..end.min(plane.data.len())].to_vec();
            let fade = (0.045 * plane.speed * RATE as f64) as usize;
            for (i, pair) in data.iter_mut().rev().take(fade).enumerate() {
                for v in pair {
                    *v *= i as f32 / fade as f32;
                }
            }
            m.library.insert(
                "plane_short".into(),
                Clip {
                    data: Arc::new(data),
                    speed: plane.speed,
                },
            );
        }
        m
    }
    pub(crate) fn set_target(&mut self, target: &Target) {
        self.offline = target.0.is_some();
        #[cfg(windows)]
        if !self.offline {
            self.output = device::connect();
        }
    }
    fn play(
        &mut self,
        key: &str,
        level: f32,
        pan: f32,
        rate: f64,
        delay: f64,
        looped: bool,
        music: bool,
    ) {
        if looped && let Some(v) = self.voices.iter_mut().find(|v| v.looped && v.key == key) {
            v.active = true;
            v.target = level;
            v.rate = rate;
            v.pan = pan;
            return;
        }
        if !looped
            && !matches!(key, "clock_gear" | "heart_spike" | "heart_reflect")
            && self
                .voices
                .iter()
                .any(|v| v.key == key && v.at < 0.046 * RATE as f64)
        {
            return;
        }
        if self.voices.len() >= 44 {
            return;
        }
        if let Some(clip) = self.library.get(key) {
            self.voices.push(Voice {
                key: key.into(),
                clip: clip.clone(),
                at: -delay * RATE as f64,
                gain: if looped { 0. } else { level },
                target: level,
                pan,
                rate,
                looped,
                music,
                active: true,
                // Keep the attack and event timing intact. Fade reverberation
                // on a short real-time envelope while watching at 4x.
                fade_out: if self.quick_volley
                    && !looped
                    && (key.starts_with("shoot_")
                        || key.starts_with("hit_")
                        || matches!(key, "stone" | "earth" | "hit" | "ice" | "heal" | "dive"))
                {
                    Some(0.18 * RATE as f64 * clip.speed * rate)
                } else {
                    None
                },
            });
        }
    }
    fn once(&mut self, key: &str, level: f32, pan: f32) {
        self.play(key, level, pan, 1., 0., false, false)
    }
    fn continuous(&mut self, key: &str, level: f32, rate: f64, pan: f32) {
        self.play(key, level, pan, rate, 0., true, false)
    }
    fn music(&mut self, key: &str) {
        self.play(key, 0.72, 0., 1., 0., true, true)
    }
    fn material_cue(unit: &str) -> Option<&'static str> {
        match unit {
            "ice_wall" => Some("spring_freeze_spring"),
            "totem_heavy" => Some("totem_heavy_stamina_tax"),
            "totem_lock" => Some("totem_lock_angle_lock"),
            _ => None,
        }
    }
    fn events(&mut self, client: &Client) {
        for v in &mut self.voices {
            if v.looped {
                v.active = false;
            }
        }
        let h = &client.h;
        if h.tribute > 0. {
            // No loop, queued effect or delayed victory cue under the dedication.
            self.voices.clear();
            self.finished = true;
            return;
        }
        if h.journal {
            if self.journey.page != Some(h.journal_page) {
                self.once("flip", 0.40, 0.);
                self.journey.page = Some(h.journal_page);
            }
            return;
        }
        self.journey.page = None;
        if h.paused != self.paused {
            self.once(if h.paused { "back" } else { "confirm" }, 0.59, 0.);
            self.paused = h.paused;
        }
        if h.paused || client.error.is_some() {
            return;
        }
        let Some(mode) = &client.mode else {
            self.journey = default();
            if let Some(sound) = client.menu.cue {
                if sound == "menu" {
                    self.play(sound, 0.66, -0.22, 1.28, 0., false, false);
                } else {
                    self.once(sound, 0.62, 0.);
                }
            } else if self.menu.is_some_and(|n| n != client.menu.row) {
                self.play("menu", 0.66, -0.22, 1.28, 0., false, false);
            }
            self.menu = Some(client.menu.row);
            self.choice = None;
            self.picked = None;
            self.countdown = None;
            self.turn = None;
            self.finished = false;
            self.last_id = None;
            self.was_playing = false;
            self.actor = None;
            self.entering = None;
            let trip = matches!(
                client.menu.page,
                crate::Page::Expedition | crate::Page::Curses
            ) || client.menu.page == crate::Page::Seats && client.menu.trip.enabled;
            self.music(if trip && self.library.contains_key("expedition") {
                "expedition"
            } else {
                "title"
            });
            return;
        };
        if self.menu.take().is_some() {
            self.once("confirm", 0.63, 0.);
        }
        let show = client.show.as_ref();
        let g = show.map(|s| &s.before).unwrap_or_else(|| mode.game());
        let pan = |x: f64| {
            ((x as f32 - client.canvas.lens.focus.x) * 1.56 / client.canvas.lens.width)
                .clamp(-0.85, 0.85)
        };
        let a = g.actor();
        let side = pan(a.x);
        let trip = g.data.expedition.is_some();
        if let Some(won) = g.result {
            // The result can arrive one frame before the dedication is set.
            if won == 0
                && g.data
                    .expedition
                    .as_deref()
                    .is_some_and(|e| e.theme == "letters")
            {
                self.finished = true;
            }
            if !self.finished {
                let cue = if !g.duel {
                    if won == 0 { "win" } else { "lose" }
                } else if won == 2 {
                    "confirm"
                } else if !h.replay
                    && client.menu.seats[won] != 0
                    && client.menu.seats[1 - won] == 0
                {
                    "lose"
                } else {
                    "win"
                };
                self.once(cue, 0.85, 0.);
                self.finished = true;
            }
            return;
        }
        if !client.report.playing() {
            self.finished = false;
        }
        if trip && self.journey_room(g, h, show, pan) {
            return;
        }
        let key = client.menu.dungeon();
        let boss = !matches!(g.map().name.as_str(), "brothers" | "crown")
            && g.units.iter().any(|u| u.boss && u.alive());
        let theme = if g.duel {
            match g.map().name.as_str() {
                "steps" => "temple",
                "bowl" => "orchard",
                "isles" => "tower_2",
                "pillars" => "tower_3",
                _ => "jungle",
            }
            .to_owned()
        } else if key == "tower" {
            match g.map().name.as_str() {
                "choir" => "tower_2",
                "clock" => "tower_3",
                "heart" if g.selecting() => "tower_4",
                "heart" => "tower_boss",
                _ => "tower",
            }
            .to_owned()
        } else if g.selecting() && self.library.contains_key("select") {
            "select".to_owned()
        } else if boss && self.library.contains_key(&format!("{key}_boss")) {
            format!("{key}_boss")
        } else {
            key.to_owned()
        };
        if !trip {
            self.music(&theme);
        }
        if !trip || g.wind.abs() > 0.55 * g.r().wind_limit.max(0.1) {
            self.continuous(
                "wind",
                0.13 + 0.07 * (g.wind.abs() / g.r().wind_limit.max(0.1)) as f32,
                1.,
                0.,
            );
        }
        if let Some(t) = h.entry {
            let beat = (t * 5.1) as usize;
            if self.entering != Some(beat) && (1..=8).contains(&beat) {
                let left = beat % 2 == 1;
                self.play(
                    "step",
                    0.36,
                    if left { -0.61 } else { 0.61 },
                    if left { 1.03 } else { 0.89 },
                    0.,
                    false,
                    false,
                );
            }
            self.entering = Some(beat);
            self.turn = None;
            self.actor = None;
            return;
        }
        self.entering = None;
        if self.turn != Some(g.turn) && !g.selecting() {
            if mode.human() {
                self.once("turn", 0.56, 0.)
            }
            self.turn = Some(g.turn);
        }
        if let Some((k, t)) = &h.toast {
            if *t > self.last_note {
                if let Some(i) = ["help", "attack", "box", "wait"]
                    .iter()
                    .position(|s| *s == k)
                {
                    self.once(&format!("signal_{i}"), 0.71, side)
                }
            }
            self.last_note = *t;
        } else {
            self.last_note = 0.;
        }
        if g.selecting() {
            let choice = (g.stage, g.current, h.card);
            if let Some((level, i, k)) = self.choice
                && level == g.stage
                && i == g.current
            {
                if h.card != k {
                    self.once("menu", 0.56, 0.);
                }
            } else {
                if self.choice.is_some() {
                    self.once("confirm", 0.58, 0.);
                }
                self.play("flip", 0.7, 0., 1., 0.12, false, false);
            }
            self.choice = Some(choice);
            return;
        }
        if self.choice.take().is_some() {
            self.once("confirm", 0.58, 0.);
            if matches!(key, "kiln" | "harbor") {
                if let Some(u) = g
                    .units
                    .iter()
                    .filter(|u| !u.human() && u.alive() && !u.passive)
                    .max_by_key(|u| (u.boss, u.status("wick")))
                {
                    self.once(&format!("{}_call", u.kind), 0.48, pan(u.x));
                }
            } else if key == "tower" || g.retries() {
                for u in g.units.iter().filter(|u| {
                    !u.human()
                        && u.alive()
                        && (!g.retries() || !u.passive || u.kind == "thorn_wall" || u.id == "start")
                }) {
                    self.once(&format!("{}_call", u.kind), 0.44, pan(u.x))
                }
            }
        }
        if let Some((turn, n)) = self.picked
            && g.turn == turn
            && a.items.len() > n
        {
            self.once("confirm", 0.4, side);
        }
        self.picked = Some((g.turn, a.items.len()));
        // The pause menu leaves the last audible second in place.
        if show.is_none()
            && mode.human()
            && !h.watching
            && !h.replay
            && h.limit > 0
            && h.time > 0.
            && h.time <= 5.
        {
            let left = h.time.ceil() as u32;
            let beat = (g.stage, g.turn, left);
            if self.countdown != Some(beat) {
                self.play(
                    "menu",
                    0.28,
                    0.,
                    1.18 + (5 - left) as f64 * 0.09,
                    0.,
                    false,
                    false,
                );
                self.countdown = Some(beat);
            }
        }
        if let Some((id, x)) = self.actor
            && id == g.current
        {
            self.walk += (a.x - x).abs() as f32;
            if self.walk > 0.31 && show.is_none() && a.alive() && (!trip || a.human()) {
                self.walk %= 0.31;
                self.once("step", 0.32, side);
            }
        }
        self.actor = Some((g.current, a.x));
        if h.charge.is_some() {
            let f = h.strength(g) as f64 / h.ceiling(g) as f64;
            self.continuous("charge", 0.4, 0.72 + 0.75 * f, side);
            if f >= 0.99 && !self.full {
                self.once("full", 0.57, side);
                self.full = true;
            }
            if f < 0.9 {
                self.full = false;
            }
        } else {
            self.full = false;
        }
        let Some(show) = show else {
            if self.was_playing {
                self.voices
                    .retain(|v| v.looped || v.at >= 0. || chambers::rings_out(&v.key));
            }
            self.diving = false;
            self.last_id = None;
            self.was_playing = false;
            self.last_fall = false;
            return;
        };
        if trip {
            self.quick_volley = h.fast || show.rate >= 3.;
            self.journey_action(show, h, pan);
            self.quick_volley = false;
            self.was_playing = true;
            return;
        }
        self.quick_volley = g.duel && show.rate >= 4. && show.finish.is_none();
        if g.retries() {
            self.orchard(show, pan);
        }
        if let Some(atk) = &show.attack {
            let gain = if a.kind == "roller" && atk.clip == "escape" {
                0.71
            } else {
                1.
            };
            let prep = if atk.clip == "push" && self.library.contains_key("mudling_push_cast") {
                "push"
            } else if atk.skill == "rest" {
                "tired"
            } else {
                &atk.skill
            };
            if atk.skill == "release" && a.kind == "old_tree" {
                if show.previous < atk.hit && show.time >= atk.hit {
                    self.once("old_tree_charge_light_cast", 0.8, side);
                }
            } else if (!self.was_playing && show.time >= atk.begin)
                || show.previous < atk.begin && show.time >= atk.begin
            {
                self.once(&format!("{}_{}_prep", a.kind, prep), 0.55 * gain, side);
            }
            if show.previous < atk.hit
                && show.time >= atk.hit
                && !matches!(prep, "charge_light" | "release" | "pebbles")
            {
                self.once(&format!("{}_{}_cast", a.kind, prep), 0.66 * gain, side);
            }
        }
        // These passive objects are created by another unit. Keep their
        // short windup next to the actual impact, including on long flights.
        for cue in show.cues.iter().filter(|cue| cue.kind() == "spawn") {
            let Some(key) = Self::material_cue(tag(&cue.event, "unit")) else {
                continue;
            };
            let start = cue.end - 0.26;
            if (show.previous < start || !self.was_playing)
                && show.time >= start
                && show.time < cue.end
            {
                self.once(&format!("{key}_prep"), 0.35, pan(cue.at[0]));
            }
        }
        for cue in &show.cues {
            let key = match cue.kind() {
                "reveal" if cue.event["spec"]["model"] == "mimic" => "mimic_ambush",
                "recover" => match g
                    .units
                    .iter()
                    .find(|u| u.id == tag(&cue.event, "source"))
                    .map(|u| u.kind.as_str())
                {
                    Some("leprechaun") => "leprechaun_recover",
                    _ => "nymph_recover",
                },
                "status" if cue.event["status"] == "trapped" && cue.event["value"] == 1 => {
                    "flytrap_grip"
                }
                _ => continue,
            };
            let prep = cue.end - 0.20;
            if (show.previous < prep || !self.was_playing)
                && show.time >= prep
                && show.time < cue.end
            {
                self.once(&format!("{key}_prep"), 0.41, pan(cue.at[0]));
            }
            if show.previous < cue.end && show.time >= cue.end {
                self.once(&format!("{key}_cast"), 0.65, pan(cue.at[0]));
            }
        }
        if let Some(second) = show.replies().nth(1)
            && show.previous < second.end
            && show.time >= second.end
        {
            self.once("mirror_copy_cast", 0.62, side);
        }
        self.was_playing = true;
        let mut flying = false;
        for path in &show.motion.paths {
            if a.kind == "crown" {
                break;
            }
            let Some((pos, false)) = crate::lens::flight(path, show.time) else {
                continue;
            };
            let end = (path.delay + path.points.len().saturating_sub(1)) as f64 * DT;
            let ahead = crate::lens::flight(path, show.time + DT).unwrap().0;
            let speed = (ahead - pos).length() as f64 / DT;
            let rate = (0.78 + speed * 0.036).clamp(0.78, 1.45);
            // Leave the gull's whistle and the three playable pitches distinct
            // from the player's projectile in the music room.
            let melody = g.map().name == "harbor_melody" && a.human() && !show.motion.plane;
            self.continuous(
                "fly",
                if matches!(a.kind.as_str(), "heart" | "clock") {
                    0.10
                } else if show.motion.plane || melody {
                    0.15
                } else {
                    0.30
                },
                rate,
                pan(pos.x as f64),
            );
            if !self.diving
                && !matches!(a.kind.as_str(), "heart" | "clock")
                && !show.motion.plane
                && end - show.time <= 0.65
                && end > 0.7
                && ahead.y < pos.y
            {
                self.play(
                    "dive",
                    if melody {
                        0.17
                    } else if g.duel && show.rate >= 4. {
                        0.32
                    } else {
                        0.51
                    },
                    pan(pos.x as f64),
                    if show.finish.is_some() {
                        0.85
                    } else {
                        show.rate.sqrt().min(1.75)
                    },
                    0.,
                    false,
                    false,
                );
                self.diving = true;
            }
            flying = true;
            break;
        }
        if !flying {
            self.diving = false;
        }
        let id = (show.before.action_id, show.next);
        if self.last_id != Some(id) {
            for cue in &show.cues[show.begin..show.next] {
                let v = &cue.event;
                let side = pan(cue.at[0]);
                if matches!(g.map().surface.as_str(), "kiln" | "harbor") {
                    self.chamber(cue, show, side);
                }
                match cue.kind() {
                    "clock_tick" => self.once("clock_tick", 0.70, side),
                    "chime" => self.once("clock_chime", 0.79, side),
                    "shadow"
                        if a.kind == "clock"
                            && v["shadows"].as_array().is_some_and(|q| q.len() > 1) =>
                    {
                        self.once("clock_warning", 0.65, side)
                    }
                    "heart_limit"
                        if v["damage_left"] == 0
                            && g.units.iter().any(|u| u.kind == "heart" && u.alive()) =>
                    {
                        self.once("heart_limit", 0.72, side)
                    }
                    "status"
                        if g.map().name == "choir"
                            && v["status"] == "attack_pct"
                            && v["value"] == 0 =>
                    {
                        self.once("chanter_release", 0.61, side)
                    }
                    "escape" => self.once("thief_escape", 0.69, side),
                    "status" if v["status"] == "stone" && v["value"] == 1 => {
                        self.once("medusa_petrify", 0.71, side)
                    }
                    "fire" if a.human() => {
                        let unit = h.members[g.current];
                        self.once(
                            &format!("shoot_{unit}"),
                            if g.duel && show.rate >= 4. {
                                0.54
                            } else if show.rate >= 4. {
                                0.69
                            } else {
                                0.84
                            },
                            side,
                        );
                    }
                    // Each pebble leaves only after the previous flight ends.
                    "fire" if a.kind == "younger" => self.once("younger_pebbles_cast", 0.62, side),
                    "takeoff" if show.cues.iter().any(|e| e.kind() == "reveal") => {
                        self.once("plane_short", 0.37, side)
                    }
                    "takeoff" => self.once("plane", 0.67, side),
                    "explosion" => match tag(v, "ammo") {
                        "fruit_down" | "fruit_up" => (),
                        "ice" => self.once("ice", 0.76, side),
                        "heal" => self.once("heal", 0.72, side),
                        "gears" => self.play(
                            "clock_gear",
                            0.60,
                            side,
                            0.91 + 0.11 * v["shot"].as_f64().unwrap_or(0.),
                            0.,
                            false,
                            false,
                        ),
                        "pendulum" => self.once("stone", 0.56, side),
                        "barrage" => {
                            let i = v["shot"].as_u64().unwrap_or(0) as usize;
                            self.play(
                                "heart_spike",
                                if i % 3 == 0 { 0.405 } else { 0.294 },
                                side,
                                [0.89, 1.09, 1.047, 0.97, 1.18][i % 5],
                                0.,
                                false,
                                false,
                            );
                        }
                        "spit" => self.once("earth", 0.39, side),
                        "collapse" => self.once("mirror_brick", 0.52, side),
                        "cart" if self.library.contains_key("cart_impact") => {
                            self.once("cart_impact", 0.78, side);
                        }
                        "mud" if self.library.contains_key("mudling_cling_cast") => {
                            // A cart can also set off a stationary attacker on contact.
                            if a.kind != "mudling" {
                                self.once("mudling_cling_cast", 0.68, side);
                            }
                            self.once("earth", 0.43, side);
                        }
                        _ => {
                            let earth = show.cues.iter().any(|o| {
                                o.end == cue.end
                                    && o.kind() == "dig"
                                    && o.at == cue.at
                                    && o.event["cells"].as_array().is_some_and(|a| !a.is_empty())
                            });
                            let stone = !earth
                                && show.cues.iter().any(|o| {
                                    o.end == cue.end
                                        && o.kind() == "impact"
                                        && o.event["what"] == "tile"
                                });
                            let accent = chambers::near_accent(show, cue);
                            let gain = if accent {
                                0.21
                            } else if g.duel && show.rate >= 4. && show.finish.is_none() {
                                0.61
                            } else {
                                0.85
                            };
                            self.once(if stone { "stone" } else { "earth" }, gain, side);
                            if earth && !(g.duel && show.rate >= 4. && show.finish.is_none()) {
                                self.play(
                                    "debris",
                                    if accent { 0.12 } else { 0.51 },
                                    side,
                                    1.,
                                    0.13 / show.rate,
                                    false,
                                    false,
                                );
                            }
                        }
                    },
                    "heal" => {
                        if g.units
                            .iter()
                            .any(|u| u.id == cue.target() && cue.blooms(u))
                        {
                            self.once("sprout_grow", 0.71, side);
                        }
                    }
                    "damage" | "down" | "spawn" => {
                        if let Some(u) = g.units.iter().find(|u| u.id == cue.target()) {
                            if cue.kind() == "damage"
                                && (u.kind == "bell_shell" || v["signal"].is_string())
                            {
                                continue;
                            }
                            if u.human() && cue.kind() == "damage" {
                                if show.finish.is_some() {
                                    self.play("hit", 0.79, side, 0.74, 0., false, false);
                                } else if a.human()
                                    && g.units
                                        .iter()
                                        .any(|o| o.kind == "heart" && v["source"] == o.id)
                                {
                                    self.once("heart_reflect", 0.63, side);
                                } else if a.kind == "heart"
                                    && show.attack.as_ref().is_some_and(|e| e.skill == "barrage")
                                {
                                    self.once("hit", 0.18, side);
                                } else if a.kind == "roller" {
                                    self.play("hit", 0.82, side, 0.72, 0., false, false);
                                    self.play("land", 0.54, side, 0.77, 0., false, false);
                                } else {
                                    self.once("hit", 0.64, side);
                                }
                            }
                            if u.kind == "heart"
                                && u.shield == 0
                                && v["blocked"].as_i64().unwrap_or(0) > 0
                            {
                                self.once("heart_shield", 0.75, side);
                            }
                            if u.kind == "roller" && cue.kind() == "damage" {
                                self.once(
                                    if u.status("stuck") > 0 {
                                        "roller_soft"
                                    } else {
                                        "roller_shell"
                                    },
                                    0.69,
                                    side,
                                );
                                continue;
                            }
                            if v["cause"] == "split" {
                                continue;
                            }
                            if cue.strikes_scales(u) && self.library.contains_key("drake_scale") {
                                self.once("drake_scale", 0.74, side);
                            } else if !u.human() {
                                let key = match cue.kind() {
                                    "damage" => "hit",
                                    "down" => "down",
                                    _ => "call",
                                };
                                let mut level = if key != "hit" {
                                    0.62
                                } else if chambers::near_accent(show, cue) {
                                    0.19
                                } else {
                                    0.50
                                };
                                if key == "call"
                                    && let Some(passive) = Self::material_cue(&u.kind)
                                {
                                    self.once(&format!("{passive}_cast"), 0.57, side);
                                    level = 0.3;
                                }
                                if (u.kind == "gate" && a.kind == "cart")
                                    || (u.kind == "cart" && u.status("rammed") > 0)
                                {
                                    level *= 0.5;
                                }
                                self.once(&format!("{}_{key}", u.kind), level, side);
                            }
                        }
                    }
                    "clear" if g.stage + 1 < g.data.dungeon.stages.len() => {
                        self.play("win", 0.86, 0., 1., 0.34 / show.rate, false, false)
                    }
                    "interrupt" => self.once("old_tree_tired_prep", 0.63, side),
                    "pickup" => self.once("collect", 0.61, side),
                    "box" => self.once("drop", 0.48, side),
                    "land" if show.orchard_interception() => (),
                    "land" if show.lost_plane => self.once("fall", 0.63, side),
                    "land" => {
                        self.once(if show.no_landing() { "back" } else { "land" }, 0.65, side)
                    }
                    _ => (),
                }
            }
            self.last_id = Some(id)
        }
        let falling = g
            .units
            .iter()
            .any(|u| u.kind != "roller" && show.moving(&u.id).is_some_and(|c| c.kind() == "fall"));
        if falling != self.last_fall {
            self.once(if falling { "fall" } else { "land" }, 0.58, side);
            self.last_fall = falling;
        }
        self.quick_volley = false;
    }
    fn mix(&mut self, n: usize, vol: [f32; 3]) -> Vec<i16> {
        self.frames = self.frames.saturating_add(n as u64);
        let mut out = vec![[0f32; 2]; n];
        for v in &mut self.voices {
            let samples = &*v.clip.data;
            let target = if v.active { v.target } else { 0. };
            let fade = if v.music { 0.42 } else { 0.026 };
            let delta = 1. / (RATE as f32 * fade);
            let pan = v.pan.clamp(-1., 1.);
            let level = vol[0] * if v.music { vol[1] } else { vol[2] };
            let gains = [(1. - pan).sqrt() * level, (1. + pan).sqrt() * level];
            for sample in &mut out {
                if v.at < 0. {
                    v.at += 1.;
                    continue;
                }
                if v.at >= samples.len() as f64 {
                    if !v.looped {
                        break;
                    }
                    v.at %= samples.len() as f64;
                }
                v.gain += (target - v.gain).clamp(-delta, delta);
                let i = v.at as usize;
                let j = if i + 1 == samples.len() {
                    if v.looped { 0 } else { i }
                } else {
                    i + 1
                };
                let f = v.at.fract() as f32;
                let gain = if let Some(end) = v.fade_out {
                    if v.at >= end {
                        break;
                    }
                    let k = ((1. - v.at / end) * 2.).min(1.) as f32;
                    v.gain * k * k * (3. - 2. * k)
                } else {
                    v.gain
                };
                for c in 0..2 {
                    sample[c] += (samples[i][c] * (1. - f) + samples[j][c] * f) * gain * gains[c];
                }
                v.at += v.clip.speed * v.rate;
            }
        }
        self.voices.retain(|v| {
            if v.looped {
                v.active || v.gain > 0.00001
            } else {
                v.at < v.clip.data.len() as f64 && v.fade_out.is_none_or(|end| v.at < end)
            }
        });
        out.into_iter()
            .flatten()
            .map(|v| ((v * 1.5).tanh() * 31900.) as i16)
            .collect()
    }
    // A segmented film must keep its music and any lingering cues in phase.
    // Advance the same mixer during a seek without keeping the discarded PCM.
    pub(crate) fn render_step(&mut self, client: &Client, dt: f64) -> Vec<i16> {
        self.events(client);
        self.rest += dt * RATE as f64;
        let n = self.rest.round().max(0.) as usize;
        self.rest -= n as f64;
        self.mix(n, client.h.volume)
    }
    pub fn export(&self, path: &Path, from: f64, seconds: f64) -> std::io::Result<()> {
        let n = (seconds * RATE as f64).round() as usize * 2;
        let offset = (from * RATE as f64).round() as usize * 2;
        let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
        let len = (n * 2) as u32;
        out.write_all(b"RIFF")?;
        out.write_all(&(36 + len).to_le_bytes())?;
        out.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x02\0")?;
        out.write_all(&RATE.to_le_bytes())?;
        out.write_all(&(RATE * 4).to_le_bytes())?;
        out.write_all(b"\x04\0\x10\0data")?;
        out.write_all(&len.to_le_bytes())?;
        for i in 0..n {
            out.write_all(
                &self
                    .captured
                    .get(offset + i)
                    .copied()
                    .unwrap_or_default()
                    .to_le_bytes(),
            )?;
        }
        out.flush()
    }
}
pub fn update(
    mut mixer: ResMut<Mixer>,
    state: Res<State>,
    time: Res<Time>,
    opening: Option<Res<crate::scene::Opening>>,
) {
    if opening.is_some_and(|o| o.covered()) {
        return;
    }
    let dt = time.delta_secs_f64();
    if dt <= 0. {
        return;
    }
    let client = state.0.lock().unwrap();
    let pcm = mixer.render_step(&client, dt);
    if mixer.offline {
        mixer.captured.extend_from_slice(&pcm);
    }
    #[cfg(windows)]
    if let Some(sender) = &mixer.output {
        let _ = sender.try_send(pcm);
    }
}

#[cfg(test)]
#[test]
fn each_guardian_pebble_has_a_distinct_release() {
    use crate::{Mode, capture, props};
    let _ = crate::tests::duel();
    let kit = props::Kit::load(Handle::default()).unwrap();
    let (mut c, _, _) = capture::scene("foe", "temple", 2).unwrap();
    let Some(Mode::Live(s)) = &mut c.mode else {
        panic!("need a live scene")
    };
    s.game.current = s
        .game
        .units
        .iter()
        .position(|u| u.kind == "younger")
        .unwrap();
    c.tick(&ButtonInput::default(), false, Vec2::ZERO, 0., 1. / 60.)
        .unwrap();
    c.show.as_mut().unwrap().sync_clips(&kit);
    let key = "younger_pebbles_cast";
    let mut mixer = Mixer::default();
    mixer.library.insert(
        key.into(),
        Clip {
            data: Arc::new(vec![[0.; 2]; 100]),
            speed: 1.,
        },
    );
    let mut releases = 0;
    let mut last = 0.;
    while let Some(show) = c.show.as_mut() {
        if show.time > show.duration {
            break;
        }
        show.advance(1. / 60., c.mode.as_ref().unwrap().game());
        let now = show.time;
        let fired = show.cues[show.begin..show.next]
            .iter()
            .any(|cue| cue.kind() == "fire");
        mixer.events(&c);
        assert_eq!(mixer.voices.iter().any(|v| v.key == key), fired);
        if fired {
            if releases > 0 {
                assert!(now - last > 0.15);
            }
            releases += 1;
            last = now;
        }
        mixer.mix(400, [1.; 3]);
    }
    assert_eq!(releases, 3);
}

#[test]
fn quick_volley_keeps_the_onset_and_fades_only_the_tail() {
    let mut m = Mixer::default();
    m.library.insert(
        "earth".into(),
        Clip {
            data: Arc::new(vec![[0.4; 2]; RATE as usize]),
            speed: 1.,
        },
    );
    let mix = |m: &mut Mixer, quick| {
        m.voices.clear();
        m.quick_volley = quick;
        m.once("earth", 1., 0.);
        m.mix(RATE as usize / 4, [1.; 3])
    };
    let normal = mix(&mut m, false);
    let quick = mix(&mut m, true);
    let first = (RATE as usize / 12) * 2;
    assert_eq!(normal[..first], quick[..first]);
    assert!(normal[RATE as usize * 2 / 5] > 0);
    assert!(quick[RATE as usize * 2 / 5..].iter().all(|&v| v == 0));
    assert!(m.voices.is_empty());
}

#[test]
fn final_seconds_sound_once_and_only_for_the_keyboard() {
    let game = crate::tests::duel();
    let mut c = Client::new(game.r());
    c.menu.duel = true;
    c.menu.seats = [0; 3];
    c.start(game, 99).unwrap();
    c.h.entry = None;
    c.h.limit = 10;
    let mut mixer = Mixer::default();
    mixer.library.insert(
        "menu".into(),
        Clip {
            data: Arc::new(vec![[0.; 2]; 100]),
            speed: 1.,
        },
    );
    let mut check = |c: &Client, expected: bool| {
        mixer.voices.clear();
        mixer.events(c);
        assert_eq!(mixer.voices.iter().any(|v| v.key == "menu"), expected);
    };
    c.h.time = 5.01;
    check(&c, false);
    c.h.time = 5.;
    check(&c, true);
    c.h.paused = true;
    check(&c, false);
    c.h.paused = false;
    check(&c, false);
    c.h.time = 4.;
    c.h.replay = true;
    check(&c, false);
    c.h.replay = false;
    check(&c, true);
    c.h.time = 0.;
    check(&c, false);
}
