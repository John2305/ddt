use crate::{Flight, Ground, Point, Rules, distance, lerp};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TileImpact {
    Bounce(Point),
    Explode(Point),
}

/// Resolve a terrain contact returned by trace after one Flight::advance.
pub fn shell_tile(
    f: &mut Flight,
    ground: &Ground,
    p: Point,
    hit: Point,
    r: &Rules,
    bounce: &mut bool,
    drill: f64,
) -> TileImpact {
    use TileImpact::*;
    const EPS: f64 = 1e-7;
    let length = distance(p, f.p);
    if (!*bounce && drill <= 0.) || length == 0. {
        return Explode(hit);
    }
    let dir = [(f.p[0] - p[0]) / length, (f.p[1] - p[1]) / length];
    let mut depth = drill.max(0.);
    for i in 0..2 {
        if dir[i] < 0. {
            depth = depth.min(-hit[i] / dir[i]);
        } else if i == 0 && dir[i] > 0. {
            depth = depth.min((ground.span() - hit[i]) / dir[i]);
        }
    }
    let end = [hit[0] + depth * dir[0], hit[1] + depth * dir[1]];
    let reach = r.radius + EPS;
    let mut soil = false;
    let mut normal = None;
    let mut stop = 1.0_f64;
    // The shell centre can be in air or touching several cells. A simultaneous
    // rock contact takes precedence over soil, independent of cell order.
    for j in ground.rows(hit[1].min(end[1]) - reach, hit[1].max(end[1]) + reach) {
        for i in ground.cols(hit[0].min(end[0]) - reach, hit[0].max(end[0]) + reach) {
            let cell = ground.rect(i, j);
            match ground.tiles[j * ground.width + i] {
                1 => soil |= cell.gap(hit) <= reach,
                2 if cell.gap(hit) <= reach => {
                    if !*bounce {
                        return Explode(hit);
                    }
                    let offset = [
                        hit[0] - hit[0].clamp(cell.0[0], cell.1[0]),
                        hit[1] - hit[1].clamp(cell.0[1], cell.1[1]),
                    ];
                    let gap = distance(offset, [0., 0.]);
                    if gap == 0. {
                        return Explode(hit);
                    }
                    let n = [offset[0] / gap, offset[1] / gap];
                    // Two different contact normals form an inside corner.
                    // Retrace the incoming direction to clear both faces.
                    normal = Some(if normal.is_some_and(|old| distance(n, old) > EPS) {
                        [-dir[0], -dir[1]]
                    } else {
                        n
                    });
                }
                2 if depth > 0. => {
                    if let Some(t) = cell.hit(hit, end, r.radius) {
                        stop = stop.min(t);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(n) = normal {
        *bounce = false;
        let incoming = (f.v[0] * n[0] + f.v[1] * n[1]).min(0.);
        for i in 0..2 {
            f.v[i] -= 2. * incoming * n[i];
            f.p[i] = hit[i] + EPS * n[i];
        }
        Bounce(f.p)
    } else if soil && depth > 0. {
        Explode(lerp(hit, end, stop))
    } else {
        Explode(hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Data, Hit, trace};

    fn lane() -> (Rules, Ground) {
        let r = Data::load("jungle").unwrap().r;
        let mut ground = Ground::new(&r, &r.duel);
        ground.tiles.fill(0);
        (r, ground)
    }

    fn next_hit(f: &mut Flight, ground: &Ground, r: &Rules) -> (Point, Point) {
        for _ in 0..12 {
            let p = f.p;
            let q = f.advance();
            if let Some((hit, Hit::Tile)) = trace(ground, &[], &[], 0, p, q, r) {
                return (p, hit);
            }
        }
        panic!("shell missed the test wall");
    }

    #[test]
    fn ricochet_leaves_the_rock_and_only_bounces_once() {
        let (r, mut ground) = lane();
        for row in ground.tiles.chunks_mut(ground.width).skip(20) {
            row[19] = 2;
            row[40] = 2;
        }
        let mut f = Flight::new(&r, [1.8, 1.5], 1., 0., 100., 0.);
        let mut bounce = true;
        let (p, hit) = next_hit(&mut f, &ground, &r);
        let v = f.v;
        let first = shell_tile(&mut f, &ground, p, hit, &r, &mut bounce, 0.5);
        assert_eq!(first, TileImpact::Bounce(f.p));
        assert!(!bounce);
        assert_eq!(f.v, [-v[0], v[1]]);
        let (p, hit) = next_hit(&mut f, &ground, &r);
        assert!((hit[0] - (1. + r.radius)).abs() < 1e-8);
        assert_eq!(
            shell_tile(&mut f, &ground, p, hit, &r, &mut bounce, 0.5),
            TileImpact::Explode(hit)
        );

        // Strike the exposed lower-left corner rather than a flat wall.
        let mut f = Flight::new(&r, [1.85, 0.85], 1., 45., 100., 0.);
        let (p, hit) = next_hit(&mut f, &ground, &r);
        bounce = true;
        let corner = shell_tile(&mut f, &ground, p, hit, &r, &mut bounce, 0.);
        assert_eq!(corner, TileImpact::Bounce(f.p));
        assert!(f.v[0] < 0. && f.v[1] < 0.);
        assert!(ground.hit(f.p, f.advance(), r.radius).is_none());
    }

    #[test]
    fn drill_follows_the_incoming_segment_but_stops_at_thin_rock() {
        let (r, mut ground) = lane();
        for row in ground.tiles.chunks_mut(ground.width) {
            row[40..60].fill(1);
        }
        let mut f = Flight::new(&r, [1.8, 1.2], 1., 30., 100., 0.);
        let (p, hit) = next_hit(&mut f, &ground, &r);
        let mut bounce = false;
        assert_eq!(
            shell_tile(&mut f, &ground, p, hit, &r, &mut bounce, 0.),
            TileImpact::Explode(hit)
        );
        bounce = true;
        let TileImpact::Explode(end) = shell_tile(&mut f, &ground, p, hit, &r, &mut bounce, 0.5)
        else {
            panic!("soil reflected a shell");
        };
        assert!(bounce);
        assert!((distance(hit, end) - 0.5).abs() < 1e-8);
        assert!((distance(p, end) - distance(p, hit) - 0.5).abs() < 1e-8);
        for row in ground.tiles.chunks_mut(ground.width) {
            row[45] = 2;
        }
        let TileImpact::Explode(stop) = shell_tile(&mut f, &ground, p, hit, &r, &mut bounce, 0.5)
        else {
            panic!("rock behind soil reflected a drilling shell");
        };
        assert!((stop[0] - (2.25 - r.radius)).abs() < 1e-8);
        assert!(hit[1] < stop[1] && stop[1] < end[1]);
    }
}
