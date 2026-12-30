//! Apply a resolved action once, at the presentation clock. The authoritative
//! snapshot stays with the session and is also the destination on a skip.
mod orchard;
mod wave;
use crate::*;
use serde_json::Value;

pub fn point(v: &Value) -> Point {
    [
        v[0].as_f64().unwrap_or_default(),
        v[1].as_f64().unwrap_or_default(),
    ]
}
fn time(e: &Value) -> f64 {
    e["tick"].as_u64().unwrap_or(0) as f64 * DT
}
pub fn tag<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

pub struct Cue {
    pub at: Point,
    pub facing: Option<Facing>,
    pub start: f64,
    pub end: f64,
    pub event: Value,
}
impl Cue {
    pub fn kind(&self) -> &str {
        tag(&self.event, "kind")
    }
    pub fn target(&self) -> &str {
        tag(&self.event, "target")
    }
    pub fn strikes_scales(&self, u: &Unit) -> bool {
        if u.kind != "drake" || self.kind() != "damage" || u.weak[0] >= 1. || u.tired > 1. {
            return false;
        }
        let p = point(&self.event["impact"]);
        p[1] < self.at[1] + u.height
            && (p[0] - self.at[0]) * self.facing.unwrap_or(u.facing).sign() >= 0.
    }
    pub fn blooms(&self, u: &Unit) -> bool {
        self.kind() == "heal"
            && u.kind == "sprout"
            && self.event["hp"] == u.hp_max
            && self.event["value"].as_i64().unwrap_or(0) > 0
    }
    pub fn from(&self) -> Point {
        point(&self.event["from"])
    }
}
// Colour crosses the felt first, then the two bodies cross in the air.
pub(crate) const INK_FLIGHT: f32 = 0.30;
pub(crate) const JOKER_CROSS: f32 = 0.56;
pub(crate) const DECK_BURST: f32 = 1.35;

pub struct Playback {
    pub before: Game,
    pub motion: Motion,
    pub cues: Vec<Cue>,
    pub time: f64,
    pub duration: f64,
    pub clock: f64,

    pub rate: f64,
    pub next: usize,
    pub begin: usize,
    pub stop: f64,
    pub previous: f64,
    pub attack: Option<actors::Attack>,
    pub auto_draw: f64,
    pub finish: Option<(f64, Point)>,
    pub lost_plane: bool,
}
impl Playback {
    pub fn from_action(mut before: Game, after: &Game, rate: f64, automated: bool) -> Self {
        let mut motion = Motion::default();
        let mut cues = Vec::<Cue>::new();
        let mut seen = 0.;
        let mut directions: std::collections::HashMap<_, _> = before
            .units
            .iter()
            .map(|u| (u.id.clone(), u.facing))
            .collect();
        for e in &after.events {
            let end = time(e);
            let at = point(&e["at"]);
            let kind = tag(e, "kind");
            if kind == "stage" {
                break;
            }
            let id = e["shot"].as_u64().unwrap_or_default() as usize;
            match kind {
                "flare" => {
                    motion.paths.clone_from(&after.motion.paths);
                    if let Some(p) = motion.paths.first() {
                        seen = f64::max(
                            seen,
                            (p.delay + p.points.len().saturating_sub(1)) as f64 * DT,
                        );
                    }
                }
                "fire" | "takeoff" => {
                    motion.plane = kind == "takeoff";
                    if motion.paths.len() <= id {
                        motion.paths.resize_with(id + 1, Path::default);
                    }
                    motion.paths[id] = Path {
                        delay: e["tick"].as_u64().unwrap_or_default() as usize,
                        points: vec![at],
                        impact: false,
                    };
                }
                "flight" => {
                    if let Some(path) = motion.paths.get_mut(id) {
                        path.points.push(at);
                    }
                    continue;
                }
                "explosion" => {
                    if let Some(p) = motion.paths.get_mut(id) {
                        p.impact = true
                    }
                }
                _ => (),
            }
            // A collapse starts at a tile index, not a simulation tick.
            let start = if kind == "card_collapse" {
                end
            } else {
                e["start"].as_u64().map(|v| v as f64 * DT).unwrap_or(end)
            };
            seen = f64::max(seen, end);
            // A turn after a volley must not move the weak point for earlier hits.
            let target = tag(e, "target");
            if matches!(kind, "walk" | "face" | "float" | "teleport")
                && let Ok(face) = serde_json::from_value(e["facing"].clone())
            {
                directions.insert(target.to_owned(), face);
            }
            cues.push(Cue {
                facing: directions.get(target).copied(),
                at,
                start,
                end,
                event: e.clone(),
            });
        }
        if before.map().surface == "kiln" {
            kiln_signals(&before, after, &mut cues);
        }
        let trip = before.data.expedition.is_some();
        let wave = trip && wave::arrange(&mut cues, &mut motion, seen);
        let flare = trip && cues.iter().any(|c| c.kind() == "flare");
        if flare {
            let end = motion.paths.first().map_or(0., |p| {
                (p.delay + p.points.len().saturating_sub(1)) as f64 * DT
            });
            let mut landing = serde_json::json!({"kind":"flare_light"});
            landing["target"] = serde_json::Value::String(before.actor().id.clone());
            cues.push(Cue {
                start: end,
                end,
                at: motion
                    .paths
                    .first()
                    .and_then(|p| p.points.last())
                    .copied()
                    .unwrap_or_default(),
                facing: None,
                event: landing,
            });
            cues.sort_by(|a, b| a.end.total_cmp(&b.end));
        }
        let reaction = if before.retries() && !trip {
            orchard::fit(&before, &mut cues, &mut seen)
        } else {
            0.
        };
        before.events.clear();
        before.motion = Default::default();
        let auto_draw: f64 =
            if automated && before.actor().human() && !motion.paths.is_empty() && !flare {
                if trip { 0.22 } else { 0.48 }
            } else {
                0.
            };
        let intro = if !before.actor().human() {
            0.55
        } else if before.actor().status("stone") > 0 {
            0.66
        } else if cues.iter().any(|c| {
            c.end < 0.20
                && (c.kind() == "reveal" || c.kind() == "status" && c.event["status"] == "trapped")
        }) {
            auto_draw.max(0.21)
        } else {
            auto_draw
        };
        let tail: f64 = if !motion.paths.is_empty() || cues.iter().any(|c| c.kind() == "dig") {
            1.05
        } else {
            0.42
        };
        let tail = if cues.iter().any(|c| c.kind() == "clear") {
            if before.map().surface == "tower"
                && before.stage + 1 < before.data.dungeon.stages.len()
            {
                3.29
            } else {
                2.26
            }
        } else if cues.iter().any(|c| {
            matches!(
                c.kind(),
                "down" | "reveal" | "escape" | "steal" | "recover" | "gaze" | "chime" | "pickup"
            )
        }) {
            1.36
        } else if cues.iter().any(|c| {
            matches!(c.kind(), "thaw" | "release" | "cage") || c.event["status"] == "trapped"
        }) {
            0.67
        } else if !motion.paths.is_empty() || tail > 0.5 {
            tail
        } else if cues.iter().any(|c| c.kind() == "clock_tick") {
            0.18
        } else if before.actor().human() {
            0.06
        } else {
            tail
        };
        let intro = if wave || flare {
            0.
        } else {
            intro.max(reaction)
        };
        let tail = if before.retries()
            && cues
                .iter()
                .any(|c| matches!(c.kind(), "checkpoint" | "reach" | "revive" | "trap"))
        {
            tail.max(0.82)
        } else if before.retries()
            && cues.iter().any(|c| {
                c.kind() == "walk"
                    && before
                        .units
                        .iter()
                        .any(|u| u.kind == "door" && u.id == c.target())
            })
        {
            tail.max(0.45)
        } else {
            tail
        };
        // An out-of-bounds plane downs its rider without updating the rule
        // position. The cutaway follows the last observed flight sample.
        // Leave the events in the tape and in the resolved game untouched.
        let lost_plane = before.duel
            && motion.plane
            && after.result.is_some()
            && cues
                .iter()
                .any(|c| c.kind() == "land" && c.event["out"] == true);
        if lost_plane && let Some(end) = motion.paths.first().and_then(|p| p.points.last()) {
            for c in &mut cues {
                if c.target() == before.actor().id && matches!(c.kind(), "land" | "down") {
                    c.at = *end;
                }
            }
        }
        let finish = if before.duel && after.result.is_some() {
            cues.iter()
                .rev()
                .find(|c| c.kind() == "down")
                .or_else(|| {
                    cues.iter()
                        .rev()
                        .find(|c| matches!(c.kind(), "damage" | "explosion"))
                })
                .map(|c| (c.end, c.at))
        } else {
            None
        };
        let duration = if wave {
            2.95
        } else if flare {
            seen + 0.15
        } else if trip && before.actor().human() {
            let transition = cues
                .iter()
                .any(|e| matches!(e.kind(), "escape" | "clear" | "loss" | "cage_shift"));
            seen + if transition { 0.84 } else { tail.min(0.48) }
        } else {
            seen + tail
        };
        let duration = if trip && before.map().name == "last_laugh" && !wave {
            cues.iter().fold(duration, |end, c| {
                let tail = match c.kind() {
                    "joker_swap" => INK_FLIGHT + JOKER_CROSS + 0.06,
                    "joker_last" if c.event["burst"] == true => DECK_BURST + 0.08,
                    _ => return end,
                };
                end.max(c.end + f64::from(tail))
            })
        } else {
            duration
        };
        // A free light never takes longer than a second, even on a long lob.
        let rate = if flare {
            rate * (duration / 0.85).max(1.)
        } else {
            rate
        };
        let mut play = Self {
            before,
            motion,
            cues,
            time: -intro,
            duration,
            clock: 0.,
            rate,
            next: 0,
            begin: 0,
            stop: 0.,
            previous: -intro,
            attack: None,
            auto_draw,
            finish,
            lost_plane,
        };
        play.advance(0., after);
        play
    }
    pub fn advance(&mut self, dt: f64, after: &Game) {
        self.previous = self.time;
        self.begin = self.next;
        // Slow the event clock, never individual paths or rule events.
        // At high spectator speeds keep the contact readable.
        let mut step = dt * self.rate;
        if let Some((at, _)) = self.finish {
            let distance = (self.time - at).abs();
            let k = ((0.52 - distance) / 0.23).clamp(0., 1.);
            let slow = 0.42 * self.rate.sqrt();
            step = dt * (self.rate + (slow - self.rate) * k * k * (3. - 2. * k));
        }
        self.clock += step;
        if self.stop > 0. {
            let used = step.min(self.stop);
            step -= used;
            self.stop -= used;
        }
        if self.before.retries() && self.before.map().name == "gate" {
            step = orchard::step(self, step);
        }
        let to = self.time + step;
        self.time = to;
        while let Some(c) = self.cues.get(self.next) {
            if c.end > self.time + 1e-8 {
                break;
            }
            if c.kind() == "explosion"
                && self.before.data.expedition.is_none()
                && !matches!(tag(&c.event, "ammo"), "barrage" | "fruit_up" | "fruit_down")
                && self.stop <= 0.
            {
                let hold = 0.045;
                self.stop = (hold - (self.time - c.end)).max(0.);
                self.time = c.end + (self.time - c.end - hold).max(0.);
            }
            apply(&mut self.before, c, after);
            self.next += 1;
        }
        // The rules resolve the wave and reload the pans on the same tick.
        // Keep the balance visible through the splash. The next action opens
        // on the real reset weights, including after a skip.
        if self.before.map().name == "harbor_balance"
            && let Some(n) = self.cues[self.begin..self.next]
                .iter()
                .find(|e| e.kind() == "ballast_even")
                .and_then(|e| e.event["ballast"].as_i64())
        {
            for u in self
                .before
                .units
                .iter_mut()
                .filter(|u| u.kind == "tide_pan")
            {
                u.statuses.insert("ballast".into(), n);
                u.statuses.remove("light_pan");
            }
        }
        if self.next != self.begin && self.before.data.expedition.is_some() {
            crate::expedition::invalidate();
        }
        // Route endpoints are sparse for a single fall or jump and dense
        // under simultaneous fire. Never integrate an extra step.
        for c in &self.cues[self.next..] {
            if self.time < c.start || c.end <= c.start {
                continue;
            }
            if c.rescue() {
                if let Some(u) = self.before.units.iter_mut().find(|u| u.id == c.target()) {
                    [u.x, u.y] = c.recall_at(self.time);
                }
                continue;
            }
            if !matches!(
                c.kind(),
                "walk" | "float" | "fall" | "jump" | "push" | "wisp_drift"
            ) {
                continue;
            }
            let t = ((self.time - c.start) / (c.end - c.start)).clamp(0., 1.);
            let from = c.from();
            let amount = if c.kind() == "fall" && c.end - c.start > DT * 1.5 {
                t * t
            } else {
                t
            };
            let mut p = from;
            for i in 0..2 {
                p[i] += (c.at[i] - from[i]) * amount;
            }
            if c.kind() == "jump"
                && self
                    .before
                    .units
                    .iter()
                    .any(|u| u.id == c.target() && u.kind.starts_with("fruit_"))
            {
                p[1] = from[1] + (c.at[1] - from[1]) * t * t;
            } else if c.kind() == "wisp_drift" {
                p[1] += 0.33 * (std::f64::consts::PI * t).sin();
            } else if c.kind() == "jump" {
                p[1] += 4. * t * (1. - t) * (1.1 + 0.15 * (c.at[0] - from[0]).abs()).min(2.7);
            }
            if let Some(u) = self.before.units.iter_mut().find(|u| u.id == c.target()) {
                [u.x, u.y] = p;
            }
        }
        if self.motion.plane
            && let Some(path) = self.motion.paths.first()
            && let Some((p, done)) = lens::flight(path, self.time)
            && (!done || self.orchard_airborne())
        {
            let i = self.before.current;
            self.before.units[i].x = p.x as f64;
            self.before.units[i].y = p.y as f64;
        }
    }
    /// Hold the struck side through the flash, then swing toward the shooter.
    /// Damage and the next turn already use the resolved simulation values.
    pub fn swivel(&self, u: &ddt_core::Unit) -> Option<(Facing, f32)> {
        if u.kind != "captain" || !self.before.actor().human() || !u.alive() {
            return None;
        }
        let age = self.latest("face", &u.id)?;
        if age >= 0.865 {
            return None;
        }
        let was = self.cues[..self.next]
            .iter()
            .rev()
            .find(|v| v.kind() == "damage" && v.target() == u.id)?
            .facing?;
        if was == u.facing {
            return None;
        }
        let t = ((age - 0.48) / 0.385).clamp(0., 1.);
        Some((was, t * t * (3. - 2. * t)))
    }
    pub fn crossing(&self) -> Option<(&Cue, f32)> {
        if self.before.map().name != "last_laugh" {
            return None;
        }
        let cue = self.recent().find(|c| c.kind() == "joker_swap")?;
        let age = self.elapsed(cue);
        (age < INK_FLIGHT + JOKER_CROSS).then_some((cue, age))
    }
    pub fn deck_burst(&self) -> bool {
        self.before.map().name == "last_laugh"
            && self.cues[..self.next]
                .iter()
                .rev()
                .any(|c| c.kind() == "joker_last" && c.event["burst"] == true)
    }
    pub fn ascent(&self) -> Option<f32> {
        let g = &self.before;
        if g.map().surface != "tower" || g.stage + 1 >= g.data.dungeon.stages.len() {
            return None;
        }
        let k = ((self.latest("clear", "")? - 1.68) / 1.51).clamp(0., 1.);
        Some(k * k * (3. - 2. * k))
    }
    pub fn elapsed(&self, c: &Cue) -> f32 {
        (self.time - c.end).max(0.) as f32
    }
    pub fn latest(&self, kind: &str, target: &str) -> Option<f32> {
        self.cues[..self.next]
            .iter()
            .rev()
            .find(|c| c.kind() == kind && (target.is_empty() || c.target() == target))
            .map(|c| self.elapsed(c))
    }
    pub fn moving(&self, id: &str) -> Option<&Cue> {
        self.cues[self.next..]
            .iter()
            .find(|c| c.start <= self.time && c.start < c.end && c.target() == id)
    }
    pub fn recent(&self) -> impl Iterator<Item = &Cue> {
        self.cues[..self.next]
            .iter()
            .rev()
            .take_while(|c| self.time - c.end < 1.35)
    }
    pub fn fire(&self, shot: usize) -> Option<&Cue> {
        self.cues
            .iter()
            .find(|e| e.kind() == "fire" && e.event["shot"].as_u64() == Some(shot as u64))
    }
    pub fn departed(&self) -> bool {
        self.lost_plane && self.finish.is_some_and(|(at, _)| self.time + 1e-8 >= at)
    }
    pub fn flying(&self) -> bool {
        if self.orchard_airborne() {
            return true;
        }
        self.motion.plane
            && self
                .motion
                .paths
                .first()
                .is_some_and(|p| lens::flight(p, self.time).is_some_and(|(_, done)| !done))
    }
}
// The rule book counts resisted shots, but only a status change or a
// damaging impact has a position and time. Annotate those presentation
// cues without changing the recorded events or the resulting game.
fn kiln_signals(g: &Game, after: &Game, cues: &mut [Cue]) {
    let changed = |id: &str| after.counts.get(id) > g.counts.get(id);
    let mut dry = changed("glaze_dry");
    let mut missed = changed("stoke_miss");
    let mut dim = changed("wick_dim");
    let mut refilled = changed("glaze_refill");
    for c in cues {
        let Some(u) = g.units.iter().find(|u| u.id == c.target()) else {
            continue;
        };
        let signal = match c.kind() {
            "status" => match tag(&c.event, "status") {
                "wick" if c.event["value"] == 1 => "kiln_wick",
                "glaze" if c.event["value"] == u.value("glaze_max") && refilled => {
                    refilled = false;
                    "kiln_glaze"
                }
                "glaze" => "kiln_spend",
                "stoke" => "kiln_stoke",
                _ => continue,
            },
            "damage" if u.kind == "bisque_elephant" && dry => {
                dry = false;
                "kiln_empty"
            }
            "damage" if u.kind == "kiln_maw" && missed => {
                missed = false;
                "kiln_miss"
            }
            "damage" if dim && u.kind.starts_with("wick_") && u.status("wick") == 0 => {
                dim = false;
                "kiln_dim"
            }
            _ => continue,
        };
        c.event["signal"] = signal.into();
    }
}

fn apply(g: &mut Game, c: &Cue, after: &Game) {
    let e = &c.event;
    let target = c.target();
    let field = |k: &str| e[k].as_i64().unwrap_or_default() as i32;
    match c.kind() {
        "joker_splash" => {
            for u in &mut g.units {
                if matches!(u.kind.as_str(), "joker_color" | "joker_plain") {
                    u.hp = field("shared_hp").clamp(0, u.hp_max);
                }
            }
        }
        "court_flip" | "court_spawn" => {
            if let Some(u) = g.units.iter_mut().find(|u| {
                u.id == if target.is_empty() {
                    tag(e, "source")
                } else {
                    target
                }
            }) && let Ok(facing) = serde_json::from_value(e["facing"].clone())
            {
                u.facing = facing;
            }
        }
        "flare_light" | "ore_light" | "flash" if g.stage == after.stage => {
            if let (Some(from), Some(to)) = (&mut g.data.expedition, &after.data.expedition) {
                from.lights.clone_from(&to.lights)
            }
        }
        "amulet" => {
            if let Some(run) = g.data.expedition.as_deref_mut() {
                run.carrier = tag(e, "carrier").into()
            }
        }
        "cage_shift" => {
            if let Some(cage) = g.units.iter_mut().find(|u| u.kind == "eclipse") {
                [cage.x, cage.y] = c.at;
            }
        }
        "experience" => {
            if let Some(run) = g.data.expedition.as_deref_mut() {
                run.xp = field("xp") as i64;
                run.level = field("level") as i64;
            }
        }
        "dig" | "fill" => {
            for v in e["cells"].as_array().into_iter().flatten() {
                let x = v[0].as_u64().unwrap_or_default() as usize;
                let y = v[1].as_u64().unwrap_or_default() as usize;
                if let Some(t) = g.ground.tiles.get_mut(y * g.ground.width + x) {
                    *t = v[3].as_u64().unwrap_or_default() as u8;
                }
            }
        }
        "move" | "intent" | "shadow" => {
            if let Some(u) = g.units.iter_mut().find(|u| u.id == tag(e, "source")) {
                if c.kind() == "move" {
                    match tag(e, "move") {
                        "charge_light" => u.charging = true,
                        "release" => u.charging = false,
                        _ => (),
                    }
                } else {
                    if let Some(points) = e["shadows"].as_array() {
                        u.shadows = points.iter().map(point).collect();
                    }
                    if c.kind() == "shadow" && u.kind == "heart" {
                        let lock = if u.shadows.is_empty() {
                            0
                        } else {
                            target
                                .strip_prefix('p')
                                .and_then(|s| s.parse::<i64>().ok())
                                .map_or(0, |n| n + 1)
                        };
                        u.counters.insert("barrage_target".into(), lock);
                    }
                    if c.kind() == "intent" {
                        u.next_move = tag(e, "move").into();
                        u.next_value = field("value");
                        u.next_count = e["count"].as_u64().unwrap_or(1) as _;
                    }
                }
            }
        }
        "spawn" => {
            if !g.units.iter().any(|u| u.id == target)
                && after.stage == g.stage
                && let Some(u) = after.units.iter().find(|u| u.id == target)
            {
                g.units.push(u.clone())
            }
        }
        "clock_tick" if tag(e, "action") == "item" && after.stage == g.stage => {
            if let Some(u) = g.units.iter_mut().find(|u| u.id == tag(e, "source"))
                && let Some(end) = after.units.iter().find(|v| v.id == u.id)
            {
                u.items.clone_from(&end.items);
                u.stamina = end.stamina;
            }
        }
        "steal" | "recover" if after.stage == g.stage => {
            for u in g
                .units
                .iter_mut()
                .filter(|u| u.id == target || u.id == tag(e, "source"))
            {
                let Some(end) = after.units.iter().find(|x| x.id == u.id) else {
                    continue;
                };
                u.stolen.clone_from(&end.stolen);
                u.boosts.clone_from(&end.boosts);
                u.stamina_max = end.stamina_max;
                u.stamina = u.stamina.min(end.stamina_max);
                u.plane_left = end.plane_left;
                u.speed = end.speed;
            }
        }
        "life" => {
            g.goals.insert("lives".into(), field("lost") as i64);
        }
        "reach" => {
            g.goals.insert("reach".into(), 1);
        }
        "takeoff" if g.current < g.seats => {
            g.units[g.current].plane_left = (g.units[g.current].plane_left - 1).max(0);
        }
        "pickup" | "reveal"
            if c.kind() == "pickup"
                || tag(e, "unit") != "spike" && !tag(e, "reason").is_empty() =>
        {
            g.boxes
                .retain(|b| (b.x - c.at[0]).abs() > 0.005 || (b.y - c.at[1]).abs() > 0.005);
        }
        "box" => {
            if let Some(b) = after
                .boxes
                .iter()
                .find(|b| (b.x - c.at[0]).abs() < 0.005 && (b.y - c.at[1]).abs() < 0.005)
            {
                g.boxes.push(b.clone())
            }
        }
        _ => (),
    }
    let pickup = if c.kind() == "pickup" {
        g.r().boxes.get(tag(e, "item")).copied().unwrap_or_default()
    } else {
        0.
    };
    let Some(u) = g.units.iter_mut().find(|u| u.id == target) else {
        return;
    };
    match c.kind() {
        "walk" | "float" | "jump" | "push" | "fall" | "land" | "touchdown" | "teleport"
        | "wisp_drift" => {
            if matches!(c.kind(), "walk" | "float" | "teleport")
                && let Ok(facing) = serde_json::from_value(e["facing"].clone())
            {
                u.facing = facing;
            }
            [u.x, u.y] = c.at;
        }
        "face" => {
            if let Ok(face) = serde_json::from_value(e["facing"].clone()) {
                u.facing = face
            }
        }
        "heart_limit" => {
            for key in ["damage_cap", "damage_left", "reflect"] {
                u.counters.insert(key.into(), field(key) as i64);
            }
        }
        "clock_tick" => {
            u.counters.insert("dial".into(), field("value") as i64);
        }
        "pickup" => match tag(e, "item") {
            "plane" => u.plane_left += pickup as i32,
            "shield" => u.shield += pickup as i32,
            "damage" => u.bonus += pickup,
            "stamina" => u.extra += pickup,
            _ => (),
        },
        "shield" => u.shield = field("shield"),
        "survive" => {
            u.hp = field("hp");
            u.stubborn_used = true;
        }
        "damage" | "heal" => {
            u.hp = field("hp");
            u.shield = (u.shield - field("blocked")).max(0);
            if c.kind() == "heal" && u.status("heal_limit") > 0 {
                let left = (u.status("heal_left") - i64::from(field("value"))).max(0);
                u.statuses.insert("heal_left".into(), left);
            }
            if u.kind == "sprout" {
                let spec = &g.data.monsters[&u.kind];
                let growth = spec
                    .traits
                    .iter()
                    .find_map(|m| m.params.get("growth")?.as_f64())
                    .unwrap_or_default();
                u.height = spec.height + growth * u.hp as f64 / u.hp_max.max(1) as f64;
            }
            if u.kind == "gate" && c.kind() == "damage" {
                g.goals.insert("ram".into(), (u.hp_max - u.hp) as i64);
            }
        }
        "level_up" => {
            u.hp = field("hp");
            u.hp_max = field("hp_max");
        }
        "escape" if !u.human() => {
            u.hp = 0;
            u.state = "escaped".into();
        }
        "down" => {
            u.hp = 0;
            if u.kind == "cart" && u.status("rammed") == 0 {
                *g.goals.entry("broken".into()).or_default() += 1;
            }
            u.state = if u.human()
                && g.data
                    .dungeon
                    .stages
                    .get(g.stage)
                    .is_some_and(|m| m.fail == "lives")
                && !g.duel
            {
                "respawn"
            } else {
                "down"
            }
            .into();
            u.frozen = false;
            u.cage = 0;
        }
        "revive" => {
            if e["checkpoint"] == true {
                u.shield = 0;
                u.statuses.clear();
                u.plane_wait = 0;
                u.thaw_guard = false;
                u.bonus = 0.;
                u.extra = 0.;
            }
            u.state = "alive".into();
            u.hp = field("hp");
            [u.x, u.y] = c.at;
        }
        "status" => {
            let key = tag(e, "status").to_owned();
            let val = field("value") as i64;
            if key == "next_pitch"
                && g.stage == after.stage
                && u.kind == "baton"
                && let Some(baton) = after.units.iter().find(|other| other.id == target)
            {
                u.counters.insert("melody".into(), baton.value("melody"));
            }
            if matches!(key.as_str(), "panting" | "stuck")
                && let Some(end) = after.units.iter().find(|x| x.id == target)
            {
                u.tired = end.tired;
                u.weak = end.weak;
            }
            if val == 0 {
                u.statuses.remove(&key);
            } else {
                u.statuses.insert(key, val);
            }
        }
        "interrupt" => {
            u.charging = false;
            u.interrupted = true;
        }
        "freeze" => u.frozen = true,
        "thaw" => u.frozen = false,
        "cage" | "cage_hit" => u.cage = field("hp"),
        "release" => u.cage = 0,
        _ => (),
    }
}

#[test]
fn water_and_scale_feedback_are_limited_to_the_corresponding_impact() {
    use serde_json::json;
    let _ = crate::tests::duel();
    let mut g = Game::new(Data::load("temple").unwrap(), false, 3, 801);
    g.stage = 1;
    g.reload(g.data.clone());
    let plant = g.units.iter().position(|u| u.kind == "sprout").unwrap();
    let u = &mut g.units[plant];
    let left = u.status("heal_left");
    assert!(left > 50);
    u.hp = u.hp_max - 50;
    let mut cue = Cue {
        at: u.feet(),
        facing: None,
        start: 0.,
        end: 0.,
        event: json!({"kind":"heal","target":u.id,"hp":u.hp_max,"value":50}),
    };
    let after = g.clone();
    apply(&mut g, &cue, &after);
    assert_eq!(g.units[plant].status("heal_left"), left - 50);
    assert!(cue.blooms(&g.units[plant]));
    cue.event["value"] = json!(0);
    assert!(!cue.blooms(&g.units[plant]));
    g.stage = 3;
    g.reload(g.data.clone());
    let u = g.units.iter_mut().find(|u| u.kind == "drake").unwrap();
    cue.at = u.feet();
    let x = u.x + u.facing.sign();
    cue.event = json!({"kind":"damage","impact":[x, u.y + u.height]});
    assert!(!cue.strikes_scales(u));
    cue.event["impact"] = json!([x, u.y + 0.1]);
    assert!(cue.strikes_scales(u));
    u.tired = 1.5;
    assert!(!cue.strikes_scales(u));
}
