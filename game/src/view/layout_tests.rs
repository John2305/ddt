use super::*;
use std::collections::BTreeSet;

fn inspect(c: &mut Canvas, scene: &str, errors: &mut BTreeSet<String>) {
    for mark in &c.marks {
        let Some(line) = &mark.text else { continue };
        let width = c.width(line, mark.h);
        let clipped = mark.x < 0 || mark.x + width > W || mark.y < 0 || mark.y + mark.h > H;
        let partial = line.ends_with('…') && !c.words.values().any(|v| v == line);
        let unresolved = line.contains(['{', '}']) || line.contains('_');
        let foreign = c.language == Language::En
            && line
                .chars()
                .any(|ch| ('\u{3040}'..='\u{9fff}').contains(&ch));
        if clipped || partial || unresolved || foreign {
            errors.insert(format!(
                "{} {scene} ({},{},{}): {line}",
                c.language.code(),
                mark.x,
                mark.y,
                width
            ));
        }
    }
    c.marks.clear();
    c.hot.clear();
    c.layer = Layer::World;
}

#[test]
fn catalogs_fit_the_real_menus_cards_encounters_and_ruler() {
    inspect_catalogs(false);
}

#[test]
fn pad_prompts_fit_all_languages_and_follow_the_same_placeholders() {
    inspect_catalogs(true);
    inspect_trip(true);
}

fn inspect_catalogs(pad: bool) {
    let _ = crate::tests::duel();
    let mut client = Client::load_front();
    client.menu.load_arenas().unwrap();
    let c = &mut client.canvas;
    let m = &mut client.menu;
    let mut errors = BTreeSet::new();
    for lang in Language::ALL {
        m.prefs.language = lang;
        c.change_language(lang);
        c.pads.active = pad;
        c.pads.connected = [pad; 2];
        if pad {
            for (key, value) in &c.words {
                if let Some(base) = key.strip_prefix("pad_tip_") {
                    let original = &c.words[base];
                    for i in ["{0}", "{1}", "{2}"] {
                        assert_eq!(
                            original.matches(i).count(),
                            value.matches(i).count(),
                            "{base}"
                        );
                    }
                    assert_eq!(c.word(base), *value);
                }
            }
        }
        for page in [
            Page::Title,
            Page::Settings,
            Page::Keys,
            Page::Help,
            Page::Archive,
        ] {
            m.open(page, 0);
            c.menu(m, 0.);
            inspect(c, &format!("{page:?}"), &mut errors);
        }
        m.duel = true;
        m.open(Page::Seats, 4);
        for arena in 0..m.arenas.len() {
            m.arena = arena;
            c.menu(m, 0.);
            inspect(c, "duel", &mut errors);
        }
        m.duel = false;
        for index in 0..m.dungeons.len() {
            m.dungeon = index;
            for page in [Page::Atlas, Page::Seats] {
                m.open(page, 1);
                c.menu(m, 0.);
                inspect(c, m.dungeon(), &mut errors);
            }
            let data = Data::load_difficulty(m.dungeon(), true).unwrap();
            for (stage, room) in data.dungeon.stages.iter().enumerate() {
                let mut g = Game::new(data.clone(), false, 3, 5);
                if stage != 0 {
                    g.stage = stage;
                    g.reload(data.clone());
                }
                let mut h = Hud::new(g.r(), 20);
                h.pad = pad;
                h.reset(&g);
                let mut offer = cards::Offer::default();
                offer.draw(c, &g, &h, 1.);
                inspect(c, &room.name, &mut errors);
                while g.selecting() {
                    g.choose(0).unwrap();
                }
                h.reset(&g);
                for ruler in [false, true] {
                    h.ruler = ruler;
                    c.battle(&g, &h, None, 1. / 60., 0.);
                    tactics::draw(c, &g, &h, None);
                    inspect(c, &room.name, &mut errors);
                }
                if stage == 0 {
                    let mut report = Report::default();
                    g.result = Some(0);
                    let ids = g.r().boosts.keys().cloned().collect::<Vec<_>>();
                    for group in ids.chunks(4) {
                        report.totals.boosts[0] = group.to_vec();
                        c.result(m, &g, &h, &report);
                        inspect(c, "results", &mut errors);
                    }
                }
            }
        }
    }
    assert!(
        errors.is_empty(),
        "{}",
        errors.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn second_player_join_and_keyboard_takeover_update_the_visible_controls() {
    let g = crate::tests::duel();
    let mut c = Canvas::new();
    let mut m = Menu::new(g.r());
    m.load_arenas().unwrap();
    m.duel = true;
    m.open(Page::Seats, 7);
    m.slots[..2].fill(0);
    let mut errors = BTreeSet::new();
    for language in Language::ALL {
        c.change_language(language);
        c.pads.active = true;
        c.pads.connected = [true; 2];
        c.menu(&m, 0.);
        assert!(
            c.marks
                .iter()
                .any(|label| label.text.as_ref() == Some(&c.word("pad_joined")))
        );
        inspect(&mut c, "second pad joined", &mut errors);
        c.pads.active = false;
        c.pads.lost = Some(0);
        let mut h = Hud::new(g.r(), 20);
        h.paused = true;
        for (connected, ready, key) in [
            (false, false, "pad_lost"),
            (true, false, "pad_neutral"),
            (true, true, "pad_ready"),
        ] {
            c.pads.connected[0] = connected;
            c.pads.ready[0] = ready;
            c.battle(&g, &h, None, 1. / 60., 0.);
            let message = c.word(key).replace("{0}", "1");
            assert!(
                c.marks
                    .iter()
                    .any(|label| label.text.as_ref() == Some(&message))
            );
            assert!(
                c.marks
                    .iter()
                    .any(|label| label.text.as_ref() == Some(&c.word("pause_hint")))
            );
            inspect(&mut c, key, &mut errors);
        }
        c.pads.lost = None;
    }
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn expedition_departure_risk_table_drafts_inventory_and_result_fit_in_all_languages() {
    inspect_trip(false);
}

fn inspect_trip(pad: bool) {
    let _ = crate::tests::duel();
    let mut client = Client::load_front();
    let (c, m) = (&mut client.canvas, &mut client.menu);
    let mut errors = BTreeSet::new();
    m.trip.prepare().unwrap();
    m.trip.digits = u64::MAX.to_string();
    for lang in Language::ALL {
        m.prefs.language = lang;
        c.change_language(lang);
        c.pads.active = pad;
        c.pads.connected = [pad; 2];
        for i in 0..=m.trip.curses.len() {
            m.open(Page::Curses, i);
            if let Some((key, _)) = m.trip.curses.get(i) {
                m.trip.chosen.insert(key.clone());
            }
            c.menu(m, 0.);
            inspect(c, "risk table", &mut errors);
        }
        m.trip.chosen.clear();
        for i in 0..m.trip.themes.len() {
            m.trip.index = i;
            let theme = m.trip.theme().to_owned();
            m.open(Page::Expedition, 1);
            c.menu(m, 0.);
            inspect(c, &theme, &mut errors);
            m.open(Page::Seats, 7);
            c.menu(m, 0.);
            inspect(c, "team", &mut errors);
            let mut g = Game::new(m.trip.draw(17230).unwrap(), false, 3, 17230);
            let mut h = Hud::new(g.r(), 0);
            h.pad = pad;
            h.seed = u64::MAX;
            crate::expedition::invalidate();
            for _ in 0..12 {
                h.reset(&g);
                if !g.selecting() {
                    break;
                }
                for j in 0..g.options.len() {
                    h.card = j;
                    c.battle(&g, &h, None, 1. / 60., 0.);
                    inspect(c, &format!("{theme} draft {j}"), &mut errors);
                }
                g.choose(0).unwrap();
                crate::expedition::invalidate();
            }
            for ruler in [false, true] {
                h.ruler = ruler;
                c.battle(&g, &h, None, 1. / 60., 0.);
                tactics::draw(c, &g, &h, None);
                inspect(c, &format!("{theme} battle"), &mut errors);
            }
            h.ruler = false;
            h.journal = true;
            for page in 0..super::journal_pages(&g) {
                h.journal_page = page;
                c.battle(&g, &h, None, 1. / 60., 0.);
                inspect(c, &format!("{theme} journal {page}"), &mut errors);
            }
            h.journal = false;
            g.result = Some(1);
            c.result(m, &g, &h, &Report::default());
            inspect(c, &format!("{theme} results"), &mut errors);
        }
    }
    assert!(
        errors.is_empty(),
        "{}",
        errors.into_iter().collect::<Vec<_>>().join("\n")
    );
}
