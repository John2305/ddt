use crate::*;

impl Game {
    pub(crate) fn start_action(&mut self) {
        self.events.clear();
        self.warned = self
            .units
            .iter()
            .map(|a| !a.shadows.is_empty() || a.charging || a.cage > 0)
            .collect();
        self.cause.clear();
        self.action_id += 1;
        self.tick = 0;
        self.motion = Motion::default();
    }

    pub(crate) fn emit(
        &mut self,
        kind: &str,
        source: Option<usize>,
        target: Option<usize>,
        at: Point,
        mut v: Value,
    ) {
        if !self.record_events {
            return;
        }
        v["kind"] = json!(kind);
        v["tick"] = json!(self.tick);
        v["action_id"] = json!(self.action_id);
        v["turn_id"] = json!(self.turn);
        v["source"] = json!(source.map(|i| &self.units[i].id));
        v["target"] = json!(target.map(|i| &self.units[i].id));
        v["at"] = json!(at);
        self.events.push(v);
    }

    pub(crate) fn effect(&mut self, kind: &str, i: usize, mut v: Value) {
        v["id"] = json!(self.units[i].id);
        self.emit(
            kind,
            self.hook_owner.or(Some(self.current)),
            Some(i),
            self.units[i].feet(),
            v,
        )
    }

    pub(crate) fn route(&mut self, kind: &str, i: usize, from: Point, seconds: f64) {
        let start = self.tick;
        self.tick += (seconds / DT).round().max(1.) as usize;
        self.effect(
            kind,
            i,
            json!({"from":from,"start":start,"facing":self.units[i].facing}),
        )
    }

    pub(crate) fn impact(&mut self, k: usize, p: Point, hit: Hit) {
        let (what, unit) = match hit {
            Hit::Body(i) => ("body", Some(i)),
            Hit::Box(_) => ("box", None),
            Hit::Tile => ("tile", None),
            Hit::Out => ("out", None),
        };
        self.emit(
            "impact",
            Some(self.current),
            unit,
            p,
            json!({"shot":k,"what":what}),
        )
    }

    pub(crate) fn dig(&mut self, p: Point, r: f64) {
        let mut cells = self.expedition_dig(p, r);
        self.card_collapse(&mut cells);
        self.expedition_crater(&cells);
        self.emit(
            "dig",
            Some(self.current),
            None,
            p,
            json!({"radius":r,"cells":cells}),
        );
        self.strata_reveal(&cells);
    }

    /// Restore missing soil in a circle without replacing rock.
    pub fn fill_soil(&mut self, p: Point, r: f64) {
        let g = &mut self.ground;
        let mut cells = vec![];
        for y in g.rows(p[1] - r, p[1] + r) {
            for x in g.cols(p[0] - r, p[0] + r) {
                let idx = y * g.width + x;
                if g.tiles[idx] == 0
                    && distance(p, [(x as f64 + 0.5) * g.cell, (y as f64 + 0.5) * g.cell]) <= r
                {
                    g.tiles[idx] = 1;
                    cells.push([x, y, 0, 1]);
                }
            }
        }
        self.emit(
            "fill",
            Some(self.current),
            None,
            p,
            json!({"radius":r,"cells":cells}),
        )
    }

    pub fn teleport(&mut self, i: usize, p: Point) {
        let from = self.units[i].feet();
        [self.units[i].x, self.units[i].y] = p;
        self.effect("teleport", i, json!({"from":from}));
    }
    pub fn status(&mut self, i: usize, key: &str, value: i64) {
        if value == 0 {
            self.units[i].statuses.remove(key);
        } else {
            self.units[i].statuses.insert(key.into(), value);
        }
        self.effect("status", i, json!({"status":key,"value":value}));
    }
    pub fn shadows(&mut self, i: usize, points: Vec<Point>) {
        self.units[i].warnings = points.clone();
        self.units[i].shadows = points;
        self.emit(
            "shadow",
            Some(i),
            None,
            self.units[i].feet(),
            json!({"shadows":self.units[i].shadows}),
        );
    }
    pub fn wall(&mut self, origin: Point, width: f64, height: f64) {
        let g = &mut self.ground;
        let mut cells = vec![];
        for y in g.rows(origin[1], origin[1] + height - 1e-7) {
            for x in g.cols(origin[0], origin[0] + width - 1e-7) {
                let k = y * g.width + x;
                if g.tiles[k] == 0 {
                    g.tiles[k] = 1;
                    cells.push([x, y, 0, 1]);
                }
            }
        }
        self.emit(
            "fill",
            self.hook_owner.or(Some(self.current)),
            None,
            origin,
            json!({"width":width,"height":height,"cells":cells}),
        );
    }
}
