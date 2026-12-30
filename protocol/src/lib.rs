mod checkpoint;
mod child;
pub use checkpoint::Checkpoint;
use child::Process;
pub use child::{Bot, discover, discover_with_errors};
use ddt_core::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::hash_map::RandomState,
    fs,
    hash::BuildHasher,
    sync::mpsc::RecvTimeoutError,
    time::{Duration, Instant},
};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Input {
    Start {
        duel: bool,
        seats: usize,
        dungeon: String,
        #[serde(default, skip_serializing_if = "full_dungeon")]
        stage: usize,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        duel_map: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        friendly_ice: Option<bool>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        hard: bool,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        theme: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        curses: Vec<String>,
    },
    Choose {
        index: usize,
    },
    Do {
        action: Action,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        signal: Option<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
    Timeout,
}
fn full_dungeon(stage: &usize) -> bool {
    *stage == 0
}
impl Input {
    pub fn play(action: Action) -> Self {
        Self::Do {
            action,
            signal: None,
            note: None,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tape {
    pub seed: u64,
    pub actions: Vec<Input>,
}
impl Tape {
    pub fn save(&self, file: &str) -> Result<(), String> {
        fs::create_dir_all("replays").map_err(|e| e.to_string())?;
        fs::write(file, serde_json::to_vec(self).unwrap()).map_err(|e| e.to_string())
    }
    pub fn load(file: &str) -> Result<Self, String> {
        serde_json::from_slice(&fs::read(file).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    }
    pub fn start(&self) -> Result<Game, String> {
        match self.actions.first() {
            Some(Input::Start {
                duel,
                seats,
                dungeon,
                stage,
                duel_map,
                friendly_ice,
                hard,
                theme,
                curses,
            }) => {
                if (*duel && (*seats != 2 || *stage != 0 || *hard))
                    || (!*duel && (!(1..=3).contains(seats) || !duel_map.is_empty()))
                {
                    return Err("incompatible mode, seats or stage".into());
                }
                let mut data = if dungeon == "expedition" {
                    if *duel || *stage != 0 || *hard {
                        return Err("invalid expedition settings".into());
                    }
                    let theme = if theme.is_empty() { "letters" } else { theme };
                    Data::expedition(self.seed, theme, curses)?
                } else {
                    if !theme.is_empty() || !curses.is_empty() {
                        return Err("unexpected expedition settings".into());
                    }
                    Data::load_difficulty(dungeon, *hard)?
                };
                if !duel_map.is_empty() {
                    data.select_duel(duel_map, self.seed)?;
                }
                if let Some(enabled) = friendly_ice {
                    data.r.friendly_ice = *enabled;
                }
                data.isolate(*stage)?;
                Ok(Game::new(data, *duel, *seats, self.seed))
            }
            _ => Err("missing start".into()),
        }
    }
    pub fn next(&self, g: &mut Game, index: &mut usize) -> Result<(), String> {
        if g.automatic() {
            g.auto()
        } else {
            apply(g, self.actions.get(*index).ok_or("short replay")?)?;
            *index += 1
        }
        Ok(())
    }
    pub fn verify(&self) -> Result<Game, String> {
        let mut game = self.start()?;
        let mut index = 1;
        while game.result.is_none() {
            self.next(&mut game, &mut index)?
        }
        if index != self.actions.len() {
            return Err("trailing actions".into());
        }
        Ok(game)
    }
}
fn exposed_monsters(g: &Game, living_only: bool) -> Vec<&Unit> {
    g.units
        .iter()
        .enumerate()
        .skip(g.seats)
        .filter(|(i, u)| (!living_only || u.alive()) && g.exposed(*i))
        .map(|(_, u)| u)
        .collect()
}

fn public_kinds(g: &Game, monsters: &[&Unit]) -> Value {
    let dark = g.dark();
    let mut kinds = serde_json::Map::new();
    let mut pending: Vec<_> = monsters.iter().map(|u| u.kind.as_str()).collect();
    if !dark {
        pending.extend(g.map().waves.iter().map(|wave| wave.kind.as_str()));
    }
    while let Some(kind) = pending.pop() {
        if kinds.contains_key(kind) {
            continue;
        }
        let Some(spec) = g.data.monsters.get(kind) else {
            continue;
        };
        if dark {
            // A visible summoner must not reveal the species waiting in the dark.
            let mut visible = spec.clone();
            let known = |m: &Move| m.kind.is_empty() || monsters.iter().any(|u| u.kind == m.kind);
            visible.moves.retain(known);
            visible.traits.retain(known);
            kinds.insert(kind.to_owned(), json!(visible));
        } else {
            kinds.insert(kind.to_owned(), json!(spec));
            pending.extend(
                spec.moves
                    .iter()
                    .chain(&spec.traits)
                    .filter(|m| !m.kind.is_empty())
                    .map(|m| m.kind.as_str()),
            );
        }
    }
    Value::Object(kinds)
}

fn can_target(g: &Game, target: &Value) -> bool {
    g.units
        .iter()
        .enumerate()
        .any(|(i, u)| u.id == *target && (!g.dark() || g.exposed(i)))
}

fn public_signal(g: &Game, signal: &Value) -> bool {
    !g.dark() || signal["kind"] != "attack" || can_target(g, &signal["target"])
}

// Dark rooms expose outcomes, never the concealed attacker's location,
// move, projectile, spawn definition or death cause. Recheck on delivery:
// a flare can expire while an event is waiting for another seat.
fn dark_event(g: &Game, e: &Value) -> Option<Value> {
    if !matches!(
        e["kind"].as_str(),
        Some(
            "damage"
                | "heal"
                | "down"
                | "survive"
                | "revive"
                | "freeze"
                | "thaw"
                | "turn"
                | "level_up"
        )
    ) || !can_target(g, &e["target"])
    {
        return None;
    }
    let mut event = json!({
        "kind":e["kind"],"tick":e["tick"],"turn_id":e["turn_id"],"action_id":e["action_id"],
        "id":e["target"],"target":e["target"],"at":e["at"],"source":null
    });
    if can_target(g, &e["source"]) {
        event["source"] = e["source"].clone();
    }
    for key in ["hp", "hp_max", "value", "blocked", "warned"] {
        if e[key].is_number() || e[key].is_boolean() {
            event[key] = e[key].clone();
        }
    }
    Some(event)
}

fn apply(g: &mut Game, input: &Input) -> Result<(), String> {
    let i = g.current;
    let turn = g.turn;
    let stage = g.stage;
    match input {
        Input::Choose { index } => g.choose(*index),
        Input::Do {
            action,
            signal,
            note,
        } => {
            if note
                .as_ref()
                .is_some_and(|s| s.chars().count() > g.r().note_length)
            {
                return Err("note_length".into());
            }
            let message = if let Some(value) = signal {
                let mut v = if let Some(s) = value.as_str() {
                    json!({"kind":s})
                } else {
                    value.clone()
                };
                match v["kind"].as_str() {
                    Some("help" | "box" | "wait") => (),
                    Some("attack") if can_target(g, &v["target"]) => (),
                    _ => return Err("signal".into()),
                }
                v["seat"] = json!(i);
                v["turn_id"] = json!(turn);
                Some(v)
            } else {
                None
            };
            g.act(action)?;
            if stage == g.stage && g.result.is_none() {
                if let Some(v) = message {
                    g.signals.insert(i, v);
                }
                if let Some(text) = note {
                    g.notes.insert(i, text.clone());
                }
            }
            Ok(())
        }
        Input::Timeout => {
            g.stats[i].timeouts += 1;
            g.signals.remove(&i);
            g.notes.remove(&i);
            if g.selecting() {
                g.choose(0)
            } else {
                while let Some(discard) = g.fallback_discard() {
                    g.act(&discard)?;
                }
                g.act(&Action::Skip)
            }
        }
        Input::Start { .. } => Err("already_started".into()),
    }
}
struct Seat {
    bot: Option<Bot>,
    p: Option<Process>,
    dead: bool,
    pending: Vec<Value>,
}
pub struct Session {
    pub game: Game,
    pub tape: Tape,
    // Automatic activations since the last recorded input.
    auto_steps: usize,
    seats: Vec<Seat>,
    label: String,
    think: u64,
    remaining: Duration,
    sent: Option<Instant>,
    errors: u32,
    error: Option<String>,
    /// Rejected replies across all turns, including retries that later succeed.
    pub rejected: usize,
    pub failures: usize,
}
impl Session {
    pub fn open(
        game: Game,
        seed: u64,
        dungeon: &str,
        bots: Vec<Option<Bot>>,
        batch: bool,
        _label: String,
    ) -> Result<Self, String> {
        let run = game.data.expedition.as_deref();
        if (run.is_some() && (game.duel || game.data.hard))
            || (run.is_none() && dungeon == "expedition")
        {
            return Err("invalid expedition settings".into());
        }
        fs::create_dir_all("logs").map_err(|e| e.to_string())?;
        let think = if batch {
            game.r().batch_ms
        } else {
            game.r().think_ms
        };
        let start = Input::Start {
            duel: game.duel,
            seats: game.seats,
            dungeon: if run.is_some() { "expedition" } else { dungeon }.into(),
            stage: 0,
            duel_map: if game.duel {
                game.map().name.clone()
            } else {
                String::new()
            },
            friendly_ice: Some(game.r().friendly_ice),
            hard: game.data.hard,
            theme: run.map(|e| e.theme.clone()).unwrap_or_default(),
            curses: run.map(|e| e.curses.clone()).unwrap_or_default(),
        };
        let seats = bots
            .into_iter()
            .map(|bot| Seat {
                bot,
                p: None,
                dead: false,
                pending: vec![],
            })
            .collect();
        let mut s = Self {
            game,
            seats,
            tape: Tape {
                seed,
                actions: vec![start],
            },
            auto_steps: 0,
            // Caller labels can contain replay seeds. Logs use an unrelated ID.
            label: format!("match-{:016x}", RandomState::new().hash_one(())),
            think,
            remaining: Duration::from_millis(think),
            sent: None,
            errors: 0,
            error: None,
            rejected: 0,
            failures: 0,
        };
        s.stage();
        Ok(s)
    }
    fn stage_message(&self) -> Value {
        let g = &self.game;
        let monsters = exposed_monsters(g, false);
        let kinds = public_kinds(g, &monsters);
        let mut message = json!({"type":"stage","hard":g.data.hard,"index":g.stage,"name":g.map().name,"title":g.map().title,"hint":g.map().hint,"surface":g.map().surface,"ground":g.map().ground,"progress":g.progress(),"terrain":g.ground.encode(),
            "boxes":g.boxes,"monsters":monsters,"kinds":kinds,"clear":g.map().clear,"fail":g.map().fail});
        if g.data.expedition.is_some() {
            message["expedition"] = g.expedition_view();
            message["rules"] = json!(g.r());
        }
        message
    }
    fn keyboard_seats(&self) -> Vec<usize> {
        self.seats
            .iter()
            .enumerate()
            .filter_map(|(i, seat)| seat.bot.is_none().then_some(i))
            .collect()
    }
    fn hello(&self, i: usize) -> Value {
        let g = &self.game;
        let mode = if g.duel {
            "duel"
        } else if g.data.expedition.is_some() {
            "expedition"
        } else {
            "dungeon"
        };
        json!({"type":"hello","protocol":1,"game":"ddt","seat":i,"mode":mode,
            "hard":g.data.hard,"keyboard_seats":self.keyboard_seats(),"timing":{"turn_think_ms":self.think},"rules":g.r()})
    }
    fn start(&mut self, i: usize) {
        let Some(bot) = self.seats[i].bot.as_ref() else {
            return;
        };
        let hello = self.hello(i);
        let ready_ms = self.game.r().ready_ms;
        let log = format!("logs/{}-{i}.log", self.label);
        match Process::start(bot, std::path::Path::new(&log), hello, ready_ms) {
            Ok(p) => self.seats[i].p = Some(p),
            Err(e) => {
                eprintln!("seat {i}: {e}");
                self.fail(i)
            }
        }
    }
    fn stage(&mut self) {
        let v = self.stage_message();
        for i in 0..self.seats.len() {
            self.seats[i].dead = false;
            self.seats[i].pending.clear();
            if self.seats[i].p.is_none() {
                self.start(i)
            }
            if let Some(p) = &self.seats[i].p {
                p.send(v.clone())
            }
        }
    }
    fn broadcast(&self, v: Value) {
        for s in &self.seats {
            if let Some(p) = &s.p {
                p.send(v.clone())
            }
        }
    }
    fn fail(&mut self, i: usize) {
        self.failures += 1;
        self.seats[i].p = None;
        self.seats[i].dead = true;
    }
    fn ready(&mut self, i: usize, block: bool) -> bool {
        let Some(p) = &mut self.seats[i].p else {
            return false;
        };
        match p.ready(block) {
            Ok(ready) => ready,
            Err(e) => {
                eprintln!("seat {i}: {e}");
                self.fail(i);
                false
            }
        }
    }
    pub fn signal(&mut self, seat: usize, signal: Value) -> Result<(), String> {
        if seat >= self.game.seats || self.game.result.is_some() {
            return Err("wrong_phase".into());
        }
        let kind = signal
            .as_str()
            .or_else(|| signal["kind"].as_str())
            .ok_or("signal")?;
        let mut v = json!({"type":"signal","kind":kind,"seat":seat,"turn_id":self.game.turn});
        match kind {
            "help" | "wait" | "box" => (),
            "attack" if can_target(&self.game, &signal["target"]) => {
                v["target"] = signal["target"].clone()
            }
            _ => return Err("signal".into()),
        }
        self.game.signals.insert(seat, v.clone());
        self.broadcast(v);
        Ok(())
    }
    pub fn remaining_ms(&self) -> u64 {
        self.remaining
            .saturating_sub(self.sent.map_or(Duration::ZERO, |t| t.elapsed()))
            .as_millis() as u64
    }
    pub fn keyboard(&self) -> bool {
        self.game.current < self.seats.len()
            && self.seats[self.game.current].bot.is_none()
            && !self.game.automatic()
    }
    fn message(&mut self, time_left_ms: u64) -> Value {
        let g = &self.game;
        let i = g.current;
        if g.selecting() {
            let mut message = json!({"type":"choose","options":g.options.iter().map(|id|json!({"id":id})).collect::<Vec<_>>(),
                "team":g.chosen.iter().enumerate().map(|(seat,id)|json!({"seat":seat,"chosen":id})).collect::<Vec<_>>(),"error":self.error});
            if g.data.expedition.is_some() {
                message["expedition"] = g.expedition_view();
            }
            return message;
        }
        let monsters = exposed_monsters(g, true);
        let mut events = std::mem::take(&mut self.seats[i].pending);
        if g.dark() {
            events = events
                .iter()
                .filter_map(|event| dark_event(g, event))
                .collect();
        }
        let mut message = json!({"type":"turn","turn_id":g.turn,"step":g.step,"time_left_ms":time_left_ms.min(self.remaining_ms()),"you":i,
            "keyboard_seats":self.keyboard_seats(),
            "wind":g.wind,"wind_prev":g.wind_prev,"wind_next":g.wind_next(),"order":g.order(),"actors":g.units[..g.seats],
            "monsters":monsters,
            "terrain":g.ground.encode(),"boxes":g.boxes,"last_shot":g.actor().last.first().cloned().unwrap_or_default(),
            "last_paths":g.actor().last,"ghost_left":g.ghost_left,"signals":g.signals.values().filter(|v|public_signal(g,v)).collect::<Vec<_>>(),
            "notes":g.notes.iter().map(|(seat,text)|json!({"seat":seat,"text":text})).collect::<Vec<_>>(),
            "events":events,"progress":g.progress(),"error":self.error});
        if g.dark() {
            message["visible_kinds"] = public_kinds(g, &monsters);
        }
        message
    }
    fn stage_outcome(&self, stage: usize, seat: usize) -> Value {
        let g = &self.game;
        let won = if g.duel {
            g.result == Some(seat)
        } else {
            stage != g.stage || g.result == Some(0)
        };
        json!({"type":"stage_end","index":stage,"won":won,"winner":g.result})
    }
    fn after(&mut self, stage: usize, turn: u64, choosing: bool) {
        let g = &self.game;
        for seat in &mut self.seats {
            if seat.bot.is_some() && !seat.dead {
                seat.pending.extend(
                    g.events
                        .iter()
                        .filter(|e| {
                            e["hidden"] != true
                                && !matches!(
                                    e["kind"].as_str(),
                                    Some(
                                        "flight"
                                            | "walk"
                                            | "float"
                                            | "fall"
                                            | "dig"
                                            | "fill"
                                            | "stage"
                                    )
                                )
                        })
                        .filter_map(|e| {
                            if g.dark() {
                                dark_event(g, e)
                            } else {
                                Some(e.clone())
                            }
                        }),
                );
            }
        }
        let ended = g.result.is_some();
        let changed = stage != g.stage;
        if changed || ended {
            for (i, seat) in self.seats.iter().enumerate() {
                if let Some(p) = &seat.p {
                    p.send(self.stage_outcome(stage, i));
                }
            }
            if ended {
                self.broadcast(json!({"type":"match_end","winner":g.result}));
                for seat in &mut self.seats {
                    if let Some(mut p) = seat.p.take() {
                        p.close()
                    }
                }
            } else {
                self.stage()
            }
        }
        if !changed
            && !ended
            && choosing
            && !self.game.selecting()
            && self.game.data.expedition.is_some()
        {
            // The opening draft resolves before the first real initiative roll.
            self.stage()
        }
        // Consecutive expedition decisions can all belong to seat 0 and
        // share one turn number. Each gets a fresh clock and retry budget.
        let choice_boundary = choosing || self.game.selecting();
        if choice_boundary {
            self.game.elapsed = 0.;
        }
        if choice_boundary || self.game.turn != turn || changed {
            self.error = None;
            self.errors = 0;
            self.remaining = Duration::from_millis(self.think);
            self.sent = None
        }
    }
    pub fn submit(&mut self, input: Input) -> Result<(), String> {
        let g = &mut self.game;
        let (stage, turn, choosing, i) = (g.stage, g.turn, g.selecting(), g.current);
        apply(g, &input)?;
        if let Input::Do {
            signal: Some(_), ..
        } = &input
            && let Some(v) = self.game.signals.get(&i)
            && public_signal(&self.game, v)
        {
            let mut msg = v.clone();
            msg["type"] = json!("signal");
            self.broadcast(msg)
        }
        self.tape.actions.push(input);
        self.auto_steps = 0;
        self.error = None;
        self.after(stage, turn, choosing);
        Ok(())
    }
    fn skip(&mut self) -> Result<(), String> {
        while let Some(discard) = self.game.fallback_discard() {
            self.submit(Input::play(discard))?;
        }
        self.submit(if self.game.selecting() {
            Input::Choose { index: 0 }
        } else {
            Input::play(Action::Skip)
        })
    }
    // One request at a time. Only outstanding requests consume the thinking budget.
    pub fn poll(&mut self, block: bool, time_left_ms: u64) -> Result<bool, String> {
        // Bound startup for the other seats too, without waiting for them.
        for i in 0..self.seats.len() {
            if i != self.game.current {
                self.ready(i, false);
            }
        }
        let g = &self.game;
        if g.result.is_some() || self.keyboard() {
            return Ok(false);
        }
        if g.automatic() {
            let (stage, turn) = (g.stage, g.turn);
            self.game.auto();
            self.auto_steps += 1;
            self.after(stage, turn, false);
            return Ok(true);
        }
        let i = g.current;
        if self.seats[i].dead {
            self.skip()?;
            return Ok(true);
        }
        if self.seats[i].p.is_none() {
            self.start(i);
            if let Some(p) = &self.seats[i].p {
                p.send(self.stage_message())
            } else {
                self.skip()?;
                return Ok(true);
            }
        }
        if self.sent.is_none() {
            if !self.ready(i, block) {
                if self.seats[i].dead {
                    self.skip()?;
                    return Ok(true);
                }
                return Ok(false);
            }
            let message = self.message(time_left_ms);
            self.seats[i].p.as_ref().unwrap().send(message);
            self.sent = Some(Instant::now())
        }
        let spent = self.sent.unwrap().elapsed();
        let wait = if block {
            self.remaining.saturating_sub(spent)
        } else {
            Duration::ZERO
        };
        let response = self.seats[i].p.as_ref().unwrap().read(wait);
        let elapsed = self.sent.unwrap().elapsed();
        if matches!(response, Err(RecvTimeoutError::Timeout)) && !block && elapsed < self.remaining
        {
            return Ok(false);
        }
        self.sent = None;
        self.remaining = self.remaining.saturating_sub(elapsed);
        match response {
            Err(RecvTimeoutError::Disconnected) => {
                self.fail(i);
                self.skip()?
            }
            Err(RecvTimeoutError::Timeout) => {
                self.seats[i].p = None;
                self.submit(Input::Timeout)?
            }
            Ok(v) => {
                let valid = if self.game.selecting() {
                    v["type"] == "choose"
                } else {
                    v["type"] == "do"
                        && v["turn_id"] == self.game.turn
                        && v["step"] == self.game.step
                };
                let result = if valid {
                    serde_json::from_value(v)
                        .map_err(|_| "bad_action".into())
                        .and_then(|a| self.submit(a))
                } else {
                    Err("bad_response".into())
                };
                if let Err(e) = result {
                    self.rejected += 1;
                    self.errors += 1;
                    self.error = Some(e);
                    if self.errors >= self.game.r().errors {
                        self.skip()?
                    }
                }
            }
        }
        Ok(true)
    }
    pub fn pause(&mut self, delta: Duration) {
        for p in self.seats.iter().filter_map(|s| s.p.as_ref()) {
            p.pause(delta);
        }
        if let Some(t) = &mut self.sent {
            *t += delta
        }
    }
}
#[cfg(test)]
mod expedition;
#[cfg(test)]
mod protocol_tests;
#[cfg(test)]
mod timeline;

#[test]
fn tape_preserves_stage_selection_and_accepts_legacy_starts() {
    let legacy = json!({"seed":13,"actions":[
        {"type":"start","duel":false,"seats":2,"dungeon":"jungle"}
    ]});
    let mut tape: Tape = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(serde_json::to_value(&tape).unwrap(), legacy);
    let full = tape.start().unwrap();
    let Input::Start { stage, .. } = &mut tape.actions[0] else {
        unreachable!()
    };
    *stage = 2;
    let encoded = serde_json::to_vec(&tape).unwrap();
    let saved: Tape = serde_json::from_slice(&encoded).unwrap();
    let isolated = saved.start().unwrap();
    assert_eq!(isolated.data.dungeon.stages.len(), 1);
    assert_eq!(isolated.map().name, full.data.dungeon.stages[1].name);
}

#[test]
fn keyboard_slots_and_wave_kinds_are_visible() {
    let game = Game::new(Data::load("jungle").unwrap(), true, 2, 1);
    let mut s = Session::open(game, 1, "jungle", vec![None, None], false, String::new()).unwrap();
    assert_eq!(s.hello(0)["mode"], "duel");
    assert!(s.stage_message().get("expedition").is_none());
    let bot: Bot = serde_json::from_value(json!({
        "name":"Fixture","command":"unused","author":"test","version":"1"
    }))
    .unwrap();
    // No processes are started. An absent child does not turn a bot into a keyboard.
    s.seats[0].bot = Some(bot.clone());
    assert_eq!(s.hello(0)["keyboard_seats"], json!([1]));
    assert_eq!(s.message(1000)["keyboard_seats"], json!([1]));
    s.seats[1].bot = Some(bot);
    assert_eq!(s.hello(0)["keyboard_seats"], json!([]));
    assert_eq!(s.message(1000)["keyboard_seats"], json!([]));

    s.game = Game::new(Data::load("jungle").unwrap(), false, 2, 1);
    assert_eq!(s.hello(0)["mode"], "dungeon");
    s.game.data.dungeon.stages[0].waves.push(Wave {
        kind: "old_tree".into(),
        x: vec![18.],
        start: 3,
        every: 1,
        repeats: [1; 3],
    });
    let stage = s.stage_message();
    assert!(stage.get("expedition").is_none());
    assert!(s.message(1000).get("expedition").is_none());
    assert!(stage["kinds"]["old_tree"].is_object());
    assert!(stage["kinds"]["spark"].is_object());
    assert!(stage["kinds"].get("captain").is_none());
}

#[test]
fn fake_treasure_is_missing_from_stage_order_and_targets_until_revealed() {
    let game = Game::new(Data::load("letters").unwrap(), false, 3, 1);
    let mut s = Session::open(
        game,
        1,
        "letters",
        vec![None, None, None],
        false,
        String::new(),
    )
    .unwrap();
    let stage = s.stage_message();
    assert_eq!(stage["boxes"][0]["rotating"], false);
    assert!(stage["kinds"].get("mimic").is_none());
    for _ in 0..3 {
        s.submit(Input::Choose { index: 0 }).unwrap()
    }
    let t = s.message(1000);
    assert_eq!(t["boxes"][0]["kind"], "heal");
    assert_eq!(t["boxes"][0]["rotating"], false);
    assert!(
        t["monsters"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["kind"] != "mimic")
    );
    let uid = s.game.units.len();
    let dx = s.game.boxes[0].x - s.game.actor().x;
    s.submit(Input::play(Action::Walk { dx })).unwrap();
    assert_eq!(s.game.units[uid].kind, "mimic");
    assert!(
        t["order"]
            .as_array()
            .unwrap()
            .iter()
            .all(|id| *id != s.game.units[uid].id)
    );
    assert!(
        s.message(1000)["monsters"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["kind"] == "mimic")
    );
}
#[test]
fn stale_signals_expire_on_timeout_or_terminal_action() {
    let mut g = Game::new(Data::load("jungle").unwrap(), true, 2, 7);
    g.notes.insert(0, "wait".into());
    g.signals.insert(0, json!({"kind":"wait"}));
    apply(&mut g, &Input::Timeout).unwrap();
    assert!(g.notes.is_empty() && g.signals.is_empty());
    g.notes.insert(1, "wait".into());
    g.signals.insert(1, json!({"kind":"wait"}));
    g.units[0].hp = 0;
    apply(
        &mut g,
        &Input::Do {
            action: Action::Skip,
            signal: Some(json!("help")),
            note: Some("wait".into()),
        },
    )
    .unwrap();
    assert!(g.result.is_some());
    assert!(g.notes.is_empty() && g.signals.is_empty());
}

#[test]
fn hidden_spikes_do_not_leak_in_stage_or_turn_before_contact() {
    let game = Game::new(Data::load("orchard").unwrap(), false, 2, 1);
    let mut s = Session::open(game, 1, "orchard", vec![None, None], false, String::new()).unwrap();
    let stage = s.stage_message();
    assert!(stage["kinds"].get("spike").is_none());
    let visible = |v: &Value| {
        v["monsters"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| u["kind"] == "spike")
            .count()
    };
    assert_eq!(visible(&stage), 0);
    for _ in 0..2 {
        s.submit(Input::Choose { index: 0 }).unwrap();
    }
    let turn = s.message(1000);
    assert_eq!(visible(&turn), 0);
    assert_eq!(turn["progress"]["plane_power"], 40);
    // Begin on the far side of the hanging fruit. One step enters the spike.
    s.game.teleport(0, [5.6, 3.]);
    s.submit(Input::Do {
        action: Action::Walk { dx: 0.4 },
        signal: None,
        note: None,
    })
    .unwrap();
    assert_eq!(
        visible(&s.message(1000)),
        s.game.units.iter().filter(|u| u.kind == "spike").count()
    );
}

#[test]
fn duel_outcome_is_relative_to_each_recipient() {
    let g = Game::new(Data::load("jungle").unwrap(), true, 2, 5);
    let mut s = Session::open(g, 5, "jungle", vec![None, None], false, String::new()).unwrap();
    for winner in [0, 1, 2] {
        s.game.result = Some(winner);
        for i in [0, 1] {
            let msg = s.stage_outcome(0, i);
            assert_eq!(msg["winner"], winner);
            assert_eq!(msg["won"], winner == i);
        }
    }
}

#[test]
fn tape_pins_random_arena_and_the_friendly_ice_setting() {
    let seed = 213;
    let mut data = Data::load("jungle").unwrap();
    data.select_duel("random", seed).unwrap();
    data.r.friendly_ice = true;
    let g = Game::new(data, true, 2, seed);
    let s = Session::open(g, seed, "jungle", vec![None, None], false, String::new()).unwrap();
    let v = serde_json::to_value(&s.tape).unwrap();
    assert_ne!(v["actions"][0]["duel_map"], "random");
    assert_eq!(v["actions"][0]["duel_map"], s.game.map().name);
    let saved: Tape = serde_json::from_value(v).unwrap();
    let replay = saved.start().unwrap();
    assert_eq!(replay.map().name, s.game.map().name);
    assert_eq!(replay.ground.tiles, s.game.ground.tiles);
    assert_eq!(replay.wind, s.game.wind);
    assert!(replay.r().friendly_ice);
    let legacy: Tape = serde_json::from_value(json!({"seed":seed,"actions":[
        {"type":"start","duel":true,"seats":2,"dungeon":"jungle"}
    ]}))
    .unwrap();
    let old = legacy.start().unwrap();
    assert_eq!(
        old.ground.tiles,
        Ground::new(old.r(), &Data::load("jungle").unwrap().r.duel).tiles
    );
    assert!(!old.r().friendly_ice);
}

#[test]
fn hard_dungeon_is_identical_in_public_messages_and_tape() {
    let g = Game::new(Data::load_difficulty("jungle", true).unwrap(), false, 3, 77);
    let s = Session::open(g, 77, "jungle", vec![None, None, None], true, String::new()).unwrap();
    assert_eq!(s.hello(0)["hard"], true);
    let stage = s.stage_message();
    assert_eq!(stage["hard"], true);
    assert_eq!(stage["progress"]["hard"], true);
    assert_eq!(
        stage["kinds"]["pitcher"]["hp"],
        s.game.data.monsters["pitcher"].hp
    );
    let mut v = serde_json::to_value(&s.tape).unwrap();
    assert_eq!(v["actions"][0]["hard"], true);
    let replay: Tape = serde_json::from_value(v.clone()).unwrap();
    let restored = replay.start().unwrap();
    assert!(restored.data.hard);
    assert_eq!(restored.map().hint, s.game.map().hint);
    assert_eq!(restored.units[3].hp, s.game.units[3].hp);
    v["actions"][0].as_object_mut().unwrap().remove("hard");
    let legacy: Tape = serde_json::from_value(v).unwrap();
    assert!(!legacy.start().unwrap().data.hard);
    v = json!({"seed":77,"actions":[{"type":"start","duel":true,"seats":2,"hard":true,"dungeon":"jungle"}]});
    let invalid: Tape = serde_json::from_value(v).unwrap();
    assert!(invalid.start().is_err());
}
