use super::*;
pub(super) fn apply(g: &mut Game, i: usize, m: &Move, phase: Phase) {
    if !matches!(phase, Phase::Act) {
        return;
    }
    let j = if m.kind.is_empty() {
        g.nearest(i)
    } else if let Some(target) = g.units.iter().position(|u| u.alive() && u.kind == m.kind) {
        target
    } else {
        return;
    };
    let targets = if m.kind.is_empty() {
        g.living()
    } else {
        vec![j]
    };
    let b = g.units[j].feet();
    let x = b[0] + m.error * (2. * g.rand() - 1.);
    let p = [
        x,
        g.ground
            .surface(x, g.ground.top(), g.r().radius * 2.)
            .unwrap_or(b[1]),
    ];
    let from = [g.actor().x, g.actor().y + g.actor().height];
    g.units[i].facing = Facing::toward(x - from[0]);
    // Solve the launch velocity for a chosen flight duration.
    let r = g.r();
    let t = (distance(from, p) / r.gravity).sqrt().max(DT);
    let k = r.drag;
    let u = if k == 0. {
        t
    } else {
        (1. - libm::exp(-k * t)) / k
    };
    let h = if k == 0. { t * t / 2. } else { (t - u) / k };
    let vx = (p[0] - from[0] - g.wind * r.wind_factor * h) / u;
    let vy = (p[1] - from[1] + r.gravity * h) / u;
    let mut f = Flight::new(
        r,
        from,
        1.,
        libm::atan2(vy, vx).to_degrees(),
        (vx * vx + vy * vy).sqrt() / r.velocity,
        g.wind,
    );
    let mut points = vec![from];
    let mut what = Hit::Tile;
    loop {
        let prev = f.p;
        let q = f.advance();
        let mut best = g.ground.hit(prev, q, r.radius);
        for &seat in &targets {
            if let Some(hit) = g.units[seat].rect().hit(prev, q, r.radius) {
                if best.is_none_or(|t| hit < t) {
                    what = Hit::Body(seat);
                    best = Some(hit)
                }
            }
        }
        if let Some(t) = best {
            points.push(lerp(prev, q, t));
            break;
        }
        points.push(q);
        if g.ground.out(q) {
            break;
        }
    }
    let impact = *points.last().unwrap();
    let hit = !g.ground.out(impact);
    let k = g.motion.paths.len();
    g.emit("fire",Some(i),None,from,json!({"shot":k,"ammo":m.id,"angle":libm::atan2(vy,vx.abs()).to_degrees(),"power":(vx*vx+vy*vy).sqrt()/g.r().velocity,"facing":Facing::toward(vx)}));
    for p in points.iter().skip(1) {
        g.tick += 1;
        g.emit("flight", Some(i), None, *p, json!({"shot":k}));
    }
    g.impact(k, impact, if hit { what } else { Hit::Out });
    g.motion.paths.push(Path {
        delay: 0,
        points,
        impact: hit,
    });
    if hit {
        g.emit(
            "explosion",
            Some(i),
            None,
            impact,
            json!({"shot":k,"ammo":m.id,"radius":g.r().blast}),
        );
        for &seat in &targets {
            let d = g.units[seat].rect().gap(impact);
            let r = g.r();
            if d <= r.blast {
                g.hurt(
                    seat,
                    m.damage
                        * (1.
                            - (1. - r.edge)
                                * ((d - r.full_range) / (r.blast - r.full_range)).max(0.)),
                    impact,
                )
            }
        }
        g.dig(impact, g.r().crater);
    }
}
