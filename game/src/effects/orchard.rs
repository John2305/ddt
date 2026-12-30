//! On the track the stone ledges and the dirt plug are part of the
//! puzzle. Attach the marks to the actual surface, even after a refill.
use super::*;
use ddt_core::Unit;

fn chevron(b: &mut Batch, p: Vec3, axis: Vec3, col: u32) {
    let side = Vec3::new(-axis.y, axis.x, 0.) * 0.69;
    let base = p - axis * 0.5;
    for edge in [base - side, base + side] {
        b.rod(edge, p + axis * 0.5, 0.039, 0x663037);
        b.rod(
            edge + Vec3::Z * 0.026,
            p + axis * 0.5 + Vec3::Z * 0.026,
            0.026,
            col,
        );
    }
}
fn direction(b: &mut Batch, p: Vec3, up: bool, t: f32) {
    let dir = Vec3::Y * if up { 1. } else { -1. };
    let col = if up { 0xcfff44 } else { 0xff9a2e };
    chevron(b, p + dir * (t * 5.).sin() * 0.066, dir * 0.16, col)
}
fn lanes(b: &mut Batch, u: &Unit, t: f32) {
    let r = u.status("reach") as f32 / 1000.;
    let up = u.status("plane_lock") > 0;
    let col = if up { 0xcfff48 } else { 0xff763c };
    for &point in &u.shadows {
        let p = xy(point);
        b.emission = 0;
        b.oval(
            p.extend(0.) + Vec3::Y * 0.025,
            Vec3::new(r, 0.024, 0.73),
            if up { 0x463147 } else { 0x692e26 },
            20,
        );
        motifs::mark(b, p, r, t, 0xff432a);
        b.emission = 148;
        for sign in [-1., 1.] {
            let edge = p.extend(0.89) + Vec3::new(sign * (r - 0.07), 0.08, 0.);
            b.rod(edge, edge + Vec3::Y * 0.17, 0.033, 0xff482e);
        }
        direction(b, p.extend(0.75) + Vec3::Y * 0.35, up, t);
        for k in 0..4 {
            b.oval(
                p.extend(0.84) + Vec3::new((k as f32 - 1.5) * 0.154, 0.075, 0.),
                Vec3::splat(0.051),
                col,
                6,
            );
        }
    }
    for ends in u.shadows.windows(2) {
        let a = xy(ends[0]);
        let z = xy(ends[1]);
        let safe = (z.x - a.x) * 0.5 - r;
        if safe > 0.1 {
            let p = a.lerp(z, 0.5).extend(0.84) + Vec3::Y * 0.052;
            b.rod(
                p - Vec3::X * (safe - 0.09),
                p + Vec3::X * (safe - 0.09),
                0.032,
                0x43ffbc,
            );
        }
    }
}
// Find a shell-wide run of columns around this sight. A narrow bore
// through the middle does not clear the two lips. Both limits in the
// rolling rule are strict, even at exact multiples of a cell.
fn gap(g: &Game, u: &Unit, x: f64) -> (f64, f64, bool) {
    const EPS: f64 = 1e-8;
    let ground = &g.ground;
    let c = ground.cell;
    let rim = ((g.map().ground / c).round() as usize).min(ground.height);
    let depth = g.data.monsters[&u.kind]
        .moves
        .iter()
        .find(|m| m.id == "roll")
        .map_or(u.height * 0.5, |m| m.radius);
    let needed = ((u.width + EPS) / c).floor() as usize + 1;
    let cols = ground.cols(x - u.width, x + u.width);
    let first = cols.start;
    let heights: Vec<_> = cols
        .map(|i| {
            let mut h = rim;
            while h > 0 && ground.tiles[(h - 1) * ground.width + i] == 0 {
                h -= 1;
            }
            h
        })
        .collect();
    let blocked = |h: usize| (rim - h) as f64 * c <= depth + EPS;
    let center = |start: usize| ((first + start) as f64 + 0.5 * needed as f64) * c;
    let Some((i, span)) = heights.windows(needed).enumerate().min_by_key(|(i, run)| {
        (
            run.iter().filter(|&&h| blocked(h)).count(),
            ((center(*i) - x).abs() / c * 100.).round() as usize,
        )
    }) else {
        return (x, rim as f64 * c, false);
    };
    // Aim at the remaining soil, not the empty original midpoint.
    if let Some((j, &h)) = span
        .iter()
        .enumerate()
        .filter(|(_, h)| blocked(**h))
        .min_by_key(|(j, h)| {
            let col = first + i + j;
            let stone = **h > 0 && ground.tiles[(**h - 1) * ground.width + col] == 2;
            (
                stone,
                (((col as f64 + 0.5) * c - x).abs() / c * 100.).round() as usize,
            )
        })
    {
        return (((first + i + j) as f64 + 0.5) * c, h as f64 * c, false);
    }
    (
        center(i),
        span.iter().max().copied().unwrap_or(0) as f64 * c,
        true,
    )
}

fn track(b: &mut Batch, g: &Game, u: &Unit, p: Option<&Playback>, t: f32) {
    let active = p
        .and_then(|s| s.attack.as_ref().filter(|a| s.time >= a.hit))
        .is_some()
        && g.actor().id == u.id;
    let y = g.map().ground as f32;
    for [marker, _] in g.pit_markers() {
        let (x, floor, open) = gap(g, u, marker);
        if open {
            if u.status("stuck") == 0 {
                motifs::mark(b, Vec2::new(x as f32, floor as f32), 0.76, t, 0x61ffc9);
            }
            continue;
        }
        // The sight and short radial bars distinguish soil from loot.
        let goal = Vec3::new(x as f32, floor as f32 - 0.075, 1.13);
        b.emission = 166;
        motifs::ring(b, goal, 0.15, 0.04, 0., 0x691c17);
        motifs::ring(b, goal + Vec3::Z * 0.03, 0.12, 0.035, 0., 0xff3b27);
        for d in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
            let at = goal + Vec3::Z * 0.065;
            b.rod(
                at + d * 0.06,
                at + d * (0.245 + 0.019 * (t * 6.).cos()),
                0.025,
                0xfff4c6,
            );
        }
    }
    if u.status("stuck") > 0 {
        motifs::mark(b, xy(u.feet()), 0.87, t, 0x63ffc4);
        if u.status("stuck") == 1
            && let Some(&landing) = u.shadows.last()
        {
            motifs::mark(b, xy(landing), u.width as f32 * 0.5, t, 0xff8537);
        }
        for j in 0..3 {
            let angle = t * 3. + j as f32 * TAU / 3.;
            let p = xy(u.feet()).extend(0.)
                + Vec3::new(
                    0.56 * angle.cos(),
                    u.height as f32 + 0.12 + angle.sin() * 0.08,
                    0.53 * angle.sin(),
                );
            motifs::star(b, p, 0.117, 0xffd530)
        }
    } else if !active && !u.frozen {
        let mut x = u.x as f32;
        b.emission = 151;
        // Victims and end points are both in the trace, in travel order.
        for &q in &u.shadows {
            let dest = q[0] as f32;
            let d = (dest - x).signum();
            let n = ((dest - x).abs() / 0.58).floor() as i32;
            for k in 0..n {
                let f = (k as f32 + (t * 1.72).fract()) / n as f32;
                let at = Vec3::new(x + (dest - x) * f, y + 0.17, 0.82);
                chevron(b, at, Vec3::X * d * 0.17, 0xff6840);
            }
            x = dest;
            motifs::mark(b, xy(q), u.width as f32 * 0.5, t, 0xff5230);
        }
    }
}
pub(super) fn draw(b: &mut Batch, glow: &mut Glow, g: &Game, show: Option<&Playback>, clock: f32) {
    for u in g
        .units
        .iter()
        .skip(g.seats)
        .filter(|u| u.visible() && u.alive())
    {
        let p = xy(u.feet());
        b.emission = 0;
        match u.kind.as_str() {
            "crown" if !u.frozen => lanes(b, u, clock),
            "roller" => track(b, g, u, show, clock),
            "flag" if u.status("active") > 0 && u.status("covered") == 0 => {
                b.emission = 166;
                motifs::ring(
                    b,
                    p.extend(-0.15) + Vec3::Y * 0.06,
                    0.43 + 0.024 * (clock * 5.).sin(),
                    0.045,
                    FRAC_PI_2,
                    0x40f7b4,
                );
                let base = p.extend(-0.23) + Vec3::Y * u.height as f32;
                for j in 0..3 {
                    let angle = clock * 2.1 + j as f32 * TAU / 3.;
                    let center =
                        base + Vec3::new(0.36 * angle.cos(), 0.14 * angle.sin() + 0.05, 0.1);
                    motifs::star(b, center, 0.065 + 0.035 * (angle * 2.).sin(), 0xffef80);
                }
                glow.lamp(
                    p + Vec2::Y * 0.45,
                    Vec2::ZERO,
                    Vec3::new(0.13, 0.54, 0.18),
                    0.78,
                );
            }
            "thorn_wall" => {
                if let Some(&mark) = u.shadows.first() {
                    let at = xy(mark).extend(0.78);
                    b.emission = 141;
                    for j in 0..10 {
                        let v = at + Vec3::Y * (0.08 + j as f32 * 0.29);
                        b.rod(v, v + Vec3::Y * 0.195, 0.027, 0xff3f39);
                    }
                    let edge = u.x as f32 + u.width as f32 * 0.5;
                    if at.x > edge + 0.39 {
                        for j in 0..3 {
                            let f = (j as f32 + (clock * 1.5).fract()) / 3.;
                            let q = Vec3::new(edge + (at.x - edge) * f, at.y + 0.23, 0.81);
                            chevron(b, q, Vec3::X * 0.19, 0xff582f);
                        }
                    }
                }
            }
            "fruit_down" if u.status("spent") == 0 => {
                let floor = g
                    .ground
                    .surface(u.x, u.y, g.r().cell)
                    .unwrap_or(g.map().ground);
                let base = Vec2::new(p.x, floor as f32);
                motifs::mark(b, base, 0.5, clock, 0xff792b);
                b.emission = 168;
                direction(b, p.extend(0.2) - Vec3::Y * 0.26, false, clock);
            }
            "fruit_up" if u.status("spent") == 0 => {
                b.emission = 173;
                direction(
                    b,
                    p.extend(0.) + Vec3::Y * (u.height as f32 + 0.29),
                    true,
                    clock,
                );
            }
            _ => (),
        }
    }
    b.emission = 0;
    let Some(s) = show else { return };
    if g.actor().kind == "roller"
        && let Some(a) = &s.attack
        && a.skill == "roll"
    {
        let mut face = a.facing;
        for c in s
            .cues
            .iter()
            .filter(|c| c.target() == g.actor().id && matches!(c.kind(), "walk" | "face"))
        {
            if c.start > s.time {
                break;
            }
            let Some(next) = c.facing else { continue };
            if face != next {
                let v = if c.kind() == "walk" { c.from() } else { c.at };
                let side = Vec3::new(face.sign() as f32 * 0.76, 0.79, 0.36);
                let t = (s.time - c.start) as f32;
                let q = xy(v).extend(0.) + side;
                motifs::rays(b, q, t, 0.88, 0xff823c);
                if t < 0.15 {
                    glow.lamp(
                        q.truncate(),
                        Vec2::ZERO,
                        Vec3::new(0.95, 0.38, 0.1) * (1. - t / 0.15),
                        1.73,
                    );
                }
            }
            face = next;
        }
    }
    for c in s.cues[s.next..]
        .iter()
        .filter(|c| c.rescue() && s.time >= c.start)
    {
        b.emission = 187;
        for j in 0..13 {
            let at = s.time - j as f64 * 0.019;
            if at < c.start {
                break;
            }
            let p = xy(c.recall_at(at)).extend(0.42) + Vec3::Y * 0.22;
            let edge = (13 - j) as f32 / 13.;
            if j % 3 == 0 {
                motifs::star(b, p, 0.16 * edge, 0xffe887);
            } else {
                b.oval(p, Vec3::splat(0.065 * edge), 0xffad3a, 7);
            }
        }
        b.emission = 0;
    }
    for cue in s.recent() {
        let t = s.elapsed(cue);
        let p = xy(cue.at);
        match cue.kind() {
            "teleport" if cue.rescue() && t < 0.48 => {
                let at = p.extend(0.32) + Vec3::Y * 0.17;
                motifs::rays(b, at, t, 0.93, 0xffc45a);
                motifs::ring(
                    b,
                    at,
                    0.24 + t,
                    0.068 * (1. - t / 0.48),
                    FRAC_PI_2,
                    0xffe687,
                );
            }
            "down" if g.actor().kind == "crown" && t < 0.76 => {
                let at = p.extend(0.41) + Vec3::Y * (0.16 + 0.9 * t);
                for j in 0..3 {
                    let a = t * 8. + j as f32 * TAU / 3.;
                    motifs::star(
                        b,
                        at + Vec3::new(a.cos() * 0.36, a.sin() * 0.08, a.sin() * 0.26),
                        0.105 * (1. - t * 0.91),
                        0xffdb61,
                    );
                }
            }
            "checkpoint" | "reach" | "revive" if t < 0.65 => {
                let col = if cue.kind() == "revive" {
                    0x50ffcb
                } else {
                    0xffdd4c
                };
                b.emission = 190;
                let k = t / 0.65;
                motifs::rays(b, p.extend(0.46) + Vec3::Y * 0.42, t, 0.87, col);
                motifs::ring(
                    b,
                    p.extend(0.) + Vec3::Y * (0.07 + 0.8 * k),
                    0.2 + 0.45 * k,
                    (1. - k) * 0.074,
                    FRAC_PI_2,
                    col,
                );
                for j in 0..9 {
                    let angle = j as f32 * TAU / 9. + k;
                    let at = p.extend(0.)
                        + Vec3::new(
                            angle.cos() * 0.42,
                            0.23 + (1. + hash(j * 9)) * k,
                            angle.sin() * 0.53,
                        );
                    motifs::star(b, at, 0.088 * (1. - k), col)
                }
                glow.lamp(p, Vec2::ZERO, rgb(col) * 1.3 * (1. - k), 1.25);
                b.emission = 0;
            }
            "trap" if matches!(timeline::tag(&cue.event, "trap"), "fruit_up" | "fruit_down") => {
                splat(b, p, t, cue.event["trap"] == "fruit_up")
            }
            "trap" => motifs::rays(b, p.extend(0.53) + Vec3::Y * 0.3, t, 0.69, 0xff462f),
            "status" if cue.event["status"] == "stuck" && cue.event["value"] == 2 && t < 0.37 => {
                motifs::rays(b, p.extend(0.86) + Vec3::Y * 0.86, t, 1.39, 0xffff99);
                dust(b, p, t * 0.73, 0xc28450, 1.36)
            }
            "jump" if g.actor().kind == "roller" && t < 0.34 => dust(b, p, t * 0.8, 0xc28450, 1.5),
            _ => (),
        }
    }
}

// Keep the fruit upright. The contact point in the path is the bottom
// of a hanging fruit and the launch point of a ground fruit.
pub(super) fn flight(
    props: &mut Props,
    cast: &mut Cast,
    b: &mut Batch,
    p: Vec2,
    i: usize,
    elapsed: f32,
    up: bool,
) {
    let model = if up { "fruit_up" } else { "fruit_down" };
    let clip = if up { "rise" } else { "drop" };
    let at = p.extend(0.18);
    let angle = 0.17 * (elapsed * 9. + i as f32 * 1.3).sin();
    let tr = Transform::from_translation(at).with_rotation(Quat::from_rotation_z(angle));
    let pose = sample(props, model, clip, 19. + (elapsed * 12.).min(10.));
    cast.draw(props, &format!("rain{i}"), model, tr, &pose, true);
    let dir = if up { -1. } else { 1. };
    let col = if up { 0xdaff58 } else { 0xffb44d };
    let strength = (elapsed * 1.3).min(1.);
    if strength > 0.07 {
        b.emission = 123;
        for k in 0..3 {
            let from = at + Vec3::new((k as f32 - 1.) * 0.13, 0.25, -0.16);
            let len = dir * (if k == 1 { 0.95 } else { 0.63 }) * strength;
            motifs::lash(b, from, from + Vec3::Y * len, 0.045, col);
        }
        b.emission = 0;
    }
}
pub(super) fn splat(b: &mut Batch, p: Vec2, t: f32, up: bool) {
    if !(0. ..0.42).contains(&t) {
        return;
    }
    let k = t / 0.42;
    let col = if up { 0xcaff38 } else { 0xff7223 };
    let at = p.extend(0.23) + Vec3::Y * 0.06;
    b.emission = 92;
    motifs::ring(b, at, 1.14 * k.sqrt(), 0.082 * (1. - k), FRAC_PI_2, col);
    for j in 0..12 {
        let d = hash(j * 37 + 8) * TAU;
        let r = k * (0.61 + 0.64 * hash(j * 9 + 3));
        let v = at
            + Vec3::new(
                d.cos() * r,
                4. * k * (1. - k) * (0.22 + hash(j + 8) * 0.56),
                d.sin() * r * 0.43,
            );
        b.tilted(
            v,
            Vec3::new(0.074, 0.124, 0.062) * (1. - k),
            Quat::from_rotation_z(-d + t * 7.),
            match j % 5 {
                0 => 0x68bc44,
                1 => 0xffed85,
                _ => col,
            },
            6,
        );
    }
    b.emission = 0;
}

// Keep the empty branch on the tree after a fruit has fallen or been shot.
pub(super) fn boughs(g: &Game) -> Vec<Vec2> {
    let ground = Ground::new(g.r(), g.map());
    g.map()
        .spawns
        .iter()
        .filter(|q| q.kind == "fruit_down")
        .map(|q| {
            let kind = &g.data.monsters[&q.kind];
            let y = ground
                .surface(q.x, ground.top(), kind.width)
                .unwrap_or_default()
                + kind.hover
                + kind.height;
            Vec2::new(q.x as f32, y as f32)
        })
        .collect()
}
pub(super) fn branch(b: &mut Batch, anchor: Vec2, t: f32) {
    let direction = if anchor.x > 12. && anchor.x < 19. {
        -1.
    } else {
        1.
    };
    let tip = anchor.extend(-0.18) - Vec3::Y * 0.043;
    let joint = tip + Vec3::new(direction * 0.16, 0.18, -0.12);
    let arm = joint + Vec3::new(direction * 0.75, 0.22, -0.18);
    let elbow = arm + Vec3::new(direction * 0.5, 0.16, -0.3);
    let base = elbow + Vec3::new(direction * 0.18, 0.75, -0.14);
    let fork = base + Vec3::new(direction * 0.32, 0.51, -0.94);
    let trunk = fork + Vec3::new(direction * 0.52, -2.36, -0.67);
    let foot = Vec3::new(trunk.x + 0.24 * direction, 2.36, -2.51);
    let wood = [
        (tip, 0.021, 0x735125),
        (joint, 0.045, 0x90512b),
        (arm, 0.069, 0x804527),
        (elbow, 0.093, 0x6d3b29),
        (base, 0.125, 0x744529),
        (fork, 0.186, 0x825737),
        (trunk, 0.231, 0x775334),
        (foot, 0.35, 0x775334),
    ];
    for (i, &(p, r, tone)) in wood.iter().enumerate() {
        b.oval(p, Vec3::splat(r), tone, 10);
        if let Some(&(next, nr, _)) = wood.get(i + 1) {
            b.taper(p, next, r, nr, tone);
        }
    }
    for i in 0..8 {
        let angle = i as f32 * TAU / 8.;
        let q = fork + Vec3::new(angle.cos() * 0.89, 0.48 + angle.sin() * 0.67, -0.32);
        b.oval(
            q,
            Vec3::new(1.13, 0.99, 0.62),
            blend(0x43823d, 0x8eb944, 0.4 + 0.4 * angle.sin()),
            12,
        );
    }
    let twig = joint + Vec3::new(-direction * 0.41, 0.21, -0.14);
    b.taper(joint, twig, 0.038, 0.016, 0x794922);
    for j in 0..10 {
        let a = j as f32 * 2.4;
        let r = if j < 2 {
            0.21
        } else {
            0.25 + hash(j + 19) * 0.52
        };
        let k = if j < 2 { twig } else { base };
        let v = k + Vec3::new(
            a.cos() * r * 0.71,
            a.sin() * r * 0.32,
            -0.23 + hash(j + 9) * 0.18,
        );
        let rot = Quat::from_rotation_z(a * 0.81 + 0.13 * (t * 3.2 + a).sin());
        b.tilted(
            v,
            Vec3::new(1.17, 0.58, 0.39) * r,
            rot,
            blend(0x36763a, 0xc4d842, hash(j + 7)),
            10,
        );
    }
}

#[test]
fn only_a_contiguous_opening_wider_than_the_shell_turns_green() {
    let _ = crate::tests::duel();
    let (client, _, _) = crate::capture::scene("rebound", "orchard", 2).unwrap();
    let mut g = client.mode.as_ref().unwrap().game().clone();
    let u = g.units.iter().find(|v| v.kind == "roller").unwrap().clone();
    let x = g.pit_markers()[0][0];
    let (target, _, open) = gap(&g, &u, x);
    assert!(!open);
    let c = g.ground.cell;
    let rim = (g.map().ground / c).round() as usize;
    let col = (target / c).floor() as usize;
    let paint = |g: &mut Game, i: usize, depth: f64| {
        let h = rim - (depth / c).round() as usize;
        for j in 0..rim {
            g.ground.tiles[j * g.ground.width + i] = u8::from(j < h);
        }
    };
    paint(&mut g, col, 1.05);
    let (remaining, _, open) = gap(&g, &u, x);
    assert!(!open && (target - remaining).abs() > c * 0.9);
    let left = ((x - u.width * 0.5) / c).round() as usize;
    let end = left + (u.width / c).round() as usize;
    for i in g.ground.cols(x - u.width, x + u.width) {
        paint(&mut g, i, if (left..end).contains(&i) { 1.05 } else { 0. });
    }
    assert!(!gap(&g, &u, x).2);
    paint(&mut g, end, 0.8);
    assert!(!gap(&g, &u, x).2);
    paint(&mut g, end, 0.8 + c);
    assert!(gap(&g, &u, x).2);
    assert!(!gap(&g, &u, g.pit_markers()[1][0]).2);
}
