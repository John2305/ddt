//! Only the presenter translates rule IDs. Recorded actions and bot data never
//! depend on the selected language.
use std::collections::BTreeMap;
pub type Words = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    Zh,
    En,
    Ja,
}
impl Language {
    pub const ALL: [Self; 3] = [Self::Zh, Self::En, Self::Ja];
    pub fn code(self) -> &'static str {
        match self {
            Self::Zh => "zh",
            Self::En => "en",
            Self::Ja => "ja",
        }
    }
    pub fn parse(name: &str) -> Option<Self> {
        let primary = name.trim().split(['-', '_', '.', '@']).next()?;
        Self::ALL
            .into_iter()
            .find(|language| language.code().eq_ignore_ascii_case(primary))
    }
    pub fn step(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|v| *v == self).unwrap();
        Self::ALL[crate::control::cycle(at, dir, Self::ALL.len())]
    }
    pub fn system() -> Self {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetUserDefaultUILanguage() -> u16;
            }
            // SAFETY: This Win32 query takes no parameters or pointers. Its
            // LANGID's lower ten bits identify the primary display language.
            match unsafe { GetUserDefaultUILanguage() } & 0x03ff {
                0x04 => return Self::Zh,
                0x11 => return Self::Ja,
                0 => (),
                _ => return Self::En,
            }
        }
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.trim().is_empty())
            .and_then(|name| Self::parse(&name))
            .unwrap_or(Self::En)
    }
    fn builtin(self) -> Words {
        let text = match self {
            Self::Zh => include_str!("../../config/zh.toml"),
            Self::En => include_str!("../../config/en.toml"),
            Self::Ja => include_str!("../../config/ja.toml"),
        };
        toml::from_str(text).expect("Invalid bundled UI language")
    }
    pub fn load(self) -> Words {
        let mut words = self.builtin();
        if let Ok(s) = std::fs::read_to_string(format!("config/{}.toml", self.code())) {
            overlay(&mut words, &s);
        }
        words
    }
}

// Check every argument, including duplicates. Word order may differ.
fn arguments(text: &str) -> Option<Vec<u32>> {
    let mut args = vec![];
    let mut parts = text.split('{');
    if parts.next()?.contains('}') {
        return None;
    }
    for part in parts {
        let (number, tail) = part.split_once('}')?;
        let n = number.parse::<u32>().ok()?;
        if number != n.to_string() || tail.contains('}') {
            return None;
        }
        args.push(n);
    }
    args.sort_unstable();
    Some(args)
}
fn overlay(words: &mut Words, text: &str) {
    if let Ok(local) = toml::from_str::<Words>(text) {
        for (key, value) in local {
            if !value.trim().is_empty()
                && !value.contains(['\n', '\r'])
                && let Some(args) = arguments(&value)
                && words
                    .get(&key)
                    .is_none_or(|base| arguments(base).as_ref() == Some(&args))
            {
                words.insert(key, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Client, Data, front::Preferences, tests::duel};
    use bevy::prelude::*;
    use serde_json::json;

    #[test]
    fn locale_preference_and_legacy_settings() {
        for (tag, expected) in [
            ("ja-JP", Language::Ja),
            ("en_US.UTF-8", Language::En),
            ("ZH_hant", Language::Zh),
            ("zh-CN", Language::Zh),
        ] {
            assert_eq!(Language::parse(tag), Some(expected));
        }
        assert_eq!(Language::parse("english"), None);
        let g = duel();
        for initial in Language::ALL {
            let mut prefs = Preferences::defaults(g.r());
            prefs.language = initial;
            prefs.read(&json!({"volume":[15,90,35], "records":{"normal":[2,91]}}));
            assert_eq!(prefs.language, initial);
            for label in [json!(null), json!(""), json!("zz")] {
                prefs.read(&json!({"language":label}));
                assert_eq!(prefs.language, initial);
            }
            let mut restored = Preferences::defaults(g.r());
            restored.read(&prefs.export());
            assert_eq!(restored.export(), prefs.export());
            assert_eq!(restored.scores["normal"], (2, 91));
            assert_eq!(restored.volume, [15, 90, 35]);
        }
    }

    #[test]
    fn local_strings_cannot_break_a_template() {
        let mut words = Language::En.builtin();
        let before = words.clone();
        overlay(
            &mut words,
            r#"post="Ace"
star=" "
tide="Bad {0}"
boost_medic="Gives {1}"
stage_normal="{1} / {0}""#,
        );
        assert_eq!(words["post"], "Ace");
        assert_eq!(words["stage_normal"], "{1} / {0}");
        for key in ["star", "tide", "boost_medic"] {
            assert_eq!(words[key], before[key]);
        }
        assert_eq!(arguments("{1} {0} {1}"), Some(vec![0, 1, 1]));
        for broken in ["{a}", "{0", "0}", "{00}", "{{0}}", "{}"] {
            assert_eq!(arguments(broken), None);
        }
    }

    #[test]
    fn keyboard_and_pointer_switch_the_live_dictionary() {
        use KeyCode::*;
        let _ = duel();
        let mut c = Client::load_front();
        c.menu.open(crate::Page::Settings, 8);
        for (key, lang) in [
            (ArrowRight, Language::En),
            (Enter, Language::Ja),
            (ArrowLeft, Language::En),
        ] {
            let mut input = ButtonInput::default();
            input.press(key);
            c.drive(&input, Vec2::ZERO, 0., 1. / 60.).unwrap();
            assert_eq!(c.canvas.language, lang);
            assert_eq!(c.menu.prefs.export()["language"], lang.code());
            assert_eq!(c.canvas.word("settings"), lang.builtin()["settings"]);
        }
        c.canvas.menu(&c.menu, 0.);
        c.pointer.set(Some(Vec2::new(865., 425.)), true, true);
        c.drive(&ButtonInput::default(), Vec2::ZERO, 0., 1. / 60.)
            .unwrap();
        assert_eq!(c.canvas.language, Language::Zh);
    }

    #[test]
    fn catalogs_match_and_each_character_can_be_drawn() {
        let _ = duel();
        let expected = Language::Zh.builtin();
        assert!(expected.len() >= 588);
        let font = fontdue::Font::from_bytes(
            std::fs::read(crate::voxel::assets().join("font/NotoSansSC.ttf")).unwrap(),
            fontdue::FontSettings::default(),
        )
        .unwrap();
        let mut missing = std::collections::BTreeSet::new();
        for lang in Language::ALL {
            let words = lang.builtin();
            for key in expected.keys().chain(words.keys()) {
                let base = expected
                    .get(key)
                    .unwrap_or_else(|| panic!("Extra {lang:?}: {key}"));
                let value = words
                    .get(key)
                    .unwrap_or_else(|| panic!("Missing {lang:?}: {key}"));
                assert!(
                    !value.trim().is_empty() && !value.contains(['\r', '\n']),
                    "Empty or multiline {lang:?}: {key}"
                );
                let args = arguments(base).unwrap_or_else(|| panic!("Invalid template: {key}"));
                assert_eq!(arguments(value), Some(args), "Arguments: {lang:?} {key}");
                for ch in value.chars().filter(|ch| !ch.is_whitespace()) {
                    if font.lookup_glyph_index(ch) == 0 {
                        missing.insert((lang.code(), ch));
                    }
                }
                if lang == Language::En && !matches!(key.as_str(), "zh" | "ja") {
                    assert!(
                        !value
                            .chars()
                            .any(|ch| ('\u{3040}'..='\u{9fff}').contains(&ch)),
                        "Untranslated {key}"
                    );
                }
            }
        }
        assert!(missing.is_empty(), "Missing font glyphs: {missing:?}");
    }

    #[test]
    fn expedition_content_has_names_and_descriptions_in_all_three_languages() {
        let _ = duel();
        let catalog = ddt_core::catalog::Catalog::for_theme("mixed").unwrap();
        let curses = Data::curses().unwrap();
        for lang in Language::ALL {
            let words = lang.builtin();
            let require = |prefix: &str, id: &str| {
                for ending in ["", "_tip"] {
                    let key = format!("{prefix}_{id}{ending}");
                    assert!(
                        words.get(&key).is_some_and(|v| !v.trim().is_empty()),
                        "Missing {lang:?} {key}"
                    );
                }
            };
            for id in Data::expedition_themes()
                .unwrap()
                .iter()
                .map(String::as_str)
                .chain(["mixed"])
            {
                require("xp_theme", id);
            }
            for id in curses.keys() {
                require("xp_curse", id);
            }
            for p in catalog.cards.iter().chain(&catalog.relics) {
                require("xp_perk", &p.id);
                if !p.school.is_empty() {
                    assert!(words.contains_key(&format!("xp_school_{}", p.school)));
                }
            }
            for event in &catalog.encounters {
                require("xp_perk", &event.id);
                for option in &event.options {
                    require("xp_perk", &option.id);
                }
            }
        }
    }
    #[test]
    fn every_shipped_map_monster_and_move_has_catalog_entries() {
        let _ = duel();
        let zh = Language::Zh.builtin();
        let check = |id: String, source: &str| {
            if !source.trim().is_empty() {
                assert_eq!(
                    zh.get(&id).map(String::as_str),
                    Some(source),
                    "Missing or stale: {id}"
                );
            }
        };
        // Data loads one global bestiary, including unpublished encounters.
        let kiln = Data::load("kiln").unwrap();
        let pending: std::collections::BTreeSet<_> = kiln
            .dungeon
            .stages
            .iter()
            .flat_map(|s| s.spawns.iter().map(|m| &m.kind))
            .collect();
        let shipped = crate::dungeons();
        assert!(!shipped.iter().any(|id| id == "kiln"));
        for id in Data::dungeons().unwrap() {
            if id != "kiln" {
                assert!(shipped.contains(&id), "Missing chapter {id}");
            }
        }
        for id in shipped {
            let data = Data::load(&id).unwrap();
            check(format!("chapter_{id}"), &data.dungeon.title);
            assert!(zh.contains_key(&format!("story_{id}")), "{id}");
            for t in &data.dungeon.hard {
                check(format!("extra_{}_{}", t.kind, t.action), &t.hint);
            }
            for stage in &data.dungeon.stages {
                check(format!("map_{}", stage.name), &stage.title);
                check(format!("tip_{}", stage.name), &stage.hint);
            }
            for (kind, m) in &data.monsters {
                if pending.contains(kind)
                    && !data.dungeon.stages.iter().any(|s| {
                        s.spawns
                            .iter()
                            .chain(&s.solo_spawns)
                            .chain(&s.duo_spawns)
                            .any(|m| &m.kind == kind)
                            || s.waves.iter().any(|w| &w.kind == kind)
                    })
                {
                    continue;
                }
                check(format!("enemy_{kind}"), &m.title);
                for a in &m.moves {
                    check(format!("skill_{kind}_{}", a.id), &a.title);
                    check(format!("desc_{kind}_{}", a.id), &a.description);
                }
                for (index, a) in m.traits.iter().enumerate() {
                    check(format!("trait_{kind}_{index}"), &a.title);
                    check(format!("note_{kind}_{index}"), &a.description);
                }
            }
            for id in data.r.boosts.keys() {
                assert!(
                    zh.contains_key(id) && zh.contains_key(&format!("boost_{id}")),
                    "{id}"
                );
            }
        }
        let mut data = Data::load("jungle").unwrap();
        for id in Data::duel_maps().unwrap() {
            data.select_duel(&id, 0).unwrap();
            check(format!("map_{id}"), &data.r.duel.title);
            check(format!("tip_{id}"), &data.r.duel.hint);
        }
    }
}
