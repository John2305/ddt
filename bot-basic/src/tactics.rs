//! Shot selection shared by the example dungeon policies.
use super::*;

pub(super) struct Board<'a> {
    pub t: &'a Turn,
    pub r: &'a Rules,
    pub ground: &'a Ground,
    pub units: &'a [Unit],
    pub me: &'a Unit,
}

impl Board<'_> {
    pub fn find(&self, kind: &str) -> Option<&Unit> {
        self.t.monsters.iter().find(|u| u.kind == kind)
    }

    pub fn knows(&self, key: &str) -> bool {
        self.t.ignore != key
    }

    pub fn round(&self) -> u64 {
        self.t.progress["round"].as_u64().unwrap_or(1)
    }

    pub fn walk(&self, dx: f64) -> Option<Action> {
        if self.t.step != 0 || dx.abs() < self.r.cell {
            return None;
        }
        let max = self.me.stamina / self.r.move_cost + self.me.free_walk;
        let dx = dx.clamp(-max, max);
        let x = self.me.x + dx;
        if self
            .ground
            .surface(x, self.ground.top(), self.me.width)
            .is_some()
        {
            Some(Action::Walk { dx })
        } else {
            None
        }
    }

    pub fn tools(&self, ids: &[&str]) -> Option<Action> {
        for &id in ids {
            if self.me.count(id) == 0 && self.me.stamina >= self.me.cost(self.r, id) {
                return Some(Action::Item { id: id.into() });
            }
        }
        None
    }

    pub fn hit(&self, target: &Unit, tools: &[&str]) -> Action {
        self.shoot(target, tools, false)
    }

    pub fn shoot(&self, target: &Unit, tools: &[&str], overhead: bool) -> Action {
        if let Some(a) = self.tools(tools) {
            return a;
        }
        let p = [
            target.x,
            target.y + target.height * if overhead { 1. } else { 0.5 },
        ];
        self.aim(p, Some(target), overhead)
    }

    pub fn aim(&self, p: Point, target: Option<&Unit>, overhead: bool) -> Action {
        let [lo, hi] = self.me.angle_limits(self.r);
        let mut shots = candidates(self.r, self.me, self.t.wind, p);
        if overhead {
            shots.sort_by_key(|s| (s.1 - 65).abs());
        }
        let mut best = None;
        let mut gap = f64::INFINITY;
        for (facing, angle, power) in shots {
            let angle = if self.knows("lob") {
                angle
            } else {
                angle.min(45)
            };
            let angle = angle.clamp(lo, hi);
            let (q, hit) = predict(
                self.t,
                self.r,
                self.ground,
                self.units,
                facing,
                angle,
                power,
            );
            if matches!(hit, Hit::Out) {
                continue;
            }
            let shot = Action::Shoot {
                facing,
                angle,
                power,
            };
            let direct =
                matches!(hit,Hit::Body(j) if target.is_some_and(|u|u.id == self.units[j].id));
            if direct && (!overhead || q[1] >= p[1]) {
                return shot;
            }
            let d = if overhead {
                distance(q, p)
            } else {
                target.map_or_else(|| distance(q, p), |u| u.rect().gap(q))
            };
            if d < gap {
                best = Some(shot);
                gap = d;
            }
        }
        best.unwrap_or(Action::Skip)
    }
}
