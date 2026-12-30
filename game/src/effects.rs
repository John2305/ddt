//! A volley is sampled only from its recorded contact and flight points.
mod chambers;
pub(crate) mod expedition;
mod jungle;
mod letters;
mod motifs;
mod orchard;
mod temple;
mod tower;
mod wave;
use crate::{
    Hud, Playback,
    geo::{Batch, blend, hash, rgb},
    lens::{flight, xy},
    props::Props,
    scene::{Cast, sample},
    shade::Glow,
    theme::Palette,
    timeline::{self, Cue},
    view::{Canvas, W},
};
use bevy::{light::NotShadowCaster, prelude::*};
use ddt_core::{DT, Game, Ground, Point};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Default)]
pub struct Effects {
    previous: Option<Entity>,
    branches: Vec<Vec2>,
}
impl Effects {
    pub fn render(
        &mut self,
        props: &mut Props,
        cast: &mut Cast,
        glow: &mut Glow,
        c: &mut Canvas,
        g: &Game,
        h: &Hud,
        play: Option<&Playback>,
        palette: Palette,
        clock: f32,
    ) {
        if let Some(e) = self.previous.take() {
            props.despawn(e)
        }
        let mut b = Batch::default();
        if g.data.expedition.is_some() {
            expedition::draw(props, cast, &mut b, glow, g, play, clock);
        } else if !g.selecting() && g.result.is_none() {
            warnings(&mut b, g, play, clock);
            if matches!(g.map().surface.as_str(), "kiln" | "harbor") {
                chambers::draw(&mut b, glow, g, play, clock);
            }
            if g.retries() {
                if g.map().name == "gate" {
                    if self.branches.is_empty() {
                        self.branches = orchard::boughs(g);
                    }
                    for &anchor in &self.branches {
                        orchard::branch(&mut b, anchor, clock);
                    }
                } else {
                    self.branches.clear();
                }
                orchard::draw(&mut b, glow, g, play, clock);
            }
            jungle::draw(&mut b, glow, g, play, clock);
            letters::draw(props, cast, &mut b, glow, g, play, clock);
            temple::draw(props, cast, &mut b, glow, g, play, clock);
            if g.map().surface == "tower" {
                tower::draw(&mut b, glow, g, play, clock);
            }
        }
        if let Some(show) = play {
            projectiles(props, cast, glow, &mut b, c, show);
            if let Some(attack) = &show.attack
                && matches!(attack.skill.as_str(), "quake" | "potter_stamp")
            {
                quake(&mut b, g, glow, (show.time - attack.hit) as f32);
            }
            if let Some(age) = show.latest("clear", "") {
                celebrate(&mut b, g, age);
            }
            for (j, cue) in show.recent().enumerate() {
                let t = show.elapsed(cue);
                let at = xy(cue.at);
                let id = format!("fx-{}-{}", cue.kind(), show.next - j - 1);
                match cue.kind() {
                    "fire" | "takeoff" | "flare" if t < 0.37 && g.actor().human() => {
                        let dir = h.facing.sign() as f32;
                        let a = h.angle.to_radians() as f32;
                        let tip = at + Vec2::new(a.cos() * dir, a.sin()) * 0.29;
                        if t < 0.125 {
                            let strength = (1. - t / 0.125).powi(2);
                            glow.lamp(tip, Vec2::ZERO, Vec3::new(2., 0.85, 0.27) * strength, 1.18);
                            b.emission = 213;
                            b.oval(
                                tip.extend(0.21),
                                Vec3::splat(0.04 + strength * 0.19),
                                0xffe9a4,
                                12,
                            );
                            b.emission = 0;
                        }
                        for k in 0..8 {
                            let v = hash(k * 79 + 2);
                            let off = Vec3::new(
                                dir * (v - 0.31) * t * 1.7,
                                t * (v * 0.87 + 0.69),
                                0.06 + k as f32 * 0.02,
                            );
                            b.oval(
                                tip.extend(0.) + off,
                                Vec3::splat(
                                    (0.05 + 0.145 * v) * (t * 8.).min(1.) * (1. - t / 0.37),
                                ),
                                blend(0xb09389, 0xffeecb, v),
                                8,
                            );
                        }
                        dust(
                            &mut b,
                            at - Vec2::Y * g.r().origin as f32,
                            t,
                            palette.clay,
                            1.,
                        );
                    }
                    "explosion"
                        if matches!(
                            timeline::tag(&cue.event, "ammo"),
                            "fruit_down" | "fruit_up"
                        ) =>
                    {
                        orchard::splat(&mut b, at, t, cue.event["ammo"] == "fruit_up")
                    }
                    "explosion" => {
                        if let Some((_, tone, edge)) = chambers::shot(&g.actor().kind) {
                            chambers::impact(&mut b, glow, at, t, tone, edge, &g.actor().kind)
                        } else {
                            burst(props, cast, glow, &mut b, &id, cue, t)
                        }
                    }
                    "ricochet" => motifs::rays(&mut b, at.extend(0.35), t, 0.67, 0xffdc69),
                    "drill" if t < 0.28 => {
                        let entry = xy(cue.from()).extend(1.04);
                        motifs::lash(
                            &mut b,
                            entry,
                            at.extend(1.04),
                            0.053 * (1. - t / 0.28),
                            0xffb059,
                        );
                        motifs::rays(&mut b, entry, t, 0.52, 0xffc056);
                    }
                    "survive" | "shield" if t < 0.79 => {
                        let col = if cue.kind() == "shield" {
                            0x6ed9ff
                        } else {
                            0xffae36
                        };
                        motifs::rays(&mut b, at.extend(0.31) + Vec3::Y * 0.21, t, 0.87, col);
                        motifs::ring(
                            &mut b,
                            at.extend(0.04) + Vec3::Y * (0.05 + t),
                            0.72 - 0.48 * t,
                            0.08 * (1. - t / 0.79),
                            FRAC_PI_2,
                            col,
                        );
                    }
                    "touchdown" if t < 0.48 && g.actor().bonus(g.r(), "landing_range") > 0. => {
                        let radius = g.actor().bonus(g.r(), "landing_range") as f32;
                        motifs::ring(
                            &mut b,
                            at.extend(0.) + Vec3::Y * 0.085,
                            (t / 0.48).sqrt() * radius,
                            0.12 * (1. - t / 0.48),
                            FRAC_PI_2,
                            0xffcb71,
                        );
                    }
                    "pickup" if cue.event["source"] != cue.event["target"] && t < 0.79 => {
                        if let Some(u) = g.units.iter().find(|u| u.id == cue.target()) {
                            let target = xy(u.feet()) + Vec2::Y * 0.51;
                            let f = (t / 0.52).min(1.);
                            let tip = at.lerp(target, f) + Vec2::Y * (1.8 * f * (1. - f));
                            b.emission = 175;
                            motifs::star(&mut b, tip.extend(0.43), 0.21 * (1. - t), 0xffdf63);
                            if t > 0.46 {
                                motifs::rays(&mut b, target.extend(0.47), t - 0.46, 0.75, 0xffdd85);
                            }
                            b.emission = 0;
                        }
                    }
                    "dig" if cue.event["reason"] != "bridge_break" => {
                        debris(&mut b, &g.ground, cue, t, palette)
                    }
                    "land" if show.lost_plane => {
                        if t < 0.61 {
                            let k = t / 0.61;
                            let p = at.extend(0.15);
                            motifs::ring(
                                &mut b,
                                p,
                                0.22 + 1.1 * k,
                                0.064 * (1. - k),
                                FRAC_PI_2,
                                0xb5ecff,
                            );
                            for i in 0..19 {
                                let side = if i % 2 == 0 { 1. } else { -1. };
                                let offset = Vec3::new(
                                    side * (0.2 + hash(i) * 1.45) * k,
                                    (1.8 + hash(i + 7) * 2.6) * k * (1. - k),
                                    hash(i + 21) * 0.36,
                                );
                                let r = (1. - k) * 0.096;
                                b.oval(p + offset, Vec3::new(r, 1.46 * r, r), 0xe0faff, 8);
                            }
                        }
                    }
                    "land" if t < 0.29 && !show.orchard_interception() => {
                        dust(&mut b, at, t, palette.root, 0.92)
                    }
                    "fall"
                        if t < 0.32
                            && show.moving(cue.target()).is_none()
                            && show
                                .latest("fall", cue.target())
                                .is_some_and(|q| (t - q).abs() < 0.00001) =>
                    {
                        dust(&mut b, at, t, palette.root, 1.22)
                    }
                    _ => (),
                }
            }
        } else if let Some(t) = h.charge {
            let heat = h.strength(g) as f32 / h.ceiling(g) as f32;
            let feet = xy(g.actor().feet());
            glow.lamp(
                feet + Vec2::Y * 0.36,
                Vec2::ZERO,
                Vec3::new(heat, heat * 0.51, heat * 0.19) * 0.73,
                0.97,
            );
            for i in 0..12 {
                let t = (t as f32 * (0.83 + heat * 1.38) + i as f32 / 12.).fract();
                let sign = if i % 2 == 0 { 1. } else { -1. };
                let p = feet
                    + Vec2::new(
                        sign * (0.15 + t * (0.56 + heat * 0.28)),
                        0.037 + (t * 3.14159).sin() * heat * 0.12,
                    );
                let size = (1. - t) * heat * 0.068;
                b.oval(
                    p.extend(0.32),
                    Vec3::splat(size),
                    blend(palette.clay, palette.root, hash(1 + i)),
                    8,
                );
            }
        }
        if !b.empty() {
            self.previous = Some(
                props
                    .commands
                    .spawn((
                        Mesh3d(props.meshes.add(b.mesh())),
                        MeshMaterial3d(glow.material.clone()),
                        NotShadowCaster,
                    ))
                    .id(),
            );
        }
    }
}
fn as_point(p: Vec2) -> Point {
    [p.x as f64, p.y as f64]
}
fn projectiles(
    props: &mut Props,
    cast: &mut Cast,
    glow: &mut Glow,
    b: &mut Batch,
    c: &mut Canvas,
    show: &Playback,
) {
    let a = show.before.actor();
    let flare =
        show.before.data.expedition.is_some() && show.cues.iter().any(|c| c.kind() == "flare");
    let schools = crate::theme::schools(&show.before);
    let (model, tone, edge) = if flare {
        ("shot_flare", 0xfffbd1, 0xf89c4b)
    } else if show.motion.plane {
        ("plane", 0xffffef, 0x83c7f5)
    } else if a.count("heal") > 0 {
        ("shot_heal", 0xd9ffb6, 0x30c975)
    } else if a.count("ice") > 0 {
        ("shot_ice", 0xbdfcff, 0x5488ff)
    } else if a.count("fork") > 0 {
        ("shot_fork", 0xffd2ea, 0xe46195)
    } else if a.count("double") > 0 {
        ("shot_double", 0xffcd6f, 0xee5231)
    } else if let Some(shot) = chambers::shot(&a.kind) {
        shot
    } else if a.kind == "pitcher" {
        ("seed", 0xc2ff77, 0x43993a)
    } else if matches!(a.kind.as_str(), "captain" | "elder" | "younger" | "slinger") {
        ("rock", 0xffb966, 0x745760)
    } else {
        ("shot_normal", 0xffffbf, 0xff8d24)
    };
    let mut markers = Vec::<i32>::new();
    for (i, path) in show.motion.paths.iter().enumerate() {
        let Some((p, done)) = flight(path, show.time) else {
            continue;
        };
        if a.kind == "crown" {
            if !done {
                let up = show.fire(i).is_some_and(|e| e.event["ammo"] == "fruit_up");
                orchard::flight(
                    props,
                    cast,
                    b,
                    p,
                    i,
                    (show.time - path.delay as f64 * DT) as f32,
                    up,
                );
            }
            continue;
        }
        let (model, tone, edge) = if show.before.data.expedition.is_some() && !a.human() {
            expedition::enemy_shot(show, i).unwrap_or((model, tone, edge))
        } else if !a.human() && show.before.map().surface == "tower" {
            match show.fire(i).map_or("", |e| timeline::tag(&e.event, "ammo")) {
                "gears" => ("brass_gear", 0xffe770, 0xd8872a),
                "spit" => ("glue_drop", 0x8cfbff, 0x2697e1),
                "barrage" => ("thorn_ray", 0xff88b2, 0xed3b56),
                "pendulum" => ("brass_gear", 0xffc551, 0xff8039),
                _ => (model, tone, edge),
            }
        } else if a.kind == "mirror" || a.kind == "medusa" {
            let event = show.fire(i);
            let ammo = event.map_or("", |e| timeline::tag(&e.event, "ammo"));
            match ammo {
                "collapse" => ("loose_brick", 0xffbc62, 0xee5641),
                "mirror_stone" | "spit_stone" => ("rock", 0xcabeff, 0x9383c9),
                "heal" => ("shot_heal", 0xd9ffb6, 0x30c975),
                "ice" => ("shot_ice", 0xbdfcff, 0x5488ff),
                _ if event.is_some_and(|f| {
                    show.cues.iter().any(|e| {
                        e.kind() == "fire" && e.end == f.end && e.event["shot"] != f.event["shot"]
                    })
                }) =>
                {
                    ("shot_fork", 0xf8c4ff, 0xe66bdc)
                }
                _ if show.motion.paths.len() > show.replies().count() => {
                    ("shot_double", 0xffcd6f, 0xee5231)
                }
                _ => (model, 0xf0d2ff, 0x9e64ff),
            }
        } else {
            (model, tone, edge)
        };
        let elapsed = show.time - path.delay as f64 * DT;
        let tail = ((path.points.len().saturating_sub(1)) as f64 * DT).min(elapsed);
        let mut last = p;
        for j in 1..=if model == "thorn_ray" { 3 } else { 20 } {
            let t = elapsed - j as f64 * 0.014;
            if t > tail {
                continue;
            }
            let Some((sample, _)) = flight(path, t + path.delay as f64 * DT) else {
                break;
            };
            let life = (1. - j as f32 / 21.)
                * if show.motion.plane {
                    (1. - (elapsed - tail) as f32 * 9.).max(0.)
                } else {
                    1.
                };
            if life < 0.001 {
                break;
            }
            let side = Vec2::new(0., (j as f32 * 0.92 + show.time as f32 * 11.).sin() * 0.052)
                * (1. - life);
            let v = sample + side;
            b.emission = (80. + 114. * life) as u8;
            let col = blend(edge, tone, life);
            if model == "plane" {
                for sign in [-1., 1.] {
                    let shift = Vec2::Y * 0.075 * sign;
                    b.rod(
                        (last + shift).extend(-0.23),
                        (v + shift).extend(-0.23),
                        0.016 * life,
                        col,
                    );
                }
            } else {
                b.rod(
                    last.extend(0.),
                    v.extend(0.),
                    (0.052 * life).max(0.004),
                    col,
                );
                let jitter = Vec3::new(hash(j * 29) - 0.5, hash(j + 9) - 0.5, 0.) * (1. - life);
                let radius = 0.039 * life;
                let at = v.extend(0.044) + jitter * 0.41;
                if model == "shot_heal" && j % 4 == 1 {
                    for axis in [Vec3::X, Vec3::Y] {
                        b.rod(
                            at - axis * radius * 2.,
                            at + axis * radius * 2.,
                            0.018 * life,
                            tone,
                        );
                    }
                } else if model == "shot_ice" && j % 3 == 1 {
                    b.tilted(
                        at,
                        Vec3::new(radius, radius * 2.6, radius),
                        Quat::from_rotation_z(j as f32 * 2.3),
                        tone,
                        5,
                    );
                } else {
                    b.oval(at, Vec3::splat(radius), col, 6);
                }
            }
            b.emission = 0;
            last = v;
        }
        if done {
            if flare && elapsed - tail < 34. / 60. {
                let tr = Transform::from_translation(p.extend(0.));
                let anim = sample(props, model, "burst", (elapsed - tail) as f32 * 60.);
                cast.draw(props, &format!("shot{i}"), model, tr, &anim, false);
            } else if show.orchard_airborne() {
                let dir = (p.x - xy(path.points[0]).x).signum();
                let tr = Transform::from_translation(p.extend(0.))
                    .with_rotation(Quat::from_rotation_y(dir * FRAC_PI_2));
                cast.draw(props, &format!("shot{i}"), model, tr, &default(), false);
            } else if show.motion.plane
                && !show.lost_plane
                && !show.orchard_interception()
                && elapsed - tail < 0.24
            {
                // Fold the wings into the landing puff, then sweep the tip away.
                let t = (elapsed - tail) as f32 / 0.24;
                let dir = (p.x - xy(path.points[0]).x).signum();
                let mut place = Transform::from_translation(
                    (p + Vec2::new(dir * 0.32 * t, 0.15 * (t * std::f32::consts::PI).sin()))
                        .extend(0.),
                );
                place.rotation =
                    Quat::from_rotation_y(dir * FRAC_PI_2) * Quat::from_rotation_z(t * 0.8);
                place.scale = Vec3::new(1. - t, 1. - t * t, 1. - t * t);
                cast.draw(props, &format!("shot{i}"), model, place, &default(), false);
            }
            continue;
        }
        let screen = c.lens.project(p);
        if !matches!(model, "loose_brick" | "brass_gear" | "thorn_ray")
            && (screen.y < 133. || !(18.0..1262.).contains(&screen.x))
        {
            let dir = if screen.x < 18. {
                "←"
            } else if screen.x > 1262. {
                "→"
            } else {
                "↑"
            };
            let x = (screen.x as i32).clamp(55, W - 55);
            if let Some(px) = (0..=markers.len() as i32)
                .flat_map(|n| [x - 82 * n, x + 82 * n])
                .find(|&v| {
                    (55..=W - 55).contains(&v) && markers.iter().all(|&m| (m - v).abs() >= 80)
                })
            {
                markers.push(px);
                c.label(px, 144, &format!("{dir} {:.1}", p.y), tone);
            }
        }
        let before = flight(path, (show.time - DT).max(path.delay as f64 * DT)).map_or(p, |v| v.0);
        let ahead = flight(path, show.time + DT).map_or(p, |v| v.0);
        let d = (ahead - before).normalize_or_zero();
        let angle = d.y.atan2(d.x);
        if chambers::projectile(b, p, angle, elapsed as f32, &a.kind, tone, edge) {
            continue;
        }
        let rotation = if show.motion.plane {
            Quat::from_rotation_z(d.y * 0.15 * d.x.signum())
                * Quat::from_rotation_y(FRAC_PI_2 * d.x.signum())
        } else {
            Quat::from_rotation_z(angle) * Quat::from_rotation_x(elapsed as f32 * 13.)
        };
        let mut tr = Transform::from_translation(p.extend(0.)).with_rotation(rotation);
        if model == "loose_brick" {
            tr.rotation =
                Quat::from_rotation_z((i as f32 * 3. + elapsed as f32 * 2.6).sin() * 0.43)
                    * Quat::from_rotation_y(elapsed as f32 * 4.);
            tr.scale = Vec3::splat(0.91);
        }
        if model == "glue_drop" {
            tr.scale = Vec3::splat(1.22);
            tr.rotation = Quat::from_rotation_z(angle);
        }
        if model == "brass_gear" {
            tr.rotation = Quat::from_rotation_z(elapsed as f32 * 9. + i as f32);
            tr.scale = Vec3::splat(1.42);
            if show.fire(i).is_some_and(|e| e.event["ammo"] == "pendulum") {
                tower::weight(b, p, xy(path.points[0]));
                continue;
            }
        }
        if model == "thorn_ray" {
            tr.rotation = Quat::IDENTITY;
            tr.scale = Vec3::splat(1.19);
            // Keep the point of the ray, not the middle, on the impact track.
            tr.translation.y += 0.29;
        }
        if model == "rock" {
            tr.scale = Vec3::splat(match a.kind.as_str() {
                "slinger" => 0.5,
                "younger" => 0.85,
                "elder" => 1.94,
                _ => 1.64,
            });
        }
        cast.draw(
            props,
            &format!("shot{i}"),
            model,
            tr,
            &sample(props, model, "idle", elapsed as f32 * 60.),
            false,
        );
        if a.human() && !show.motion.plane && !flare && show.before.data.expedition.is_some() {
            expedition::trim(
                props,
                cast,
                &schools,
                &show.before,
                b,
                i,
                tr,
                elapsed as f32,
            );
        }
        glow.lamp(p, Vec2::ZERO, rgb(tone) * 0.74, 0.72);
    }
}
fn dust(b: &mut Batch, p: Vec2, t: f32, colour: u32, strength: f32) {
    for k in 0..10 {
        let x = (hash(k + 1) * 0.98 + 0.67) * strength * if k % 2 == 0 { 1. } else { -1. };
        let y = 0.07 + hash(k * 71) * 0.2;
        let life = (1. - t / 0.36).max(0.);
        if life <= 0. {
            continue;
        }
        let v = p + Vec2::new(x * (0.07 + t), 0.03 + y * (1. - life));
        b.oval(
            v.extend(0.23),
            Vec3::new(0.115, 0.08, 0.075) * life * strength,
            blend(colour, 0xffecac, hash(k) * 0.64),
            8,
        );
    }
}
fn burst(
    props: &mut Props,
    cast: &mut Cast,
    glow: &mut Glow,
    b: &mut Batch,
    id: &str,
    cue: &Cue,
    t: f32,
) {
    let p = xy(cue.at);
    let (model, light, edge) = match timeline::tag(&cue.event, "ammo") {
        "barrage" | "gears" | "pendulum" | "spit" => {
            tower::burst(b, glow, cue, t);
            return;
        }
        "collapse" => {
            dust(b, p, t, 0x965451, 1.8);
            motifs::rays(b, p.extend(0.23), t, 0.97, 0xf48632);
            if t < 0.54 {
                for j in 0..12 {
                    let v = (hash(j + 9) - 0.5) * 3.94;
                    let y = (2.3 + hash(32 + j) * 1.1) * t - 7. * t * t;
                    let at = Vec3::new(p.x + v * t, p.y + 0.08 + y.max(0.), 0.39);
                    let size = 0.12 * (1. - t / 0.54);
                    b.tilted(
                        at,
                        Vec3::new(size * 1.5, size, size),
                        Quat::from_rotation_z(5. * t + v),
                        blend(0x885063, 0xeaa353, hash(j * 37)),
                        5,
                    );
                }
            }
            return;
        }
        "toss" => ("blast_fire", 0xe3ff86, 0x9fcd26),
        "ice" => ("blast_ice", 0xafffff, 0x3fcaff),
        "heal" => ("blast_heal", 0xeaffda, 0x43e481),
        _ => ("blast_fire", 0xfff6c8, 0xff7623),
    };
    let intensity = (1. - t / 0.42).max(0.);
    if intensity > 0. {
        glow.lamp(p, Vec2::ZERO, rgb(edge) * 3.7 * intensity * intensity, 2.38);
    }
    for (kind, model, start) in [("core", model, 0.), ("haze", "blast_smoke", 4. / 60.)] {
        if kind == "haze" && edge != 0xff7623 {
            continue;
        }
        let u = (t - start) * 60.;
        if u < 0. || u > if kind == "core" { 32. } else { 44. } {
            continue;
        }
        let offset = if kind == "haze" {
            Vec3::new(0.19 * t, t * 0.79, 0.12)
        } else {
            Vec3::Z * 0.47
        };
        let pose = sample(props, model, "burst", u);
        cast.draw(
            props,
            &format!("{id}-{kind}"),
            model,
            Transform::from_translation(p.extend(0.) + offset)
                .with_scale(Vec3::splat(if kind == "haze" { 1.18 } else { 1.48 })),
            &pose,
            false,
        );
    }
    if t < 0.23 {
        b.emission = 163;
        let k = (t / 0.23).min(1.);
        if k < 0.42 {
            b.oval(
                p.extend(0.53),
                Vec3::splat(0.16 + (1. - k / 0.42) * 0.21),
                light,
                18,
            );
        }
        let radius = 0.27 + 0.68 * (1. - (1. - k).powi(2));
        for j in 0..24 {
            let ray = |f: f32| Vec3::new(f.cos(), f.sin(), 0.);
            let a = j as f32 * TAU / 24.;
            let from = p.extend(0.56) + ray(a) * radius;
            let to = p.extend(0.56) + ray(a + TAU / 24.) * radius;
            b.rod(from, to, 0.042 * (1. - k), blend(light, edge, k));
            if j % 2 == 0 {
                let x = p.extend(0.54) + ray(a) * (0.36 + 0.65 * k) * (0.88 + hash(j) * 0.4);
                b.rod(x, x + ray(a) * (0.23 * (1. - k)), 0.052 * (1. - k), light);
            }
        }
        b.emission = 0;
    }
}
fn debris(b: &mut Batch, g: &Ground, cue: &Cue, t: f32, col: Palette) {
    let Some(cells) = cue.event["cells"].as_array() else {
        return;
    };
    let p = xy(cue.at);
    if cells.is_empty() {
        if t < 0.29 {
            dust(b, p, t, col.rock, 0.85);
        }
        return;
    }
    if t > 1.02 {
        return;
    }
    let cell = g.cell as f32;
    let groups = cells.len().div_ceil(7).clamp(1, 54);
    for i in 0..groups {
        let k = i as u32 * 241 + 11;
        let source = &cells[i * cells.len() / groups];
        let pos = Vec2::new(
            source[0].as_f64().unwrap_or_default() as f32 + 0.5,
            source[1].as_f64().unwrap_or_default() as f32 + 0.5,
        ) * cell;
        let material = if pos.y > p.y - 0.14 {
            col.grass
        } else if pos.y > p.y - 0.31 {
            col.root
        } else {
            col.clay
        };
        let r = cell
            * (cells.len() as f32 / groups as f32 / std::f32::consts::PI).sqrt()
            * (0.58 + 0.86 * hash(k + 1));
        let vx = (pos.x - p.x) * 4.6 + hash(k) * 2.3 - 1.15;
        let vy = 2.55 + hash(k + 3) * 2.17;
        let (v, count) = chip(g, p, Vec2::new(vx, vy), t, r);
        let age = (t - 0.68).max(0.) / 0.34;
        let shrink = (1. - age).max(0.)
            * if count >= 2 {
                (1. - (t - 0.48).max(0.) * 2.1).max(0.)
            } else {
                1.
            };
        if shrink < 0.02 {
            continue;
        }
        let rot = Quat::from_rotation_z(t * vx * 4.);
        let at = v.extend(0.07 + hash(k * 11) * 0.67);
        b.tilted(
            at,
            Vec3::new(1.19, 0.82, 0.92) * r * shrink,
            rot,
            blend(material, col.deep, hash(k + 9) * 0.38),
            9,
        );
    }
}
pub fn chip(g: &Ground, p: Vec2, mut velocity: Vec2, t: f32, r: f32) -> (Vec2, u8) {
    let mut at = p;
    let mut bounces = 0;
    let mut remaining = t;
    while remaining > 0.000001 {
        let dt = remaining.min(1. / 120.);
        remaining -= dt;
        velocity.y -= 15.4 * dt;
        let to = at + velocity * dt;
        if let Some(q) = g.hit(as_point(at), as_point(to), r as f64 * 0.94) {
            at = at.lerp(to, q as f32);
            if velocity.y <= 0. {
                at.y += 0.001;
                if bounces >= 2 {
                    break;
                }
                velocity.y *= -0.39;
                velocity.x *= 0.72;
                bounces += 1;
            } else {
                velocity.x *= -0.55;
                at.y += 0.01;
            }
        } else {
            at = to;
        }
    }
    (at, bounces)
}
// Show only impacts that have already landed. The newest cue anchors the
// running total, even when a shot has moved the target across the board.
fn burst_total(resolved: &[Cue], newest: &Cue, barrage: bool) -> Option<Cue> {
    let mut count = 0;
    let mut value = 0_i64;
    let mut blocked = 0_i64;
    for hit in resolved {
        if hit.kind() == newest.kind() && hit.target() == newest.target() {
            count += 1;
            value += hit.event["value"].as_i64().unwrap_or_default();
            blocked += hit.event["blocked"].as_i64().unwrap_or_default();
        }
    }
    if !barrage && count <= 1 {
        return None;
    }
    let mut event = newest.event.clone();
    event["value"] = value.into();
    event["blocked"] = blocked.into();
    event[if barrage { "hits" } else { "burst_hits" }] = count.into();
    Some(Cue {
        at: newest.at,
        start: newest.start,
        end: newest.end,
        facing: newest.facing,
        event,
    })
}

#[test]
fn volley_numbers_follow_resolved_hits_per_target_and_keep_healing_separate() {
    let shot = |kind: &str, target: &str, amount: i64| Cue {
        at: [amount as f64, 0.],
        start: 0.,
        end: 0.,
        facing: None,
        event: serde_json::json!({"kind":kind,"target":target,"value":amount,"blocked":2}),
    };
    let cues = [
        shot("damage", "a", 12),
        shot("damage", "b", 20),
        shot("heal", "a", 8),
        shot("damage", "a", 15),
        shot("damage", "a", 40),
    ];
    assert!(burst_total(&cues[..3], &cues[0], false).is_none());
    let total = burst_total(&cues[..4], &cues[3], false).unwrap();
    assert_eq!(total.event["value"], 27);
    assert_eq!(total.event["blocked"], 4);
    assert_eq!(total.event["burst_hits"], 2);
    assert_eq!(total.at, [15., 0.]);
    let flurry = burst_total(&cues, &cues[4], true).unwrap();
    assert_eq!(flurry.event["value"], 67);
    assert_eq!(flurry.event["hits"], 3);
    let shields = [
        shot("shield", "a", 400),
        shot("shield", "b", 400),
        shot("shield", "a", 400),
    ];
    let bonus = burst_total(&shields, &shields[2], false).unwrap();
    assert_eq!(bonus.kind(), "shield");
    assert_eq!(bonus.event["value"], 800);
}

pub fn feedback(
    c: &mut Canvas,
    g: &Game,
    h: &Hud,
    s: &Playback,
    tags: &mut crate::view::tags::Names,
) {
    if s.deck_burst() {
        return;
    }
    if g.data.expedition.is_some() && s.cues.iter().any(|c| c.kind() == "wave_start") {
        wave::draw(c, g, h, s, tags);
        return;
    }
    let grouped = s
        .attack
        .as_ref()
        .is_some_and(|a| matches!(a.skill.as_str(), "barrage" | "fruit_down" | "fruit_up"));
    let volley =
        g.data.expedition.is_some() && s.before.actor().human() && !s.motion.paths.is_empty();
    let mut summed = Vec::new();
    for cue in s.recent().filter(|cue| {
        matches!(
            cue.kind(),
            "heal" | "damage" | "shield" | "survive" | "revive"
        )
    }) {
        let barrage = grouped && cue.kind() == "damage";
        let mut total = None;
        if barrage || (volley && matches!(cue.kind(), "damage" | "heal" | "shield")) {
            let key = (cue.kind(), cue.target());
            if summed.contains(&key) {
                continue;
            }
            summed.push(key);
            total = burst_total(&s.cues[..s.next], cue, barrage);
        }
        numbers(
            c,
            g,
            h,
            total.as_ref().unwrap_or(cue),
            s.elapsed(cue),
            tags,
            !s.motion.paths.is_empty(),
        );
    }
}
fn numbers(
    c: &mut Canvas,
    g: &Game,
    h: &Hud,
    cue: &Cue,
    t: f32,
    tags: &mut crate::view::tags::Names,
    projectile: bool,
) {
    if t > 0.9 {
        return;
    }
    let e = &cue.event;
    let val = e[if matches!(cue.kind(), "survive" | "revive") {
        "hp"
    } else {
        "value"
    }]
    .as_i64()
    .unwrap_or_default();
    let heal = cue.kind() != "damage";
    if heal && val == 0 {
        return;
    }
    let Some((seat, u)) = g
        .units
        .iter()
        .enumerate()
        .find(|(_, u)| u.id == cue.target())
    else {
        return;
    };
    if g.data.expedition.is_some() && !crate::expedition::visible(g, seat) {
        return;
    }
    let point = timeline::point(&e["impact"]);
    let front = (point[0] - cue.at[0]) * cue.facing.unwrap_or(u.facing).sign() >= 0.;
    let blocked = e["blocked"].as_i64().unwrap_or(0);
    // A pan, bell or jar registers a strike without losing health. Its
    // moving weight, ringing note or refill is the feedback for that hit.
    let mechanism = u.passive && matches!(g.map().surface.as_str(), "kiln" | "harbor");
    if (u.kind.starts_with("joker_") || mechanism) && val == 0 && blocked == 0 {
        return;
    }
    let reflected = cue.kind() == "damage"
        && u.human()
        && g.actor().human()
        && g.units
            .iter()
            .any(|o| o.kind == "heart" && o.id == e["source"]);
    let wave = e["wave_total"] == true;
    let badge = if wave {
        if blocked > 0 { "absorbed" } else { "" }
    } else if !heal && e["burst_hits"].is_number() {
        "xp_salvo_hits"
    } else if reflected {
        "reflected"
    } else if e["hits"].is_number() {
        if g.actor().kind == "crown" {
            "rain_hits"
        } else {
            "barrage_hits"
        }
    } else if !heal && u.kind == "heart" && blocked == 0 && val == 0 && u.value("damage_left") == 0
    {
        "heart_full"
    } else if cue.kind() == "revive" && g.retries() {
        "back_full"
    } else if u.kind == "roller" && !heal {
        if u.status("stuck") > 0 {
            "shell_crack"
        } else {
            "shell_guard"
        }
    } else if matches!(cue.kind(), "shield" | "survive" | "revive") {
        cue.kind()
    } else if heal {
        ""
    } else if u.kind == "ice_wall" {
        "wall_damage"
    } else if blocked > 0 {
        "absorbed"
    } else if u.kind == "captain" {
        if front || point[1] >= cue.at[1] + u.height {
            "shell_block"
        } else {
            "shell_rear"
        }
    } else if cue.strikes_scales(u) {
        "scales_guard"
    } else if u.tired > 1. {
        "tired_hit"
    } else if !projectile {
        ""
    } else if point[1] >= cue.at[1] + u.height - 0.04 {
        "head_hit"
    } else if (point[0] - cue.at[0]) * cue.facing.unwrap_or(u.facing).sign() < -u.width * 0.39 {
        "back_hit"
    } else if u.at(cue.at[0], cue.at[1]).gap(point) <= g.r().full_range {
        "full_hit"
    } else {
        ""
    };
    let color = if wave && heal {
        0x87ffb9
    } else if reflected && blocked == 0 {
        0xff84bb
    } else if blocked > 0 || cue.kind() == "shield" || badge == "wall_damage" {
        0x8ffaff
    } else if cue.kind() == "survive" {
        0xffce6a
    } else if heal {
        0x87ffb9
    } else if badge == "shell_block" {
        0xc1deea
    } else if badge.is_empty() {
        0xffede0
    } else {
        0xffcf54
    };
    let digits = if wave && val == 0 {
        "0".into()
    } else if blocked > 0 && val == 0 {
        format!("−{blocked}")
    } else if badge == "heart_full" {
        "0".into()
    } else {
        format!(
            "{}{val}",
            if cue.kind() == "survive" {
                ""
            } else if heal {
                "+"
            } else {
                "−"
            }
        )
    };
    let fade = (1. - ((t - 0.69) / 0.21).clamp(0., 1.)).sqrt();
    let size = ((22. + (val as f32 * 0.057).min(17.))
        * (1. + 0.23 * (1. - t / 0.18).max(0.))
        * fade) as i32;
    if size < 10 {
        return;
    }
    let anchor = if g.retries() && cue.kind() == "survive" {
        xy(u.feet())
    } else {
        xy(cue.at)
    };
    let mut at = c
        .lens
        .project(anchor + Vec2::new(0.09, u.height as f32 + 0.72));
    let head = c.lens.project(anchor + Vec2::Y * u.height as f32);
    let icons = if crate::view::tags::statuses(u).is_empty() {
        0.
    } else {
        23.
    };
    let intent = if u.boss || !u.human() && g.actor().id == u.id {
        31.
    } else {
        0.
    };
    at.y = at.y.min(head.y - 37. - icons - intent - size as f32);
    at.y -= 32. * (1. - (-t * 11.).exp()) + 15. * t;
    at.x += t * 21.;
    if at.x < 0. || at.x > W as f32 {
        return;
    }
    let shadow = 0x48202b;
    let label = if badge == "xp_salvo_hits" {
        c.word(badge).replace("{0}", &e["burst_hits"].to_string())
    } else if reflected && blocked > 0 {
        format!("{} · {} {blocked}", c.word("reflected"), c.word("absorbed"))
    } else if matches!(badge, "barrage_hits" | "rain_hits") {
        format!("{} × {}", c.word(badge), e["hits"])
    } else if !wave && blocked > 0 && val > 0 {
        format!("{} {blocked}", c.word("absorbed"))
    } else if badge.is_empty() {
        String::new()
    } else {
        c.word(badge)
    };
    let label = if !wave && !heal && u.human() && g.actor().kind == "roller" {
        let target = crate::view::tags::name(c, h, g, seat);
        if label.is_empty() {
            target
        } else {
            format!("{target} · {label}")
        }
    } else {
        label
    };
    let dw = c.width(&digits, size);
    let lw = c.width(&label, 15);
    let width = dw.max(lw) + 8;
    let pad = if label.is_empty() { 0 } else { 19 };
    let (left, top) = tags.number(
        at.x as i32 - width / 2,
        at.y as i32 - 22 - pad,
        width,
        size + pad + 8,
    );
    let x = left + (width - dw) / 2;
    let y = top + pad;
    for (dx, dy) in [(-2, -1), (-2, 2), (2, -1), (2, 2), (0, 3)] {
        c.text(x + dx, y + dy, size, shadow, &digits);
    }
    c.text(x, y, size, color, &digits);
    if !label.is_empty() {
        let x = left + (width - lw) / 2;
        for dx in [-1, 1] {
            c.text(x + dx, top + 2, 15, shadow, &label);
            c.text(x + dx, top, 15, shadow, &label);
        }
        c.text(x, top + 1, 15, color, &label);
    }
}

/// The wind-up travels along the surface. The final heave, thrown stones
/// and damage all start on the recorded strike, even in a fast replay.
fn quake(b: &mut Batch, g: &Game, glow: &mut Glow, t: f32) {
    if !(-0.25..=0.64).contains(&t) {
        return;
    }
    let origin = xy(g.actor().feet());
    let reach = g.units[..g.seats]
        .iter()
        .map(|u| (u.x as f32 - origin.x).abs())
        .fold(1., f32::max);
    let push = reach * (1. + t * 4.).clamp(0., 1.);
    b.emission = 202;
    for side in [-1., 1.] {
        let mut last = None;
        for i in 0..=((reach + 0.32) / 0.16) as u32 {
            let d = i as f32 * 0.16;
            if d > push + 0.21 {
                break;
            }
            let x = origin.x + side * d;
            let Some(y) = g.ground.surface(x as f64, g.ground.top(), 0.04) else {
                last = None;
                continue;
            };
            let v = hash(i * 79 + 15);
            let wave = (1. - (d - push).abs() / 1.05).max(0.);
            let fade = (1. - t.max(0.) / 0.5).max(0.);
            let p = Vec3::new(
                x,
                y as f32 + 0.02 + v * (0.06 + 0.13 * wave) * fade,
                0.66 + 0.18 * v,
            );
            if let Some(prev) = last
                && p.distance(prev) < 0.48
                && fade > 0.
            {
                b.rod(
                    prev,
                    p,
                    fade * (0.035 + wave * 0.05),
                    if wave > 0.45 { 0xfff6b2 } else { 0xff9e36 },
                );
            }
            last = Some(p);
            if (0. ..0.55).contains(&t) && i % 3 == 0 {
                let f = t / 0.55;
                let lift = 4. * f * (1. - f);
                b.emission = 0;
                b.oval(
                    p + Vec3::new((v - 0.5) * f, (0.23 + 0.57 * v) * lift, 0.18),
                    Vec3::splat((0.065 + 0.092 * v) * (1. - f)),
                    blend(0x693729, 0xc28a4c, v),
                    7,
                );
                b.emission = 202;
            }
        }
    }
    b.emission = 0;
    if (0. ..0.34).contains(&t) {
        for u in &g.units[..g.seats] {
            glow.lamp(
                xy(u.feet()),
                Vec2::ZERO,
                Vec3::new(2.2, 0.8, 0.27) * (1. - t / 0.34),
                1.,
            );
        }
    }
}

fn celebrate(b: &mut Batch, g: &Game, age: f32) {
    let t = age - 0.43;
    if t < 0. {
        return;
    }
    b.emission = 160;
    for (j, u) in g.units[..g.seats]
        .iter()
        .enumerate()
        .filter(|(_, u)| u.alive())
    {
        for i in 0..24 {
            let seed = 351 * j as u32 + i * 571 + 23;
            let p = t - hash(seed) * 0.5;
            if !(0. ..1.44).contains(&p) {
                continue;
            }
            let dx = (hash(seed + 1) - 0.5) * 3.6;
            let y = 0.35 + (3.65 + 1.88 * hash(seed + 2)) * p - 3.47 * p * p;
            if y < 0.09 {
                continue;
            }
            let pos = xy(u.feet()).extend(-0.27) + Vec3::new(dx * (0.21 + p * 0.83), y, 0.);
            let width = (1.44 - p).min(1.) * (0.018 + hash(seed + 3) * 0.019);
            let rgb = [0xffe075, 0xff7055, 0x89ffe0, 0xfff4ba, 0x74b6ff][i as usize % 5];
            b.tilted(
                pos,
                Vec3::new(width, width * 1.85, width * 0.49),
                Quat::from_rotation_z(p * dx * 7.),
                rgb,
                6,
            );
        }
    }
    b.emission = 0;
}

fn warnings(b: &mut Batch, g: &Game, s: Option<&Playback>, clock: f32) {
    let shimmer = 0.5 + 0.5 * (clock * 6.8).sin();
    for u in g.units.iter().filter(|u| {
        u.alive()
            && !u.frozen
            && u.next_move != "revive"
            && !matches!(
                u.kind.as_str(),
                "flytrap" | "roller" | "crown" | "thorn_wall"
            )
            && !u.shadows.is_empty()
    }) {
        if s.is_some_and(|s| {
            g.actor().id == u.id
                && s.attack.as_ref().is_some_and(|atk| {
                    if matches!(
                        atk.skill.as_str(),
                        "gears" | "pendulum" | "barrage" | "heartbeat"
                    ) {
                        false
                    } else if atk.skill == "collapse" {
                        s.latest("explosion", "").is_some()
                    } else {
                        s.time >= atk.hit
                    }
                })
        }) {
            continue;
        }
        // A press selects whoever is closest inside a band, even if the
        // originally marked player escaped. Mark the reach from the body.
        let band = (u.next_move == "press")
            .then(|| {
                g.data.monsters[&u.kind]
                    .moves
                    .iter()
                    .find(|m| m.id == "press")
                    .map(|m| m.near as f32)
            })
            .flatten();
        for &at in &u.shadows {
            let center =
                xy(if band.is_some() { u.feet() } else { at }).extend(0.) + Vec3::Y * 0.021;
            let r = if let Some(radius) = band {
                radius
            } else if u.kind == "clock" {
                u.status("reach") as f32 * 0.001
            } else if u.kind == "heart" {
                u.value("barrage_radius") as f32 * 0.001
            } else if u.next_move == "split" {
                u.width as f32 * 0.33
            } else if u.next_move == "collapse" {
                g.data.monsters[&u.kind]
                    .moves
                    .iter()
                    .find(|m| m.id == u.next_move)
                    .map_or(0.65, |m| m.radius as f32)
            } else if u.next_move == "jump" {
                u.width as f32 * 0.55
            } else {
                0.58
            };
            let col = if u.next_move == "split" {
                0x4bceff
            } else {
                blend(0xff1029, 0xff4826, shimmer)
            };
            b.emission = 113;
            for i in 0..40 {
                if i % 4 == 0 {
                    continue;
                }
                let dot = |j: f32| {
                    let a = j * TAU / 40. + clock * 0.74;
                    center + Vec3::new(a.cos() * r, 0.018, a.sin() * 0.8)
                };
                b.rod(dot(i as f32), dot(i as f32 + 1.), 0.03, col);
            }
            for dx in [-1., 1.] {
                let p = center + Vec3::new(dx * (r + 0.07), 0.13 + 0.08 * shimmer, 0.37);
                let mark = p + Vec3::Y * 0.025;
                b.rod(mark, mark + Vec3::Y * 0.13, 0.038, col);
                b.rod(p - Vec3::Y * 0.056, p - Vec3::Y * 0.031, 0.036, col);
            }
            b.emission = 0;
        }
    }
}
