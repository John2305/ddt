//! Expedition terrain, warnings and monster actions. Coordinates are in world
//! units outside this module. Cell spans use an exclusive right edge.
use super::*;

const EPS: f64 = 1e-7;

#[derive(Clone, Debug, Serialize)]
pub(super) struct Mine {
    at: Point,
    owner: usize,
    damage: i32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Ditch {
    // Preserve the original surface on slopes. A hill is not a trench.
    surface: Vec<usize>,
    boards: Vec<Board>,
    mound: Option<(usize, Point)>,
    pedestals: Vec<Pedestal>,
}

#[derive(Clone, Copy, Debug)]
struct Board {
    left: usize,
    right: usize,
    row: usize,
}

impl Board {
    fn rect(self, g: &Ground) -> Rect {
        Rect(
            g.rect(self.left, self.row).0,
            g.rect(self.right - 1, self.row).1,
        )
    }
}

#[derive(Clone, Copy, Debug)]
struct Pedestal {
    owner: usize,
    left: usize,
    right: usize,
    bottom: usize,
    top: usize,
    spent: bool,
}

#[derive(Clone, Copy, Debug)]
struct Gap {
    left: usize,
    right: usize,
    rim: usize,
    depth: f64,
}

impl Gap {
    fn width(self, c: f64) -> f64 {
        (self.right - self.left) as f64 * c
    }

    fn footprints(self, c: f64, ranks: [(f64, f64); 3]) -> [bool; 3] {
        ranks.map(|(depth, width)| self.depth + EPS >= depth && self.width(c) + EPS >= width)
    }

    fn blocks(self, a: &Unit, c: f64, ranks: [(f64, f64); 3]) -> bool {
        self.footprints(c, ranks)[tier(a)]
    }
}

fn tier(a: &Unit) -> usize {
    if a.boss || a.status("elite") > 0 || a.height >= 1.5 || a.width >= 1.2 {
        2
    } else if a.height >= 0.8 || a.width >= 0.9 {
        1
    } else {
        0
    }
}

#[derive(Clone, Copy)]
struct Obstacle {
    gap: Gap,
    stop: Point,
    target: usize,
    damage: f64,
}

#[derive(Clone, Copy)]
struct Intent {
    id: &'static str,
    at: Point,
    count: usize,
    obstacle: Option<Obstacle>,
}

impl Intent {
    fn new(id: &'static str, at: Point) -> Self {
        Self {
            id,
            at,
            count: 1,
            obstacle: None,
        }
    }
}

impl Game {
    pub(crate) fn setup_trench(&mut self) {
        let Some(e) = self.data.expedition.as_mut() else {
            return;
        };
        e.mines.clear();
        e.ditch = Ditch::default();
        let g = &self.ground;
        let rim = ((self.map().ground / g.cell).round() as usize).min(g.height);
        let surface = (0..g.width)
            .map(|x| {
                let mut row = rim;
                while row < g.height && g.tiles[row * g.width + x] == 1 {
                    row += 1;
                }
                row
            })
            .collect();
        self.data.expedition.as_mut().unwrap().ditch.surface = surface;
        let counter = self.map().params.get("trench").copied().unwrap_or_default() as i64;
        // A flier in any wave owns the room's counter. Never reassign the
        // specialist when it dies, including after a reinforcement arrives.
        let flying = self.units[self.seats..]
            .iter()
            .any(|a| a.alive() && a.role == "monster" && !a.boss && a.hover > 0.)
            || self
                .map()
                .waves
                .iter()
                .any(|w| self.data.monsters[&w.kind].hover > 0.);
        if !flying
            && (2..=4).contains(&counter)
            && let Some(i) = (self.seats..self.units.len()).find(|&i| self.ground_walker(i))
        {
            self.status(i, "trench_counter", counter);
            if counter == 2 || counter == 4 {
                let (w, h) = if counter == 2 { (1., 1.1) } else { (0.95, 0.7) };
                let u = &self.units[i];
                if let Some(y) = self.ground.surface(u.x, self.ground.top(), w)
                    && self
                        .ground
                        .free(Rect([u.x - w / 2., y], [u.x + w / 2., y + h]))
                {
                    let u = &mut self.units[i];
                    (u.width, u.height, u.y) = (w, h, y);
                }
                if counter == 2 {
                    self.status(i, "bridge", 1);
                    self.status(
                        i,
                        "boards",
                        self.data
                            .expedition
                            .as_ref()
                            .unwrap()
                            .settings
                            .trench_boards,
                    );
                } else {
                    self.status(i, "tunnel", 1);
                }
            }
        }
        if self.map().params.get("pedestal") == Some(&1.) {
            for i in self.seats..self.units.len() {
                self.build_pedestal(i);
            }
        }
    }

    fn ground_walker(&self, i: usize) -> bool {
        let u = &self.units[i];
        u.alive()
            && u.role == "monster"
            && !u.boss
            && !u.passive
            && u.hover == 0.
            && self.data.monsters[&u.kind]
                .moves
                .iter()
                .any(|m| m.effect == "approach")
    }

    // Only contiguous open air below the original surface counts. A solid
    // deck at the lip wins over the empty space below it.
    fn gap_from(&self, col: usize) -> Option<Gap> {
        let g = &self.ground;
        let surface = &self.data.expedition.as_ref()?.ditch.surface;
        let open = |x: usize| {
            surface
                .get(x)
                .is_some_and(|&y| y > 0 && g.tiles[(y - 1) * g.width + x] == 0)
        };
        if !open(col) {
            return None;
        }
        let mut left = col;
        let mut right = col + 1;
        while left > 0 && open(left - 1) {
            left -= 1;
        }
        while right < g.width && open(right) {
            right += 1;
        }
        let rim = *surface[left..right].iter().min()?;
        let depth = (left..right)
            .map(|x| {
                let y = (0..rim).rev().find(|&y| g.tiles[y * g.width + x] != 0);
                rim - y.map_or(0, |y| y + 1)
            })
            .max()? as f64
            * g.cell;
        Some(Gap {
            left,
            right,
            rim,
            depth,
        })
    }

    fn below_rim(&self, i: usize) -> Option<Gap> {
        let a = &self.units[i];
        let c = self.ground.cell;
        let gap = self.gap_from((a.x / c) as usize)?;
        (a.hover == 0. && a.y + c / 2. < gap.rim as f64 * c).then_some(gap)
    }

    pub(crate) fn trench_width(&self, i: usize) -> f64 {
        self.below_rim(i)
            .map_or(0., |gap| gap.width(self.ground.cell))
    }

    // Walking down a sub-threshold slot must not strand a larger monster
    // against its far wall. Do not grant this step to ordinary dungeon AI.
    pub(crate) fn ditch_foothold(&self, x: f64) -> Option<f64> {
        let i = self.current;
        if self.data.expedition.is_none() || !self.ground_walker(i) {
            return None;
        }
        let a = &self.units[i];
        let gap = self.below_rim(i)?;
        let g = &self.ground;
        if gap.blocks(
            a,
            g.cell,
            self.data
                .expedition
                .as_ref()
                .unwrap()
                .settings
                .trench_thresholds,
        ) {
            return None;
        }
        let y = g.surface(x, g.top(), a.width)?;
        let edge = x + (x - a.x).signum() * (a.width / 2. - EPS);
        let col = (edge / g.cell) as usize;
        (col < g.width
            && y > a.y
            && y <= gap.rim as f64 * g.cell + EPS
            && g.rows(a.y, y - EPS)
                .all(|row| g.tiles[row * g.width + col] == 1)
            && g.free(Rect(a.rect().0, a.at(a.x, y).1))
            && g.free(a.at(x, y)))
        .then_some(y)
    }

    fn trench_ahead(&self, i: usize) -> Option<Obstacle> {
        if !self.ground_walker(i) {
            return None;
        }
        let a = &self.units[i];
        let action = self.plan(i).0;
        if action.effect != "approach" {
            return None;
        }
        let target = (0..self.seats)
            .filter(|&j| self.units[j].alive())
            .min_by(|&j, &k| {
                distance(self.units[j].feet(), a.feet())
                    .total_cmp(&distance(self.units[k].feet(), a.feet()))
            })?;
        let b = &self.units[target];
        let dx = b.x - a.x;
        let reach = (dx.abs() - (a.width + b.width) / 2.).min(action.distance);
        if reach <= 0. {
            return None;
        }
        let c = self.ground.cell;
        let dir = dx.signum();
        let start = a.x + dir * a.width / 2.;
        let end = start + dir * reach;
        let mut x = start;
        while (end - x) * dir >= -EPS {
            let col = ((x + dir * EPS) / c) as usize;
            if let Some(gap) = self.gap_from(col) {
                if gap.blocks(
                    a,
                    c,
                    self.data
                        .expedition
                        .as_ref()
                        .unwrap()
                        .settings
                        .trench_thresholds,
                ) {
                    let edge = (if dir > 0. { gap.left } else { gap.right }) as f64 * c;
                    let stop = a.x + dir * ((edge - start) * dir).clamp(0., reach);
                    let y = self.ground.surface(stop, self.ground.top(), a.width)?;
                    return Some(Obstacle {
                        gap,
                        stop: [stop, y],
                        target,
                        damage: action.damage,
                    });
                }
                x = (if dir > 0. { gap.right } else { gap.left }) as f64 * c;
            } else {
                x += dir * c;
            }
        }
        None
    }

    fn climb_actions(&self, i: usize) -> usize {
        let a = &self.units[i];
        let Some(gap) = self.below_rim(i) else {
            return 0;
        };
        let c = self.ground.cell;
        let help = self.units.iter().enumerate().any(|(j, u)| {
            j != i
                && u.alive()
                && u.team == a.team
                && u.role == "monster"
                && u.hover == 0.
                && (u.y - gap.rim as f64 * c).abs() <= 2. * c
                && [gap.left, gap.right]
                    .iter()
                    .any(|&x| (u.x - x as f64 * c).abs() <= u.width / 2. + c)
        });
        if help {
            1
        } else {
            a.status("trench_climb") as usize
        }
    }

    fn tunnel_exit(&self, i: usize, target: usize) -> Option<Point> {
        let a = &self.units[i];
        let b = &self.units[target];
        let c = self.ground.cell;
        let space = (a.width + b.width) / 2. + c;
        for dir in [-b.facing.sign(), b.facing.sign()] {
            for n in 0..=(1.5 / c) as usize {
                let x = b.x + dir * (space + n as f64 * c);
                if let Some(y) = self.ground.surface(x, self.ground.top(), a.width)
                    && self.trench_space(i, [x, y])
                    && (y - b.y).abs() < b.height
                {
                    return Some([x, y]);
                }
            }
        }
        None
    }

    // First open cell above the floor. A cave under solid ground does not
    // count as a fill target, even when the surface above it is occupied.
    fn fill_base(&self, gap: Gap, x: usize) -> usize {
        (0..gap.rim)
            .rev()
            .find(|&y| self.ground.tiles[y * self.ground.width + x] != 0)
            .map_or(0, |y| y + 1)
    }

    fn trench_plan(&self, i: usize) -> Option<Intent> {
        if self.units[i].status("dazzle") > 0
            || self.units[i].status("hoist") > 0
            || self.challenge(i) == "wisps"
        {
            return None;
        }
        let a = &self.units[i];
        let e = self.data.expedition.as_ref()?;
        if !a.alive() || a.role != "monster" || a.passive || a.hover > 0. {
            return None;
        }
        if a.boss {
            return (a.status("trench_level") > 0 && self.below_rim(i).is_some())
                .then(|| Intent::new("trench_level", a.feet()));
        }
        if let Some((owner, destination)) = e.ditch.mound
            && owner == i
        {
            return Some(Intent::new("worm_emerge", destination));
        }
        if a.status("trench_climb") > 0 {
            let count = self.climb_actions(i);
            if count > 0 {
                let mut plan = Intent::new("trench_climb", self.climb_exit(i).unwrap_or(a.feet()));
                plan.count = count;
                return Some(plan);
            }
        }
        let ob = self.trench_ahead(i)?;
        let gap = ob.gap;
        let mut plan = Intent::new("trench_stop", ob.stop);
        plan.obstacle = Some(ob);
        match a.status("trench_counter") {
            2 if a.status("boards") > 0
                && (gap.left..gap.right).all(|x| self.can_restore(x, gap.rim - 1)) =>
            {
                plan.id = "trench_bridge";
            }
            3 if (gap.left..gap.right).any(|x| {
                let y = self.fill_base(gap, x);
                y < gap.rim && self.can_restore(x, y)
            }) =>
            {
                plan.id = "trench_fill";
            }
            4 => {
                if let Some(to) = self.tunnel_exit(i, ob.target) {
                    plan.id = "trench_burrow";
                    plan.at = to;
                }
            }
            _ => {}
        }
        if plan.id == "trench_stop" {
            let left = self.data.expedition.as_ref().unwrap().settings.trench_stops
                - a.status("trench_wait");
            if left > 0 {
                plan.count = left as usize;
            } else {
                plan.id = "trench_stone";
                plan.at = self.units[ob.target].feet();
            }
        }
        Some(plan)
    }

    pub(crate) fn trench_intents(&mut self) {
        if self.data.expedition.is_none() {
            return;
        }
        for i in self.seats..self.units.len() {
            let a = &self.units[i];
            if !a.alive() || a.role != "monster" || a.passive {
                continue;
            }
            if a.hover > 0. && !a.boss && a.status("trench_counter") == 0 {
                self.status(i, "trench_counter", 1);
            }
            if self.ground_walker(i) && self.units[i].status("trench_tier") == 0 {
                self.status(i, "trench_tier", tier(&self.units[i]) as i64 + 1);
            }
            let plan = self.trench_plan(i);
            let stopped = i64::from(plan.is_some_and(|p| p.id != "trench_stone"));
            if self.units[i].status("trench_stop") != stopped {
                self.status(i, "trench_stop", stopped);
            }
            let Some(plan) = plan else { continue };
            let mut marks = self.units[i].warnings.clone();
            if !marks.contains(&plan.at) {
                marks.push(plan.at);
            }
            let value = if let Some(ob) = plan.obstacle
                && plan.id == "trench_stone"
            {
                self.incoming(i, ob.damage * 0.5).round() as i32
            } else {
                0
            };
            let a = &mut self.units[i];
            a.next_move = plan.id.into();
            a.next_value = value;
            a.next_count = plan.count;
            a.shadows = marks.clone();
            self.emit(
                "intent",
                Some(i),
                None,
                self.units[i].feet(),
                json!({"move":plan.id,"value":value,"count":plan.count,"shadows":marks,
                    "trench":plan.at}),
            );
        }
    }

    /// A walker that fell into a deep trench needs two activations. Search
    /// both banks so a blocked or missing bank never strands the climber.
    fn climb_exit(&self, i: usize) -> Option<Point> {
        let a = &self.units[i];
        let c = self.ground.cell;
        let rim = self.below_rim(i)?.rim as f64 * c;
        for step in 1..self.ground.width {
            for dir in [a.facing.sign(), -a.facing.sign()] {
                let x = a.x + step as f64 * dir * c;
                if let Some(y) = self.ground.surface(x, self.ground.top(), a.width)
                    && y + c / 2. >= rim
                    && self.trench_space(i, [x, y])
                {
                    return Some([x, y]);
                }
            }
        }
        None
    }

    fn trench_space(&self, i: usize, [x, y]: Point) -> bool {
        let rect = self.units[i].at(x, y);
        self.ground.free(rect)
            && !self
                .units
                .iter()
                .enumerate()
                .any(|(j, u)| i != j && u.alive() && !u.passable && u.rect().overlaps(rect))
    }

    fn trench_move(&mut self, i: usize, id: &str) {
        let a = &mut self.units[i];
        a.previous = id.into();
        a.times += 1;
        a.warnings.clear();
        self.mark(id);
        self.emit(
            "move",
            Some(i),
            None,
            self.units[i].feet(),
            json!({"move":id}),
        );
    }

    pub(crate) fn expedition_trench_turn(&mut self, i: usize) -> bool {
        if self.data.expedition.is_none() || !self.units[i].alive() {
            return false;
        }
        self.trip_mine(i);
        if !self.units[i].alive() {
            return true;
        }
        let Some(plan) = self.trench_plan(i) else {
            for key in ["trench_wait", "trench_climb", "trench_level"] {
                if self.units[i].status(key) != 0 {
                    self.status(i, key, 0);
                }
            }
            return false;
        };
        self.trench_move(i, plan.id);
        match plan.id {
            "trench_level" => {
                self.level_trench(i);
                return true;
            }
            "worm_emerge" => {
                self.data.expedition.as_mut().unwrap().ditch.mound = None;
                self.status(i, "mound", 0);
                let to = plan.at;
                // A moved player cannot redirect an already warned emergence.
                if self.trench_space(i, to)
                    && self
                        .ground
                        .surface(to[0], self.ground.top(), self.units[i].width)
                        .is_some_and(|y| (y - to[1]).abs() < EPS)
                {
                    self.teleport(i, to);
                    self.effect("worm_emerge", i, json!({}));
                    self.trip_mine(i);
                } else {
                    self.effect("worm_break", i, json!({"blocked":true}));
                }
                return true;
            }
            "trench_climb" => {
                self.status(i, "trench_climb", plan.count as i64 - 1);
                if plan.count == 1 && plan.at != self.units[i].feet() {
                    let from = self.units[i].feet();
                    self.units[i].y = plan.at[1];
                    self.route("jump", i, from, 0.45);
                    self.units[i].x = plan.at[0];
                    self.route("walk", i, [from[0], plan.at[1]], 0.25);
                    self.trip_mine(i);
                }
                return true;
            }
            _ => {}
        }
        let Some(ob) = plan.obstacle else {
            return false;
        };
        let dx = ob.stop[0] - self.units[i].x;
        if dx.abs() > EPS {
            let _ = self.walk(dx);
        }
        if !self.units[i].alive() || (self.units[i].x - ob.stop[0]).abs() > self.ground.cell {
            return true;
        }
        let gap = ob.gap;
        match plan.id {
            "trench_bridge" => {
                let board = Board {
                    left: gap.left,
                    right: gap.right,
                    row: gap.rim - 1,
                };
                let mut cells = vec![];
                for x in board.left..board.right {
                    if self.restore_cell(x, board.row) {
                        cells.push([x, board.row, 0, 1]);
                    }
                }
                if !cells.is_empty() {
                    let n = self.units[i].status("boards") - 1;
                    self.status(i, "boards", n);
                    self.data
                        .expedition
                        .as_mut()
                        .unwrap()
                        .ditch
                        .boards
                        .push(board);
                    self.emit_fill(ob.stop, cells, plan.id);
                    let Rect(from, to) = board.rect(&self.ground);
                    self.effect("bridge_board", i, json!({"from":from,"to":to,"left":n}));
                }
            }
            "trench_fill" => {
                let mut cells = vec![];
                for x in gap.left..gap.right {
                    // Only fill air open to this cut, never a cave below it.
                    let bottom = self.fill_base(gap, x);
                    for y in bottom..gap.rim {
                        if !self.restore_cell(x, y) {
                            break;
                        }
                        cells.push([x, y, 0, 1]);
                    }
                }
                self.emit_fill(ob.stop, cells, plan.id);
            }
            "trench_burrow" => {
                self.data.expedition.as_mut().unwrap().ditch.mound = Some((i, plan.at));
                self.status(i, "mound", 1);
                self.effect("worm_mound", i, json!({"exit":plan.at}));
            }
            "trench_stone" => {
                let amount = ob.damage * 0.5;
                let u = &self.units[i];
                let from = [u.x, u.y + u.height * 0.5];
                let start = self.tick;
                self.tick += (0.4 / DT).round() as usize;
                self.emit(
                    "trench_stone",
                    Some(i),
                    Some(ob.target),
                    plan.at,
                    json!({"start":start,"from":from,"damage":self.incoming(i, amount).round() as i32}),
                );
                self.hurt(ob.target, amount, from);
            }
            _ => self.status(i, "trench_wait", self.units[i].status("trench_wait") + 1),
        }
        true
    }

    // Invoke before ground excavation, even if the hit touches only a deck.
    // A board is one object, so striking one end removes its entire span.
    pub(crate) fn ditch_impact(&mut self, p: Point, r: f64) {
        let Some(e) = self.data.expedition.as_mut() else {
            return;
        };
        let mound = e.ditch.mound;
        let boards = std::mem::take(&mut e.ditch.boards);
        for board in boards {
            let bounds = board.rect(&self.ground);
            if bounds.gap(p) > r + EPS {
                self.data
                    .expedition
                    .as_mut()
                    .unwrap()
                    .ditch
                    .boards
                    .push(board);
                continue;
            }
            let mut cells = vec![];
            for x in board.left..board.right {
                let index = board.row * self.ground.width + x;
                if self.ground.tiles[index] == 1 {
                    self.ground.tiles[index] = 0;
                    cells.push([x, board.row, 1, 0]);
                }
            }
            self.emit(
                "dig",
                Some(self.current),
                None,
                p,
                json!({"reason":"bridge_break","radius":r,"cells":cells}),
            );
            self.emit(
                "bridge_break",
                Some(self.current),
                None,
                p,
                json!({"from":bounds.0,"to":bounds.1}),
            );
        }
        if let Some((i, _)) = mound
            && (!self.units[i].alive() || self.units[i].rect().gap(p) <= self.r().blast + EPS)
        {
            self.data.expedition.as_mut().unwrap().ditch.mound = None;
            self.status(i, "mound", 0);
            self.effect("worm_break", i, json!({"impact":p}));
        }
    }

    /// Called once at touchdown, not at each integration tick.
    pub(crate) fn trench_landing(&mut self, i: usize, drop: f64) {
        self.paper_fall(i, drop);
        if self.data.expedition.is_none()
            || !self.units[i].alive()
            || self.units[i].role != "monster"
        {
            return;
        }
        if drop > EPS {
            if self.units[i].boss {
                self.pedestal_landing(i);
                if !self.units[i].alive() {
                    return;
                }
            }
            if let Some(gap) = self.below_rim(i) {
                let a = &self.units[i];
                if a.boss && gap.rim as f64 * self.ground.cell - a.y > a.height * 0.5 + EPS {
                    self.status(i, "trench_level", 1);
                } else if self.ground_walker(i)
                    && gap.blocks(
                        a,
                        self.ground.cell,
                        self.data
                            .expedition
                            .as_ref()
                            .unwrap()
                            .settings
                            .trench_thresholds,
                    )
                {
                    self.status(i, "trench_climb", 2);
                }
            }
            let amount = self.expedition_effect("fall_hit");
            if amount > 0 && drop > self.units[i].height + EPS {
                self.effect("fall_hit", i, json!({"drop":drop,"damage":amount}));
                self.hurt(i, amount as f64, self.units[i].feet());
            }
        }
        self.trip_mine(i);
    }

    fn build_pedestal(&mut self, i: usize) {
        let a = &self.units[i];
        if !a.boss || !a.alive() || a.hover > 0. || a.status("pedestal") > 0 {
            return;
        }
        let g = &self.ground;
        let c = g.cell;
        let x = a.x;
        let columns = g.cols(x - a.width / 2., x + a.width / 2. - EPS);
        let (left, right) = (columns.start, columns.end);
        let bottom = (a.y / c).round() as usize;
        let top = bottom
            + (self
                .data
                .expedition
                .as_ref()
                .unwrap()
                .settings
                .platform_height
                / c
                - EPS)
                .ceil() as usize;
        let lo = [left as f64 * c, bottom as f64 * c];
        let hi = [right as f64 * c, top as f64 * c];
        let volume = Rect(lo, [hi[0], hi[1] + a.height]);
        if hi[1] + a.height > g.top() + EPS
            || !g.free(volume)
            || self
                .units
                .iter()
                .enumerate()
                .any(|(j, b)| j != i && b.alive() && volume.overlaps(b.rect()))
            || self.boxes.iter().any(|b| volume.overlaps(b.rect(self.r())))
        {
            return;
        }
        self.data
            .expedition
            .as_mut()
            .unwrap()
            .ditch
            .pedestals
            .push(Pedestal {
                owner: i,
                left,
                right,
                bottom,
                top,
                spent: false,
            });
        self.teleport(i, [x, hi[1]]);
        self.wall(lo, hi[0] - lo[0], hi[1] - lo[1]);
        let a = &mut self.units[i];
        a.hp_max = a.hp_max.saturating_add(a.hp_max / 2);
        a.hp = a.hp.saturating_add(a.hp / 2);
        self.status(i, "pedestal", 1);
        self.effect(
            "pedestal",
            i,
            json!({"from":lo,"to":hi,"hp":self.units[i].hp,
            "hp_max":self.units[i].hp_max}),
        );
    }

    pub(crate) fn ditch_hard(&self, x: usize, y: usize) -> bool {
        self.data.expedition.as_ref().is_some_and(|e| {
            e.ditch
                .pedestals
                .iter()
                .any(|p| (p.left..p.right).contains(&x) && (p.bottom..p.top).contains(&y))
        })
    }

    fn pedestal_landing(&mut self, i: usize) {
        let a = &self.units[i];
        let c = self.ground.cell;
        let Some(p) = self
            .data
            .expedition
            .as_mut()
            .unwrap()
            .ditch
            .pedestals
            .iter_mut()
            .find(|p| {
                p.owner == i
                    && !p.spent
                    && a.y <= p.bottom as f64 * c + EPS
                    && (p.left as f64 * c..p.right as f64 * c).contains(&a.x)
            })
        else {
            return;
        };
        p.spent = true;
        self.status(i, "pedestal", 0);
        // Losing support skips the rest of one bar, bypassing armor and
        // shields. A direct hit and the fall still share the same bar lock.
        let n = self.cap_expedition_hit(i, self.units[i].hp);
        self.units[i].hp -= n;
        self.effect(
            "pedestal_break",
            i,
            json!({"value":n,"hp":self.units[i].hp}),
        );
        let source = self.hook_owner.unwrap_or(self.current);
        if source < self.seats && n > 0 {
            self.stats[source].damage += n;
            self.expedition_damage(i, source, n, 0);
        }
        if self.units[i].hp == 0 {
            let old = std::mem::replace(&mut self.cause, "pedestal".into());
            self.down(i);
            self.cause = old;
        }
    }

    fn level_trench(&mut self, i: usize) {
        self.status(i, "trench_level", 0);
        let Some(gap) = self.below_rim(i) else { return };
        let c = self.ground.cell;
        let a = &self.units[i];
        let from = a.feet();
        let floor = (a.y / c).round() as usize;
        let y = (floor + (gap.rim - floor).div_ceil(2)) as f64 * c;
        let path = Rect(a.rect().0, a.at(a.x, y).1);
        if self.ground.free(path)
            && !self
                .units
                .iter()
                .enumerate()
                .any(|(j, b)| j != i && b.alive() && !b.passable && b.rect().overlaps(path))
        {
            self.units[i].y = y;
            self.route("jump", i, from, 0.25);
        }
        let mut cells = vec![];
        for x in gap.left..gap.right {
            let Some(bottom) = (0..gap.rim)
                .rev()
                .find(|&row| self.ground.tiles[row * self.ground.width + x] != 0)
                .map(|row| row + 1)
            else {
                continue;
            };
            for row in bottom..bottom + (gap.rim - bottom).div_ceil(2) {
                if !self.restore_cell(x, row) {
                    break;
                }
                cells.push([x, row, 0, 1]);
            }
        }
        self.emit_fill(from, cells, "trench_level");
        self.settle_one(i);
        // The raising animation itself never schedules another quake.
        if self.units[i].status("trench_level") != 0 {
            self.status(i, "trench_level", 0);
        }
    }

    pub(super) fn ditch_view(&self) -> Value {
        let Some(e) = self.data.expedition.as_ref() else {
            return Value::Null;
        };
        let g = &self.ground;
        let c = g.cell;
        let mut gaps = Vec::new();
        let mut x = 0;
        while x < g.width {
            if let Some(gap) = self.gap_from(x) {
                gaps.push(json!({
                    "left":gap.left as f64 * c,"right":gap.right as f64 * c,
                    "rim":gap.rim as f64 * c,"depth":gap.depth,"width":gap.width(c),
                    "footprints":gap.footprints(c,e.settings.trench_thresholds),
                }));
                x = gap.right;
            } else {
                x += 1;
            }
        }
        let boards = e
            .ditch
            .boards
            .iter()
            .map(|b| {
                let Rect(from, to) = b.rect(g);
                json!({"from":from,"to":to})
            })
            .collect::<Vec<_>>();
        let mound = e.ditch.mound.and_then(|(i, exit)| {
            (self.units[i].alive() && self.exposed(i))
                .then(|| json!({"id":self.units[i].id,"at":self.units[i].feet(),"exit":exit}))
        });
        let pedestals = e
            .ditch
            .pedestals
            .iter()
            .filter_map(|p| {
                if !self.exposed(p.owner) {
                    return None;
                }
                let total = (p.right - p.left) * (p.top - p.bottom);
                let removed: usize = (p.bottom..p.top)
                    .map(|y| {
                        (p.left..p.right)
                            .filter(|&x| g.tiles[y * g.width + x] == 0)
                            .count()
                    })
                    .sum();
                Some(json!({
                    "id":self.units[p.owner].id,
                    "from":[p.left as f64 * c,p.bottom as f64 * c],
                    "to":[p.right as f64 * c,p.top as f64 * c],
                    "spent":p.spent,"removed_pct":100 * removed / total.max(1),
                }))
            })
            .collect::<Vec<_>>();
        json!({"gaps":gaps,"thresholds":e.settings.trench_thresholds,"boards":boards,
            "mound":mound,"pedestals":pedestals})
    }

    pub(crate) fn plant_mine(&mut self, p: Point) {
        let damage = self.expedition_effect("mine");
        if damage <= 0 || self.current >= self.seats {
            return;
        }
        let c = self.ground.cell;
        let Some(y) = self.ground.surface(p[0], self.ground.top(), c) else {
            return;
        };
        if y + c / 2. >= self.map().ground {
            return;
        }
        let at = [p[0], y];
        let mines = &mut self.data.expedition.as_mut().unwrap().mines;
        if mines.iter().any(|m| distance(m.at, at) < c) {
            return;
        }
        mines.push(Mine {
            at,
            owner: self.current,
            damage,
        });
        self.emit(
            "mine",
            Some(self.current),
            None,
            at,
            json!({"damage":damage}),
        );
    }

    fn trip_mine(&mut self, i: usize) {
        let a = &self.units[i];
        if !a.alive() || a.hover > 0. || a.role != "monster" {
            return;
        }
        let c = self.ground.cell;
        let Some(e) = self.data.expedition.as_mut() else {
            return;
        };
        let Some(slot) = e
            .mines
            .iter()
            .position(|m| (a.x - m.at[0]).abs() <= (a.width + c) / 2. && (a.y - m.at[1]).abs() < c)
        else {
            return;
        };
        let m = e.mines.remove(slot);
        self.emit(
            "explosion",
            Some(m.owner),
            Some(i),
            m.at,
            json!({"ammo":"mine","radius":a.width / 2.}),
        );
        let old = self.hook_owner.replace(m.owner);
        self.hurt(i, m.damage as f64, m.at);
        self.hook_owner = old;
    }

    pub(crate) fn expedition_crater(&mut self, cells: &[[usize; 4]]) {
        let Some(e) = self.data.expedition.as_mut() else {
            return;
        };
        if cells.is_empty() {
            return;
        }
        let g = &self.ground;
        // A deeper hit can move a charge down or knock it out of the map.
        e.mines.retain_mut(|m| {
            if let Some(y) = g.surface(m.at[0], m.at[1], g.cell) {
                m.at[1] = y;
                true
            } else {
                false
            }
        });
        if e.node().modifier == "grace" {
            e.soil
                .extend(cells.iter().map(|&[x, y, _, _]| [x, y, 1, self.round]));
        }
    }

    fn can_restore(&self, x: usize, y: usize) -> bool {
        let g = &self.ground;
        let index = y * g.width + x;
        if g.tiles[index] != 0 {
            return false;
        }
        let rect = g.rect(x, y);
        // Leave open sky above occupied columns as well as the bodies
        // themselves. A thin bridge must never seal a live unit in a cave.
        if self.units.iter().any(|u| {
            u.alive()
                && rect.1[1] > u.y + 1e-7
                && rect.0[0] < u.x + u.width / 2. - 1e-7
                && rect.1[0] > u.x - u.width / 2. + 1e-7
        }) || self.boxes.iter().any(|b| rect.overlaps(b.rect(self.r())))
            || self
                .data
                .expedition
                .as_ref()
                .unwrap()
                .mines
                .iter()
                .any(|m| rect.1[1] > m.at[1] && (rect.0[0]..rect.1[0]).contains(&m.at[0]))
        {
            return false;
        }
        true
    }

    pub(super) fn restore_cell(&mut self, x: usize, y: usize) -> bool {
        if !self.can_restore(x, y) {
            return false;
        }
        self.ground.tiles[y * self.ground.width + x] = 1;
        true
    }

    fn emit_fill(&mut self, at: Point, cells: Vec<[usize; 4]>, reason: &str) {
        if !cells.is_empty() {
            self.emit(
                "fill",
                Some(self.current),
                None,
                at,
                json!({"reason":reason,"cells":cells}),
            );
        }
    }

    pub(crate) fn trench_round(&mut self) {
        let Some(e) = self.data.expedition.as_mut() else {
            return;
        };
        if e.soil.is_empty() {
            return;
        }
        let mut pending = std::mem::take(&mut e.soil);
        // A repaired bridge can be broken again before its old repair was
        // due. Only the newest excavation owns the cell's recovery time.
        pending.sort_unstable_by_key(|&[x, y, _, round]| (x, y, std::cmp::Reverse(round)));
        pending.dedup_by_key(|p| (p[0], p[1]));
        let mut cells = vec![];
        let mut raised = vec![0; self.ground.width];
        let rate = (self.r().crater * 0.5 / self.ground.cell).ceil().max(1.) as usize;
        pending.retain(|&[x, y, _, round]| {
            if self.ground.tiles[y * self.ground.width + x] != 0 {
                return false;
            }
            if self.round <= round + 1
                || raised[x] >= rate
                || (y > 0 && self.ground.tiles[(y - 1) * self.ground.width + x] == 0)
                || !self.restore_cell(x, y)
            {
                return true;
            }
            cells.push([x, y, 0, 1]);
            raised[x] += 1;
            false
        });
        self.data.expedition.as_mut().unwrap().soil = pending;
        if let Some(&[x, y, _, _]) = cells.first() {
            self.emit_fill(self.ground.rect(x, y).0, cells, "grace");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena(counter: i32, grace: bool) -> Game {
        let mut data = Data::expedition(44, "letters", &[]).unwrap();
        let e = data.expedition.as_mut().unwrap();
        if grace {
            std::sync::Arc::make_mut(&mut e.route)[0][0].modifier = "grace".into();
        }
        data.dungeon.stages[0] = Stage {
            name: "trench".into(),
            size: [24., 14.],
            ground: 5.,
            players: vec![12., 11., 13.],
            params: Values::from([("trench".into(), counter as f64)]),
            clear: "all".into(),
            fail: "party_down".into(),
            spawns: vec![Spawn {
                kind: "crawler".into(),
                x: 7.,
                id: "scout".into(),
            }],
            ..Stage::default()
        };
        let mut g = draft::arena(data, false, 1, 44);
        g.units[1].hp = 1000;
        g.units[1].hp_max = 1000;
        g
    }

    // Vertical walls make the horizontal and depth thresholds exact.
    fn cut(g: &mut Game, lo: f64, hi: f64, depth: f64) {
        let mut cells = vec![];
        for x in g.ground.cols(lo, hi - 1e-7) {
            for y in g.ground.rows(5. - depth, 5. - 1e-7) {
                let index = y * g.ground.width + x;
                if g.ground.tiles[index] == 1 {
                    g.ground.tiles[index] = 0;
                    cells.push([x, y, 1, 0]);
                }
            }
        }
        g.expedition_crater(&cells);
    }

    #[test]
    fn edge_warning_matches_the_stop_on_both_banks_and_keeps_other_marks() {
        let original = arena(0, false);
        for (x, lo, hi) in [(7., 8.5, 10.5), (17., 13.5, 15.5)] {
            let mut g = original.clone();
            g.units[1].x = x;
            cut(&mut g, lo, hi, 0.5);
            g.intents();
            assert_eq!(g.units[1].status("trench_stop"), 0);
            cut(&mut g, lo, hi, 2.);
            g.shadows(1, vec![[2., 5.]]);
            g.intents();
            assert_eq!(g.units[1].status("trench_stop"), 1);
            let marks = g.units[1].shadows.clone();
            assert!(marks.contains(&[2., 5.]));
            let edge = *marks.last().unwrap();
            g.current = 1;
            let hp = g.units[0].hp;
            assert!(g.expedition_trench_turn(1));
            assert!(distance(g.units[1].feet(), edge) < 1e-6);
            assert_eq!(g.units[0].hp, hp);
        }
    }

    #[test]
    fn thresholds_accept_equality_and_share_the_same_lit_footprints() {
        let base = arena(0, false);
        for (depth, width, lit) in [
            (0.75, 2., [false, false, false]),
            (0.80, 0.45, [true, false, false]),
            (1.60, 1.15, [true, false, false]),
            (1.60, 1.20, [true, true, false]),
            (2.40, 1.95, [true, true, false]),
            (2.35, 2., [true, true, false]),
            (2.40, 2., [true, true, true]),
        ] {
            let mut g = base.clone();
            cut(&mut g, 8.5, 8.5 + width, depth);
            assert_eq!(g.ditch_view()["gaps"][0]["footprints"], json!(lit));
            for (rank, h) in [0.5, 0.9, 1.6].into_iter().enumerate() {
                g.units[1].height = h;
                assert_eq!(g.trench_ahead(1).is_some(), lit[rank]);
            }
            g.units[1].height = 0.5;
            g.status(1, "elite", 1);
            assert_eq!(g.trench_ahead(1).is_some(), lit[2]);
        }
    }

    #[test]
    fn two_standard_impacts_in_one_spot_make_a_small_ditch() {
        let mut g = arena(0, false);
        for expected in [false, true] {
            let y = g
                .ground
                .surface(9.5, g.ground.top(), g.ground.cell)
                .unwrap();
            g.dig([9.5, y + g.r().radius], g.r().crater);
            assert_eq!(g.trench_ahead(1).is_some(), expected);
            assert_eq!(
                g.ditch_view()["gaps"][0]["footprints"],
                json!([expected, false, false])
            );
        }
    }

    #[test]
    fn a_medium_walker_can_actually_leave_a_shallow_cut() {
        let mut g = arena(0, false);
        g.units[1].height = 0.9;
        cut(&mut g, 8.5, 10.5, 1.);
        g.current = 1;
        assert!(!g.expedition_trench_turn(1));
        g.walk(4.).unwrap();
        assert!((g.units[1].x - 11.).abs() < EPS);
        assert_eq!(g.units[1].y, 5.);
    }

    #[test]
    fn two_free_stops_then_half_melee_damage_every_action() {
        let mut g = arena(0, false);
        cut(&mut g, 8.5, 10.5, 1.);
        g.current = 1;
        let initial = g.units[0].hp;
        let stone = g.incoming(1, 190. * 0.5).round() as i32;
        for turn in 1..=4 {
            g.intents();
            if turn <= 2 {
                assert_eq!(g.units[1].next_move, "trench_stop");
                assert_eq!(g.units[1].next_count, 3 - turn);
            } else {
                assert_eq!(g.units[1].next_move, "trench_stone");
                assert_eq!(g.units[1].next_value, stone);
                assert!(g.units[1].shadows.contains(&g.units[0].feet()));
                assert_eq!(g.units[1].status("trench_stop"), 0);
            }
            assert!(g.expedition_trench_turn(1));
            assert_eq!(g.units[0].hp, initial - stone * (turn as i32 - 2).max(0));
        }
        assert_eq!(
            g.events
                .iter()
                .filter(|e| e["kind"] == "trench_stone")
                .count(),
            2
        );
    }

    #[test]
    fn a_helper_on_the_rim_saves_one_action() {
        let mut g = arena(0, false);
        cut(&mut g, 8.5, 10.5, 2.);
        g.units[1].x = 9.5;
        g.settle_one(1);
        g.spawn("crawler", 8.175, "helper".into());
        g.intents();
        assert_eq!(g.units[1].next_move, "trench_climb");
        assert_eq!(g.units[1].next_count, 1);
        g.current = 1;
        assert!(g.expedition_trench_turn(1));
        assert_eq!(g.units[1].y, 5.);
        assert_eq!(g.units[1].status("trench_climb"), 0);
        assert!(!g.units[1].rect().overlaps(g.units[2].rect()));
    }

    #[test]
    fn fly_or_one_specialist_never_both() {
        let mut g = arena(0, false);
        g.data.dungeon.stages[0].params.insert("trench".into(), 2.);
        g.spawn("bat", 16., "flyer".into());
        g.setup_trench();
        g.intents();
        assert_eq!(g.units[1].status("trench_counter"), 0);
        assert_eq!(g.units[2].status("trench_counter"), 1);
        let mut g = arena(2, false);
        g.down(1);
        g.spawn("crawler", 8., "second".into());
        g.intents();
        assert_eq!(g.units[2].status("trench_counter"), 0);
    }

    #[test]
    fn one_shot_breaks_the_whole_board_and_only_three_can_be_placed() {
        let mut g = arena(2, false);
        cut(&mut g, 8.5, 10.5, 2.);
        assert_eq!(g.units[1].status("bridge"), 1);
        for left in (0..3).rev() {
            g.current = 1;
            g.intents();
            assert_eq!(g.units[1].next_move, "trench_bridge");
            assert!(g.expedition_trench_turn(1));
            assert_eq!(g.units[1].status("boards"), left);
            assert_eq!(g.ground.surface(10.4, 5., 0.1), Some(5.));
            assert_eq!(g.ground.tiles[80 * g.ground.width + 190], 0);
            g.current = 0;
            g.dig([8.8, 5.], 0.1);
            assert_eq!(g.ground.surface(10.4, 5., 0.1), Some(3.));
            assert_eq!(g.ditch_view()["boards"], json!([]));
        }
        g.intents();
        assert_eq!(g.units[1].next_move, "trench_stop");
    }

    #[test]
    fn a_bridge_cannot_roof_over_a_live_player() {
        let mut g = arena(2, false);
        cut(&mut g, 8.5, 10.5, 2.);
        g.units[0].x = 9.5;
        g.settle_one(0);
        g.current = 1;
        g.intents();
        assert_eq!(g.actor().next_move, "trench_stop");
        assert!(g.expedition_trench_turn(1));
        assert_eq!(g.actor().status("boards"), 3);
        assert_eq!(g.ground.surface(9.5, 5., 0.1), Some(3.));
    }

    #[test]
    fn the_bridge_reaches_both_lips_of_a_round_crater() {
        let mut g = arena(2, false);
        g.dig([9.5, 5.], 1.7);
        g.intents();
        g.current = 1;
        assert!(g.expedition_trench_turn(1));
        g.walk(4.).unwrap();
        assert!(g.actor().x > 11.2);
        assert_eq!(g.actor().y, 5.);
    }

    #[test]
    fn fill_restores_the_bottom_and_a_worm_can_be_interrupted() {
        let mut fill = arena(3, false);
        cut(&mut fill, 8.5, 10.5, 2.);
        fill.current = 1;
        assert!(fill.expedition_trench_turn(1));
        assert_eq!(fill.ground.tiles[80 * fill.ground.width + 190], 1);
        assert_eq!(fill.ground.surface(9.5, 5., 0.2), Some(5.));
        let mut g = arena(4, false);
        g.current = 1;
        assert!(!g.expedition_trench_turn(1));
        cut(&mut g, 8.5, 10.5, 2.);
        assert!(g.expedition_trench_turn(1));
        assert!(g.units[1].x < 8.5);
        g.intents();
        assert_eq!(g.units[1].next_move, "worm_emerge");
        let exit = g.units[1].shadows[0];
        let mut hit = g.clone();
        assert!(g.expedition_trench_turn(1));
        assert_eq!(g.units[1].feet(), exit);
        assert!(g.units[1].x > 10.5);
        hit.current = 0;
        hit.dig(hit.units[1].feet(), 0.1);
        hit.intents();
        assert!(hit.ditch_view()["mound"].is_null());
        assert_ne!(hit.units[1].next_move, "worm_emerge");
        assert!(hit.events.iter().any(|e| e["kind"] == "worm_break"));
    }

    #[test]
    fn a_three_unit_hard_pedestal_skips_one_bar_once() {
        let mut g = arena(0, false);
        g.units[1].boss = true;
        g.status(1, "segments", 3);
        g.status(1, "phase", 1);
        g.data.dungeon.stages[0]
            .params
            .insert("pedestal".into(), 1.);
        g.setup_trench();
        assert_eq!(g.units[1].hp_max, 1500);
        assert_eq!(g.units[1].y, 8.);
        assert!(g.ditch_hard(140, 110));
        assert!(!g.ditch_hard(140, 99));
        let p = g.data.expedition.as_ref().unwrap().ditch.pedestals[0];
        for y in p.bottom..p.top {
            for x in p.left..p.right {
                g.ground.tiles[y * g.ground.width + x] = 0;
            }
        }
        assert_eq!(g.ditch_view()["pedestals"][0]["removed_pct"], 100);
        g.start_action();
        let mut simultaneous = g.clone();
        simultaneous.hurt(1, 5000., [7., 8.]);
        simultaneous.settle_one(1);
        assert_eq!(simultaneous.units[1].status("phase"), 2);
        assert_eq!(simultaneous.units[1].hp, 1000);
        g.settle_one(1);
        assert_eq!(g.units[1].status("phase"), 2);
        assert_eq!(g.units[1].hp, 1000);
        assert_eq!(g.ditch_view()["pedestals"][0]["spent"], true);
        g.hurt(1, 5000., [7., 5.]);
        assert_eq!(g.units[1].hp, 1000);
        g.start_action();
        g.units[1].y = 8.;
        g.settle_one(1);
        assert_eq!(g.units[1].hp, 1000);
    }

    #[test]
    fn deeper_than_half_a_boss_forces_one_quake_and_raises_it_with_the_soil() {
        let mut g = arena(0, false);
        g.units[1].boss = true;
        g.units[1].height = 2.;
        cut(&mut g, 6., 8., 1.);
        g.settle_one(1);
        g.intents();
        assert_ne!(g.units[1].next_move, "trench_level");
        cut(&mut g, 6., 8., 2.);
        g.settle_one(1);
        g.intents();
        assert_eq!(g.units[1].next_move, "trench_level");
        g.current = 1;
        assert!(g.expedition_trench_turn(1));
        assert_eq!(g.units[1].y, 4.);
        assert_eq!(g.ground.surface(6.5, 5., 0.1), Some(4.));
        assert!(g.ground.free(g.units[1].rect()));
        assert!(!g.expedition_trench_turn(1));
    }

    #[test]
    fn one_fall_hit_one_mine_then_two_climbing_actions() {
        let mut g = arena(0, false);
        let e = g.data.expedition.as_mut().unwrap();
        e.add("fall_hit", 77);
        e.add("mine", 31);
        cut(&mut g, 8.5, 10.5, 2.);
        g.plant_mine([9.5, 5.]);
        assert_eq!(g.expedition_view()["mines"][0]["at"], json!([9.5, 3.]));
        g.units[1].x = 9.5;
        let mut speeds = vec![];
        for _ in 0..200 {
            g.tick += 1;
            if !g.fall_step(&mut speeds) {
                break;
            }
        }
        g.settle_one(1);
        assert_eq!(g.units[1].hp, 1000 - 77 - 31);
        assert_eq!(g.trench_width(1), 2.);
        assert_eq!(g.units[1].status("trench_climb"), 2);
        assert_eq!(g.expedition_view()["mines"], json!([]));
        g.current = 1;
        for remaining in [1, 0] {
            assert!(g.expedition_trench_turn(1));
            assert_eq!(g.units[1].status("trench_climb"), remaining);
            assert_eq!(g.units[1].y, if remaining == 0 { 5. } else { 3. });
        }
    }

    #[test]
    fn grace_rebuilds_in_layers_without_sealing_the_player_in() {
        let mut g = arena(0, true);
        let before = g.ground.tiles.clone();
        cut(&mut g, 11., 13., 2.);
        g.settle_one(0);
        let cut = g.ground.tiles.clone();
        g.round += 1;
        g.trench_round();
        assert_eq!(g.ground.tiles, cut);
        for _ in 0..12 {
            g.round += 1;
            g.trench_round();
            assert!(g.ground.free(g.units[0].rect()));
            assert_eq!(g.ground.surface(12., 5., g.units[0].width), Some(3.));
        }
        assert_ne!(g.ground.tiles, cut);
        assert!(
            g.events
                .iter()
                .any(|e| e["kind"] == "fill" && e["reason"] == "grace")
        );
        g.walk(1.5).unwrap();
        assert_eq!(g.units[0].y, 5.);
        for _ in 0..12 {
            g.round += 1;
            g.trench_round();
        }
        assert_eq!(g.ground.tiles, before);
    }

    #[test]
    fn a_player_can_scale_deep_soil_but_not_rock_or_an_ordinary_dungeon_wall() {
        let mut g = arena(0, false);
        cut(&mut g, 11., 13., 4.);
        g.settle_one(0);
        let mut rock = g.clone();
        let mut fixed = g.clone();
        fixed.data.expedition = None;
        for row in 20..100 {
            rock.ground.tiles[row * rock.ground.width + 260] = 2;
        }
        for game in [&mut g, &mut rock, &mut fixed] {
            game.current = 0;
            game.walk(1.5).unwrap();
        }
        assert_eq!(g.actor().y, 5.);
        assert_eq!(rock.actor().y, 1.);
        assert_eq!(fixed.actor().y, 1.);
    }

    #[test]
    fn a_rebirth_ends_the_previous_walk_or_push() {
        let mut original = arena(0, false);
        let e = original.data.expedition.as_mut().unwrap();
        std::sync::Arc::make_mut(&mut e.route)[0][0].rule = "rebirth".into();
        cut(&mut original, 12.5, 15.5, 5.);
        for forced in [false, true] {
            let mut g = original.clone();
            if forced {
                g.push(0, 4.);
            } else {
                g.walk(4.).unwrap();
            }
            assert_eq!(g.goal("rebirths"), 1);
            assert_eq!(g.actor().status("rebirth"), 1);
            assert_eq!(g.actor().feet(), [12., 5.]);
        }
    }
}
