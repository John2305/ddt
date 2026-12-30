//! Field effects for a run. The team inventory, terrain and visibility are
//! owned by the simulation. Only presentation time is sampled here.
use super::{motifs::*, *};
use crate::theme::Light;
use ddt_core::Unit;
use serde_json::Value;

mod room;
mod suits;
mod trench;
mod vault;

fn value(v: &Value, default: f32) -> f32 {
    v.as_f64().map_or(default, |f| f as f32)
}

fn at(v: &Value) -> Vec2 {
    xy(timeline::point(v))
}

fn points(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

fn tracer(glow: &mut Glow, p: Vec2, r: f32, energy: f32) {
    glow.reveal(p, r, energy);
    glow.lamp(
        p,
        Vec2::ZERO,
        Vec3::new(0.24, 0.126, 0.035) * energy,
        r.min(1.18),
    );
}

/// Illuminate the foreground, not the HUD. The flight itself reveals a
/// growing prefix. After touchdown, the persistent path takes its place.
pub(crate) fn light(
    light: &mut Light,
    glow: &mut Glow,
    g: &Game,
    view: &Value,
    play: Option<&Playback>,
) {
    let Some(e) = g.data.expedition.as_deref() else {
        return;
    };
    light.bleach = suits::bleach(g, play, glow);
    light.transfer = value(&view["jokers"]["transfer"], 0.).clamp(0., 0.5);
    if !g.dark() {
        return;
    }
    let vision = value(&view["light_radius"], 2.5);
    light.night = (0.40 + 0.076 * g.stage as f32).min(0.975);
    for u in g.units.iter().filter(|u| u.alive()) {
        let p = xy(u.feet());
        if u.human() {
            let r = if e.carrier == u.id {
                vision.max(value(&view["amulet_light"], 3.8))
            } else {
                vision
            };
            glow.reveal(p, r, 1.);
            glow.lamp(
                p + Vec2::Y * 0.42,
                Vec2::ZERO,
                Vec3::new(0.61, 0.39, 0.16),
                2.18,
            );
        }
        if u.status("burning") > 0 {
            let p = p + Vec2::Y * (u.height as f32 * 0.48);
            glow.reveal(p, 1.38, 1.);
            glow.lamp(p, Vec2::ZERO, Vec3::new(1.26, 0.38, 0.07), 1.86);
        }
    }
    for beam in &e.lights {
        let radius = beam.radius as f32;
        if beam.points.len() == 1 {
            let p = xy(beam.points[0]);
            glow.reveal(p, radius, 0.92);
            glow.lamp(p, Vec2::ZERO, Vec3::new(0.17, 0.97, 1.13), radius);
            continue;
        }
        let power = if g.map().name == "lockhouse" {
            1.
        } else {
            (0.52 + 0.16 * beam.rounds as f32).min(1.)
        };
        for (j, &p) in beam.points.iter().enumerate() {
            if j % 2 == 0 || j + 1 == beam.points.len() {
                tracer(glow, xy(p), radius, power);
            }
        }
    }
    let Some(s) = play else { return };
    if let Some(c) = s.cues.iter().find(|c| c.kind() == "flare")
        && let Some(path) = s.motion.paths.first()
        && let Some((head, done)) = flight(path, s.time)
    {
        let r = value(&c.event["radius"], 1.65);
        let tick = (s.time / DT - path.delay as f64).max(0.);
        if !done {
            let mut anchor = Vec2::splat(-10.);
            for p in path.points.iter().take(tick as usize + 1) {
                if anchor.distance_squared(xy(*p)) >= 0.16 {
                    anchor = xy(*p);
                    tracer(glow, anchor, r, 1.);
                }
            }
        }
        let t = ((tick + 1. - path.points.len() as f64).max(0.) / 50.) as f32;
        if t < 1. {
            glow.reveal(head, r * (1. - t * 0.3), 1. - t);
            glow.lamp(head, Vec2::ZERO, Vec3::new(1.92, 0.94, 0.32) * (1. - t), r);
        }
    }
    for c in s.recent() {
        let t = s.elapsed(c);
        if c.kind() == "flash" && t < 0.37 {
            let r = value(&c.event["radius"], 1.1);
            glow.reveal(xy(c.at), r + 0.65, (1. - t / 0.37).sqrt());
        }
    }
}

pub(super) fn draw(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    play: Option<&Playback>,
    clock: f32,
) {
    let view = crate::expedition::view(g);
    if !g.selecting() {
        vault::draw(props, cast, b, glow, g, &view, play, clock);
        trench::draw(props, cast, b, glow, g, &view, play, clock);
        suits::draw(props, cast, b, glow, g, &view, play, clock);
        room::draw(b, glow, g, &view, play, clock);
    }
    for (i, u) in g.units.iter().enumerate().skip(g.seats) {
        if !u.alive() || !u.visible() || u.role != "monster" {
            continue;
        }
        if !crate::expedition::visible(g, i) {
            glimmer(b, u, clock + hash(i as u32 * 13) * 6.);
            continue;
        }
        let p = xy(u.feet());
        room::unit(b, u, play, clock);
        if u.status("burning") > 0 {
            for j in 0..6u32 {
                let f = (clock * 1.67 + hash(j + i as u32)).fract();
                let q = p + Vec2::new(
                    (j as f32 * 3.3 + clock * 5.).sin() * 0.21,
                    u.height as f32 * (0.18 + f),
                );
                b.emission = 180;
                b.tilted(
                    q.extend(0.28),
                    Vec3::new(0.061, 0.15, 0.035) * (1. - f * 0.89),
                    Quat::from_rotation_z(0.4 * (clock * 5. + j as f32).sin()),
                    blend(0xffca5d, 0xfd5030, f),
                    6,
                );
            }
            b.emission = 0;
        }
        if let Some(s) = play
            && let Some(cue) = s.cues.iter().find(|e| e.kind() == "wave_start")
            && s.time >= cue.end
            && s.time - cue.end < 0.4
            && points(&cue.event["attackers"]).any(|a| a["id"] == u.id)
        {
            let a = ((s.time - cue.end) as f32 / 0.4 * FRAC_PI_2 * 2.)
                .sin()
                .max(0.);
            let middle = p + Vec2::Y * u.height as f32 * 0.5;
            glow.lamp(middle, Vec2::ZERO, Vec3::new(2., 0.97, 0.36) * a, 1.38);
            b.emission = 184;
            for side in [-1., 1.] {
                let end = middle + Vec2::X * side * (u.width as f32 * 0.46 + 0.13);
                star(b, end.extend(0.24), 0.14 * a, 0xffdc6c);
            }
            b.emission = 0;
        }
    }
}

// No silhouettes, nameplates or attack beams leak a monster's identity.
fn glimmer(b: &mut Batch, u: &Unit, t: f32) {
    let phase = (t / 3.28).fract();
    let blink = ((phase - 0.82).abs() * 41.).clamp(0.08, 1.);
    let p = xy(u.feet()) + Vec2::Y * (u.height as f32 * 0.64 + 0.028 * (t * 4.).sin());
    b.tag = -5;
    b.emission = 118;
    if u.kind == "eclipse" {
        let phase = (t * 2.8).sin().max(0.);
        star(b, p.extend(0.1), 0.04 + 0.10 * phase, 0xf8d382);
    } else {
        for s in [-1., 1.] {
            b.tilted(
                p.extend(0.2) + Vec3::X * (s * 0.081),
                Vec3::new(0.041, 0.057 * blink, 0.021),
                Quat::from_rotation_z(-s * 0.29),
                0xf3cd7b,
                8,
            );
        }
    }
    b.tag = 0;
    b.emission = 0;
}

pub(super) fn enemy_shot(s: &Playback, i: usize) -> Option<(&'static str, u32, u32)> {
    let fire = s.fire(i)?;
    let owner = timeline::tag(&fire.event, "source");
    let kind = s.before.units.iter().find(|u| u.id == owner)?.kind.as_str();
    match (kind, timeline::tag(&fire.event, "ammo")) {
        ("letter_d", _) => Some(("shot_normal", 0xffec78, 0xe93a24)),
        ("pitcher" | "orchard_slinger", _) => Some(("seed", 0xc2ff77, 0x43993a)),
        ("captain" | "elder" | "younger" | "slinger", _)
        | (_, "trench_stone" | "spit_stone" | "mirror_stone") => Some(("rock", 0xeab57f, 0x745760)),
        (_, "heart_toss") => Some(("card_pip", 0xffcabb, 0xe63360)),
        (_, "queen_fan") => Some(("card_back", 0xffedae, 0xef9638)),
        (_, "gears" | "pendulum") => Some(("brass_gear", 0xffe770, 0xd8872a)),
        (_, "spit") => Some(("glue_drop", 0x8cfbff, 0x2697e1)),
        (_, "barrage") => Some(("thorn_ray", 0xff88b2, 0xed3b56)),
        _ => None,
    }
}

pub(super) fn trim(
    props: &mut Props,
    cast: &mut Cast,
    schools: &[&str],
    g: &Game,
    b: &mut Batch,
    i: usize,
    tr: Transform,
    age: f32,
) {
    for school in schools {
        let model = format!("trim_{school}");
        if !props.kit.library.models.contains_key(&model) {
            continue;
        }
        cast.draw(
            props,
            &format!("trim/{i}/{school}"),
            &model,
            tr,
            &sample(props, &model, "idle", age * 60.),
            false,
        );
    }
    if let Some(e) = g.data.expedition.as_deref() {
        // A short train of satellites follows the shell's own local frame.
        for (j, _) in e.relics.iter().enumerate().take(5) {
            let phase = age * 5.7 + j as f32 * 2.4;
            let p = tr.transform_point(Vec3::new(
                -0.23 - j as f32 * 0.074,
                0.18 * phase.sin(),
                0.18 * phase.cos(),
            ));
            b.emission = 151;
            b.oval(p, Vec3::splat(0.042), 0xffcb54, 6);
            b.emission = 0;
        }
    }
}
