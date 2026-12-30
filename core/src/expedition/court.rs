//! The four suits share the same ranks. A card's identity never depends on
//! its current HP, facing, position or position in the remaining deck.
use super::*;

const SUITS: [&str; 4] = ["spade", "heart", "diamond", "club"];
const FACES: [&str; 3] = ["jack", "queen", "king"];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    title: String,
    size: Point,
    speed: f64,
    #[serde(default)]
    hp: i32,
    moves: Vec<Move>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Court {
    pip: i32,
    ace: i32,
    ace_size: f64,
    ace_power: i32,
    blind_multiplier: f64,
    glint_slope: f64,
    glint_retain: f64,
    glint_lift: f64,
    leaf_spacing: f64,
    leaf_count: usize,
    heart_sword: i32,
    flip: Move,
    cards: BTreeMap<String, Profile>,
}

impl Court {
    pub(super) fn load() -> Result<Self, String> {
        let path = crate::config::expedition_dir().join("court.toml");
        let mut c: Self = crate::config::read(&path)?;
        let expected: [(&str, &[&str]); 8] = [
            ("spade", &["spade_thrust", "spade_burrow", "spade_fill"]),
            ("heart", &["heart_mend", "heart_toss"]),
            ("diamond", &["diamond_dash", "diamond_glint"]),
            ("club", &["club_swing"]),
            ("leaf", &["leaf_spin"]),
            ("jack", &["jack_guard", "jack_lunge"]),
            ("queen", &["queen_deal", "queen_fan"]),
            ("king", &["king_order", "king_strike"]),
        ];
        if !(1..=10000).contains(&c.pip)
            || !(c.pip..=100000).contains(&c.ace)
            || !(1.0..=3.).contains(&c.ace_size)
            || !(1..=5).contains(&c.ace_power)
            || !(1.0..=5.).contains(&c.blind_multiplier)
            || !(0.01..=5.).contains(&c.glint_slope)
            || !(0.01..=1.).contains(&c.glint_retain)
            || !(0.0..=1.).contains(&c.glint_lift)
            || !(0.1..=3.).contains(&c.leaf_spacing)
            || !(1..=8).contains(&c.leaf_count)
            || !(1..=10000).contains(&c.heart_sword)
            || c.flip.id != "court_flip"
            || !(0.01..=0.99).contains(&c.flip.below)
            || c.cards.len() != expected.len()
        {
            return Err(format!("{}: invalid suit settings", path.display()));
        }
        c.flip.effect = "court".into();
        for (key, ids) in expected {
            let Some(card) = c.cards.get_mut(key) else {
                return Err(format!("{}: missing cards.{key}", path.display()));
            };
            if card.title.trim().is_empty()
                || !card.size.iter().all(|n| (0.1..=4.).contains(n))
                || !(1.0..=300.).contains(&card.speed)
                || (!SUITS.contains(&key) && !(1..=100000).contains(&card.hp))
                || card.moves.len() != ids.len()
            {
                return Err(format!("{}: invalid cards.{key}", path.display()));
            }
            for (m, id) in card.moves.iter_mut().zip(ids) {
                if m.id != *id
                    || m.title.trim().is_empty()
                    || m.description.trim().is_empty()
                    || !(0.0..=10000.).contains(&m.damage)
                    || ![m.distance, m.range, m.radius]
                        .iter()
                        .all(|n| (0.0..=30.).contains(n))
                    || m.count > 20
                    || !(0.0..=1.).contains(&m.scale)
                    || (matches!(*id, "king_order" | "jack_guard") && !(2..=20).contains(&m.every))
                    || (matches!(*id, "heart_mend" | "queen_fan" | "club_swing") && m.count == 0)
                    || (*id == "spade_fill" && m.radius == 0.)
                {
                    return Err(format!("{}: invalid move cards.{key}.{id}", path.display()));
                }
                m.effect = "court".into();
            }
        }
        Ok(c)
    }

    pub(super) fn install(&self, data: &mut Data) -> Result<(), String> {
        let mut add = |kind: String, key: &str, suit: &str| -> Result<(), String> {
            if data.monsters.contains_key(&kind) {
                return Err(format!("duplicate card monster: {kind}"));
            }
            let p = &self.cards[key];
            let royal = FACES.contains(&key);
            let title = if royal {
                format!("{}{}", self.cards[suit].title, p.title)
            } else {
                p.title.clone()
            };
            let mut moves = p.moves.clone();
            if royal {
                moves.push(self.flip.clone());
            }
            let mut weak = [1.; 3];
            if matches!(kind.as_str(), "jack_spade" | "jack_heart" | "king_diamond") {
                weak[1] = self.blind_multiplier;
            }
            data.monsters.insert(
                kind.clone(),
                Monster {
                    title,
                    role: "monster".into(),
                    hover: 0.,
                    fixed_hp: !royal,
                    initial_hp: None,
                    passive: false,
                    passable: false,
                    hp: if SUITS.contains(&key) { self.pip } else { p.hp },
                    speed: p.speed,
                    width: p.size[0],
                    height: p.size[1],
                    model: kind,
                    weak,
                    boss: false,
                    traits: vec![],
                    moves,
                },
            );
            Ok(())
        };
        for suit in SUITS {
            add(format!("suit_{suit}"), suit, suit)?;
            for rank in FACES {
                add(format!("{rank}_{suit}"), rank, suit)?;
            }
        }
        add("club_leaf".into(), "leaf", "club")
    }
}

// "suit" is one-based in public state. Leaves and imitations are never
// real cards, so they cannot return a rank to the hand or split again.
fn identity(u: &Unit) -> Option<(usize, usize)> {
    let suit = (u.status("suit") as usize).checked_sub(1)?;
    let rank = u.status("rank") as usize;
    let (face, name) = u.kind.split_once('_')?;
    let family = match rank {
        1..=10 => "suit",
        11..=13 => FACES[rank - 11],
        _ => return None,
    };
    (face == family && *SUITS.get(suit)? == name).then_some((suit, rank))
}

impl Game {
    pub(crate) fn court_spawn(&mut self, i: usize, suit: usize, rank: usize) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        if suit >= SUITS.len() || !(1..=13).contains(&rank) || !self.units[i].alive() {
            return;
        }
        let family = if rank > 10 { FACES[rank - 11] } else { "suit" };
        if self.units[i].kind.split_once('_') != Some((family, SUITS[suit])) {
            return;
        }
        let c = &e.court;
        let u = &mut self.units[i];
        u.statuses.insert("suit".into(), suit as i64 + 1);
        u.statuses.insert("rank".into(), rank as i64);
        let spec = &self.data.monsters[&u.kind];
        if rank == 1 {
            u.width = spec.width * c.ace_size;
            u.height = spec.height * c.ace_size;
            u.x = u.x.clamp(u.width * 0.5, self.ground.span() - u.width * 0.5);
            u.y = self
                .ground
                .surface(u.x, self.ground.top(), u.width)
                .unwrap_or(u.y);
            u.hp = c.ace;
            u.hp_max = u.hp;
            u.statuses.insert("ace".into(), i64::from(c.ace));
        } else if rank <= 10 {
            u.hp = spec.hp * rank as i32;
            u.hp_max = u.hp;
        }
        if rank == 1 || rank >= 11 {
            u.statuses.insert("elite".into(), 1);
        }
        if rank <= 10 {
            u.statuses.insert("pips".into(), rank as i64);
        }
        if u.weak[1] > 1. {
            u.statuses.insert("one_eye".into(), 1);
        }
        let payload = json!({
            "suit":suit+1, "rank":rank, "pips":u.status("pips"),
            "hp":u.hp, "hp_max":u.hp_max, "width":u.width, "height":u.height,
            "one_eye":u.status("one_eye"), "facing":u.facing,
        });
        self.effect("court_spawn", i, payload);
    }

    /// Quantise only the unshielded residue. Plated enemies still lose
    /// their shield through the ordinary damage pipeline.
    pub(crate) fn court_damage(&self, i: usize, damage: i32) -> i32 {
        let Some(e) = self.data.expedition.as_deref() else {
            return damage;
        };
        let u = &self.units[i];
        if damage <= u.shield {
            return damage;
        }
        let Some((_, rank)) = identity(u) else {
            return damage;
        };
        let rest = damage - u.shield;
        let loss = match rank {
            1 if rest < e.court.ace => 0,
            1 => u.hp,
            2..=10 => {
                // The hefty curse scales the value of a pip, never its count.
                let step = (u.hp_max / rank as i32).max(1);
                (rest / step).clamp(1, rank as i32) * step
            }
            _ => return damage,
        };
        u.shield.saturating_add(loss.min(u.hp))
    }

    pub(crate) fn court_hit(&mut self, i: usize) {
        let Some(e) = self.data.expedition.as_deref() else {
            return;
        };
        let u = &self.units[i];
        let Some((suit, rank)) = identity(u) else {
            return;
        };
        if rank >= 11 {
            if u.alive()
                && u.status("flipped") == 0
                && u.hp as f64 <= u.hp_max as f64 * e.court.flip.below
            {
                let facing = Facing::toward(-u.facing.sign());
                self.units[i].facing = facing;
                self.status(i, "flipped", 1);
                self.effect("face", i, json!({"facing":facing}));
                self.effect(
                    "court_flip",
                    i,
                    json!({"facing":facing,"suit":suit+1,"rank":rank}),
                );
                self.mark("court_flip");
            }
            return;
        }
        let before = u.status("pips");
        let remaining =
            (i64::from(u.hp) * rank as i64 + i64::from(u.hp_max) - 1) / i64::from(u.hp_max);
        if before == remaining {
            return;
        }
        self.status(i, "pips", remaining);
        for n in 0..before - remaining {
            self.effect(
                "pip_drop",
                i,
                json!({"suit":suit+1,"rank":rank,"index":n,"count":before-remaining,
                       "pips":before-n-1,"left":before-n-1}),
            );
        }
    }

    pub(crate) fn court_death(&mut self, i: usize) {
        if self.data.expedition.is_none() || identity(&self.units[i]).is_none() {
            return;
        }
        // A fall or an execution skips the normal hit notification.
        self.court_hit(i);
        if self.units[i].status("suit") != 4 {
            return;
        }
        let c = &self.data.expedition.as_ref().unwrap().court;
        let (count, spacing) = (c.leaf_count, c.leaf_spacing);
        let center = self.units[i].x;
        let leaf = &self.data.monsters["club_leaf"];
        let size = [leaf.width, leaf.height];
        for k in 0..count {
            let x = center + (k as f64 - (count - 1) as f64 * 0.5) * spacing;
            let Some(p) = self.card_spot(i, x, size) else {
                continue;
            };
            let j = self.units.len();
            self.spawn("club_leaf", p[0], String::new());
            self.units[j].statuses.insert("suit".into(), 4);
            self.units[j].statuses.remove("elite");
            self.emit(
                "club_split",
                Some(i),
                Some(j),
                p,
                json!({"index":k,"count":count}),
            );
        }
    }

    /// Use the same test and velocity change in the preview and simulation.
    /// The calling shell tracks whether it has already used this rebound.
    pub(crate) fn court_reflect(&self, i: usize, f: &mut Flight, from: Point) -> bool {
        let Some(e) = self.data.expedition.as_deref() else {
            return false;
        };
        let u = &self.units[i];
        let c = &e.court;
        if !matches!(identity(u), Some((2, _))) || f.v[1] < -f.v[0].abs() * c.glint_slope {
            return false;
        }
        f.p = from;
        if u.rect().gap(from) <= self.r().radius {
            let side = if from[0] < u.x { -1. } else { 1. };
            f.p[0] = u.x + side * (u.width * 0.5 + self.r().radius + 1e-6);
        }
        f.v[1] = f.v[1].abs() * c.glint_retain + f.v[0].abs() * c.glint_lift;
        f.v[0] *= -c.glint_retain;
        true
    }

    pub(crate) fn court_guard(
        &mut self,
        i: usize,
        source: usize,
        amount: f64,
        point: Point,
    ) -> bool {
        if self.data.expedition.is_none() || source >= self.seats || amount <= 0. {
            return false;
        }
        let Some((suit, rank)) = identity(&self.units[i]) else {
            return false;
        };
        if rank == 11 {
            return false;
        }
        let from = self.units[source].x;
        let dx = self.units[i].x - from;
        let Some(j) = (self.seats..self.units.len()).find(|&j| {
            let u = &self.units[j];
            let delta = u.x - from;
            u.alive()
                && !u.frozen
                && delta * dx > 0.
                && delta.abs() < dx.abs()
                && (identity(u) == Some((suit, 11))
                    || (u.status("joker_rank") == 11 && u.status("joker_suit") == suit as i64 + 1))
        }) else {
            return false;
        };
        // Blocking a shot from the front must not count as striking the
        // jack from behind just because the original aim point was farther.
        self.emit(
            "jack_guard",
            Some(j),
            Some(i),
            point,
            json!({"amount":amount}),
        );
        self.hurt(j, amount, self.units[source].feet());
        true
    }

    /// Find a supported, unobstructed spot without moving any other unit.
    /// Passing units.len() as the exception checks every existing body.
    fn card_spot(&self, except: usize, x: f64, [width, height]: Point) -> Option<Point> {
        let g = &self.ground;
        let half = width / 2.;
        if g.span() < width {
            return None;
        }
        let center = x.clamp(half, g.span() - half);
        for k in 0..=g.width {
            let d = k as f64 * g.cell;
            for x in [center - d, center + d] {
                if !(half..=g.span() - half).contains(&x) {
                    continue;
                }
                let Some(y) = g.surface(x, g.top(), width) else {
                    continue;
                };
                let body = Rect([x - half, y], [x + half, y + height]);
                if g.free(body)
                    && !self.units.iter().enumerate().any(|(j, u)| {
                        j != except && u.alive() && !u.passable && body.overlaps(u.rect())
                    })
                {
                    return Some([x, y]);
                }
            }
        }
        None
    }

    fn card_target(&self, i: usize) -> Option<usize> {
        let d = |j: usize| distance(self.units[j].feet(), self.units[i].feet());
        (0..self.seats)
            .filter(|&j| self.units[j].alive())
            .min_by(|&a, &b| d(a).total_cmp(&d(b)))
    }

    fn mend_targets(&self, i: usize) -> Vec<usize> {
        let mut targets: Vec<_> = (self.seats..self.units.len())
            .filter(|&j| {
                let u = &self.units[j];
                i != j && u.alive() && u.hp < u.hp_max && identity(u).is_some()
            })
            .collect();
        let d = |j: usize| distance(self.units[j].feet(), self.units[i].feet());
        targets.sort_by(|&a, &b| d(a).total_cmp(&d(b)));
        targets
    }

    fn ordered_cards(&self, suit: usize) -> Vec<usize> {
        (self.seats..self.units.len())
            .filter(|&j| {
                let u = &self.units[j];
                u.alive() && !u.frozen && matches!(identity(u), Some((s, 1..=10)) if s == suit)
            })
            .collect()
    }

    fn spade_hole(&self, i: usize, m: &Move) -> Option<Point> {
        let u = &self.units[i];
        let target = self.card_target(i)?;
        let dx = self.units[target].x - u.x;
        let g = &self.ground;
        let rim = self.map().ground;
        let steps = (m.distance.min(dx.abs()) / g.cell).ceil() as usize;
        for k in 1..=steps {
            let x = u.x + k as f64 * g.cell * dx.signum();
            let floor = g.surface(x, rim, g.cell).unwrap_or(0.);
            if rim - floor > self.r().stairs as f64 * g.cell + 1e-7 {
                return Some([x, rim]);
            }
        }
        None
    }

    fn burrow_point(&self, i: usize) -> Option<Point> {
        let u = &self.units[i];
        if u.status("burrow") != 0 {
            return Some([
                u.value("burrow_x") as f64 / 1000.,
                u.value("burrow_y") as f64 / 1000.,
            ]);
        }
        let b = &self.units[self.card_target(i)?];
        let x = b.x + (u.x - b.x).signum() * ((b.width + u.width) * 0.5 + self.r().cell);
        self.card_spot(i, x, [u.width, u.height])
    }

    fn deal_point(&self, i: usize, suit: usize, m: &Move) -> Option<Point> {
        let u = &self.units[i];
        let b = &self.units[self.card_target(i)?];
        let x = u.x + (b.x - u.x).signum() * m.distance;
        let size = self.data.expedition.as_ref()?.court.cards[SUITS[suit]].size;
        self.card_spot(self.units.len(), x, size)
    }

    pub(crate) fn court_plan(&self, i: usize) -> Option<Move> {
        let e = self.data.expedition.as_deref()?;
        let u = &self.units[i];
        if u.kind == "club_leaf" && u.status("suit") == 4 {
            return Some(self.data.monsters[&u.kind].moves[0].clone());
        }
        let (suit, rank) = identity(u)?;
        let moves = &self.data.monsters[&u.kind].moves;
        let target = self.card_target(i);
        let pick = match rank {
            11 => usize::from(!u.times.is_multiple_of(moves[0].every)),
            12 => usize::from(!self.has_soldier(suit)),
            13 => usize::from(u.status("order_ready") == 0),
            _ if suit == 0 => {
                if u.status("burrow") > 0 {
                    0
                } else if u.previous != "spade_fill" && self.spade_hole(i, &moves[2]).is_some() {
                    2
                } else if target
                    .is_some_and(|j| distance(u.feet(), self.units[j].feet()) > moves[1].distance)
                {
                    1
                } else {
                    0
                }
            }
            _ if suit == 1 => usize::from(self.mend_targets(i).is_empty()),
            _ => 0,
        };
        let mut m = moves[pick].clone();
        if rank == 1 {
            m.damage *= f64::from(e.court.ace_power);
            if m.id == "heart_mend" {
                m.count *= e.court.ace_power as usize;
            }
        }
        if m.id == "king_order" {
            m.count = self.ordered_cards(suit).len();
        }
        Some(m)
    }

    /// A joker borrows a single active move. It keeps its own HP,
    /// appearance, movement anchors and initiative.
    pub(crate) fn court_wild_plan(&self, _i: usize, suit: usize, rank: usize) -> Move {
        if self.data.expedition.is_none() || suit >= SUITS.len() || !(11..=13).contains(&rank) {
            return Move::default();
        }
        let kind = format!("{}_{}", FACES[rank - 11], SUITS[suit]);
        let Some(spec) = self.data.monsters.get(&kind) else {
            return Move::default();
        };
        let mut m = match rank {
            12 if self.has_soldier(suit) => spec.moves[0].clone(),
            13 if !self.ordered_cards(suit).is_empty() => spec.moves[0].clone(),
            _ => spec.moves[1].clone(),
        };
        if m.id == "king_order" {
            m.count = self.ordered_cards(suit).len();
        }
        m.kind = kind;
        m
    }

    pub(crate) fn court_shadows(&self, i: usize, m: &Move) -> Vec<Point> {
        let u = &self.units[i];
        let suit = identity(u)
            .map(|(s, _)| s)
            .or_else(|| SUITS.iter().position(|s| m.kind.ends_with(*s)))
            .or_else(|| (u.status("joker_suit") as usize).checked_sub(1))
            .filter(|&s| s < SUITS.len())
            .unwrap_or(0);
        let target = || self.card_target(i).map(|j| self.units[j].feet());
        let p = match m.id.as_str() {
            "spade_burrow" => self.burrow_point(i),
            "spade_thrust" if u.status("burrow") > 0 => self.burrow_point(i),
            "spade_fill" => self.spade_hole(i, m),
            "heart_mend" => self.mend_targets(i).first().map(|&j| self.units[j].feet()),
            "queen_deal" => self.deal_point(i, suit, m),
            "king_order" => {
                let points: Vec<_> = self
                    .ordered_cards(suit)
                    .into_iter()
                    .map(|j| self.units[j].feet())
                    .collect();
                return if points.is_empty() {
                    vec![u.feet()]
                } else {
                    points
                };
            }
            _ => target(),
        };
        p.into_iter().collect()
    }

    fn fill_card_trench(&mut self, i: usize, m: &Move) {
        let Some(at) = self.spade_hole(i, m) else {
            return;
        };
        let mut cells = vec![];
        for x in self.ground.cols(at[0] - m.radius, at[0] + m.radius) {
            for y in self.ground.rows(0., at[1] - 1e-7) {
                if self.restore_cell(x, y) {
                    cells.push([x, y, 0, 1]);
                }
            }
        }
        if !cells.is_empty() {
            self.emit(
                "fill",
                Some(i),
                None,
                at,
                json!({"reason":"spade_fill","cells":cells}),
            );
        }
    }

    fn mend_cards(&mut self, i: usize, count: usize, all: bool) {
        let mut targets = self.mend_targets(i);
        if targets.is_empty() {
            return;
        }
        if !all {
            targets.truncate(1);
        }
        let c = &self.data.expedition.as_ref().unwrap().court;
        let (pip, sword) = (c.pip, c.heart_sword);
        for j in targets {
            let u = &self.units[j];
            let rank = u.status("rank") as i32;
            let step = if rank <= 10 { u.hp_max / rank } else { pip };
            let hp = u.hp;
            self.heal(j, step * count as i32);
            self.court_hit(j);
            self.emit(
                "heart_mend",
                Some(i),
                Some(j),
                self.units[j].feet(),
                json!({"value":self.units[j].hp-hp,"pips":self.units[j].status("pips")}),
            );
        }
        if all {
            let p = self.units[i].feet();
            self.emit("heart_sword", Some(i), Some(i), p, json!({"damage":sword}));
            self.hurt(i, f64::from(sword), p);
        }
    }

    /// The active unit changes for each ordered strike, but neither its
    /// regular initiative appointment nor the king's turn budget changes.
    fn king_order(&mut self, i: usize, suit: usize) {
        let soldiers = self.ordered_cards(suit);
        let ids: Vec<_> = soldiers.iter().map(|&j| self.units[j].id.clone()).collect();
        self.emit(
            "king_order",
            Some(i),
            None,
            self.units[i].feet(),
            json!({"suit":suit+1,"units":ids,"count":ids.len()}),
        );
        let owner = self.hook_owner.take();
        let current = self.current;
        let start = self.tick;
        let first = self.events.len();
        let mut end = start;
        for j in soldiers {
            if !self.units[j].alive() || self.units[j].frozen || self.card_target(j).is_none() {
                continue;
            }
            self.current = j;
            self.tick = start;
            self.monster_turn();
            end = end.max(self.tick);
        }
        self.tick = end;
        self.current = current;
        self.hook_owner = owner;
        // An order borrowed by a joker runs outside the normal wave sorter.
        self.events[first..].sort_by_key(|v| v["tick"].as_u64());
    }

    // Each thrown card is a separate arcing projectile. Intervening heroes
    // can intercept it, and a card-house wall stops it before it deals damage.
    fn court_toss(&mut self, i: usize, j: usize, m: &Move, index: usize) {
        let u = &self.units[i];
        let from = [u.x, u.y + u.height];
        let b = &self.units[j];
        let aim = [b.x, b.y + b.height * 0.5];
        let offset = index as f64 - (m.count.max(1) - 1) as f64 * 0.5;
        let arc = distance(from, aim) * (1. + offset * m.scale).clamp(0.1, 3.);
        let duration = (2. * arc / self.r().gravity).sqrt().max(DT);
        let ticks = (duration / DT).ceil() as usize;
        let mut path = vec![from];
        let mut target = None;
        let mut blocked = false;
        let mut last = from;
        for k in 1..=ticks {
            let t = k as f64 / ticks as f64;
            let mut p = lerp(from, aim, t);
            p[1] += arc * t * (1. - t);
            let mut first = self.ground.hit(last, p, self.r().radius);
            for seat in 0..self.seats {
                let b = &self.units[seat];
                if b.alive()
                    && let Some(hit) = b.rect().hit(last, p, self.r().radius)
                    && first.is_none_or(|v| hit < v)
                {
                    first = Some(hit);
                    target = Some(seat);
                }
            }
            if let Some(hit) = first {
                blocked = target.is_none();
                last = lerp(last, p, hit);
                path.push(last);
                break;
            }
            last = p;
            path.push(p);
        }
        self.emit(
            "fragment",
            Some(i),
            target,
            from,
            json!({"ammo":m.id,"points":path,"index":index}),
        );
        if let Some(target) = target {
            self.hurt(target, m.damage, last);
        } else if blocked {
            self.tear_stand(last);
        }
    }

    // A card pulled into a closed stand can tear the paper, never
    // the felt underneath. Collapsing cards may also free other units.
    fn tear_stand(&mut self, point: Point) {
        let radius = self.r().crater.min(point[1] - self.map().ground);
        if radius > 0. {
            self.dig(point, radius);
            self.settle();
        }
    }

    fn court_approach(&mut self, i: usize, j: usize, m: &Move) {
        let u = &self.units[i];
        let b = &self.units[j];
        let dx = b.x - u.x;
        let gap = (dx.abs() - (u.width + b.width) / 2.).max(0.);
        let travel = dx.signum() * gap.min(m.distance);
        if travel.abs() < 1e-7 {
            return;
        }
        if m.id == "diamond_dash" {
            let x = u.x + travel;
            let from = u.feet();
            if let Some(y) = self.ground.surface(x, self.ground.top(), u.width)
                && y - u.y <= m.distance
                && self.ground.free(u.at(x, y))
            {
                self.units[i].facing = Facing::toward(dx);
                self.units[i].x = x;
                self.units[i].y = y;
                self.route("jump", i, from, (travel.abs() / self.r().walk).min(0.5));
                return;
            }
        }
        let facing = u.facing;
        let _ = self.walk(travel);
        // Royals have a persistent left/right side. Walking, unlike the
        // one-time flip, cannot turn their vulnerable side around.
        if self.units[i].status("rank") >= 11 && self.units[i].facing != facing {
            self.units[i].facing = facing;
            self.effect("face", i, json!({"facing":facing}));
        }
    }

    fn court_attack(&mut self, i: usize, m: &Move, wild: bool) {
        let Some(mut j) = self.card_target(i) else {
            return;
        };
        if matches!(m.id.as_str(), "heart_toss" | "queen_fan") {
            for k in 0..m.count.max(1) {
                if !self.units[j].alive() || !self.units[i].alive() {
                    break;
                }
                self.court_toss(i, j, m, k);
            }
            return;
        }
        let start = self.units[i].x;
        if m.id == "spade_thrust" && self.units[i].status("burrow") > 0 {
            let u = &self.units[i];
            let emergence = self
                .burrow_point(i)
                .and_then(|p| self.card_spot(i, p[0], [u.width, u.height]));
            self.status(i, "burrow", 0);
            if let Some(p) = emergence {
                self.teleport(i, p);
                j = self.card_target(i).unwrap_or(j);
            }
        } else if !wild {
            self.court_approach(i, j, m);
        }
        let u = &self.units[i];
        if !u.alive() || m.damage <= 0. {
            return;
        }
        let p = [u.x, u.y + u.height * 0.5];
        if !wild && self.units[j].rect().gap(p) > m.range + u.width * 0.5 + 1e-7 {
            if start == u.x && matches!(m.id.as_str(), "king_strike" | "jack_lunge") {
                let dx = self.units[j].x - u.x;
                if dx.abs() > u.width * 0.5 {
                    self.tear_stand([u.x + dx.signum() * u.width * 0.5, p[1]]);
                }
            }
            return;
        }
        for k in 0..m.count.max(1) {
            if !self.units[j].alive() || !self.units[i].alive() {
                break;
            }
            self.emit(
                &m.id,
                Some(i),
                Some(j),
                self.units[j].feet(),
                json!({"index":k,"from":p}),
            );
            self.hurt(j, m.damage, p);
        }
    }

    fn court_move(&mut self, i: usize, suit: usize, m: &Move, wild: bool) {
        match m.id.as_str() {
            "spade_fill" => self.fill_card_trench(i, m),
            "spade_burrow" => {
                if let Some(p) = self.burrow_point(i) {
                    let u = &mut self.units[i];
                    u.counters
                        .insert("burrow_x".into(), (p[0] * 1000.).round() as i64);
                    u.counters
                        .insert("burrow_y".into(), (p[1] * 1000.).round() as i64);
                    self.status(i, "burrow", 1);
                    self.emit(
                        "spade_burrow",
                        Some(i),
                        None,
                        p,
                        json!({"from":self.units[i].feet()}),
                    );
                }
            }
            "heart_mend" => self.mend_cards(i, m.count, false),
            "queen_deal" => {
                if let Some(p) = self.deal_point(i, suit, m)
                    && let Some(j) = self.deal_soldier(suit, p[0])
                {
                    self.emit(
                        "queen_deal",
                        Some(i),
                        Some(j),
                        self.units[j].feet(),
                        json!({"suit":suit+1,"rank":self.units[j].status("rank")}),
                    );
                }
            }
            "king_order" => self.king_order(i, suit),
            _ => self.court_attack(i, m, wild),
        }
    }

    pub(crate) fn court_wild(&mut self, i: usize, suit: usize, rank: usize) {
        let m = self.court_wild_plan(i, suit, rank);
        if m.effect == "court" {
            let owner = self.hook_owner.replace(i);
            self.emit(
                "move",
                Some(i),
                None,
                self.units[i].feet(),
                json!({"move":m.id,"wild":true}),
            );
            self.court_move(i, suit, &m, true);
            self.hook_owner = owner;
        }
    }

    pub(crate) fn court_act(&mut self, i: usize, m: &Move) {
        if self.data.expedition.is_none() || !self.units[i].alive() {
            return;
        }
        let Some((suit, rank)) = identity(&self.units[i]) else {
            if self.units[i].kind == "club_leaf" {
                self.court_attack(i, m, false);
            }
            return;
        };
        if rank >= 11 && suit == 0 {
            let fill = self.data.monsters["suit_spade"].moves[2].clone();
            self.fill_card_trench(i, &fill);
        }
        self.court_move(i, suit, m, false);
        if rank >= 11 && suit == 1 && self.units[i].alive() {
            self.mend_cards(i, 1, rank == 13);
        }
        if rank == 13 && self.units[i].alive() {
            // Decide now. A late deal cannot turn an announced hammer
            // into an unannounced order. Killing all recruits wastes it.
            let u = &self.units[i];
            let period = self.data.monsters[&u.kind].moves[0].every;
            let ready = i64::from(
                (u.times + 1).is_multiple_of(period) && !self.ordered_cards(suit).is_empty(),
            );
            if ready != u.status("order_ready") {
                self.status(i, "order_ready", ready);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Game {
        let mut g = Game::new(Data::expedition(82, "suits", &[]).unwrap(), false, 3, 82);
        let stage = Stage {
            name: "table".into(),
            size: [24., 14.],
            ground: 5.,
            players: vec![3., 20., 22.],
            clear: "all".into(),
            fail: "party_down".into(),
            ..Stage::default()
        };
        g.units.truncate(g.seats);
        for (u, &x) in g.units.iter_mut().zip(&stage.players) {
            u.x = x;
            u.y = stage.ground;
            u.shield = 0;
            u.facing = Facing::Right;
        }
        g.ground = Ground::new(g.r(), &stage);
        g.data.dungeon.stages[g.stage] = stage;
        g.current = 0;
        g.wind = 0.;
        g.options.clear();
        g.start_action();
        g
    }

    fn put(g: &mut Game, suit: usize, rank: usize, x: f64) -> usize {
        let role = if rank > 10 { FACES[rank - 11] } else { "suit" };
        let i = g.units.len();
        g.spawn(&format!("{role}_{}", SUITS[suit]), x, String::new());
        g.court_spawn(i, suit, rank);
        i
    }

    #[test]
    fn blocked_hearts_and_queens_cut_the_paper_without_excavating_the_felt() {
        for rank in [5, 12] {
            let mut g = table();
            let map = g.data.expedition.as_ref().unwrap().house.stage(9, "court");
            g.ground = Ground::new(g.r(), &map);
            let felt = (map.ground / g.ground.cell).round() as usize * g.ground.width;
            g.data.dungeon.stages[g.stage] = map;
            let i = put(&mut g, 1, rank, 22.7);
            g.units[0].x = 14.;
            g.units[0].y = g.map().ground;
            g.units[i].y = g.map().ground + 2.2;
            g.current = i;
            let m = g.data.monsters[&g.units[i].kind].moves[1].clone();
            let before = g.ground.tiles.clone();
            g.court_toss(i, 0, &m, 0);
            assert!(g.ground.tiles[felt..] != before[felt..], "{}", m.id);
            assert_eq!(g.ground.tiles[..felt], before[..felt]);
        }
    }

    #[test]
    fn a_king_blocked_by_the_post_breaks_out_without_hitting_a_distant_hero() {
        let mut g = table();
        let map = g.data.expedition.as_ref().unwrap().house.stage(9, "court");
        g.ground = Ground::new(g.r(), &map);
        g.data.dungeon.stages[g.stage] = map;
        let i = put(&mut g, 1, 13, 22.8);
        for seat in 0..g.seats {
            g.units[seat].x = 14. - 1.5 * seat as f64;
            g.units[seat].y = g.map().ground;
        }
        g.units[i].y = g.map().ground + 2.2;
        g.current = i;
        let m = g.data.monsters["king_heart"].moves[1].clone();
        let before = g.ground.tiles.clone();
        let hp = g.units[0].hp;
        g.court_attack(i, &m, false);
        assert!(g.ground.tiles != before);
        assert_eq!(hp, g.units[0].hp);
    }

    #[test]
    fn individual_pips_survive_shields_and_aces_require_one_heavy_hit() {
        let mut g = table();
        let i = put(&mut g, 0, 10, 8.);
        g.units[i].shield = 30;
        let p = g.units[i].feet();
        for (damage, pips) in [(30., 10), (1., 9), (119., 8), (180., 5)] {
            g.pellet(i, damage, p);
            assert_eq!(g.units[i].status("pips"), pips);
            assert_eq!(i64::from(g.units[i].hp), pips * 60);
        }
        assert_eq!(
            g.events.iter().filter(|e| e["kind"] == "pip_drop").count(),
            5
        );
        let a = put(&mut g, 2, 1, 10.);
        let p = g.units[a].feet();
        assert_eq!(g.units[a].status("elite"), 1);
        assert_eq!(g.units[a].status("pips"), 1);
        assert!((g.units[a].width - 1.05).abs() < 1e-8);
        assert_eq!(g.court_plan(a).unwrap().damage, 320.);
        for _ in 0..5 {
            g.pellet(a, 249., p);
            assert_eq!(g.units[a].hp, 250);
        }
        g.pellet(a, 250., p);
        assert!(!g.units[a].alive());
        assert_eq!(g.units[a].status("pips"), 0);
    }

    #[test]
    fn diamond_bounce_agrees_in_preview_and_flight_but_does_not_block_a_plunge() {
        let mut g = table();
        let i = put(&mut g, 2, 8, 5.);
        g.data.r.preview = 5.;
        let preview = g.preview(Facing::Right, 0, 90);
        assert!(preview.windows(2).any(|p| p[1][0] < p[0][0]));
        g.fire(0, 90, false);
        let line = &g.motion.paths[0].points;
        assert!(line.windows(2).any(|p| p[1][0] < p[0][0]));
        assert_eq!(
            g.events
                .iter()
                .filter(|e| e["kind"] == "diamond_glint")
                .count(),
            1
        );
        assert_eq!(g.units[i].status("pips"), 8);
        let p = [5., 6.1];
        let mut f = Flight::new(g.r(), p, 1., -90., 40., 0.);
        assert!(!g.court_reflect(i, &mut f, p));
    }

    #[test]
    fn volatile_leaves_use_the_announced_blast_damage_even_under_high_pressure() {
        let mut g = table();
        let e = g.data.expedition.as_mut().unwrap();
        e.curses.push("volatile".into());
        let settings = std::sync::Arc::make_mut(&mut e.settings);
        settings.pressure.fill(5.);
        settings.theme_pressure.clear();
        let damage = settings.volatile_damage;
        let club = put(&mut g, 3, 2, 4.5);
        assert!(g.incoming(club, f64::from(damage)) > 400.);
        g.units[0].shield = 95;
        g.start_action();
        g.hurt(club, 120., g.units[club].feet());
        let hits: Vec<_> = g
            .events
            .iter()
            .filter(|e| e["kind"] == "damage" && e["target"] == "p0")
            .collect();
        assert!(hits.len() >= 2);
        for hit in hits {
            let total = hit["value"].as_i64().unwrap() + hit["blocked"].as_i64().unwrap();
            assert_eq!(total, i64::from(damage));
        }
        assert!(!g.counts.contains_key("unwarned"));
    }

    #[test]
    fn clubs_leave_three_independent_bodies_but_no_second_generation() {
        let mut g = table();
        let i = put(&mut g, 3, 2, 5.);
        g.current = i;
        let hp = g.units[0].hp;
        g.monster_turn();
        assert_eq!(hp - g.units[0].hp, 3 * g.incoming(i, 50.).round() as i32);
        g.current = 0;
        g.hurt(i, 120., g.units[i].feet());
        let leaves: Vec<_> = (g.seats..g.units.len())
            .filter(|&j| g.units[j].kind == "club_leaf")
            .collect();
        assert_eq!(leaves.len(), 3);
        for &j in &leaves {
            assert!(g.units[j].alive() && identity(&g.units[j]).is_none());
            assert_eq!(g.court_plan(j).unwrap().id, "leaf_spin");
            assert!(
                leaves
                    .iter()
                    .all(|&k| j == k || !g.units[j].rect().overlaps(g.units[k].rect()))
            );
        }
        let count = g.units.len();
        for j in leaves {
            g.down(j);
        }
        assert_eq!(g.units.len(), count);
    }

    #[test]
    fn all_twelve_faces_have_distinct_models_and_only_three_are_one_eyed() {
        let mut g = table();
        let mut models = std::collections::BTreeSet::new();
        for suit in 0..4 {
            for rank in 11..=13 {
                let i = put(&mut g, suit, rank, 5. + models.len() as f64);
                let u = &g.units[i];
                let one_eye = matches!((suit, rank), (0, 11) | (1, 11) | (2, 13));
                assert_eq!(u.status("one_eye") > 0, one_eye);
                assert_eq!(u.weak, [1., if one_eye { 2. } else { 1. }, 1.]);
                assert_eq!(identity(u), Some((suit, rank)));
                assert!(!u.boss && u.status("elite") == 1);
                let spec = &g.data.monsters[&u.kind];
                assert!(spec.moves.iter().any(|m| m.id == "court_flip"));
                assert!(models.insert(spec.model.clone()));
            }
        }
        assert_eq!(models.len(), 12);
    }

    #[test]
    fn a_spade_repairs_the_gap_then_marks_and_uses_its_exit() {
        let mut g = table();
        let i = put(&mut g, 0, 4, 9.5);
        g.current = i;
        g.dig([8., 5.], 0.8);
        assert_eq!(g.court_plan(i).unwrap().id, "spade_fill");
        g.monster_turn();
        assert_eq!(g.ground.surface(8., 5., 0.1), Some(5.));
        assert_eq!(g.court_plan(i).unwrap().id, "spade_burrow");
        g.monster_turn();
        g.intents();
        let marker = g.units[i].shadows[0];
        assert_eq!(g.units[i].next_move, "spade_thrust");
        let hp = g.units[0].hp;
        g.monster_turn();
        assert!(distance(g.units[i].feet(), marker) < 1e-6);
        assert!(g.units[0].hp < hp);
        assert_eq!(g.units[i].status("burrow"), 0);
    }

    #[test]
    fn healing_restores_a_lost_pip_and_the_king_pays_once_for_the_group() {
        let mut g = table();
        let first = put(&mut g, 0, 6, 6.);
        let second = put(&mut g, 1, 8, 8.);
        let heart = put(&mut g, 1, 5, 9.);
        let king = put(&mut g, 1, 13, 11.);
        for j in [first, second] {
            g.hurt(j, 120., g.units[j].feet());
        }
        g.current = heart;
        assert_eq!(g.court_plan(heart).unwrap().id, "heart_mend");
        g.monster_turn();
        assert_eq!(g.units[first].status("pips"), 4);
        assert_eq!(g.units[second].status("pips"), 7);
        g.current = king;
        let hp = g.units[king].hp;
        g.monster_turn();
        assert_eq!(g.units[first].status("pips"), 5);
        assert_eq!(g.units[second].status("pips"), 8);
        assert_eq!(g.units[king].hp, hp - 110);
        assert_eq!(
            g.events
                .iter()
                .filter(|e| e["kind"] == "heart_sword")
                .count(),
            1
        );
    }

    #[test]
    fn the_jack_intercepts_from_the_front_and_the_blind_side_flips_only_once() {
        let mut g = table();
        let j = put(&mut g, 0, 11, 6.);
        let q = put(&mut g, 0, 12, 8.);
        let hp = g.units[j].hp;
        g.hurt(q, 100., g.units[q].feet());
        assert_eq!(g.units[q].hp, g.units[q].hp_max);
        assert_eq!(g.units[j].hp, hp - 100);
        assert_eq!(g.units[j].facing, Facing::Left);
        g.hurt(j, 50., [7., 5.]);
        assert_eq!(g.units[j].hp, hp - 200);
        g.hurt(j, f64::from(hp / 2 - 200), [5., 5.]);
        assert_eq!(g.units[j].facing, Facing::Right);
        assert_eq!(g.units[j].status("flipped"), 1);
        g.hurt(j, 30., [5., 5.]);
        assert_eq!(g.units[j].hp, hp / 2 - 60);
        g.current = j;
        g.monster_turn();
        assert_eq!(g.units[j].facing, Facing::Right);
        assert_eq!(
            g.events
                .iter()
                .filter(|e| e["kind"] == "court_flip")
                .count(),
            1
        );
    }

    #[test]
    fn order_is_telegraphed_and_does_not_consume_a_regular_turn() {
        let mut g = table();
        let k = put(&mut g, 2, 13, 10.);
        let a = put(&mut g, 2, 1, 7.);
        let b = put(&mut g, 2, 7, 8.);
        let outsider = put(&mut g, 3, 7, 9.);
        let frozen = put(&mut g, 2, 3, 14.);
        g.units[frozen].frozen = true;
        let due = [g.units[a].due, g.units[b].due];
        g.current = k;
        g.monster_turn();
        g.intents();
        assert_eq!(g.units[k].next_move, "king_order");
        assert_eq!(g.units[k].next_count, 2);
        assert_eq!(
            g.units[k].shadows,
            vec![g.units[a].feet(), g.units[b].feet()]
        );
        let mut stopped = g.clone();
        stopped.units[a].frozen = true;
        stopped.units[b].frozen = true;
        let hp = stopped.units[0].hp;
        stopped.monster_turn();
        assert_eq!(stopped.units[k].previous, "king_order");
        assert_eq!(stopped.units[0].hp, hp);
        g.monster_turn();
        assert_eq!(g.current, k);
        assert_eq!(g.units[a].times, 1);
        assert_eq!(g.units[b].times, 1);
        assert_eq!(g.units[outsider].times, 0);
        assert_eq!(g.units[frozen].times, 0);
        assert_eq!(due, [g.units[a].due, g.units[b].due]);
    }

    #[test]
    fn the_queen_consumes_unique_remaining_ranks_before_using_her_fan() {
        let mut g = table();
        let q = put(&mut g, 3, 12, 9.);
        g.current = q;
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..9 {
            if !g.has_soldier(3) {
                break;
            }
            assert_eq!(g.court_plan(q).unwrap().id, "queen_deal");
            let n = g.units.len();
            g.monster_turn();
            assert_eq!(g.units.len(), n + 1);
            let (suit, rank) = identity(&g.units[n]).unwrap();
            assert!(suit == 3 && (2..=10).contains(&rank) && seen.insert(rank));
        }
        assert!(!seen.is_empty() && !g.has_soldier(3));
        assert_eq!(g.court_plan(q).unwrap().id, "queen_fan");
        g.monster_turn();
        let fan: Vec<_> = g
            .events
            .iter()
            .filter(|e| e["kind"] == "fragment" && e["ammo"] == "queen_fan")
            .collect();
        assert_eq!(fan.len(), 3);
        assert!(fan.windows(2).all(|e| e[0]["points"] != e[1]["points"]));
    }
}
