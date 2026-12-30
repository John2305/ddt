//! Keep motion linked to the world's displacement and each clip's contact time.
mod chambers;
mod expedition;
mod orchard;
mod temple;
mod tower;
use crate::{
    Hud, Playback,
    clip::Pose,
    lens::xy,
    props::{Kit, Props},
    scene::{Cast, sample, turn},
    shade::Glow,
    support::Support,
    timeline::tag,
    voxel::TILE,
};
use bevy::prelude::*;
use ddt_core::{Facing, Game, Unit};
use std::collections::HashMap;

pub fn motion_id<'a>(kind: &str, skill: &'a str) -> &'a str {
    match (kind, skill) {
        ("pitcher", "toss") => "seed",
        ("spark", "burst") => "explode",
        ("captain", "stone") => "rock",
        ("captain", "jump") => "leap",
        ("old_tree", "summon") => "swarm",
        ("old_tree", "vine") => "cage",
        ("old_tree", "charge_light") => "charge",
        ("old_tree", "tired" | "rest") => "exhaust",
        ("cart", "haul") => "roll",
        ("mudling", "cling") => "explode",
        ("slinger", "sling") => "shoot",
        ("beetle", "gnaw") => "bite",
        ("elder", "boulder") => "rock",
        ("younger", "pebbles") => "triple",
        ("elder" | "younger", "totem_heavy" | "totem_lock") => "totem",
        ("drake", "gust") => "wind",
        ("drake", "breathe") => "fire",
        ("drake", "pant") => "rest",
        ("bat", "flutter") | ("snake", "fang") | ("mimic", "chomp") | ("flytrap", "snap") => "bite",
        ("letter_t", _) => "club",
        ("letter_d", _) => "toss",
        ("letter_z", _) => "smash",
        ("hob", "club") => "smash",
        ("nymph" | "leprechaun", "pilfer" | "sap") => "steal",
        ("nymph" | "leprechaun", "flee") => "escape",
        ("medusa", "call_snake") => "summon",
        ("medusa", "spit_stone") => "stone",
        ("mirror", "copy_two") => "double",
        ("mirror", "mirror_stone") => "rock",
        ("crown", "fruit_down") => "drop",
        ("crown", "fruit_up") => "rise",
        ("roller", "struggle") => "stuck",
        ("door", "run_away") => "run",
        ("flag_false", "snap") => "bite",
        ("spike", "pierce") => "stab",
        ("glob" | "glob_mid" | "glob_small", "press") => "slam",
        ("warden", "slam") => "smash",
        ("heart", "heartbeat") => "pulse",
        ("heart", "barrage") => "spikes",
        ("heart", "harden") => "shield",
        _ => skill,
    }
}
pub struct Attack {
    pub skill: String,
    // Intent can advance to the next move before the impact label fades.
    pub announced: i32,
    pub count: usize,
    pub clip: String,
    pub begin: f64,
    pub hit: f64,
    pub finish: f64,
    pub facing: Facing,
}
impl Playback {
    pub fn sync_clips(&mut self, kit: &Kit) {
        if self.clock > 0. || self.attack.is_some() || self.before.actor().human() {
            return;
        }
        if self.before.data.expedition.is_some() {
            // A wave can have several actors, each with its own release key.
            // Its time budget is shared, so no individual clip may extend it.
            return;
        }
        let Some(plan) = self.cues.iter().find(|c| c.kind() == "move") else {
            return;
        };
        let a = self.before.actor();
        let skill = tag(&plan.event, "move");
        let model = &self.before.data.monsters[&a.kind].model;
        let discharging = a.kind == "old_tree" && skill == "release";
        let pushing = skill == "cling"
            && self
                .cues
                .iter()
                .any(|c| c.kind() == "push" || c.kind() == "damage" && c.target().starts_with('p'));
        let stone = a.kind == "mirror"
            && self
                .cues
                .iter()
                .filter(|c| c.kind() == "fire")
                .all(|c| tag(&c.event, "ammo") == "mirror_stone");
        let key = if a.kind == "roller" && skill == "struggle" && a.status("stuck") == 1 {
            "escape"
        } else if stone {
            "rock"
        } else if pushing {
            "push"
        } else if discharging {
            "charge"
        } else {
            motion_id(&a.kind, skill)
        };
        let Some(clip) = kit.clips.get(model).and_then(|clips| clips.find(key)) else {
            return;
        };
        let hit = self.cues.iter().find_map(|c| match c.kind() {
            "spawn" if matches!(skill, "cling" | "gnaw" | "haul") => None,
            "fire" | "damage" | "explosion" | "cage" | "spawn" | "dig" | "revive" | "breath"
            | "steal" | "escape" | "gaze" | "heal" => Some(c.end),
            "status" if skill == "chant" && c.event["status"] == "attack_pct" => Some(c.end),
            "shield" if skill == "harden" => Some(c.end),
            "jump" | "push" => Some(c.start),
            _ => None,
        });
        // An approach that never gets into reach is a move, not a bite.
        if hit.is_none()
            && matches!(
                skill,
                "ram"
                    | "bite"
                    | "burst"
                    | "cling"
                    | "gnaw"
                    | "snap"
                    | "flee"
                    | "pilfer"
                    | "sap"
                    | "smash"
                    | "flutter"
                    | "chomp"
                    | "club"
                    | "fang"
                    | "slam"
            )
        {
            self.time = -0.06;
            self.previous = self.time;
            return;
        }
        let hit = if skill == "haul" || a.kind == "roller" {
            plan.end
        } else {
            hit.unwrap_or(plan.end)
        };
        let begin = hit
            - if discharging {
                0.42
            } else {
                clip.release.unwrap_or(0.) as f64 / 60.
            };
        let finish = if key == "double"
            && let Some(second) = self.replies().nth(1)
        {
            second.end + (clip.length as f64 - 58.) / 60.
        } else if key == "triple" {
            self.cues
                .iter()
                .rev()
                .find(|c| c.kind() == "fire")
                .map_or(hit, |e| e.end)
                + (clip.length as f64 - 39.) / 60.
        } else if a.kind == "roller" {
            self.cues
                .iter()
                .filter(|c| c.target() == a.id && matches!(c.kind(), "walk" | "fall" | "jump"))
                .map(|c| c.end)
                .next_back()
                .map_or(begin + clip.length as f64 / 60., |end| end + 0.21)
        } else if key == "roll" {
            self.cues
                .iter()
                .rev()
                .find(|c| c.kind() == "walk")
                .map_or(hit, |e| e.end)
        } else if discharging {
            hit + 0.82
        } else if let Some(c) = self
            .cues
            .iter()
            .find(|c| c.kind() == "jump" && skill == "jump")
        {
            c.end + 0.25
        } else {
            begin + clip.length as f64 / 60.
        };
        let face = self
            .cues
            .iter()
            .filter(|c| c.target() == a.id || c.kind() == "fire" && tag(&c.event, "source") == a.id)
            .find_map(|c| serde_json::from_value(c.event["facing"].clone()).ok())
            .unwrap_or(a.facing);
        self.attack = Some(Attack {
            skill: skill.to_owned(),
            announced: a.next_value,
            count: a.next_count,
            clip: key.to_owned(),
            begin,
            hit,
            finish,
            facing: face,
        });
        let rising =
            key == "wind" && a.kind == "drake" && (a.status("panting") > 0 || a.tired > 1.);
        self.time = if rising {
            begin - 34. / 60.
        } else {
            begin.min(if key == "roll" { -0.23 } else { -0.06 })
        };
        self.previous = self.time;
        self.duration = self.duration.max(finish + 0.08);
    }
    /// Every mirror reply carries this marker, even if the value is unchanged.
    /// Forked rounds and extra ammo are part of the same volley.
    pub fn replies(&self) -> impl Iterator<Item = &crate::timeline::Cue> {
        self.cues
            .iter()
            .filter(|c| c.kind() == "status" && tag(&c.event, "status") == "mirror_harmless")
    }
    /// Target and angle belong to one reply, not to the latest pellet.
    pub fn imitation(&self) -> Option<&crate::timeline::Cue> {
        let start = self
            .replies()
            .take_while(|e| e.end <= self.time)
            .last()
            .or_else(|| self.replies().next())?;
        self.cues
            .iter()
            .find(|e| e.kind() == "fire" && e.end >= start.end)
    }

    pub fn no_landing(&self) -> bool {
        self.motion.plane
            && self
                .cues
                .iter()
                .any(|e| e.kind() == "land" && e.event["out"] == false)
            && !self.cues.iter().any(|e| e.kind() == "touchdown")
    }
}
#[derive(Default)]
struct Actor {
    model: String,
    last: Option<Vec2>,
    stride: f32,
    step: f32,
    items: usize,
    item: f32,
    support: Support,
    pose: Pose,
    from: Pose,
    blending: f32,
    clip: String,
    hold: [Shell; 3],
}
#[derive(Default)]
struct Shell {
    on: bool,
    age: f32,
    began: bool,
}
impl Shell {
    fn tick(
        &mut self,
        on: bool,
        dt: f32,
        enter: f32,
        exit: f32,
        clock: f32,
    ) -> Option<(&'static str, f32)> {
        if self.on != on {
            self.age = 0.;
            self.on = on;
            self.began = true;
        } else {
            self.age += dt * 60.;
        }
        if !self.began {
            return None;
        }
        if on {
            Some(if self.age < enter {
                ("enter", self.age)
            } else {
                ("idle", clock * 60.)
            })
        } else if self.age < exit {
            Some(("break", self.age))
        } else {
            None
        }
    }
}
#[derive(Default)]
pub struct Actors {
    units: HashMap<String, Actor>,
    scene: Option<(bool, usize)>,
}
impl Actor {
    fn measure(&mut self, p: Vec2, u: &Unit, dt: f32, walking: bool) {
        let dx = self.last.map_or(0., |old| (old.x - p.x).abs());
        self.last = Some(p);
        self.step = (self.step - dt).max(0.);
        self.item = (self.item - dt).max(0.);
        if walking && dx > 0.000001 && dx < 0.46 {
            self.stride += dx * TILE;
            self.step = 0.075;
        }
        if self.items < u.items.len() {
            self.item = 0.5;
        }
        self.items = u.items.len();
    }
    fn sample(&mut self, props: &Props, name: &str, clip: &str, t: f32, dt: f32) -> Pose {
        // A wild card can change skeleton while keeping the same unit ID.
        if self.model != name {
            self.model = name.to_owned();
            self.clip.clear();
            self.pose = Pose::default();
            self.blending = 0.;
        }
        let mut pose = sample(props, name, clip, t);
        if self.clip != clip {
            self.blending = if self.clip.is_empty()
                || matches!(clip, "fly" | "shoot" | "ghost" | "down" | "court_flip")
                || matches!(self.clip.as_str(), "ghost" | "court_flip")
                || name == "roller" && matches!(clip, "walk" | "stuck")
            {
                0.
            } else {
                4.
            };
            self.from = self.pose.clone();
            self.clip = clip.to_owned();
        }
        if self.blending > 0.
            && let Some(model) = props.kit.library.models.get(name)
        {
            self.blending = (self.blending - dt * 60.).max(0.);
            let z = 1. - self.blending / 4.;
            pose = self.from.blend(&pose, z * z * (3. - 2. * z), model)
        }
        self.pose = pose.clone();
        pose
    }
}
fn clip_at<'a>(
    state: &Actor,
    props: &Props,
    u: &Unit,
    name: &str,
    active: bool,
    h: &Hud,
    play: Option<&'a Playback>,
    clock: f32,
    result: Option<usize>,
    duel: bool,
) -> (&'a str, f32) {
    let regular = clock * 60.;
    let latest = |key| play.and_then(|s| s.latest(key, &u.id));
    if let Some(age) = latest("down").filter(|v| *v < 0.74) {
        return ("down", age * 60.);
    }
    if let Some(winner) = result {
        if (duel && winner == u.team) || (!duel && winner == 0 && u.human() && u.alive()) {
            return ("cheer", regular);
        }
        if u.human() {
            return ("down", 44.);
        }
    }
    if duel && !u.alive() {
        return ("down", 44.);
    }
    if !u.alive() {
        return ("ghost", regular);
    }
    if u.human()
        && let Some(age) = play
            .and_then(|s| s.latest("clear", ""))
            .filter(|v| *v > 0.34)
    {
        return ("cheer", (age - 0.34) * 60.);
    }
    if name == "mimic"
        && let Some(age) = latest("spawn").filter(|t| *t < 0.7)
    {
        return ("reveal", age * 60.);
    }
    if u.status("stone") > 0 {
        return ("idle", 0.);
    }
    if active && play.is_some_and(|s| s.flying()) {
        return ("fly", regular);
    }
    let route = play.and_then(|s| s.moving(&u.id));
    if route.is_some_and(|c| c.kind() == "fall") {
        return ("fall", regular);
    }
    if let Some(age) = latest("fall")
        .or_else(|| latest("land"))
        .filter(|v| *v < 0.33 && u.human())
    {
        return ("land", age * 60.);
    }
    if let Some(age) = latest("damage").filter(|v| *v < 0.34) {
        return ("hurt", age * 60.);
    }
    if active
        && u.human()
        && let Some(t) = play
            .and_then(|s| s.latest("fire", ""))
            .filter(|t| *t < 0.43)
    {
        return ("shoot", t * 60.);
    }
    if u.frozen {
        return ("frozen", regular);
    }
    if u.cage > 0 {
        return ("caged", regular);
    }
    if active
        && name == "drake"
        && let Some(s) = play
        && let Some(a) = &s.attack
        && a.clip == "wind"
        && s.time < a.begin
    {
        return ("rest", 96. - ((a.begin - s.time) * 60.) as f32);
    }
    if active
        && !u.human()
        && let Some(s) = play
        && let Some(a) = &s.attack
        && s.time >= a.begin
        && s.time < a.finish
    {
        let tick = ((s.time - a.begin) * 60.) as f32;
        let t = if name == "cart" {
            state.stride * 48. / 37.7
        } else if name == "mirror"
            && a.clip == "double"
            && let Some(second) = s.replies().nth(1)
        {
            if s.time < a.hit {
                tick
            } else if s.time < second.end {
                34. + 24. * ((s.time - a.hit) / (second.end - a.hit).max(0.001)) as f32
            } else {
                58. + ((s.time - second.end) * 60.) as f32
            }
        } else if a.clip == "triple" {
            temple::triple(s, tick)
        } else if name == "drake" && a.clip == "inhale" {
            tick.min(54.)
        } else if name == "drake" && a.clip == "rest" {
            tick.min(40.) + (tick - 40.).max(0.) % 22.
        } else if a.skill == "release" && name == "old_tree" {
            78. + (s.time - a.hit).max(0.) as f32 * 60.
        } else if a.skill == "jump"
            && name == "captain"
            && s.time >= a.hit
            && let Some(c) = s.cues.iter().find(|c| c.kind() == "jump")
        {
            if s.time < c.end {
                20. + 23. * ((s.time - c.start) / (c.end - c.start).max(0.001)) as f32
            } else {
                43. + (s.time - c.end) as f32 * 60.
            }
        } else if a.clip == "charge" {
            tick.min(78.)
        } else if a.clip == "exhaust" {
            tick.min(23.)
        } else {
            tick
        };
        return (&a.clip, t);
    }
    if state.step > 0.
        && let Some(walk) = props.kit.clips.get(name).and_then(|m| m.find("walk"))
    {
        return ("walk", state.stride * walk.length / walk.stride.max(1.));
    }
    if u.human() {
        if active && let Some(t) = h.charge {
            return ("charge", t as f32 * 60.);
        }
        if state.item > 0. {
            return ("item", (0.5 - state.item) * 60.);
        }
        if active && play.is_none() {
            return ("aim", h.angle as f32);
        }
    } else {
        if name == "drake" {
            if u.status("inhaling") > 0 {
                return ("inhale", 54.);
            }
            if u.status("panting") > 0 || u.tired > 1. {
                return ("rest", 40. + regular % 22.);
            }
        }
        if u.charging {
            return ("charge", 78.);
        }
        if u.interrupted || u.tired > 0. {
            return ("exhaust", 23.);
        }
        if u.boss && u.hp * 10 < u.hp_max * 3 {
            return ("rage", regular);
        }
    }
    ("idle", regular)
}

impl Actors {
    pub fn draw(
        &mut self,
        props: &mut Props,
        cast: &mut Cast,
        glow: &mut Glow,
        g: &Game,
        h: &Hud,
        play: Option<&Playback>,
        clock: f32,
        dt: f32,
        menu: bool,
    ) {
        let scene = (menu, g.stage);
        if self.scene != Some(scene) {
            self.units.clear();
            self.scene = Some(scene)
        }
        let delta = dt * play.map_or(1., |s| s.rate as f32);
        for (i, u) in g.units.iter().enumerate() {
            if !crate::expedition::visible(g, i) {
                continue;
            }
            let crossing = expedition::crossing(play, u);
            let name = if let Some((_, model)) = crossing {
                model
            } else if u.human() {
                h.members[i]
            } else if g.data.expedition.is_some()
                && let Some(specialist) = expedition::specialist(props, u)
            {
                specialist
            } else if g.data.expedition.is_some() && u.kind.starts_with("joker_") {
                expedition::joker_model(g, u)
            } else {
                &g.data.monsters[&u.kind].model
            };
            if g.duel
                && (play.is_some_and(|p| p.departed() && i == g.current)
                    || g.result.is_some()
                        && !u.alive()
                        && g.events.iter().any(|e| {
                            e["kind"] == "land" && e["out"] == true && e["target"] == u.id
                        }))
            {
                continue;
            }
            let down_time = props
                .kit
                .clips
                .get(name)
                .and_then(|m| m.find(temple::down(name)))
                .map_or(0.6, |v| v.length / 60.);
            let down = play.and_then(|s| s.latest("down", &u.id));
            if g.retries()
                && u.human()
                && !u.alive()
                && down.is_none_or(|t| {
                    t > if g.actor().kind == "crown" {
                        0.76
                    } else {
                        0.65
                    }
                })
            {
                continue;
            }
            if !u.alive()
                && u.kind.starts_with("glob")
                && play.is_some_and(|s| {
                    s.before.actor().id == u.id
                        && s.attack.as_ref().is_some_and(|a| a.skill == "split")
                })
            {
                continue;
            }
            if !u.alive()
                && !u.human()
                && !temple::stays(name)
                && down.is_none_or(|a| a >= down_time)
            {
                continue;
            }
            let active = i == g.current && !menu && !g.selecting() && g.result.is_none();
            let facing = if active && u.human() {
                h.facing
            } else if active && let Some(attack) = play.and_then(|s| s.attack.as_ref()) {
                attack.facing
            } else {
                u.facing
            };
            let mut p = xy(u.feet());
            if menu {
                p.x = if i == 0 { 8.55 } else { 15.45 };
            }
            let chamber = !u.human() && matches!(g.map().surface.as_str(), "harbor" | "kiln");
            let mut place =
                if chamber || matches!(name, "trench_builder" | "trench_worm" | "iron_hog") {
                    // These rigs face the camera and advance toward +X.
                    Transform::from_scale(Vec3::new(facing.sign() as f32, 1., 1.))
                } else {
                    turn(name, facing)
                };
            if let Some((was, k)) = play.and_then(|s| s.swivel(u)) {
                let yaw = was.sign() as f32 * (1. - 2. * k);
                if k < 0.5 {
                    place = turn(name, was)
                }
                place.rotation = Quat::from_rotation_y(yaw * 52_f32.to_radians());
            }
            place.translation = p.extend(0.);
            let actor = self.units.entry(u.id.clone()).or_default();
            let route = play.and_then(|s| s.moving(&u.id));
            let walking = play.is_none()
                || route.is_some_and(|c| matches!(c.kind(), "walk" | "float"))
                || play.is_some_and(|s| s.latest("walk", &u.id).is_some_and(|v| v < 0.045));
            actor.measure(p, u, delta, walking);
            let (clip, t) = if g.data.expedition.is_some()
                && u.alive()
                && let Some(take) = expedition::action(props, u, name, play, clock)
            {
                take
            } else if g.retries()
                && let Some(take) = orchard::take(g, u, play, clock)
            {
                take
            } else if chamber
                && u.alive()
                && let Some(take) = chambers::action(u, play, clock)
            {
                take
            } else if let Some(take) = tower::special(u, play) {
                take
            } else if let Some(take) = temple::prop(name, g, u, play, clock) {
                take
            } else if !u.human()
                && let Some(t) = down
            {
                (temple::down(name), t * 60.)
            } else {
                clip_at(
                    actor, props, u, name, active, h, play, clock, g.result, g.duel,
                )
            };
            let t = if !u.alive() && name.starts_with("joker_") && clip == "down" {
                // The last shot and the deck burst share release frame 15.
                t + 15.
            } else if clip == "walk" && name.starts_with("exp_") && facing.sign() < 0. {
                -t
            } else {
                t
            };
            let mut pose = actor.sample(props, name, clip, t, delta);
            if g.retries() {
                orchard::place(g, u, play, clip, t, &mut place);
            }
            if chamber && u.alive() {
                chambers::overlay(props, u, &mut pose, clock);
            }
            if g.map().surface == "tower" && !u.human() {
                tower::pose(props, u, play, clip, t, facing, &mut place, &mut pose);
            }
            if name == "mirror"
                && matches!(clip, "copy" | "double")
                && let Some(s) = play
                && let Some(f) = s
                    .cues
                    .iter()
                    .filter(|e| e.kind() == "fire")
                    .min_by(|l, r| (l.end - s.time).abs().total_cmp(&(r.end - s.time).abs()))
            {
                let angle = f.event["angle"].as_f64().unwrap_or(30.) as f32;
                let aim = sample(props, name, "aim", angle);
                let base = sample(props, name, "aim", 30.);
                pose.add_delta(
                    &aim,
                    &base,
                    ((t - 7.) / 14.).clamp(0., 1.)
                        * (1. - ((s.time - f.end) as f32 * 3.).clamp(0., 1.)),
                );
            }
            if matches!((name, clip), ("beetle", "bite") | ("mudling", "push")) {
                let hit = if name == "beetle" { 18. } else { 19. };
                // Compress on the planted feet, then extend the body through contact.
                let load = ((t / hit).min(1.) * std::f32::consts::PI).sin();
                let snap = (1. - ((t - hit) / 6.).abs()).max(0.);
                let k = load * 0.18 - snap * 0.13;
                pose.stretch(0, Vec3::new(1. + k * 0.56, 1. - k, 1. + k * 0.56));
                let away = place.rotation.inverse() * Vec3::X * (-facing.sign() as f32);
                pose.shift(0, away * place.scale * (load * 3.45 - snap * 1.6));
            }
            if name == "sprout" && u.alive() {
                temple::grow(&mut pose, props, u, play)
            }
            if name == "captain" && clip == "leap" {
                // The game already supplies the feet along the entire jump.
                pose.shift(0, -pose.root().translation * TILE);
            }
            if matches!(clip, "charge" | "shoot") && u.human() {
                let aim = sample(props, name, "aim", h.angle as f32);
                let base = sample(props, name, "aim", 20.);
                let gain = if clip == "charge" {
                    1.
                } else {
                    (1. - t / 18.).max(0.)
                };
                pose.add_delta(&aim, &base, gain);
                if clip == "charge" {
                    let heat = h.strength(g) as f32 / h.ceiling(g) as f32;
                    // Pull away along the ground. The authored spine and wrists
                    // already lift the throwing hand into the aim pose.
                    let back = place.rotation.inverse() * Vec3::X * (-facing.sign() as f32);
                    pose.shift(0, back * place.scale * 1.85 * heat);
                }
            }

            if u.human()
                && let Some(model) = props.kit.library.models.get(name)
            {
                actor.support.fit(
                    &g.ground,
                    u,
                    menu || matches!(clip, "fly" | "fall" | "ghost" | "cheer"),
                    dt,
                    facing.sign() as f32,
                    &mut place,
                    &mut pose,
                    model,
                );
            }
            if g.map().name == "roller" {
                orchard::separate(g, u, &mut place);
            }
            if g.data.expedition.is_some() {
                expedition::equip(
                    props, cast, g, u, name, &mut pose, &mut place, facing, play, clock,
                );
            }
            if let Some((position, _)) = crossing {
                place.translation = position;
            }
            if g.data.expedition.is_some()
                && u.status("tunnel") > 0
                && (name != "trench_worm" || u.status("mound") > 0)
            {
                // At the entry frame the separate mound takes the worm's
                // place. Older art packs draw the segmented body in effects.
                if u.alive() && u.status("mound") == 0 {
                    glow.blob(place.translation.truncate(), u.width as f32 * 0.52, 0.71);
                }
            } else if u.status("stone") > 0 && u.alive() {
                cast.draw(props, &format!("stone/{}", u.id), name, place, &pose, true);
                glow.blob(place.translation.truncate(), u.width as f32 * 0.58, 0.9);
            } else if clip == "ghost" {
                let spirit = format!("spirit/{}", u.id);
                cast.draw(props, &spirit, name, place, &pose, false);
                glow.lamp(
                    p + Vec2::Y * 0.27,
                    Vec2::ZERO,
                    Vec3::new(0.11, 0.35, 0.44),
                    0.63,
                );
            } else {
                cast.draw(props, &u.id, name, place, &pose, true);
                if !matches!(clip, "fly" | "fall") {
                    glow.blob(place.translation.truncate(), u.width as f32 * 0.54, 0.7);
                }
            }
            for (j, (kind, on)) in [
                ("ice_block", u.frozen),
                ("cage", u.cage > 0),
                ("shield", u.shield > 0),
            ]
            .into_iter()
            .enumerate()
            {
                let duration = |k| {
                    props
                        .kit
                        .clips
                        .get(kind)
                        .and_then(|v| v.find(k))
                        .map_or(0., |v| v.length)
                };
                let Some((take, t)) = actor.hold[j].tick(
                    on && u.alive(),
                    delta,
                    duration("enter"),
                    duration("break"),
                    clock,
                ) else {
                    continue;
                };
                let anim = sample(props, kind, take, t);
                let scale = if u.human() && kind == "cage" {
                    Vec3::new(1.40, 0.98, 1.02)
                } else if u.human() {
                    Vec3::new(1.24, 0.64, 0.95)
                } else {
                    Vec3::new(
                        (u.width as f32 / 0.82).max(0.65),
                        u.height as f32 / 0.86,
                        1.,
                    )
                };
                let tr = Transform::from_translation(place.translation)
                    .with_scale(scale)
                    .with_rotation(Quat::from_rotation_z(
                        -(place.rotation * Vec3::Y).x.clamp(-1., 1.).asin(),
                    ));
                cast.draw(props, &format!("hold{i}/{j}"), kind, tr, &anim, true);
            }
        }
        if menu {
            return;
        }
        for b in &g.boxes {
            let name = format!("box_{}", b.kind);
            let at = Vec3::new(b.x as f32, (b.y - g.r().box_size * 0.5) as f32, 0.);
            let age = play.and_then(|s| {
                s.recent()
                    .find(|c| c.kind() == "box" && c.at == [b.x, b.y])
                    .map(|c| s.elapsed(c))
            });
            let floating = g
                .ground
                .surface(b.x, b.y, g.r().box_size)
                .is_none_or(|y| b.y - y > g.r().box_size * 0.5 + 0.05);
            let id = format!("box{:.4}/{:.4}", b.x, b.y);
            let (take, t) = if let Some(v) = age.filter(|a| *a < 0.34) {
                ("enter", v * 60.)
            } else {
                ("idle", clock * 60.)
            };
            let take = if !b.rotating { "still" } else { take };
            let pose = sample(props, &name, take, t);
            cast.draw(
                props,
                &id,
                &name,
                Transform::from_translation(at),
                &pose,
                true,
            );
            if floating {
                let pose = sample(props, "balloon", take, t);
                cast.draw(
                    props,
                    &format!("balloon/{id}"),
                    "balloon",
                    Transform::from_translation(at),
                    &pose,
                    true,
                );
            }
        }
        if let Some(s) = play {
            for (i, e) in s
                .recent()
                .filter(|e| e.kind() == "pickup" && s.elapsed(e) < 0.32)
                .enumerate()
            {
                let name = format!("box_{}", tag(&e.event, "item"));
                if !props.kit.library.models.contains_key(&name) {
                    continue;
                }
                let pose = sample(props, &name, "break", s.elapsed(e) * 60.);
                let at = xy(e.at) - Vec2::Y * g.r().box_size as f32 * 0.5;
                cast.draw(
                    props,
                    &format!("open{i}"),
                    &name,
                    Transform::from_translation(at.extend(0.)),
                    &pose,
                    false,
                );
            }
        }
    }
}
