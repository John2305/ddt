//! The public ditch report already accounts for the original slope, bridges
//! and the three classes of walkers. Never infer a find from a hidden site.
use super::*;

fn stops(gap: &Value, thresholds: &Value, tier: usize) -> Option<bool> {
    if let Some(v) = gap["footprints"][tier].as_bool() {
        return Some(v);
    }
    let [depth, width] = [thresholds[tier][0].as_f64()?, thresholds[tier][1].as_f64()?];
    let span = gap["width"]
        .as_f64()
        .or_else(|| Some(gap["right"].as_f64()? - gap["left"].as_f64()?))?;
    Some(gap["depth"].as_f64()? + 1e-7 >= depth && span + 1e-7 >= width)
}

struct Deck {
    from: Vec2,
    to: Vec2,
}

impl Deck {
    fn read(row: &Value) -> Option<Self> {
        let from = at(row.get("from")?);
        let to = at(row.get("to")?);
        (to.x > from.x).then_some(Self { from, to })
    }

    fn same(&self, other: &Self) -> bool {
        self.from.distance_squared(other.from) < 0.0001
            && self.to.distance_squared(other.to) < 0.0001
    }
}

// A replay holds a snapshot of the previous turn. Reapply every board
// change, not just recent particles: a long volley may break and rebuild
// the same span before it reaches the next turn.
fn decks(ditch: &Value, applied: &[Cue]) -> Vec<Deck> {
    let mut out: Vec<_> = points(&ditch["boards"]).filter_map(Deck::read).collect();
    for c in applied
        .iter()
        .filter(|c| matches!(c.kind(), "bridge_board" | "bridge_break"))
    {
        let Some(board) = Deck::read(&c.event) else {
            continue;
        };
        out.retain(|old| !old.same(&board));
        if c.kind() == "bridge_board" {
            out.push(board);
        }
    }
    out
}

fn mound(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    g: &Game,
    ditch: &Value,
    applied: &[Cue],
    time: f64,
    clock: f32,
) {
    let initial = &ditch["mound"];
    let mut anchor = initial.get("at").map(at);
    let mut id = timeline::tag(initial, "id");
    let mut clip = "idle";
    let mut tick = clock * 60.;
    for c in applied
        .iter()
        .filter(|c| matches!(c.kind(), "worm_mound" | "worm_break" | "worm_emerge"))
    {
        let age = (time - c.end).max(0.) as f32 * 60.;
        if c.kind() == "worm_mound" {
            anchor = Some(xy(c.at));
            id = if c.target().is_empty() {
                timeline::tag(&c.event, "id")
            } else {
                c.target()
            };
            (clip, tick) = if age < 17. {
                ("spawn", age)
            } else {
                ("idle", age - 17.)
            };
        } else {
            // The entrance breaks in place. The separately teleported worm
            // emerges at its announced exit, which can be across the field.
            (clip, tick) = ("down", age + 6.);
        }
    }
    let Some(p) = anchor else { return };
    if clip == "down" && tick >= 32. {
        return;
    }
    let Some((i, owner)) = g.units.iter().enumerate().find(|(_, u)| {
        if id.is_empty() {
            u.status("tunnel") > 0
        } else {
            u.id == id
        }
    }) else {
        return;
    };
    if !crate::expedition::visible(g, i) || (!owner.alive() && clip != "down") {
        return;
    }
    if props.kit.library.models.contains_key("worm_mound") {
        let tr = Transform::from_translation(p.extend(0.16));
        cast.draw(
            props,
            "mound",
            "worm_mound",
            tr,
            &sample(props, "worm_mound", clip, tick),
            true,
        );
    } else if clip != "down" {
        soil_mound(b, p, clock);
    }
}

pub(super) fn draw(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    glow: &mut Glow,
    g: &Game,
    view: &Value,
    play: Option<&Playback>,
    clock: f32,
) {
    let ditch = &view["ditch"];
    if play.is_none() && g.actor().human() && g.result.is_none() {
        let gaps = ditch["gaps"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        for (index, gap) in gaps.iter().enumerate() {
            let x1 = value(&gap["left"], 0.);
            let x2 = value(&gap["right"], 0.);
            let y = value(&gap["rim"], 0.);
            let span = g.ground.span() as f32;
            let before = index
                .checked_sub(1)
                .map_or(0., |i| value(&gaps[i]["right"], 0.));
            let after = gaps
                .get(index + 1)
                .map_or(span, |g| value(&g["left"], span));
            let left = (x1 - before).min(1.31);
            let right = (after - x2).min(1.31);
            let near = x1 + x2 > 2. * g.actor().x as f32;
            let center = if left > right || (left == right && near) {
                x1 - 0.654
            } else {
                x2 + 0.654
            };
            let x = center.clamp(0.615, (span - 0.615).max(0.615));
            for j in 0..3 {
                if let Some(lit) = stops(gap, &ditch["thresholds"], j) {
                    let p = Vec3::new(x + (j as f32 - 1.) * 0.397, y - 0.164, 1.14);
                    footprint(b, p, j, lit, clock);
                }
            }
        }
    }
    let applied = play.map_or(&[][..], |s| &s.cues[..s.next]);
    for (index, board) in decks(ditch, applied).into_iter().enumerate() {
        let (from, to) = (board.from, board.to);
        if props.kit.library.models.contains_key("bridge_board") {
            let size = Vec3::new(to.x - from.x, 1., 8.56);
            let tr = Transform::from_xyz((from.x + to.x) * 0.5, to.y + 0.014, 0.).with_scale(size);
            cast.draw(
                props,
                &format!("board/{index}"),
                "bridge_board",
                tr,
                &default(),
                true,
            );
        } else {
            plank(b, from, to);
        }
    }
    for p in points(&ditch["pedestals"]).filter(|p| p["spent"] != true) {
        let from = at(&p["from"]);
        let to = at(&p["to"]);
        for x in [from.x, to.x] {
            for j in 0..8 {
                let y = from.y + (to.y - from.y) * (j as f32 + 0.5) / 8.;
                let towards = if x == from.x { 0.05 } else { -0.05 };
                let col = ((x + towards) / g.ground.cell as f32) as usize;
                let row = (y / g.ground.cell as f32) as usize;
                if g.ground.tiles.get(row * g.ground.width + col) == Some(&1) {
                    b.oval(
                        Vec3::new(x + towards, y, 1.017),
                        Vec3::new(0.044, 0.07, 0.022),
                        0xe7b260,
                        6,
                    );
                }
            }
        }
    }
    for p in points(&view["strata"]["glints"]) {
        let point = at(p);
        let shimmer = 0.5 + 0.5 * (clock * 4.75 + point.x).sin();
        b.emission = 117;
        b.tag = -5;
        star(b, point.extend(1.135), 0.084 + shimmer * 0.048, 0xffdc79);
        star(
            b,
            (point + Vec2::new(0.092, 0.081)).extend(1.14),
            0.047,
            0xfff8d3,
        );
        b.tag = 0;
        b.emission = 0;
        glow.lamp(
            point,
            Vec2::ZERO,
            Vec3::new(0.94, 0.53, 0.12) * (0.53 + shimmer),
            0.98,
        );
    }
    let mut mines: Vec<_> = points(&view["mines"]).map(|m| at(&m["at"])).collect();
    for c in applied {
        if c.kind() == "mine" || (c.kind() == "explosion" && c.event["ammo"] == "mine") {
            let p = xy(c.at);
            mines.retain(|m| m.distance_squared(p) > 0.0001);
            if c.kind() == "mine" {
                mines.push(p);
            }
        }
    }
    for p in mines {
        b.oval(
            (p + Vec2::Y * 0.045).extend(0.59),
            Vec3::new(0.21, 0.093, 0.12),
            0x353953,
            10,
        );
        b.emission = 110;
        star(
            b,
            (p + Vec2::Y * 0.15).extend(0.64),
            0.06 + 0.012 * (clock * 8.).sin(),
            0xffc450,
        );
        b.emission = 0;
    }
    for (i, u) in g.units.iter().enumerate().skip(g.seats) {
        if !u.alive() || !crate::expedition::visible(g, i) {
            continue;
        }
        let p = xy(u.feet());
        let dir = u.facing.sign() as f32;
        if u.status("bridge") > 0 && !props.kit.library.models.contains_key("trench_builder") {
            let rack = p + Vec2::new(-dir * u.width as f32 * 0.4, u.height as f32 * 0.64);
            for j in 0..u.status("boards").min(3) {
                let angle = dir * (0.45 - 0.31 * j as f32);
                let mid = rack + Vec2::X * dir * (j as f32 - 1.) * 0.087;
                let end = Vec2::new(-angle.sin(), angle.cos()) * 0.45;
                let tr = |f: f32| (mid + end * f).extend(-0.2);
                b.rod(tr(-1.), tr(1.), 0.094, 0x764334);
                b.rod(
                    tr(-0.98) + Vec3::Z * 0.021,
                    tr(0.98) + Vec3::Z * 0.021,
                    0.077,
                    0xf8bd73,
                );
                b.oval(tr(0.77) + Vec3::Z * 0.09, Vec3::splat(0.027), 0x784b49, 6);
            }
            let hat = (p + Vec2::Y * (u.height as f32 * 0.90)).extend(0.135);
            b.oval(hat, Vec3::new(0.30, 0.176, 0.23), 0xf2ad37, 12);
            b.oval(
                hat + Vec3::new(0., -0.035, 0.075),
                Vec3::new(0.365, 0.044, 0.295),
                0xf9ce6a,
                12,
            );
            b.oval(
                hat + Vec3::new(0., 0.061, 0.215),
                Vec3::new(0.078, 0.089, 0.047),
                0x4f4643,
                10,
            );
            b.emission = 115;
            b.oval(
                hat + Vec3::new(0., 0.061, 0.253),
                Vec3::new(0.056, 0.068, 0.03),
                0xc8fff0,
                8,
            );
            b.emission = 0;
        }
        if u.status("tunnel") > 0
            && u.status("mound") == 0
            && !props.kit.library.models.contains_key("trench_worm")
        {
            let clock = if u.frozen { 0. } else { clock };
            worm(b, p, dir, clock, u.width as f32, u.height as f32);
        }
    }
    mound(
        props,
        cast,
        b,
        g,
        ditch,
        applied,
        play.map_or(0., |s| s.time),
        clock,
    );
    let Some(s) = play else { return };
    for (j, c) in s.cues.iter().enumerate() {
        let p = xy(c.at);
        if c.kind() == "trench_stone" && c.start <= s.time && s.time < c.end {
            let k = ((s.time - c.start) / (c.end - c.start).max(DT)).clamp(0., 1.) as f32;
            let from = xy(c.from());
            let mid = from.lerp(p, k)
                + Vec2::Y * (4. * k * (1. - k) * (0.58 + 0.085 * (p.x - from.x).abs()).min(1.72));
            let tr = Transform::from_translation(mid.extend(0.41))
                .with_rotation(Quat::from_rotation_z(k * 9.))
                .with_scale(Vec3::splat(0.72));
            cast.draw(
                props,
                &format!("skip_stone/{j}"),
                if props.kit.library.models.contains_key("trench_pebble") {
                    "trench_pebble"
                } else {
                    "rock"
                },
                tr,
                &default(),
                false,
            );
        }
        let t = (s.time - c.end) as f32;
        if !(0. ..1.).contains(&t) {
            continue;
        }
        match c.kind() {
            "bridge_break" => {
                let from = xy(c.from());
                let to = at(&c.event["to"]);
                if props.kit.library.models.contains_key("bridge_board") {
                    let tick = 6. + t * 60.;
                    if tick < 35. {
                        let depth = 1. + 7.56 * (1. - t * 6.).max(0.);
                        let tr = Transform::from_xyz((from.x + to.x) * 0.5, to.y + 0.014, 0.)
                            .with_scale(Vec3::new(to.x - from.x, 1., depth));
                        cast.draw(
                            props,
                            &format!("splinters/{j}"),
                            "bridge_board",
                            tr,
                            &sample(props, "bridge_board", "down", tick),
                            false,
                        );
                    }
                    continue;
                }
                let k = (1. - t * 1.23).max(0.);
                if k > 0.01 {
                    for n in 0..12 {
                        let p = from.lerp(to, n as f32 / 12.)
                            + Vec2::new((hash(n) - 0.5) * 2., 2.5 + hash(n + 12) - 7.2 * t) * t;
                        b.tilted(
                            p.extend(1.08),
                            Vec3::new(0.17, 0.04, 0.037) * k,
                            Quat::from_rotation_z((hash(n + 17) - 0.5) * 13. * t),
                            0xc18449,
                            6,
                        );
                    }
                }
            }
            "worm_break" | "worm_emerge" | "trench_stone" if t < 0.37 => {
                dust(b, p, t, 0x845143, 1.1)
            }
            "pedestal_break" if t < 0.42 => {
                dust(b, p, t, 0xb47651, 1.7);
                rays(b, p.extend(1.08), t, 1.12, 0xffcb72);
            }
            "unearth" => {
                let col = match timeline::tag(&c.event, "find") {
                    "nest" => 0xff855a,
                    "fragment" => 0x7aeef1,
                    _ => 0xffce52,
                };
                rays(b, p.extend(1.06), t, 0.84, col);
                glow.lamp(p, Vec2::ZERO, rgb(col) * (1. - t), 1.75);
                let model = match timeline::tag(&c.event, "find") {
                    "box" => "buried_chest",
                    "nest" => "buried_nest",
                    "fragment" if !props.kit.library.models.contains_key("buried_shard") => {
                        "exp_quartz"
                    }
                    _ => "buried_shard",
                };
                if t < 0.8 && props.kit.library.models.contains_key(model) {
                    let tr = Transform::from_translation((p + Vec2::Y * (t * 1.75)).extend(1.15))
                        .with_scale(Vec3::splat((1. - t / 0.81).sqrt() * 0.6))
                        .with_rotation(Quat::from_rotation_y(5.8 * t));
                    cast.draw(props, &format!("find/{j}"), model, tr, &default(), false);
                }
            }
            _ => (),
        }
    }
}

// A brass earth auger and six telescoping segments. The contact points
// move with the feet; the travelling compression stays inside the hitbox.
fn worm(b: &mut Batch, p: Vec2, dir: f32, clock: f32, width: f32, height: f32) {
    let local = |x: f32, y: f32, z: f32| p.extend(0.) + Vec3::new(x * dir * width, y * height, z);
    let phase = p.x * 11.2 + clock * 3.65;
    b.gloss = 108;
    for j in 0..6 {
        let f = j as f32 / 5.;
        let wave = (phase - f * 6.4).sin();
        let x = -0.38 + f * 0.50;
        let y = 0.18 + 0.16 * f + 0.092 * wave * (1. - f);
        let r = width * (0.097 + 0.092 * f + 0.012 * wave);
        let center = local(x, y.max(0.151), 0.);
        b.oval(center, Vec3::new(0.83, 1., 1.12) * r, 0x3e514d, 10);
        b.oval(
            center + Vec3::Y * 0.027,
            Vec3::new(0.74, 0.92, 1.15) * r,
            blend(0x699576, 0x99cc8b, f),
            10,
        );
        if j % 2 == 0 {
            b.oval(
                local(x - 0.043 + wave * 0.027, 0.086, 0.114),
                Vec3::new(0.076, 0.053, 0.058),
                0xd88345,
                8,
            );
        }
    }
    let head = local(0.116, 0.522, 0.);
    b.oval(head, Vec3::new(0.242, 0.244, 0.218), 0xf7c574, 12);
    b.oval(
        head + Vec3::Y * 0.128,
        Vec3::new(0.244, 0.169, 0.219),
        0x44958b,
        12,
    );
    b.oval(
        head + Vec3::Y * 0.082,
        Vec3::new(0.265, 0.043, 0.234),
        0x2e625d,
        10,
    );
    for side in [-1., 1.] {
        let eye = head + Vec3::new(0.083 * side, 0.016, 0.192);
        b.oval(eye, Vec3::new(0.066, 0.082, 0.054), 0xfff0cd, 10);
        b.oval(
            eye + Vec3::new(dir * 0.014, -0.004, 0.04),
            Vec3::new(0.038, 0.055, 0.028),
            0x342639,
            8,
        );
        b.oval(
            eye + Vec3::new(dir * 0.016, 0.016, 0.064),
            Vec3::splat(0.013),
            0xfff5da,
            6,
        );
    }
    let nose = local(0.246, 0.414, 0.18);
    let axis = local(0.519, 0.29, 0.18) - nose;
    b.taper(nose, nose + axis, 0.113, 0.006, 0x7697b1);
    for j in 0..3 {
        let f = 0.06 + j as f32 * 0.242;
        let r = 0.13 * (1. - f);
        b.tilted(
            nose + axis * f,
            Vec3::new(0.024, r, r),
            Quat::from_rotation_z(-dir * 0.31),
            0xe3af57,
            8,
        );
        let a = f * 7.3 + clock * 7.;
        b.oval(
            nose + axis * f + Vec3::new(0., r * a.sin(), r * a.cos()),
            Vec3::splat(0.017),
            0xffdf89,
            6,
        );
    }
    b.gloss = 0;
}

fn plank(b: &mut Batch, from: Vec2, to: Vec2) {
    let span = to.x - from.x;
    let count = (span / 0.33).ceil().clamp(1., 96.) as usize;
    let dx = span / count as f32;
    for i in 0..count {
        let x = from.x + (i as f32 + 0.5) * dx;
        let p = Vec3::new(x, to.y - 0.04, 0.);
        b.block(
            p,
            Vec3::new(dx * 0.95, 0.13, 2.18),
            blend(0xb56738, 0xf5bd70, hash(i as u32)),
        );
        for side in [-1., 1.] {
            b.oval(
                p + Vec3::new(0., 0.067, side * 0.84),
                Vec3::new(0.037, 0.016, 0.038),
                0x635271,
                6,
            );
        }
    }
}

fn soil_mound(b: &mut Batch, p: Vec2, clock: f32) {
    for j in 0..5 {
        let dx = (j as f32 - 2.) * 0.168;
        let y = 0.12 - dx.abs() * 0.36 + (clock * 7.7 + j as f32).sin() * 0.029;
        b.oval(
            (p + Vec2::new(dx, y)).extend(0.29),
            Vec3::new(0.21, 0.18, 0.21),
            blend(0x81493b, 0xd6985e, hash(j + 14)),
            8,
        );
    }
}

fn footprint(b: &mut Batch, p: Vec3, rank: usize, lit: bool, clock: f32) {
    let size = 0.072 + rank as f32 * 0.031;
    let tint = if lit { 0xffe6a3 } else { 0x818697 };
    b.tag = -5;
    b.oval(
        p - Vec3::Z * 0.018,
        Vec3::new(0.188, 0.193, 0.027),
        0x201d34,
        12,
    );
    b.emission = if lit {
        (153. + 22. * (clock * 4.).cos()) as u8
    } else {
        71
    };
    let p = p + Vec3::Z * 0.021;
    b.oval(
        p - Vec3::Y * size * 0.45,
        Vec3::new(0.70, 0.56, 0.17) * size,
        tint,
        8,
    );
    for j in [-1., 0., 1.] {
        let toe = Vec3::new(0.68 * j, 0.97 - 0.46 * j * j, 0.);
        b.oval(p + toe * size, Vec3::new(0.25, 0.34, 0.17) * size, tint, 8);
    }
    if lit {
        // A lit footprint means blocked. Give the slash a contrasting rim
        // so that a player can read it without distinguishing red and green.
        let d = Vec3::new(0.111, 0.122, 0.);
        for (z, r, ink) in [(0.062, 0.047, 0x351625), (0.098, 0.028, 0xff5944)] {
            let center = p + Vec3::Z * z;
            b.rod(center - d, center + d, r, ink);
        }
    }
    b.tag = 0;
    b.emission = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn old_ditch_reports_use_both_thresholds_but_explicit_lights_always_win() {
        let levels = json!([[0.8, 0.], [1.6, 1.2], [2.4, 2.]]);
        let mut cut = json!({"depth":2.5, "left":4.4, "right":5.6});
        assert_eq!(
            [0, 1, 2].map(|j| stops(&cut, &levels, j)),
            [Some(true), Some(true), Some(false)]
        );
        cut["footprints"] = json!([true, false, false]);
        assert_eq!(stops(&cut, &levels, 1), Some(false));
        assert_eq!(stops(&Value::Null, &Value::Null, 2), None);
    }

    #[test]
    fn replay_tracks_entire_bridge_lifetime() {
        let event = |kind| Cue {
            at: [0., 0.],
            start: 0.,
            end: 0.,
            facing: None,
            event: json!({"kind":kind,"from":[1.,2.],"to":[4.,2.1]}),
        };
        let cues = [
            event("bridge_board"),
            event("bridge_break"),
            event("bridge_board"),
        ];
        let ditch = json!({"boards":[{"from":[1.,2.],"to":[4.,2.1]}]});
        assert_eq!(decks(&ditch, &cues[..1]).len(), 1);
        assert!(decks(&ditch, &cues[..2]).is_empty());
        assert_eq!(decks(&ditch, &cues).len(), 1);
    }
}
