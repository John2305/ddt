//! The route and the battle share one sound stage. In the dark, a direction
//! from the public view is the only information a footstep can communicate.
use super::*;
use crate::{
    Hud, Playback,
    expedition::{anonymous, view, visible},
};
use ddt_core::{Game, Unit};
use serde_json::Value;

#[derive(Default)]
pub(super) struct Journey {
    pub(super) page: Option<usize>,
    room: Option<usize>,
    prompt: Option<(u64, String)>,
    direct: Option<u64>,
    shot: Pulse,
    contact: Pulse,
    ground: Pulse,
    voice: Pulse,
    down: Pulse,
    mark: Pulse,
    pip: Pulse,
    accent: usize,
    stride: bool,
}

// The clock is in output samples, independent of replay and fast-forward
// speed. One hit per chord, with space for the next volley to be heard.
#[derive(Default)]
struct Pulse(Option<u64>);
impl Pulse {
    fn gain(&mut self, now: u64) -> Option<f32> {
        let gap = self.0.map_or(u64::MAX, |n| now.saturating_sub(n));
        if gap < u64::from(RATE) * 60 / 1000 {
            return None;
        }
        self.0 = Some(now);
        Some(if gap < u64::from(RATE) / 4 { 0.5 } else { 1. })
    }
}

fn direction(v: &Value) -> f32 {
    match v.as_i64() {
        Some(-1) => -0.82,
        Some(1) => 0.82,
        _ => 0.,
    }
}

fn public_unit<'a>(g: &'a Game, id: &str) -> Option<&'a Unit> {
    let i = g.units.iter().position(|u| u.id == id)?;
    (visible(g, i) && !anonymous(g, i)).then(|| &g.units[i])
}

fn pitch(u: &Unit) -> f64 {
    if u.kind.starts_with("suit_") && (u.status("ace") > 0 || u.status("rank") == 1) {
        0.8
    } else {
        1.
    }
}

fn prompt(choice: &str) -> &'static str {
    match choice {
        "card" | "upgrade" => "route_level",
        "relic" => "route_relic",
        "rest" => "route_camp",
        "event" => "route_event",
        "route" => "route_step",
        "discard" => "card_discard",
        _ => "flip",
    }
}

fn field_cue(e: &Value) -> Option<&str> {
    let kind = tag(e, "kind");
    Some(match kind {
        "unearth" => "buried_cache",
        "ring_guard" | "raid_lower" | "raid_upper" | "shell_drop" | "hoist_fall" | "dazzle"
        | "bridge_board" | "worm_mound" | "worm_emerge" | "worm_break" | "trench_stone" => kind,
        "boss_volley" => match e["percent"].as_i64()? {
            0 => return None,
            1.. => "boss_volley_gain",
            _ => "boss_volley_loss",
        },
        "move" => match tag(e, "move") {
            m @ ("hoist_pin" | "hoist_pair" | "hoist_arc" | "hoist_sweep" | "hoist_storm"
            | "wisp_bolt" | "wisp_drain" | "wisp_collapse" | "wisp_rest" | "trench_climb") => m,
            _ => return None,
        },
        "status" => match (tag(e, "status"), e["value"].as_i64()?) {
            ("trench_stop", 1..) => "trench_stop",
            ("plates", 0) => "plates_break",
            ("wisp_shield", 1..) => "wisp_shield",
            _ => return None,
        },
        _ => return None,
    })
}

fn card_cue(e: &Value) -> Option<&str> {
    let kind = tag(e, "kind");
    Some(match kind {
        "boss_rule" | "boss_practice" => match tag(e, "rule") {
            "tether" => "rule_tether",
            "fury" => "rule_fury",
            "brood" => "rule_brood",
            "rime" => "rule_rime",
            "duet" => "rule_duet",
            "reprisal" => "rule_reprisal",
            "plates" => "rule_plates",
            "fuse" => "rule_fuse",
            "ring_guard" => "ring_guard",
            "floor_raid" => "raid_lower",
            "hoist" => "hoist_rise",
            "dazzle" => "dazzle",
            "wisps" => "wisp_shield",
            _ => "boss_rule",
        },
        "choose" => match (tag(e, "choice"), tag(e, "option")) {
            ("card", "redraw") => "route_redraw",
            ("elite", "gamble") => "elite_gamble",
            ("elite", "plain") => "elite_plain",
            ("toll", _) => "route_toll",
            _ => return None,
        },
        "card_collapse" => "cardhouse",
        "paper_fall" => "land",
        "court_spawn" => "card_deal",
        "hand_collect" => "card_keep",
        "hand_discard" => "card_discard",
        "hand_paint" => "flip",
        id if id.starts_with("hand_") => id,
        _ => return None,
    })
}

impl Mixer {
    /// A menu selection can change the stage without a Playback. In contrast,
    /// an animated action must never sound the resolved game ahead of its cues.
    pub(super) fn journey_room(
        &mut self,
        g: &Game,
        h: &Hud,
        show: Option<&Playback>,
        pan: impl Fn(f64) -> f32,
    ) -> bool {
        let v = view(g);
        let kind = tag(&v, "kind");
        let choice = tag(&v, "choice");
        let dungeon = tag(&v, "dungeon");
        let escape = kind == "escape";
        if show.is_none() && self.journey.direct != Some(g.action_id) {
            self.journey.direct = Some(g.action_id);
            if !self.was_playing {
                for event in &g.events {
                    match tag(event, "kind") {
                        "identify" => {
                            let key = if tag(event, "item").starts_with("scroll_") {
                                "blind_scroll"
                            } else {
                                "blind_potion"
                            };
                            self.once(key, 0.68, 0.);
                        }
                        "cage_shift" => self.once("cage_shift", 0.8, direction(&event["side"])),
                        "cage_lock" => self.latch(event, &v),
                        "cage_free" => self.once("cage_free", 0.65, 0.),
                        _ => {
                            if let Some(key) = card_cue(event) {
                                self.once(key, 0.60, 0.);
                            }
                        }
                    }
                }
            }
        }
        if g.selecting() {
            self.music(if self.library.contains_key("expedition") {
                "expedition"
            } else {
                "select"
            });
            if !self
                .journey
                .prompt
                .as_ref()
                .is_some_and(|(id, s)| *id == g.action_id && s == choice)
            {
                self.journey.prompt = Some((g.action_id, choice.into()));
                let key = prompt(choice);
                let quiet = h.fast || g.events.iter().any(|e| e["kind"] == "identify");
                self.once(key, if quiet { 0.37 } else { 0.64 }, 0.);
            } else if self.choice.is_some_and(|(_, _, card)| card != h.card) {
                self.once("menu", 0.45, 0.);
            }
            self.choice = Some((g.stage, g.current, h.card));
            self.actor = None;
            self.was_playing = false;
            self.last_id = None;
            return true;
        }
        self.choice = None;
        self.journey.prompt = None;
        if escape
            && let Some(s) = show
            && s.cues[..s.next].iter().any(|c| {
                c.kind() == "escape" && (c.target() == tag(&v, "carrier") || c.target().is_empty())
            })
        {
            if s.cues[s.begin..s.next].iter().any(|c| c.kind() == "escape") {
                self.once("exit_stair", 0.8, 0.33);
            }
            return true;
        }
        let boss = kind == "boss";
        let suits = dungeon == "suits" || v["theme"] == "suits";
        let court = suits && kind == "court";
        let key = if escape {
            "escape".to_owned()
        } else if suits && boss {
            "suits_boss".to_owned()
        } else if court {
            "suits_court".to_owned()
        } else if suits {
            "suits".to_owned()
        } else if boss {
            format!("{dungeon}_boss")
        } else {
            dungeon.to_owned()
        };
        let track = [key.as_str(), dungeon, "expedition", "select"]
            .into_iter()
            .find(|s| self.library.contains_key(*s))
            .unwrap_or("title");
        // Leave room for the only directional hints in an unlit room.
        let level = if g.dark() { 0.42 } else { 0.58 };
        self.play(track, level, 0., 1., 0., true, true);
        if self.journey.room != Some(g.stage) {
            self.journey.room = Some(g.stage);
            self.turn = None;
            let key = if escape {
                "amulet"
            } else if boss || court {
                "route_boss"
            } else {
                "route_step"
            };
            self.once(key, if escape { 0.8 } else { 0.63 }, 0.);
            if v["cage"].is_object() {
                self.once("cage_shift", 0.78, direction(&v["cage"]["side"]));
            } else if !escape {
                // A single audible greeting, even when an entire wave spawns.
                if let Some(u) = g
                    .units
                    .iter()
                    .enumerate()
                    .skip(g.seats)
                    .find(|(i, u)| u.alive() && !u.passive && visible(g, *i) && !anonymous(g, *i))
                    .map(|(_, u)| u)
                {
                    self.play(
                        &format!("{}_call", u.kind),
                        0.40,
                        pan(u.x),
                        pitch(u),
                        0.,
                        false,
                        false,
                    );
                }
            }
        }
        false
    }

    fn latch(&mut self, e: &Value, v: &Value) {
        let key = if e["lit"] == true {
            "cage_lock"
        } else {
            "cage_shift"
        };
        self.once(key, 0.78, direction(&v["cage"]["side"]));
    }

    // No unison swell for a crowd. A wave produces at most a pair of steps
    // per side, with different samples on the left and right.
    fn footsteps(&mut self, sounds: &Value) {
        let Some(list) = sounds.as_array() else {
            return;
        };
        for sign in [-1, 1] {
            if let Some(side) = list.iter().find(|s| s.as_i64() == Some(sign)) {
                let key = if self.journey.stride == (sign < 0) {
                    "dark_step_a"
                } else {
                    "dark_step_b"
                };
                self.once(key, 0.78, direction(side));
            }
        }
        self.journey.stride = !self.journey.stride;
    }

    fn swings(&mut self, s: &Playback, pan: impl Fn(f64) -> f32, speed: f64) {
        let g = &s.before;
        let first = !self.was_playing;
        let crossed = |t: f64| (first || s.previous + 1e-8 < t) && s.time + 1e-8 >= t;
        let crowd = s.cues.iter().find(|c| c.kind() == "wave_start");
        if let Some(start) = crowd
            && (crossed(start.end + 0.40) || crossed(start.end + 0.72))
            && start.event["attackers"].as_array().is_some_and(|list| {
                list.iter().any(|a| {
                    g.units
                        .iter()
                        .position(|u| u.id == tag(a, "id"))
                        .is_some_and(|i| !visible(g, i))
                })
            })
        {
            self.footsteps(&view(g)["sounds"]);
        }
        for c in &s.cues {
            // The court can react on the shooter's turn. These actions have
            // no independent move event and share the projectile's clock.
            if c.kind() == "court_flip" && crossed(c.end - 0.168) {
                self.once("court_flip", 0.61, pan(c.at[0]));
            }
            if c.kind() == "joker_swap" && crossed(c.end - 24. / 60.) {
                self.once("joker_color_joker_swap_prep", 0.47, pan(c.at[0]));
                self.once(
                    "joker_plain_joker_swap_prep",
                    0.47,
                    pan(crate::timeline::point(&c.event["to"])[0]),
                );
            }
            if matches!(c.kind(), "diamond_glint" | "jack_guard") {
                let Some(u) = public_unit(g, tag(&c.event, "source"))
                    .filter(|u| !u.human())
                    .or_else(|| public_unit(g, c.target()).filter(|u| !u.human()))
                else {
                    continue;
                };
                if crossed(c.end - 0.36) && speed < 2.5 {
                    self.play(
                        &format!("{}_{}_prep", u.kind, c.kind()),
                        0.32,
                        pan(u.x),
                        pitch(u),
                        0.,
                        false,
                        false,
                    );
                }
                if crossed(c.end) {
                    self.play(
                        &format!("{}_{}_cast", u.kind, c.kind()),
                        0.57,
                        pan(u.x),
                        pitch(u),
                        0.,
                        false,
                        false,
                    );
                }
                continue;
            }
            if matches!(c.kind(), "cage_drop" | "cage_swing" | "cage_open") {
                let (windup, lead) = match c.kind() {
                    "cage_drop" => (32., 17.),
                    "cage_swing" => (40., 24.),
                    _ => (32., 0.),
                };
                let side = direction(&view(g)["cage"]["side"]);
                let lit = public_unit(g, tag(&c.event, "source")).is_some();
                if crossed(c.end - windup / 60.) {
                    if lit {
                        self.once(&format!("eclipse_{}_prep", c.kind()), 0.60, side);
                    } else {
                        self.once("cage_shift", 0.67, side);
                    }
                }
                // Align the impact *inside* the chain recording to the clip's
                // release. In fast-forward, scale the lead as well as pitch.
                let rate = speed.clamp(1., 1.7);
                let start = c.end - (lead * speed / rate).min(windup) / 60.;
                if lit && crossed(start) {
                    self.play(
                        &format!("eclipse_{}_cast", c.kind()),
                        0.77,
                        pan(c.at[0]),
                        rate,
                        0.,
                        false,
                        false,
                    );
                }
                continue;
            }
            if c.kind() != "move" {
                continue;
            }
            let source = tag(&c.event, "source");
            let Some(u) = public_unit(g, source) else {
                continue;
            };
            if u.kind == "eclipse" {
                continue;
            }
            let skill = tag(&c.event, "move");
            let hit = s.cues.iter().find(|o| {
                o.end >= c.end
                    && tag(&o.event, "source") == source
                    && (matches!(
                        o.kind(),
                        "damage"
                            | "fire"
                            | "heal"
                            | "shield"
                            | "push"
                            | "steal"
                            | "gaze"
                            | "cage"
                            | "explosion"
                            | "spawn"
                            | "breath"
                            | "fragment"
                    ) || o.kind() == "fill" && o.event["reason"] == skill
                        || o.kind() == skill)
            });
            let Some(hit) = hit else { continue };
            let sound = match u.kind.as_str() {
                "letter_t" | "letter_d" | "letter_z" => crate::actors::motion_id(&u.kind, skill),
                _ => skill,
            };
            let gain = if let Some(w) = crowd {
                let count = w.event["attackers"].as_array().map_or(1, Vec::len);
                0.61 / (count.max(1) as f32).sqrt()
            } else {
                0.66
            };
            let kind = if c.event["wild"] == true {
                s.cues
                    .iter()
                    .find(|e| e.kind() == "joker_wild" && e.event["broken"] == false)
                    .map_or(u.kind.as_str(), |e| tag(&e.event, "form"))
            } else {
                &u.kind
            };
            if s.time < hit.end - 0.8 || s.previous > hit.end {
                continue;
            }
            let prep = format!("{kind}_{sound}_prep");
            let lead = self.library.get(&prep).map_or(0., |clip| {
                (clip.data.len() as f64 * speed / (RATE as f64 * clip.speed * pitch(u))).min(0.8)
            });
            if crossed(hit.end - lead) && speed < 2.5 {
                self.play(&prep, gain * 0.65, pan(u.x), pitch(u), 0., false, false);
            }
            if crossed(hit.end) {
                self.play(
                    &format!("{kind}_{sound}_cast"),
                    gain,
                    pan(u.x),
                    pitch(u),
                    0.,
                    false,
                    false,
                );
            }
        }
    }

    fn school(&mut self, g: &Game, side: f32, preferred: &str) {
        let Some(run) = g.data.expedition.as_deref() else {
            return;
        };
        let schools = crate::theme::schools(g);
        if schools.is_empty() {
            return;
        }
        let Some(gain) = self.journey.contact.gain(self.frames) else {
            return;
        };
        // Cycle accents rather than layering up to four different chords.
        // Each school already has a richer arrangement at tiers two and three.
        let school = if schools.contains(&preferred) {
            preferred
        } else {
            schools[self.journey.accent % schools.len()]
        };
        let tier = run.school_counts[school].min(3);
        self.journey.accent = self.journey.accent.wrapping_add(1);
        self.once(&format!("hit_{school}_{tier}"), gain * 0.65, side);
    }

    fn flight_sound(&mut self, s: &Playback, pan: impl Fn(f64) -> f32) {
        // A flare has a single trajectory and no ordinary shot or dive cue.
        if s.cues.iter().any(|c| c.kind() == "flare") {
            if let Some(p) = s.motion.paths.first()
                && let Some((pos, _)) = crate::lens::flight(p, s.time)
                && let Some(voice) = self
                    .voices
                    .iter_mut()
                    .rev()
                    .find(|v| v.key == "flare_launch")
            {
                voice.pan = pan(pos.x as f64);
            }
            return;
        }
        if !s.before.actor().human() {
            return;
        }
        for path in &s.motion.paths {
            let Some((pos, false)) = crate::lens::flight(path, s.time) else {
                continue;
            };
            let Some((ahead, _)) = crate::lens::flight(path, s.time + DT) else {
                continue;
            };
            let speed = (ahead - pos).length() as f64 / DT;
            self.continuous(
                "fly",
                if s.motion.plane { 0.15 } else { 0.24 },
                (0.78 + speed * 0.036).clamp(0.78, 1.45),
                pan(pos.x as f64),
            );
            break;
        }
    }

    pub(super) fn journey_action(
        &mut self,
        s: &Playback,
        h: &Hud,
        pan: impl Fn(f64) -> f32 + Copy,
    ) {
        let g = &s.before;
        let player = g.current < g.seats;
        if !player
            || g.data
                .expedition
                .as_deref()
                .is_some_and(|e| e.theme == "suits")
        {
            self.swings(s, pan, s.rate * if h.fast { 3. } else { 1. });
        }
        let id = (g.action_id, s.next);
        if self.last_id != Some(id) {
            self.last_id = Some(id);
            for c in &s.cues[s.begin..s.next] {
                let e = &c.event;
                let side = pan(c.at[0]);
                // Unrevealed monsters never give away their position by sound.
                let speaker = e["source"].as_str().or_else(|| e["target"].as_str());
                let audible = !g.dark() || speaker.is_some_and(|id| public_unit(g, id).is_some());
                if audible {
                    if let Some(key) = field_cue(e) {
                        self.once(key, 0.56, side);
                    } else if c.kind() == "float"
                        && g.units.iter().any(|u| {
                            u.id == c.target() && u.status("hoist") > 0 && c.at[1] > c.from()[1]
                        })
                    {
                        self.once("hoist_rise", 0.57, side);
                    }
                }
                match c.kind() {
                    "wave_start" => self.once("route_wave", 0.63, 0.),
                    "flare" => {
                        let speed = s.rate * if h.fast { 3. } else { 1. };
                        let air =
                            s.motion.paths.first().map_or(0., |p| {
                                p.points.len().saturating_sub(1) as f64 * DT / speed
                            });
                        let rate = self.library.get("flare_launch").map_or(1., |clip| {
                            (clip.data.len() as f64 / (RATE as f64 * clip.speed * air.max(0.1)))
                                .clamp(0.78, 1.45)
                        });
                        self.play("flare_launch", 0.69, side, rate, 0., false, false);
                    }
                    "flare_light" => self.once("flare_glow", 0.63, side),
                    "cage_shift" => self.once("cage_shift", 0.80, direction(&e["side"])),
                    "cage_lock" => self.latch(e, &view(g)),
                    "cage_free" => self.once("cage_free", 0.7, side),
                    "amulet" => self.once("amulet", 0.74, side),
                    "boss_break" => self.once("route_boss", 0.60, 0.),
                    "pip_drop" => {
                        if let Some(scale) = self.journey.pip.gain(self.frames) {
                            let index = e["pips"].as_u64().unwrap_or_default() % 4;
                            self.play(
                                "card_pip",
                                scale * 0.62,
                                side,
                                0.94 + 0.04 * index as f64,
                                0.,
                                false,
                                false,
                            );
                        }
                    }
                    "joker_swap" => {
                        self.once("joker_color_joker_swap_cast", 0.53, side);
                        self.once(
                            "joker_plain_joker_swap_cast",
                            0.53,
                            pan(crate::timeline::point(&e["to"])[0]),
                        );
                    }
                    "joker_last" => {
                        let key = if e["burst"] == true {
                            "joker_color_joker_last_cast"
                        } else {
                            "joker_color_joker_last_prep"
                        };
                        self.once(key, 0.75, side);
                    }
                    "mark_burst" => {
                        if let Some(gain) = self.journey.mark.gain(self.frames) {
                            let side = if public_unit(g, c.target()).is_some() {
                                side
                            } else {
                                0.
                            };
                            self.once("route_mark", 0.70 * gain, side);
                        }
                    }
                    "fire" if player => {
                        if let Some(gain) = self.journey.shot.gain(self.frames) {
                            self.once(
                                &format!("shoot_{}", h.members[g.current]),
                                0.74 * gain,
                                side,
                            );
                        }
                    }
                    "takeoff" => self.once("plane", 0.64, side),
                    "land" => self.once(if s.no_landing() { "back" } else { "land" }, 0.56, side),
                    "pickup" => self.once("collect", 0.55, side),
                    "box" => self.once("drop", 0.42, side),
                    "explosion" => {
                        let Some(gain) = self.journey.ground.gain(self.frames) else {
                            continue;
                        };
                        let key = match tag(e, "ammo") {
                            "ice" => "ice",
                            "heal" => "heal",
                            _ if s.cues.iter().any(|o| {
                                o.end == c.end
                                    && o.kind() == "impact"
                                    && o.event["what"] == "tile"
                                    && o.at == c.at
                            }) && !s
                                .cues
                                .iter()
                                .any(|o| o.end == c.end && o.kind() == "dig" && o.at == c.at) =>
                            {
                                "stone"
                            }
                            _ => "earth",
                        };
                        self.once(key, 0.55 * gain, side);
                    }
                    "damage" | "heal" | "down" | "spawn" => {
                        let Some(u) = public_unit(g, c.target()) else {
                            // A public impact can carry the player's own chord.
                            // It cannot disclose the target's position or kind.
                            if player
                                && c.kind() == "damage"
                                && let Some(flash) = s.cues[..s.next]
                                    .iter()
                                    .rev()
                                    .find(|o| o.end == c.end && o.kind() == "explosion")
                            {
                                self.school(g, pan(flash.at[0]), "");
                            }
                            continue;
                        };
                        if u.human() {
                            if c.kind() == "damage" {
                                self.once("hit", 0.53, side);
                            } else if player && c.kind() == "heal" {
                                self.school(g, side, "heal");
                            }
                            continue;
                        }
                        if player && c.kind() == "damage" {
                            let key = if s.motion.plane { "flight" } else { "" };
                            self.school(g, side, key);
                        }
                        let (suffix, gain) = match c.kind() {
                            "damage" => ("hit", 0.33),
                            "down" => ("down", 0.54),
                            "spawn" => ("call", 0.46),
                            _ => continue,
                        };
                        if e["cause"] == "split" || e["cause"] == "joker_last" {
                            continue;
                        }
                        let gate = if suffix == "down" {
                            &mut self.journey.down
                        } else {
                            &mut self.journey.voice
                        };
                        if let Some(scale) = gate.gain(self.frames) {
                            self.play(
                                &format!("{}_{suffix}", u.kind),
                                gain * scale,
                                side,
                                pitch(u),
                                0.,
                                false,
                                false,
                            );
                        }
                    }
                    _ => {
                        if let Some(key) = card_cue(e) {
                            self.once(
                                key,
                                0.58,
                                if matches!(c.kind(), "boss_rule" | "boss_practice") {
                                    0.
                                } else {
                                    side
                                },
                            );
                        }
                    }
                }
            }
        }
        self.flight_sound(s, pan);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Keep tests independent of the output device and installed sample bank.
    fn bank(keys: &[&str]) -> Mixer {
        let mut m = Mixer::default();
        let data = Arc::new(vec![[0.2; 2]; RATE as usize]);
        for &key in keys {
            m.library.insert(
                key.into(),
                Clip {
                    data: Arc::clone(&data),
                    speed: 1.,
                },
            );
        }
        m
    }

    #[test]
    fn dense_impacts_follow_the_sample_clock_and_rotate_acquired_schools() {
        let _ = crate::tests::duel();
        let data = ddt_core::Data::expedition(19, "letters", &[]).unwrap();
        let mut g = Game::new(data, false, 1, 19);
        let run = g.data.expedition.as_deref_mut().unwrap();
        run.schools = vec!["dig".into(), "heal".into(), "blast".into()];
        run.school_counts.clear();
        run.school_counts.insert("dig".into(), 1);
        run.school_counts.insert("blast".into(), 7);
        let mut m = bank(&["hit_dig_1", "hit_blast_3"]);
        for _ in 0..15 {
            m.school(&g, 0., "");
        }
        assert_eq!(m.voices.len(), 1);
        assert_eq!(m.voices[0].key, "hit_dig_1");
        let gain = m.voices[0].gain;
        m.mix(RATE as usize * 60 / 1000 - 1, [1.; 3]);
        m.school(&g, 0., "");
        assert_eq!(m.voices.len(), 1);
        m.mix(1, [1.; 3]);
        m.school(&g, 0., "");
        assert_eq!(m.voices[1].key, "hit_blast_3");
        assert_eq!(m.voices[1].gain, gain / 2.);
        m.mix(RATE as usize / 4, [1.; 3]);
        m.school(&g, 0., "");
        assert_eq!(m.voices[2].gain, gain);
    }

    #[test]
    fn a_dark_crowd_has_no_per_monster_voice_or_exact_position() {
        let mut m = bank(&["dark_step_a", "dark_step_b"]);
        m.footsteps(&json!([-1, -1, -1, 1, 1]));
        assert_eq!(m.voices.len(), 2);
        assert_eq!(m.voices[0].pan, -0.82);
        assert_eq!(m.voices[1].pan, 0.82);
        let first = m.voices[0].key.clone();
        m.voices.clear();
        m.footsteps(&json!([-1, 0, 12]));
        assert_eq!(m.voices.len(), 1);
        assert_ne!(m.voices[0].key, first);
        let left = m.mix(1, [1.; 3]);
        assert!(left[0] > 2 * left[1]);
        m.voices.clear();
        m.footsteps(&json!([1]));
        let right = m.mix(1, [1.; 3]);
        assert_eq!(right, [left[1], left[0]]);
    }

    #[test]
    fn dedication_flushes_music_and_pending_effects_even_on_a_pause() {
        let g = crate::tests::duel();
        let mut c = Client::new(g.r());
        let mut m = bank(&["expedition", "escape", "exit_stair", "win", "back"]);
        c.menu.page = crate::Page::Expedition;
        m.events(&c);
        assert_eq!(m.voices[0].key, "expedition");
        m.music("escape");
        m.once("exit_stair", 0.8, 0.);
        m.play("win", 0.8, 0., 1., 0.1, false, false);
        c.h.tribute = 3.;
        c.h.paused = true;
        m.events(&c);
        assert!(m.voices.is_empty());
        assert!(m.mix(RATE as usize / 4, [1.; 3]).iter().all(|&x| x == 0));
    }

    #[test]
    fn free_flare_tracks_the_actual_path_until_light_and_never_fires_a_cannon() {
        let _ = crate::tests::duel();
        let data = ddt_core::Data::expedition(93, "letters", &[]).unwrap();
        let mut g = Game::new(data, false, 1, 93);
        g.current = 0;
        let h = Hud::new(g.r(), 0);
        let mut after = g.clone();
        after.motion.paths = vec![ddt_core::Path {
            delay: 0,
            points: (0..=60).map(|i| [i as f64 / 60., 3.]).collect(),
            impact: false,
        }];
        after.events = vec![json!({
            "kind":"flare", "tick":0, "at":[0.,3.], "source":"p0",
            "points":after.motion.paths[0].points
        })];
        let mut s = Playback::from_action(g, &after, 1., false);
        let mut m = bank(&["flare_launch", "flare_glow", "shoot_post", "fly", "dive"]);
        let pan = |x: f64| x as f32 - 0.5;
        m.journey_action(&s, &h, pan);
        assert_eq!(m.voices.len(), 1);
        assert_eq!(m.voices[0].key, "flare_launch");
        assert!(m.voices[0].pan < 0.);
        s.advance(0.375, &after);
        m.journey_action(&s, &h, pan);
        assert_eq!(m.voices.len(), 1);
        assert!(m.voices[0].pan > 0.);
        s.advance(0.125, &after);
        m.journey_action(&s, &h, pan);
        assert_eq!(m.voices.len(), 2);
        assert_eq!(m.voices[1].key, "flare_glow");
        assert_eq!(m.voices[1].pan, 0.5);
    }

    #[test]
    fn rule_cues_follow_the_revealed_rule_and_the_sign_of_the_bonus() {
        let _ = crate::tests::duel();
        let mut keys = std::collections::BTreeSet::new();
        for rule in [
            "tether",
            "fury",
            "brood",
            "rime",
            "duet",
            "reprisal",
            "plates",
            "fuse",
            "ring_guard",
            "floor_raid",
            "hoist",
            "dazzle",
            "wisps",
        ] {
            let key = card_cue(&json!({"kind":"boss_rule", "rule":rule}))
                .unwrap()
                .to_owned();
            assert_eq!(
                card_cue(&json!({"kind":"boss_practice", "rule":rule})),
                Some(key.as_str())
            );
            assert!(voxel::assets().join(format!("sound/{key}.wav")).is_file());
            assert!(keys.insert(key));
        }
        for (percent, key) in [
            (20, Some("boss_volley_gain")),
            (-35, Some("boss_volley_loss")),
            (0, None),
        ] {
            assert_eq!(
                field_cue(&json!({"kind":"boss_volley", "percent":percent})),
                key
            );
        }
        assert_eq!(
            field_cue(&json!({"kind":"status", "status":"plates", "value":0})),
            Some("plates_break")
        );
        assert_eq!(
            field_cue(&json!({"kind":"status", "status":"plates", "value":1})),
            None
        );
    }

    #[test]
    fn route_and_table_prompts_match_the_published_keys() {
        assert_eq!(prompt("card"), "route_level");
        assert_eq!(prompt("rest"), "route_camp");
        assert_eq!(prompt("relic"), "route_relic");
        assert_eq!(prompt("event"), "route_event");
        assert_eq!(
            card_cue(&json!({"kind":"card_collapse"})),
            Some("cardhouse")
        );
        assert_eq!(card_cue(&json!({"kind":"court_spawn"})), Some("card_deal"));
        assert_eq!(card_cue(&json!({"kind":"hand_collect"})), Some("card_keep"));
        assert_eq!(
            card_cue(&json!({"kind":"hand_discard"})),
            Some("card_discard")
        );
        assert_eq!(
            card_cue(&json!({"kind":"hand_flush_heart"})),
            Some("hand_flush_heart")
        );
    }
}
