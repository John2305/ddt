use crate::{
    Hud, Playback,
    view::{H, W},
};
use bevy::prelude::*;
use ddt_core::{DT, Game, Point};

pub(crate) const PITCH: f32 = 10. * std::f32::consts::PI / 180.;
pub(crate) const DIST: f32 = 46.;
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub focus: Vec2,
    pub width: f32,
    pub aspect: f32,
    pub initialized: bool,
    pub speed: f32,
    pub shake: bool,
}
impl Default for Lens {
    fn default() -> Self {
        Self {
            focus: Vec2::ZERO,
            width: 17.,
            aspect: W as f32 / H as f32,
            initialized: false,
            speed: 1.,
            shake: true,
        }
    }
}
pub fn xy([x, y]: Point) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}
pub fn flight(path: &ddt_core::Path, time: f64) -> Option<(Vec2, bool)> {
    let tick = time / DT - path.delay as f64;
    // Use the event clock's tolerance at both ends. In particular, a land
    // at 235.99999999999 ticks must not be overwritten by the last flight.
    if tick < -1e-8 / DT || path.points.is_empty() {
        return None;
    }
    let tick = tick.max(0.);
    let i = tick as usize;
    if tick + 1e-8 / DT >= (path.points.len() - 1) as f64 {
        return Some((xy(*path.points.last()?), true));
    }
    Some((
        xy(path.points[i]).lerp(xy(path.points[i + 1]), tick.fract() as f32),
        false,
    ))
}
impl Lens {
    pub fn camera(&self) -> (Transform, Projection) {
        let at = self.focus.extend(0.);
        let eye = at + Vec3::new(0., PITCH.sin(), PITCH.cos()) * DIST;
        let fov = 2. * (self.width * 0.5 / (self.aspect * DIST)).atan();
        (
            Transform::from_translation(eye).looking_at(at, Vec3::Y),
            Projection::Perspective(PerspectiveProjection {
                fov,
                aspect_ratio: self.aspect,
                near: 0.5,
                far: 180.,
                ..default()
            }),
        )
    }
    pub fn project(&self, p: Vec2) -> Vec2 {
        let d = p - self.focus;
        let scale = DIST / (DIST - PITCH.sin() * d.y) * W as f32 / self.width;
        Vec2::new(
            W as f32 * 0.5 + d.x * scale,
            H as f32 * 0.5 - d.y * PITCH.cos() * scale * self.aspect / (W as f32 / H as f32),
        )
    }
    pub fn track(&mut self, g: &Game, h: &Hud, play: Option<&Playback>, dt: f32) {
        let a = g.actor();
        let mut goal = xy(a.feet()) + Vec2::new(h.facing.sign() as f32 * 2.15, 1.17);
        let mut width = g.r().view_width as f32 / h.zoom as f32;
        let mut follow = 5.8;
        if let Some(play) = play {
            let primary = play
                .motion
                .paths
                .iter()
                .find(|p| (p.delay + p.points.len()) as f64 * DT > play.time)
                .or_else(|| play.motion.paths.last());
            if let Some(path) = primary
                && let Some((p, _)) = flight(path, play.time)
            {
                let ahead = flight(path, play.time + 0.18).unwrap().0;
                let left = ((path.delay + path.points.len()) as f64 * DT - play.time) as f32;
                let land = xy(*path.points.last().unwrap());
                let lead = if path.impact {
                    (1. - left / 0.36).clamp(0., 1.)
                } else {
                    0.
                };
                let floor = if g.duel {
                    a.y as f32
                } else {
                    g.map().ground as f32
                };
                let high = (p.y - floor).max(0.);
                width *= 1. + 0.24 * (high / 5.).min(1.);
                let chase = p.lerp(ahead, 0.58).lerp(land, lead);
                goal = chase + Vec2::Y * 0.54;
                goal.y = goal.y.min(floor + width / self.aspect * 0.29);
                // A rider stays in frame. For a high lob keep the battlefield
                // visible below its altitude cue, even on a hillside.
                if play.motion.plane {
                    goal.y = goal.y.max(chase.y - width / self.aspect * 0.19);
                } else if path.impact {
                    let ground = floor + (land.y - floor) * lead;
                    goal.y = (chase.y + 0.54).min(ground + width / self.aspect * 0.225);
                } else {
                    goal.y = goal.y.min(floor + width / self.aspect * 0.225);
                }
                let start = (play.time as f32 * 5.).clamp(0., 1.);
                goal = (xy(a.feet()) + Vec2::new(h.facing.sign() as f32 * 2.15, 1.17))
                    .lerp(goal, start);
                if self.shake && path.impact && (-0.16..=0.).contains(&left) {
                    goal += Vec2::new((left * 165.).sin(), (left * 125.).cos())
                        * (1. + left / 0.16)
                        * 0.17;
                }
                follow = 11.;
            }
        }
        if let Some(s) = play
            && s.time < 0.
        {
            goal = xy(a.feet()) + Vec2::new(h.facing.sign() as f32 * 1.1, 1.18);
        }
        // Frame both ends of a melee, summon or area attack through impact.
        // For a projectile, hand off to the flight camera at release.
        if let Some(s) = play
            && s.attack.is_some()
            && (s.motion.paths.is_empty() || s.time < 0.)
        {
            let mut left = a.x - a.width / 2.;
            let mut right = a.x + a.width / 2.;
            let mut low = a.y;
            let mut high = a.y + a.height;
            for u in &g.units {
                if !(u.alive() && u.human() && a.boss)
                    && !s.cues.iter().any(|e| {
                        e.target() == u.id
                            && matches!(
                                e.kind(),
                                "damage"
                                    | "cage"
                                    | "spawn"
                                    | "push"
                                    | "jump"
                                    | "revive"
                                    | "breath"
                                    | "steal"
                                    | "recover"
                            )
                    })
                {
                    continue;
                }
                left = left.min(u.x - u.width / 2.);
                right = right.max(u.x + u.width / 2.);
                low = low.min(u.y);
                high = high.max(u.y + u.height);
            }
            width = width
                .max((right - left) as f32 + 3.8)
                .max((high - low) as f32 * self.aspect * 1.56);
            goal = Vec2::new(
                (left + right) as f32 * 0.5,
                (low + high) as f32 * 0.5 + 0.43,
            );
            follow = 8.2;
        }
        if let Some(s) = play {
            if let Some(atk) = &s.attack
                && atk.skill == "quake"
                && self.shake
                && (0. ..=0.29).contains(&(s.time - atk.hit))
            {
                let t = (s.time - atk.hit) as f32;
                goal.y += (t * 82.).sin() * (1. - t / 0.29) * 0.28;
            }
            // A ceiling attack falls in parallel. Keep every marked lane on
            // screen instead of racing after a single brick to the ceiling.
            if s.attack
                .as_ref()
                .is_some_and(|a| matches!(a.skill.as_str(), "collapse" | "gears"))
            {
                width = (g.ground.span() as f32 + 0.86).max(g.r().view_width as f32);
                goal = Vec2::new(g.ground.span() as f32 * 0.5, g.map().ground as f32 + 2.54);
                follow = 8.2;
            }
            if s.attack
                .as_ref()
                .is_some_and(|a| matches!(a.skill.as_str(), "barrage" | "pendulum"))
                && let Some(point) = s.motion.paths.first().and_then(|p| p.points.last())
            {
                width = width.max((a.x - point[0]).abs() as f32 + 5.5);
                goal = Vec2::new(
                    ((point[0] + a.x) * 0.5) as f32,
                    g.map().ground as f32 + 1.88,
                );
                follow = 8.2;
            }
            if s.latest("chime", "").is_some()
                && let Some(u) = g.units.iter().find(|u| u.kind == "clock" && u.alive())
            {
                let min = g.units[..g.seats]
                    .iter()
                    .filter(|v| v.alive())
                    .fold(u.x, |x, v| x.min(v.x));
                let max = g.units[..g.seats]
                    .iter()
                    .filter(|v| v.alive())
                    .fold(u.x, |x, v| x.max(v.x));
                goal = Vec2::new(((min + max) * 0.5) as f32, u.y as f32 + 1.17);
                width = width.max((max - min) as f32 + 3.12);
                follow = 7.4;
            }
            if let Some(age) = s.latest("clear", "") {
                let mut min = Vec2::splat(f32::MAX);
                let mut max = Vec2::splat(f32::MIN);
                for u in g.units[..g.seats].iter().filter(|u| u.alive()) {
                    let p = xy(u.feet());
                    min = min.min(p);
                    max = max.max(p);
                }
                let t = ((age - 0.19) / 1.2).clamp(0., 1.);
                let t = t * t * (3. - 2. * t);
                if min.x <= max.x {
                    let lift = if g.retries() && g.map().name == "gate" {
                        (0.125 * (max.x - min.x)).max(0.8)
                    } else {
                        0.8
                    };
                    goal = goal.lerp((min + max) * 0.5 + Vec2::Y * lift, t);
                    let size = (max - min) + Vec2::new(4.3, 2.5);
                    width = width.lerp(size.x.max(size.y * self.aspect * 1.45).max(7.45), t);
                }
                if let Some(k) = s.ascent() {
                    goal.y += k * 11.1;
                    width = width.lerp(16., k);
                    follow = 10.0 * s.rate as f32;
                }
            }
        }
        // A ghost can float to the ceiling. Keep the recipients of its
        // supplies in view, even while the cursor follows the box.
        if a.human()
            && !a.alive()
            && !g.duel
            && !g.retries()
            && !g.selecting()
            && play.is_none_or(|p| p.latest("down", &a.id).is_none())
        {
            let mut low = xy(a.feet());
            let mut high = low;
            let receipt = play.and_then(|s| s.recent().find(|e| e.kind() == "pickup"));
            for u in g.units[..g.seats]
                .iter()
                .filter(|u| u.alive() && receipt.is_none_or(|e| e.target() == u.id))
            {
                let p = xy(u.feet());
                low = low.min(p);
                high = high.max(p);
            }
            goal = (low + high) * 0.5 + Vec2::Y * 0.92;
            width = width
                .max(high.x - low.x + 3.4)
                .max((high.y - low.y + 2.95) * self.aspect * 1.61);
        }
        if g.map().surface == "tower"
            && !g.selecting()
            && a.alive()
            && play.is_none_or(|s| {
                s.latest("clear", "").is_none()
                    && (s.attack.is_none() && s.motion.paths.is_empty() || s.time < 0.)
            })
        {
            if g.map().name == "choir" && h.zoom == 1. {
                let party = g.units.iter().filter(|u| u.alive()).map(|u| u.x as f32);
                let min = party.clone().fold(f32::MAX, f32::min);
                let max = party.fold(f32::MIN, f32::max);
                goal.x = (min + max) * 0.5;
                width = width.max(max - min + 3.35);
            }
            if g.map().name == "heart" {
                goal.y = goal.y.max(g.map().ground as f32 + 1.91);
            }
        }
        if g.retries() && !g.selecting() && play.is_none_or(|s| s.latest("clear", "").is_none()) {
            let floor = g.map().ground as f32;
            if a.kind == "crown" && play.is_some() {
                width = g.ground.span() as f32 + 1.05;
                goal = Vec2::new(g.ground.span() as f32 * 0.5, floor + 2.68);
                follow = 14.;
            } else if g.map().name == "roller" && h.zoom == 1. {
                width = g.r().view_width as f32;
                goal.x = g.ground.span() as f32 * 0.5;
                goal.y = goal.y.clamp(floor + 0.79, floor + 1.83);
            } else if g.map().name == "gate" {
                if play.is_none_or(|s| s.motion.paths.is_empty() || s.time < 0.) {
                    goal.y = goal.y.max(floor + 1.67);
                }
                if let Some(s) = play {
                    for e in &s.cues {
                        if s.time < e.start - 0.23 || s.time > e.end + 0.75 {
                            continue;
                        }
                        let kind = g
                            .units
                            .iter()
                            .find(|u| u.id == e.target())
                            .map(|u| u.kind.as_str());
                        let focus = match (e.kind(), kind) {
                            ("teleport", _) if e.rescue() && s.time >= e.start => {
                                xy(e.recall_at(s.time + 0.08)) + Vec2::Y * 0.96
                            }
                            ("push", Some("thorn_wall")) => {
                                Vec2::new(e.at[0] as f32 + 4.5, floor + 1.5)
                            }
                            ("walk", Some("door")) => Vec2::new(e.at[0] as f32 - 2.3, floor + 1.5),
                            ("trap", _) | ("revive", _) | ("checkpoint", _) => {
                                xy(e.at) + Vec2::new(0.4, 1.26)
                            }
                            _ => continue,
                        };
                        follow = 9. * s.rate as f32;
                        goal = focus;
                        width = g.r().view_width as f32 / h.zoom as f32;
                    }
                }
            }
        }
        if g.duel {
            if h.entry.is_some() {
                let middle = g.ground.span() as f32 * 0.5;
                let rise = match g.map().name.as_str() {
                    "bowl" => -1.53,
                    "pillars" | "steps" => 2.03,
                    _ => 1.44,
                };
                goal = Vec2::new(middle, a.y as f32 + rise);
                width = g.ground.span() as f32 + 0.52;
            } else if (h.watching || h.replay)
                && h.zoom == 1.
                && play.is_none_or(|p| p.motion.paths.is_empty() || p.time < 0.)
            {
                let (a, b) = (xy(g.units[0].feet()), xy(g.units[1].feet()));
                let height = (a.y - b.y).abs();
                width = width
                    .max((a.x - b.x).abs() + 3.6)
                    .max((height + 3.1) * self.aspect * 1.52);
                goal = (a + b) * 0.5 + Vec2::Y * if g.map().name == "bowl" { -0.26 } else { 1.46 };
                follow = 6.3;
            }
            if let Some(s) = play {
                follow *= (s.rate as f32).sqrt();
                if let Some((at, point)) = s.finish {
                    let t = ((s.time - at + 0.52) / 0.58).clamp(0., 1.) as f32;
                    let k = t * t * (3. - 2. * t);
                    let mut contact = xy(point);
                    contact.y = contact.y.max(0.2);
                    let center = contact + Vec2::Y * if s.lost_plane { 1.39 } else { 0.73 };
                    width = width.lerp(if s.lost_plane { 9.8 } else { 7.8 }, k);
                    goal = goal.lerp(center, k);
                    follow = follow.max(11.);
                }
            }
        }
        if g.data.expedition.is_some() {
            let group = play.is_some_and(|p| p.cues.iter().any(|e| e.kind() == "wave_start"));
            let hidden = !crate::expedition::visible(g, g.current);
            if (group || hidden)
                && play.is_none_or(|p| p.motion.paths.is_empty() || !p.before.actor().human())
            {
                let mut min = Vec2::splat(f32::INFINITY);
                let mut max = Vec2::splat(f32::NEG_INFINITY);
                for (i, u) in g.units.iter().enumerate().filter(|(_, u)| u.alive()) {
                    if i >= g.seats && (!group || !crate::expedition::visible(g, i)) {
                        continue;
                    }
                    let p = xy(u.feet());
                    min = min.min(p);
                    max = max.max(p + Vec2::Y * u.height as f32);
                }
                if min.is_finite() && max.is_finite() {
                    goal = (min + max) * 0.5 + Vec2::Y * 0.22;
                    width = width
                        .max(max.x - min.x + 3.7)
                        .max((max.y - min.y + 1.7) * self.aspect * 1.5);
                    follow = 10.;
                }
            }
            if g.map().name == "lockhouse" && play.is_none() && h.free <= 0. {
                let whole = (g.ground.span() as f32 + 1.2) / h.zoom as f32;
                width = whole.max(width);
                goal = Vec2::new(g.ground.span() as f32 * 0.5, g.map().ground as f32 + 3.8)
                    + (goal - Vec2::new(g.ground.span() as f32 * 0.5, g.map().ground as f32 + 3.8))
                        * (h.zoom as f32 - 1.).clamp(0., 1.);
            }
            // Both ends of the same stand can fall together. Keep the two
            // supports and the colour transfer in frame until the player zooms.
            if g.data
                .expedition
                .as_ref()
                .is_some_and(|e| e.theme == "suits")
                && h.zoom <= 1.
                && h.free <= 0.
            {
                let span = g.ground.span() as f32;
                let floor = g.map().ground as f32;
                let boss = g.map().name == "last_laugh";
                let court = g.map().name.starts_with("court_");
                // Leave room for the king's name over the third floor and the
                // queen underneath the deck counter on right-hand courts.
                let board = if boss {
                    span - 1.5
                } else if court {
                    span + 2.35
                } else {
                    span + 0.5
                };
                width = board / h.zoom as f32;
                let bottom = g
                    .units
                    .iter()
                    .take(g.seats)
                    .filter(|u| u.alive())
                    .map(|u| u.y as f32)
                    .fold(floor, f32::min);
                let rise = (bottom - floor + 0.55).clamp(-2.4, 0.);
                let base = floor + if court { 2.51 } else { 1.88 } + rise;
                let lob = if play.is_some_and(|s| s.flying()) {
                    ((goal.y - base - 2.8) * 0.6).clamp(0., 1.55)
                } else {
                    0.
                };
                goal = Vec2::new(span * 0.5, base + lob);
                follow = 8.;
            }
            if h.fast {
                follow *= 2.;
            }
        }
        let half = (width * 0.46).min(g.ground.span() as f32 * 0.5);
        goal.x = goal.x.clamp(half, g.ground.span() as f32 - half);
        goal += xy(h.pan);
        let t = if !self.initialized || h.free >= 1. {
            1.
        } else {
            1. - (-dt * self.speed * follow).exp()
        };
        self.focus = self.focus.lerp(goal, t);
        self.width = self.width.lerp(
            width,
            if !self.initialized {
                1.
            } else {
                1. - (-dt * 9.).exp()
            },
        );
        self.initialized = true;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_ends_of_the_card_table_fit_above_the_hand_at_default_zoom() {
        let _ = crate::tests::duel();
        let data = ddt_core::Data::expedition(71, "suits", &[]).unwrap();
        let mut g = Game::new(data, false, 3, 71);
        let mut lens = Lens::default();
        let mut hud = Hud::new(g.r(), 0);
        for (name, spots) in [
            ("last_laugh", [6., 22.]),
            ("deal", [2.5, 25.5]),
            ("court_9_heart", [5.8, 22.7]),
        ] {
            g.data.dungeon.stages[g.stage].name = name.into();
            lens.initialized = false;
            lens.track(&g, &hud, None, 1. / 60.);
            for x in spots {
                let p = lens.project(Vec2::new(x, g.map().ground as f32));
                assert!((55.0..1225.).contains(&p.x) && p.y < 480., "{p:?}");
            }
        }
        let overview = lens.width;
        hud.zoom = 1.4;
        lens.initialized = false;
        lens.track(&g, &hud, None, 1. / 60.);
        assert!(lens.width < overview);
    }

    #[test]
    fn logical_overlay_agrees_with_render_projection() {
        let l = Lens {
            focus: Vec2::new(11., 4.),
            ..default()
        };
        let (eye, projection) = l.camera();
        let vp = projection.get_clip_from_view() * eye.to_matrix().inverse();
        for x in 4..19 {
            for y in 0..9 {
                let p = Vec2::new(x as f32, y as f32);
                let q = vp.project_point3(p.extend(0.));
                let screen = Vec2::new(1920. * (1. + q.x), 1080. * (1. - q.y));
                assert!((l.project(p) * 3. - screen).length() < 1.);
            }
        }
    }
}
