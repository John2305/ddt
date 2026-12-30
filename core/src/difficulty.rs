use super::*;

pub(super) fn hp_scale() -> f64 {
    1.3
}
pub(super) fn damage_scale() -> f64 {
    1.25
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardMove {
    pub kind: String,
    pub action: String,
    pub field: MoveField,
    pub value: f64,
    pub hint: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveField {
    Distance,
    Radius,
    Error,
    Count,
}

impl Data {
    pub(super) fn validate_hard_moves(&self) -> Result<(), String> {
        for (i, t) in self.dungeon.hard.iter().enumerate() {
            let root = format!("hard[{i}]");
            let m = self
                .monsters
                .get(&t.kind)
                .ok_or_else(|| format!("{root}.kind: unknown monster {}", t.kind))?;
            if m.role != "monster" || !m.moves.iter().any(|a| a.id == t.action) {
                return Err(format!(
                    "{root}.action: unknown monster move {}.{}",
                    t.kind, t.action
                ));
            }
            if t.hint.trim().is_empty() {
                return Err(format!("{root}.hint: expected a description"));
            }
            if !t.value.is_finite()
                || t.value <= 0.
                || (matches!(t.field, MoveField::Count)
                    && (t.value.fract() != 0. || t.value > 100.))
            {
                return Err(format!(
                    "{root}.value: expected a positive value or an integer count in 1..100"
                ));
            }
        }
        Ok(())
    }
    /// Apply the selected dungeon's move changes once, before isolating a stage.
    pub fn load_difficulty(name: &str, hard: bool) -> Result<Self, String> {
        let mut d = Self::load(name)?;
        if !hard {
            return Ok(d);
        }
        d.hard = true;
        for t in &d.dungeon.hard {
            for room in &mut d.dungeon.stages {
                if room
                    .spawns
                    .iter()
                    .chain(&room.solo_spawns)
                    .chain(&room.duo_spawns)
                    .any(|s| s.kind == t.kind)
                    || room.waves.iter().any(|w| w.kind == t.kind)
                {
                    room.hint.push_str(&t.hint);
                }
            }
            let spec = d.monsters.get_mut(&t.kind).expect("validated monster");
            let a = spec
                .moves
                .iter_mut()
                .find(|a| a.id == t.action)
                .expect("validated move");
            match t.field {
                MoveField::Distance => a.distance = t.value,
                MoveField::Radius => a.radius = t.value,
                MoveField::Error => a.error = t.value,
                MoveField::Count => a.count = t.value as usize,
            }
        }
        d.scale_enemies(d.r.hard_hp, d.r.hard_damage);
        let root = crate::config::folder();
        validation::check(
            &d,
            root,
            &root.join("dungeons").join(format!("{name}.toml")),
        )?;
        Ok(d)
    }

    pub(crate) fn scale_enemies(&mut self, hp: f64, damage: f64) {
        let scale_hp = |n: i32| ((n as f64 * hp).round() as i32).max(1);
        for spec in self.monsters.values_mut().filter(|m| m.role == "monster") {
            spec.hp = scale_hp(spec.hp);
            spec.initial_hp = spec.initial_hp.map(scale_hp);
            for a in spec.traits.iter_mut().chain(&mut spec.moves) {
                a.damage *= damage;
                if a.effect == "escort"
                    && let Some(v) = a.params.get_mut("bump")
                    && let Some(amount) = v.as_f64()
                {
                    *v = serde_json::json!(amount * damage);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;
    #[test]
    fn hard_scales_enemies_once_and_leaves_allies_and_props_unchanged() {
        for dungeon in Data::dungeons().unwrap() {
            let normal = Data::load(&dungeon).unwrap();
            let hard = Data::load_difficulty(&dungeon, true).unwrap();
            assert!(!normal.hard && hard.hard);
            assert_eq!((hard.r.hard_hp, hard.r.hard_damage), (1.3, 1.25));
            assert!((1..=2).contains(&hard.dungeon.hard.len()));
            for (id, a) in &normal.monsters {
                let b = &hard.monsters[id];
                if a.role != "monster" {
                    assert_eq!(
                        serde_json::to_value(a).unwrap(),
                        serde_json::to_value(b).unwrap()
                    );
                    continue;
                }
                assert_eq!(b.hp, (a.hp as f64 * 1.3).round() as i32, "{id}");
                for (ma, mb) in a
                    .moves
                    .iter()
                    .chain(&a.traits)
                    .zip(b.moves.iter().chain(&b.traits))
                {
                    assert_eq!(mb.damage, ma.damage * 1.25, "{id} {}", ma.id);
                    if ma.effect == "escort" && ma.params.contains_key("bump") {
                        assert_eq!(
                            mb.params["bump"].as_f64().unwrap(),
                            ma.params["bump"].as_f64().unwrap() * 1.25
                        );
                    }
                }
            }
            for change in &hard.dungeon.hard {
                let value = |d: &Data| {
                    let m = d.monsters[&change.kind]
                        .moves
                        .iter()
                        .find(|m| m.id == change.action)
                        .unwrap();
                    match change.field {
                        MoveField::Count => m.count as f64,
                        MoveField::Distance => m.distance,
                        MoveField::Radius => m.radius,
                        MoveField::Error => m.error,
                    }
                };
                assert_eq!(value(&hard), change.value);
                assert_ne!(value(&normal), change.value);
                assert!(
                    hard.dungeon
                        .stages
                        .iter()
                        .any(|stage| stage.hint.contains(&change.hint))
                );
            }
        }
    }
    #[test]
    fn hard_throw_marks_the_target_and_uses_scaled_damage_in_the_preview() {
        let mut d = Data::load_difficulty("jungle", true).unwrap();
        d.isolate(2).unwrap();
        let mut g = Game::new(d.clone(), false, 3, 7);
        for _ in 0..2 {
            let captain = &g.units[3];
            assert_eq!(captain.next_move, "stone");
            assert!(captain.next_value > 400);
            assert_eq!(captain.shadows, vec![g.units[2].feet()]);
            assert_eq!(captain.hp_max, d.monsters["captain"].hp);
            assert_eq!(g.progress()["hard"], true);
            g.reload(d.clone());
        }
    }
    #[test]
    fn invalid_difficulty_overrides_fail_before_a_game_starts() {
        let mut d = Data::load("letters").unwrap();
        d.dungeon.hard[0].value = 1.5;
        assert!(
            d.validate_hard_moves()
                .unwrap_err()
                .contains("hard[0].value")
        );
        d.dungeon.hard[0].action = "absent".into();
        assert!(
            d.validate_hard_moves()
                .unwrap_err()
                .contains("hard[0].action")
        );
    }

    #[test]
    fn threats_against_allies_show_the_objective_damage() {
        for hard in [false, true] {
            for (room, kind, target) in [
                (1, "slinger", "cart"),
                (1, "mudling", "cart"),
                (2, "beetle", "sprout"),
                (2, "mudling", "sprout"),
            ] {
                let mut d = Data::load_difficulty("temple", hard).unwrap();
                let base = d.monsters[kind].moves[0].damage;
                d.isolate(room).unwrap();
                let g = crate::Game::new(d, false, 3, 13);
                let source = g.units.iter().find(|u| u.kind == kind).unwrap();
                let expected = (base * g.map().params["trio_ally"]).round() as i32;
                assert_eq!(source.next_value, expected);
                if expected > 400 {
                    assert_eq!(
                        source.shadows,
                        [g.units.iter().find(|u| u.kind == target).unwrap().feet()]
                    );
                }
            }
        }
    }
}
