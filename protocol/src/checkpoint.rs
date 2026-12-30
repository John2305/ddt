use super::*;
use std::{collections::BTreeMap, io::Write};

const VERSION: u32 = 1;

/// A resumable match. Bot commands, process state and replayed animations
/// are intentionally absent. The caller supplies the seats again on resume.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Checkpoint {
    version: u32,
    pub tape: Tape,
    auto_steps: usize,
    position: Position,
    signals: BTreeMap<usize, Value>,
    elapsed: f64,
    action_id: u64,
    remaining_ms: u64,
    errors: u32,
    error: Option<String>,
    rejected: usize,
    failures: usize,
}

// Catch incompatible rules or a truncated action list before starting bots.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Position {
    stage: usize,
    map: String,
    turn: u64,
    step: u32,
    current: usize,
    options: Vec<String>,
    finished: bool,
}
impl Position {
    fn capture(g: &Game) -> Self {
        Self {
            stage: g.stage,
            map: g.map().name.clone(),
            turn: g.turn,
            step: g.step,
            current: g.current,
            options: g.options.clone(),
            finished: g.result.is_some(),
        }
    }
}

impl Checkpoint {
    pub fn seats(&self) -> usize {
        match self.tape.actions.first() {
            Some(Input::Start { seats, .. }) => *seats,
            _ => 0,
        }
    }
    fn validate(&self) -> Result<(), String> {
        if self.version != VERSION {
            return Err("unsupported checkpoint version".into());
        }
        if self.position.finished {
            return Err("match already finished".into());
        }
        if !(1..=3).contains(&self.seats())
            || !self.elapsed.is_finite()
            || self.elapsed < 0.
            || self.action_id == u64::MAX
            || self.errors == u32::MAX
            || self.failures == usize::MAX
            || self.rejected == usize::MAX
            || self.signals.iter().any(|(&i, v)| {
                i >= self.seats()
                    || v["seat"] != i
                    || v["turn_id"]
                        .as_u64()
                        .is_none_or(|id| id > self.position.turn)
                    || !matches!(v["kind"].as_str(), Some("help" | "box" | "wait" | "attack"))
            })
        {
            return Err("invalid checkpoint".into());
        }
        Ok(())
    }
    pub fn save(&self, file: &str) -> Result<(), String> {
        self.validate()?;
        let path = std::path::Path::new(file);
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        // Replace the last good save only after a complete write on the same volume.
        let temp = path.with_file_name(format!(
            ".checkpoint-{:016x}.tmp",
            RandomState::new().hash_one(())
        ));
        let mut out = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
        let written = out.write_all(&bytes).and_then(|_| out.sync_all());
        drop(out);
        if let Err(e) = written.and_then(|_| fs::rename(&temp, path)) {
            let _ = fs::remove_file(&temp);
            return Err(e.to_string());
        }
        Ok(())
    }
    pub fn load(file: &str) -> Result<Self, String> {
        let bytes = fs::read(file).map_err(|e| e.to_string())?;
        let saved: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        saved.validate()?;
        Ok(saved)
    }
}

impl Session {
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            version: VERSION,
            tape: self.tape.clone(),
            auto_steps: self.auto_steps,
            position: Position::capture(&self.game),
            // Keyboard signals can be sent between inputs, even on another seat's turn.
            signals: self.game.signals.clone(),
            elapsed: self.game.elapsed,
            action_id: self.game.action_id,
            remaining_ms: self.remaining_ms(),
            errors: self.errors,
            error: self.error.clone(),
            rejected: self.rejected,
            failures: self.failures,
        }
    }
    pub fn resume(
        saved: Checkpoint,
        bots: Vec<Option<Bot>>,
        batch: bool,
        label: String,
    ) -> Result<Self, String> {
        saved.validate()?;
        if bots.len() != saved.seats() {
            return Err("checkpoint seat count mismatch".into());
        }
        let tape = saved.tape;
        let mut game = tape.start()?;
        let mut index = 1;
        while index < tape.actions.len() {
            if game.result.is_some() {
                return Err("trailing checkpoint actions".into());
            }
            tape.next(&mut game, &mut index)?;
        }
        // Tape::next handles automatic steps *between* inputs. At the end of a
        // prefix we must stop exactly where the save was made, even mid-wave.
        for _ in 0..saved.auto_steps {
            if game.result.is_some() || !game.automatic() {
                return Err("invalid automatic step count".into());
            }
            game.auto();
        }
        if saved.position != Position::capture(&game) {
            return Err("checkpoint does not match the current rules or replay".into());
        }
        game.signals = saved.signals;
        game.elapsed = saved.elapsed;
        game.action_id = saved.action_id;
        game.events.clear();
        game.motion = Motion::default();
        game.tick = 0;
        let Input::Start { dungeon, .. } = &tape.actions[0] else {
            return Err("missing start".into());
        };
        // Send a fresh hello and the restored stage, without any historical events.
        let mut session = Self::open(game, tape.seed, dungeon, bots, batch, label)?;
        session.tape = tape;
        session.auto_steps = saved.auto_steps;
        session.remaining = Duration::from_millis(saved.remaining_ms.min(session.think));
        session.errors = saved.errors;
        session.error = saved.error;
        session.rejected = saved.rejected;
        session.failures = session.failures.saturating_add(saved.failures);
        Ok(session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jungle(seats: usize) -> Session {
        let game = Game::new(Data::load("jungle").unwrap(), false, seats, 17);
        Session::open(game, 17, "jungle", vec![None; seats], false, String::new()).unwrap()
    }
    fn resume(saved: Checkpoint) -> Result<Session, String> {
        let bots = vec![None; saved.seats()];
        Session::resume(saved, bots, false, String::new())
    }

    #[test]
    fn draft_and_mid_turn_saves_preserve_the_screen_and_input_history() {
        let mut first = jungle(2);
        first.submit(Input::Choose { index: 0 }).unwrap();
        let mut other = resume(first.checkpoint()).unwrap();
        assert_eq!(first.message(1000), other.message(1000));
        for s in [&mut first, &mut other] {
            s.submit(Input::Choose { index: 1 }).unwrap();
            s.submit(Input::Do {
                action: Action::Turn,
                signal: Some(json!("wait")),
                note: Some("Hold".into()),
            })
            .unwrap();
            s.signal(1, json!("help")).unwrap();
        }
        assert_eq!(first.message(1000), other.message(1000));
        first.game.elapsed = 4.25;
        first.remaining = Duration::from_millis(837);
        first.errors = 1;
        first.error = Some("aim".into());
        first.rejected = 3;
        first.failures = 1;
        let bytes = serde_json::to_vec(&first.checkpoint()).unwrap();
        let mut loaded = resume(serde_json::from_slice(&bytes).unwrap()).unwrap();
        assert_eq!(loaded.game.elapsed, 4.25);
        assert_eq!(loaded.remaining_ms(), 837);
        assert_eq!((loaded.errors, loaded.rejected, loaded.failures), (1, 3, 1));
        assert_eq!(first.message(1000), loaded.message(1000));
        assert_eq!(first.stage_message(), loaded.stage_message());
        assert_eq!(json!(first.tape), json!(loaded.tape));
    }

    #[test]
    fn save_between_monsters_neither_drops_nor_repeats_an_activation() {
        let mut original = jungle(1);
        original.submit(Input::Choose { index: 0 }).unwrap();
        original.submit(Input::play(Action::Skip)).unwrap();
        assert!(original.poll(false, 1000).unwrap());
        assert!(original.game.automatic());
        let mut loaded = resume(original.checkpoint()).unwrap();
        assert_eq!(original.game.turn, loaded.game.turn);
        assert_eq!(original.game.current, loaded.game.current);
        assert_eq!(json!(original.game.units), json!(loaded.game.units));
        assert!(loaded.game.events.is_empty());
        assert!(loaded.game.motion.paths.is_empty() && loaded.game.motion.walk.is_empty());
        assert_eq!(loaded.game.tick, 0);
        for _ in 0..20 {
            if original.keyboard() {
                break;
            }
            assert!(original.poll(false, 1000).unwrap());
            assert!(loaded.poll(false, 1000).unwrap());
            assert_eq!(original.game.events, loaded.game.events);
        }
        assert!(original.keyboard() && loaded.keyboard());
        let mut again = resume(loaded.checkpoint()).unwrap();
        assert_eq!(original.message(1000), again.message(1000));
        again.submit(Input::play(Action::Turn)).unwrap();
        assert_eq!(again.checkpoint().auto_steps, 0);
        assert_eq!(
            again.message(1000),
            resume(again.checkpoint()).unwrap().message(1000)
        );
    }

    #[test]
    fn invalid_checkpoints_do_not_replace_a_good_save_or_start_a_session() {
        let s = jungle(2);
        let file = format!(
            "logs/checkpoint-test-{:016x}.json",
            RandomState::new().hash_one(())
        );
        s.checkpoint().save(&file).unwrap();
        s.checkpoint().save(&file).unwrap();
        let mut invalid = s.checkpoint();
        invalid.version += 1;
        assert!(invalid.save(&file).is_err());
        assert!(resume(invalid).is_err());
        let good = Checkpoint::load(&file).unwrap();
        fs::remove_file(&file).unwrap();
        assert!(Checkpoint::load(&file).is_err());
        assert!(Session::resume(good.clone(), vec![None], false, String::new()).is_err());
        let mut broken = good.clone();
        broken.auto_steps = 1;
        assert!(resume(broken).is_err());
        let mut broken = good.clone();
        broken.position.turn += 1;
        assert!(resume(broken).is_err());
        let mut broken = good.clone();
        broken.tape.actions.push(Input::Choose { index: 99 });
        assert!(resume(broken).is_err());
        let mut ended = resume(good).unwrap();
        ended.game.result = Some(1);
        assert!(resume(ended.checkpoint()).is_err());
    }
}
