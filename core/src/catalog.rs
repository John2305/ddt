//! The expedition's draft pool, relics and two-way encounters.
//! Keep file order stable: a seeded draft samples indices in these lists.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub const SCHOOLS: [&str; 7] = ["volley", "blast", "guard", "dig", "frost", "flight", "heal"];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Perk {
    pub id: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub school: String,
    #[serde(default)]
    pub major: bool,
    #[serde(
        default,
        deserialize_with = "read_rarity",
        skip_serializing_if = "String::is_empty"
    )]
    pub rarity: String,
    #[serde(default)]
    pub risky: bool,
    pub effects: BTreeMap<String, i32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Encounter {
    pub id: String,
    pub title: String,
    pub description: String,
    pub options: Vec<Perk>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub cards: Vec<Perk>,
    pub relics: Vec<Perk>,
    pub encounters: Vec<Encounter>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Theme {
    cards: Vec<Perk>,
    relics: Vec<Perk>,
}

fn read_rarity<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = String::deserialize(d)?;
    if value.is_empty() {
        return Err(serde::de::Error::custom("empty rarity"));
    }
    Ok(value)
}

fn has_cost(p: &Perk) -> bool {
    p.effects.iter().any(|(key, &n)| match key.as_str() {
        "lob" | "wild" | "interval" => n > 0,
        k if k.ends_with("_cost") => n > 0,
        "hp_pct" | "stamina" | "heal" | "planes" | "damage_pct" | "single_pct" => n < 0,
        _ => false,
    })
}

fn valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn read<T: DeserializeOwned>(root: &Path, file: &str) -> Result<T, String> {
    let path = root.join(file);
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

// Distances are hundredths of a world unit. All other values are whole
// points, counts, degrees, percentages or multipliers, never fractions.
fn check_effect(key: &str, n: i32) -> Result<(), String> {
    let range = match key {
        "double_cost" | "fork_cost" | "damage_cost" | "ice_cost" | "heal_cost" => -50..=50,
        "stamina" => -50..=100,
        "sight" | "flare_radius" => 1..=500,
        "flare_turns" => 1..=5,
        "double_extra" | "fork_extra" => 1..=3,
        "fork_angle" => -5..=5,
        "mark" => 1..=10,
        "damage_pct" | "single_pct" | "hp_pct" => -90..=200,
        "guard_pct" | "return_pct" => 1..=100,
        "hit" | "shield" | "depth" | "shatter" | "landing" | "ward" | "split" | "death"
        | "trench" | "fall_hit" | "mine" => 1..=1000,
        "blast" | "pull" | "crater" | "push" | "drill" | "ice_radius" => 1..=500,
        "planes" | "interval" => -3..=5,
        "heal" => -200..=500,
        "bounce" => 1..=3,
        "reverse" | "wild_card" | "sleeve" | "paint" | "peek" => 1..=1,
        "lob" => 1..=85,
        "wild" => 2..=10,
        _ => return Err(format!("effects.{key}: unknown effect")),
    };
    if n == 0 || !range.contains(&n) {
        return Err(format!(
            "effects.{key}: expected a nonzero integer in {range:?}, got {n}"
        ));
    }
    Ok(())
}

#[derive(Default)]
struct Validator<'a> {
    ids: BTreeSet<&'a str>,
}

impl<'a> Validator<'a> {
    fn identity(&mut self, id: &'a str, title: &str, description: &str) -> Result<(), String> {
        if !valid_id(id) {
            return Err(format!("invalid id {id:?}"));
        }
        if !self.ids.insert(id) {
            return Err(format!("duplicate id {id}"));
        }
        if title.trim().is_empty() || description.trim().is_empty() {
            return Err(format!("{id}: expected a title and description"));
        }
        Ok(())
    }

    fn perk(&mut self, p: &'a Perk, kind: &str) -> Result<(), String> {
        self.identity(&p.id, &p.title, &p.description)?;
        if kind == "cards" {
            if !SCHOOLS.contains(&p.school.as_str()) {
                return Err(format!("{}: unknown school {:?}", p.id, p.school));
            }
        } else if p.major || !p.school.is_empty() {
            return Err(format!("{}: only cards have a school or major flag", p.id));
        }
        if !p.rarity.is_empty()
            && (kind != "cards"
                || p.major
                || !matches!(p.rarity.as_str(), "common" | "uncommon" | "rare"))
        {
            return Err(format!("{}: invalid rarity {:?}", p.id, p.rarity));
        }
        if p.risky && kind != "relics" {
            return Err(format!("{}: only relics may be risky", p.id));
        }
        if p.effects.is_empty() {
            return Err(format!("{}: expected effects", p.id));
        }
        for (key, &value) in &p.effects {
            check_effect(key, value).map_err(|e| format!("{}: {e}", p.id))?;
        }
        if kind == "relics" && p.risky != has_cost(p) {
            return Err(format!(
                "{}: risky flag does not match the relic cost",
                p.id
            ));
        }
        Ok(())
    }
}

impl Catalog {
    pub fn load() -> Result<Self, String> {
        Self::load_from(&crate::config::expedition_dir())
    }

    /// Extend the common pool with one theme, or all installed themes
    /// ordered by filename for a mixed expedition.
    pub fn for_theme(theme: &str) -> Result<Self, String> {
        let root = crate::config::expedition_dir();
        let dir = root.join("themes");
        if !valid_id(theme) {
            return Err(format!("invalid expedition theme {theme:?}"));
        }
        let mut names = Vec::new();
        let failure = |e| format!("{}: {e}", dir.display());
        for entry in fs::read_dir(&dir).map_err(failure)? {
            let file = entry.map_err(failure)?;
            if !file.file_type().map_err(failure)?.is_file() {
                continue;
            }
            let path = file.path();
            if path.extension().is_none_or(|ext| ext != "toml") {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if theme == "mixed" || name == theme {
                if !valid_id(name) || name == "mixed" {
                    return Err(format!("{}: invalid theme filename", path.display()));
                }
                names.push(name.to_owned());
            }
        }
        if names.is_empty() {
            return Err(format!("{}: no data for theme {theme:?}", dir.display()));
        }
        names.sort();
        let mut pool = Self::load_from(&root)?;
        for name in names {
            let file = format!("{name}.toml");
            pool.extend_theme(&name, read(&dir, &file)?)
                .map_err(|e| format!("{}: {e}", dir.join(file).display()))?;
        }
        Ok(pool)
    }

    fn extend_theme(&mut self, name: &str, theme: Theme) -> Result<(), String> {
        if theme.cards.len() < 12 || theme.relics.len() < 8 {
            return Err("expected at least 12 cards and 8 relics in this theme".into());
        }
        let prefix = format!("{name}_");
        let mut check = Validator::default();
        for (label, entries) in [("cards", &theme.cards), ("relics", &theme.relics)] {
            for (i, p) in entries.iter().enumerate() {
                let path = format!("{label}[{i}]");
                if p.major || !p.id.starts_with(&prefix) {
                    return Err(format!(
                        "{path}: expected a regular entry with prefix {prefix}"
                    ));
                }
                if self.card(&p.id).is_some()
                    || self.relic(&p.id).is_some()
                    || self.encounter(&p.id).is_some()
                    || self.option(&p.id).is_some()
                {
                    return Err(format!("{path}: duplicate id {}", p.id));
                }
                check.perk(p, label).map_err(|e| format!("{path}: {e}"))?;
            }
        }
        self.cards.extend(theme.cards);
        self.relics.extend(theme.relics);
        Ok(())
    }

    pub fn load_from(root: &Path) -> Result<Self, String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Cards {
            cards: Vec<Perk>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Relics {
            relics: Vec<Perk>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Encounters {
            encounters: Vec<Encounter>,
        }
        let catalog = Self {
            cards: read::<Cards>(root, "cards.toml")?.cards,
            relics: read::<Relics>(root, "relics.toml")?.relics,
            encounters: read::<Encounters>(root, "encounters.toml")?.encounters,
        };
        catalog
            .validate()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        Ok(catalog)
    }

    pub fn validate(&self) -> Result<(), String> {
        let mut check = Validator::default();
        for (i, p) in self.cards.iter().enumerate() {
            check
                .perk(p, "cards")
                .map_err(|e| format!("cards.toml: cards[{i}]: {e}"))?;
        }
        for school in SCHOOLS {
            let cards = self.cards.iter().filter(|p| p.school == school);
            let majors = cards.clone().filter(|p| p.major).count();
            let regular = cards.count() - majors;
            if regular < 8 || majors != 1 {
                return Err(format!(
                    "cards.toml: {school}: expected at least 8 regular cards and one major, got {regular} and {majors}"
                ));
            }
        }
        if self.relics.len() < 30 {
            return Err("relics.toml: expected at least 30 relics".into());
        }
        for (i, p) in self.relics.iter().enumerate() {
            check
                .perk(p, "relics")
                .map_err(|e| format!("relics.toml: relics[{i}]: {e}"))?;
        }
        let risky = self.relics.iter().filter(|p| p.risky).count();
        if risky == 0 || self.relics.len() - risky < 2 {
            return Err(
                "relics.toml: opening draw needs two safe relics and one risky relic".into(),
            );
        }
        if self.encounters.is_empty() {
            return Err("encounters.toml: missing encounters".into());
        }
        for (i, e) in self.encounters.iter().enumerate() {
            let path = format!("encounters.toml: encounters[{i}]");
            check
                .identity(&e.id, &e.title, &e.description)
                .map_err(|err| format!("{path}: {err}"))?;
            if e.options.len() != 2 {
                return Err(format!("{path}: expected two options"));
            }
            for (j, option) in e.options.iter().enumerate() {
                check
                    .perk(option, "options")
                    .map_err(|err| format!("{path}.options[{j}]: {err}"))?;
            }
            if e.options[0].effects == e.options[1].effects
                || e.options[0].title == e.options[1].title
            {
                return Err(format!("{path}: expected distinct choices"));
            }
        }
        Ok(())
    }

    pub fn card(&self, id: &str) -> Option<&Perk> {
        self.cards.iter().find(|p| p.id == id)
    }

    pub fn relic(&self, id: &str) -> Option<&Perk> {
        self.relics.iter().find(|p| p.id == id)
    }

    pub fn encounter(&self, id: &str) -> Option<&Encounter> {
        self.encounters.iter().find(|e| e.id == id)
    }

    pub fn option(&self, id: &str) -> Option<&Perk> {
        self.encounters
            .iter()
            .flat_map(|e| &e.options)
            .find(|p| p.id == id)
    }

    /// Combine selected IDs, including explicitly awarded major cards.
    /// Costs and stats are deltas; apply gameplay limits to the final sum.
    /// Unknown IDs contribute nothing, so validate saved choices separately.
    pub fn effects(
        &self,
        cards: &[String],
        relics: &[String],
        options: &[String],
    ) -> BTreeMap<String, i32> {
        let mut totals = BTreeMap::<String, i32>::new();
        let mut awarded = BTreeSet::new();
        for p in cards
            .iter()
            .filter_map(|id| self.card(id))
            .chain(relics.iter().filter_map(|id| self.relic(id)))
            .chain(options.iter().filter_map(|id| self.option(id)))
        {
            if p.major && !awarded.insert(&p.id) {
                continue;
            }
            for (key, &n) in &p.effects {
                let value = totals.entry(key.clone()).or_default();
                *value = match key.as_str() {
                    "lob" | "reverse" | "wild" => (*value).max(n),
                    _ => value.saturating_add(n),
                };
            }
        }
        totals
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_content_loads_in_stable_order_and_resolves_all_ids() {
        let c = Catalog::load().unwrap();
        assert_eq!(c, Catalog::load().unwrap());
        for p in &c.cards {
            assert_eq!(c.card(&p.id), Some(p));
        }
        for p in &c.relics {
            assert_eq!(c.relic(&p.id), Some(p));
        }
        for e in &c.encounters {
            assert_eq!(c.encounter(&e.id), Some(e));
            for p in &e.options {
                assert_eq!(c.option(&p.id), Some(p));
            }
        }
        assert!(c.card("missing_card").is_none());
    }

    #[test]
    fn choices_stack_across_sources_without_spending_the_same_major_twice() {
        let c = Catalog::load().unwrap();
        let mut cards = [
            "woven_rain",
            "short_cycle",
            "split_quill",
            "flip_wing",
            "woven_rain",
            "long_mortar",
        ]
        .map(String::from);
        let relics = ["spool", "fan", "wind_stamp", "marbles"].map(String::from);
        let events = ["file_long", "long_stock"].map(String::from);
        let stack = c.effects(&cards, &relics, &events);
        assert_eq!(stack["double_extra"], 2);
        assert_eq!(stack["fork_extra"], 2);
        assert_eq!(stack["double_cost"], -27);
        assert_eq!(stack["fork_cost"], -10);
        assert_eq!(stack["hit"], 22);
        assert_eq!(stack["reverse"], 1);
        assert_eq!(stack["lob"], 50);
        assert_eq!(stack["single_pct"], 55);
        assert_eq!(stack["damage_cost"], -5);
        cards.reverse();
        assert_eq!(stack, c.effects(&cards, &relics, &events));
        assert!(c.effects(&[], &[], &[]).is_empty());
    }

    #[test]
    fn letters_stays_separate_from_the_common_pool_and_keeps_its_majors() {
        let common = Catalog::load().unwrap();
        let letters = Catalog::for_theme("letters").unwrap();
        assert!(letters.cards.starts_with(&common.cards));
        assert!(letters.relics.starts_with(&common.relics));
        assert_eq!(letters.encounters, common.encounters);
        let added = &letters.cards[common.cards.len()..];
        assert!(added.len() >= 12 && letters.relics.len() >= common.relics.len() + 8);
        assert!(added.iter().all(|p| !p.major));
        for prefix in ["letters_potion_", "letters_scroll_"] {
            assert!(added.iter().any(|p| p.id.starts_with(prefix)));
        }
        let mixed = Catalog::for_theme("mixed").unwrap();
        assert_eq!(mixed, Catalog::for_theme("mixed").unwrap());
        for p in added {
            assert_eq!(mixed.card(&p.id), Some(p));
            assert!(common.card(&p.id).is_none());
        }
        for id in [
            "",
            "../letters",
            r"..\letters",
            "letters.toml",
            "no_such_theme",
        ] {
            assert!(Catalog::for_theme(id).is_err());
        }
        mixed.validate().unwrap();
    }

    #[test]
    fn mixed_draws_keep_the_common_prefix_and_single_theme_order() {
        let common = Catalog::load().unwrap();
        let mixed = Catalog::for_theme("mixed").unwrap();
        assert!(mixed.cards.starts_with(&common.cards));
        assert!(mixed.relics.starts_with(&common.relics));
        assert_eq!(mixed.encounters, common.encounters);
        let mut previous = None;
        for name in ["jungle", "letters", "orchard", "suits", "temple", "tower"] {
            let theme = Catalog::for_theme(name).unwrap();
            let cards = &theme.cards[common.cards.len()..];
            let relics = &theme.relics[common.relics.len()..];
            for school in SCHOOLS {
                assert!(cards.iter().any(|p| p.school == school), "{name} {school}");
            }
            let start = mixed
                .cards
                .windows(cards.len())
                .position(|w| w == cards)
                .unwrap();
            let at = mixed
                .relics
                .windows(relics.len())
                .position(|w| w == relics)
                .unwrap();
            if let Some((prior, last)) = previous {
                assert!(start > prior && at > last);
            }
            previous = Some((start, at));
            for other in &mixed.cards[common.cards.len()..] {
                if !other.id.starts_with(&format!("{name}_")) {
                    assert!(theme.card(&other.id).is_none());
                }
            }
        }
    }

    #[test]
    fn card_table_relics_are_awarded_independently_of_the_normal_shot() {
        let table = Catalog::for_theme("suits").unwrap();
        let relics =
            ["suits_blank", "suits_sleeve", "suits_red_pen", "suits_peek"].map(String::from);
        let effects = table.effects(&["suits_ace_high".into()], &relics, &[]);
        for key in ["wild_card", "sleeve", "paint", "peek"] {
            assert_eq!(effects[key], 1);
        }
        assert_eq!(effects["single_pct"], 45);
        assert_eq!(effects["double_cost"], 5);
        assert!(
            Catalog::for_theme("letters")
                .unwrap()
                .effects(&[], &relics, &[])
                .is_empty()
        );
    }

    #[test]
    fn reject_incomplete_or_mislabelled_themes_before_mutating_the_pool() {
        let base = Catalog::load().unwrap();
        let mut pool = base.clone();
        let themes = crate::config::expedition_dir().join("themes");
        let load = || read::<Theme>(&themes, "letters.toml").unwrap();
        let mut bad = load();
        bad.cards.truncate(11);
        assert!(pool.extend_theme("letters", bad).is_err());
        let mut bad = load();
        bad.relics.truncate(7);
        assert!(pool.extend_theme("letters", bad).is_err());
        let mut bad = load();
        bad.cards[3].major = true;
        assert!(
            pool.extend_theme("letters", bad)
                .unwrap_err()
                .contains("cards[3]")
        );
        let mut bad = load();
        bad.relics[0].id = bad.cards[1].id.clone();
        assert!(
            pool.extend_theme("letters", bad)
                .unwrap_err()
                .contains("duplicate")
        );
        assert!(pool.extend_theme("other", load()).is_err());
        assert_eq!(pool, base);
    }

    #[test]
    fn invalid_entries_explain_which_file_to_repair() {
        let c = Catalog::load().unwrap();
        let mut bad = c.clone();
        bad.cards[0].school = "missing".into();
        assert!(bad.validate().unwrap_err().contains("cards.toml: cards[0]"));
        let mut bad = c.clone();
        bad.cards.retain(|p| p.school != "dig" || !p.major);
        assert!(bad.validate().unwrap_err().contains("cards.toml: dig"));
        let mut bad = c.clone();
        bad.relics[0].id = c.cards[0].id.clone();
        assert!(
            bad.validate()
                .unwrap_err()
                .contains("relics.toml: relics[0]: duplicate")
        );
        let mut bad = c.clone();
        bad.encounters[0].options[1]
            .effects
            .insert("typo".into(), 1);
        let err = bad.validate().unwrap_err();
        assert!(
            err.contains("encounters.toml: encounters[0].options[1]")
                && err.contains("effects.typo")
        );
        let mut bad = c;
        bad.encounters[0].options.pop();
        assert!(bad.validate().unwrap_err().contains("expected two options"));
    }

    #[test]
    fn common_school_pools_and_opening_draws_have_all_choices() {
        let base = Catalog::load().unwrap();
        for school in SCHOOLS {
            for tier in ["common", "uncommon", "rare"] {
                assert!(
                    base.cards
                        .iter()
                        .any(|p| p.school == school && p.rarity == tier),
                    "{school} is missing a {tier} card"
                );
            }
        }
        assert!(base.relics.iter().filter(|p| !p.risky).count() >= 2);
        assert!(base.relics.iter().filter(|p| p.risky).count() >= 2);
        let mixed = Catalog::for_theme("mixed").unwrap();
        for p in &mixed.cards {
            assert_eq!(p.major, p.rarity.is_empty(), "{}", p.id);
        }
        let ring = base.effects(&[], &["gather_ring".into()], &[]);
        assert_eq!(6 + ring["fork_angle"], 3);
    }

    #[test]
    fn empty_rarity_and_impossible_opening_draws_are_rejected() {
        let base = Catalog::load().unwrap();
        let text = toml::to_string(&base.relics[0]).unwrap();
        assert!(toml::from_str::<Perk>(&text).unwrap().rarity.is_empty());
        let explicit = format!("rarity = \"\"\n{text}");
        assert!(
            toml::from_str::<Perk>(&explicit)
                .unwrap_err()
                .to_string()
                .contains("empty rarity")
        );
        let mut bad = base.clone();
        bad.relics.iter_mut().find(|p| p.risky).unwrap().risky = false;
        assert!(bad.validate().unwrap_err().contains("risky flag"));
        let mut bad = base;
        bad.relics.retain(|p| !p.risky);
        assert!(bad.validate().unwrap_err().contains("opening draw"));
    }

    #[test]
    fn reject_misplaced_draft_fields() {
        let base = Catalog::load().unwrap();
        let mut bad = base.clone();
        bad.cards[0].rarity = "legendary".into();
        assert!(bad.validate().unwrap_err().contains("invalid rarity"));
        let mut bad = base.clone();
        bad.cards.iter_mut().find(|p| p.major).unwrap().rarity = "rare".into();
        assert!(bad.validate().unwrap_err().contains("invalid rarity"));
        let mut bad = base.clone();
        bad.cards[0].risky = true;
        assert!(bad.validate().unwrap_err().contains("risky"));
        let mut bad = base;
        bad.encounters[0].options[1].risky = true;
        assert!(bad.validate().unwrap_err().contains("options[1]"));
    }

    #[test]
    fn bounds_reject_unusable_effects_and_unknown_keys() {
        for (k, n) in [
            ("mark", 0),
            ("hit", -1),
            ("lob", 90),
            ("fork_angle", -6),
            ("hp_pct", -100),
            ("unknown", 1),
        ] {
            assert!(check_effect(k, n).is_err());
        }
        assert!(check_effect("hp_pct", -50).is_ok());
        assert!(check_effect("double_cost", -15).is_ok());
    }
}
