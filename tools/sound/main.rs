//! Local, deterministic sound rendering. No output device is opened.
mod ascent;
mod bestiary;
mod common;
mod court;
mod dub;
mod escape;
mod expedition;
mod firing;
mod grove;
mod harbor_music;
mod impacts;
mod jokers;
mod kiln_music;
mod lamps;
mod letters;
mod letters_extra;
mod marine;
mod music;
mod omens;
mod orchard;
mod pottery;
mod pulse;
mod rule_cues;
mod ruins;
mod soldiers;
mod suits;
mod synth;
mod temple;
mod timbres;
mod tower;
mod trench;
mod tricks;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use synth::*;
#[derive(Default)]
struct Collection(BTreeMap<String, (u16, Vec<f32>)>);
impl Collection {
    fn mono(&mut self, key: &str, v: Vec<f32>) {
        assert!(
            self.0.insert(key.into(), (1, v)).is_none(),
            "duplicate {key}"
        );
    }
    fn effect(&mut self, key: &str, len: f32, level: f32, build: impl FnOnce(&mut Sound)) {
        let seed = key
            .bytes()
            .fold(171u32, |a, c| a.wrapping_mul(41).wrapping_add(c as u32));
        let mut s = Sound::new(len, seed);
        build(&mut s);
        let level = if key.starts_with("spark_") {
            level * 0.58
        } else if key.starts_with("crawler_") || key.starts_with("pitcher_") {
            level * 0.79
        } else {
            level
        };
        s.finish(level);
        let end = s.data.iter().rposition(|x| x.abs() > 0.0001).unwrap_or(0);
        s.data.truncate((end + SR / 32).max(SR / 10));
        self.mono(key, s.data);
    }
    fn check(&self) {
        for (key, (channels, pcm)) in &self.0 {
            assert!(pcm.iter().all(|x| x.is_finite()), "{key}");
            assert!(
                pcm.len() >= SR / 10 && pcm.len() % (*channels as usize) == 0,
                "{key}"
            );
            assert!((0.06..=0.98).contains(&peak(pcm)), "{key}");
        }
    }
    fn render(&self, dir: &Path) {
        self.check();
        std::fs::create_dir_all(dir).unwrap();
        for (key, (ch, pcm)) in &self.0 {
            wave(&dir.join(format!("{key}.wav")), *ch, pcm);
        }
        println!("{} original cues", self.0.len());
    }
}
fn bank(args: &[String]) -> Option<(&str, bool)> {
    let (key, dry) = match args {
        [key] => (key, false),
        [key, flag] if flag == "--dry-run" => (key, true),
        _ => return None,
    };
    matches!(
        key.as_str(),
        "common"
            | "expedition"
            | "suits"
            | "orchard"
            | "tower"
            | "letters"
            | "temple"
            | "jungle"
            | "depths"
            | "harbor"
            | "kiln"
    )
    .then_some((key, dry))
}
fn cards(c: &mut Collection) {
    soldiers::render(c);
    court::render(c);
    jokers::render(c);
    tricks::render(c);
    suits::render(c);
}
fn depths(c: &mut Collection) {
    trench::render(c);
    omens::render(c);
    rule_cues::render(c);
}
fn harbor(c: &mut Collection) {
    marine::render(c);
    lamps::render(c);
    harbor_music::render(c);
}
fn kiln(c: &mut Collection) {
    pottery::render(c);
    firing::render(c);
    kiln_music::render(c);
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let dir = PathBuf::from("assets/sound");
    let mut c = Collection::default();
    if let [cmd, sheet, dest, frames] = args.as_slice()
        && cmd == "dub"
        && !sheet.starts_with('-')
        && !dest.starts_with('-')
    {
        return dub::print(
            &dir,
            Path::new(sheet),
            Path::new(dest),
            frames.parse().unwrap(),
        );
    }
    let Some((name, dry)) = bank(&args) else {
        eprintln!(
            "Usage: ddt-sound (common | jungle | temple | letters | tower | orchard | expedition | suits | depths | harbor | kiln) [--dry-run]\n       ddt-sound dub SHEET OUTPUT.wav FRAMES"
        );
        std::process::exit(2)
    };
    match name {
        "suits" => cards(&mut c),
        "depths" => depths(&mut c),
        "harbor" => harbor(&mut c),
        "kiln" => kiln(&mut c),
        "common" => common::render(&mut c),
        "expedition" => {
            expedition::render(&mut c);
            impacts::render(&mut c);
            escape::render(&mut c);
            letters_extra::render(&mut c);
        }
        "orchard" => {
            orchard::render(&mut c);
            grove::render(&mut c);
        }
        "tower" => {
            tower::render(&mut c);
            ascent::render(&mut c);
        }
        "letters" => {
            letters::render(&mut c);
            pulse::render(&mut c);
        }
        "temple" => {
            temple::render(&mut c);
            ruins::render(&mut c);
        }
        "jungle" => {
            bestiary::render(&mut c, bestiary::JUNGLE);
            music::render(&mut c, music::START);
        }
        _ => unreachable!(),
    }
    if dry {
        c.check();
        println!("{} verified cues, no files written", c.0.len());
    } else {
        c.render(&dir);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_boss_variants_and_trench_counterplay() {
        let mut c = Collection::default();
        depths(&mut c);
        c.check();
        assert_eq!(c.0.len(), 19 + 16 + 6 + 12);
        for id in [
            "raid_lower",
            "raid_upper",
            "ring_guard",
            "hoist_rise",
            "hoist_fall",
            "hoist_pin",
            "hoist_pair",
            "hoist_arc",
            "hoist_sweep",
            "hoist_storm",
            "dazzle",
            "wisp_bolt",
            "wisp_drain",
            "wisp_collapse",
            "wisp_rest",
            "wisp_shield",
        ] {
            assert_eq!(c.0[id].0, 1);
        }
        assert_ne!(c.0["raid_upper"].1, c.0["raid_lower"].1);
    }
    #[test]
    fn harbor_music_and_shells() {
        let mut c = Collection::default();
        harbor(&mut c);
        c.check();
        check_score(&c, &harbor_music::SCORES);
        assert_eq!(c.0.len(), 41 + 10 + 2);
        for i in 1..=3 {
            let sample = &c.0[&format!("shell_{i}")].1;
            let crossings = sample[SR / 20..SR / 4]
                .windows(2)
                .filter(|w| w[0] < 0. && w[1] >= 0.)
                .count();
            let pitch = hz([63, 67, 72][i - 1]);
            assert!(
                (crossings as f32 * 5. - pitch).abs() < 12.,
                "shell {i} pitch"
            );
        }
    }
    #[test]
    fn pottery_score_and_puzzles() {
        let mut c = Collection::default();
        kiln(&mut c);
        c.check();
        check_score(&c, &kiln_music::SCORES);
        assert_eq!(c.0.len(), 42 + 7 + 2);
        for id in ["wick", "glaze", "spend", "empty", "stoke", "miss", "brick"] {
            assert_eq!(c.0[&format!("kiln_{id}")].0, 1);
        }
    }
    #[test]
    fn render_requires_an_explicit_bank_and_no_extra_options() {
        assert_eq!(bank(&["common".into()]), Some(("common", false)));
        assert_eq!(
            bank(&["common".into(), "--dry-run".into()]),
            Some(("common", true))
        );
        for args in [
            vec![],
            vec!["common", "--dryrun"],
            vec!["suits", "x"],
            vec!["dub", "--dry-run"],
            vec!["common", "--dry-run", "--force"],
        ] {
            assert!(bank(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_none());
        }
    }
    #[test]
    fn suits_and_card_table() {
        let mut c = Collection::default();
        cards(&mut c);
        c.check();
        assert_eq!(c.0.len(), 33 + 84 + 26 + 18 + 3);
        for (name, beats, bpm) in [
            ("suits", 128., 120.),
            ("suits_court", 144., 135.),
            ("suits_boss", 128., 144.),
        ] {
            let (channels, v) = &c.0[name];
            assert_eq!(*channels, 2);
            assert!((v.len() / 2).abs_diff(samples(beats * 60. / bpm)) < 3);
            for side in 0..2 {
                assert!((v[side] - v[v.len() - 2 + side]).abs() < 0.17, "{name}");
            }
        }
        for suit in ["spade", "heart", "diamond", "club"] {
            assert!(c.0.contains_key(&format!("hand_flush_{suit}")));
        }
        for key in [
            "pair",
            "two_pair",
            "three",
            "straight",
            "full",
            "four",
            "straight_flush",
        ] {
            assert!(c.0.contains_key(&format!("hand_{key}")));
        }
        for cue in [
            "court_flip",
            "card_pip",
            "cardhouse",
            "card_deal",
            "card_keep",
            "card_discard",
            "boss_rule",
        ] {
            assert_eq!(c.0[cue].0, 1);
        }
        let pip = &c.0["card_pip"].1;
        let mut mix = vec![0.; SR + pip.len()];
        for n in 0..10 {
            for (v, x) in mix[SR * n / 24..].iter_mut().zip(pip) {
                *v += x * 0.68;
            }
        }
        assert!(peak(&mix) < 0.83);
    }
    #[test]
    fn expedition_keys_levels_and_dense_hits() {
        let mut c = Collection::default();
        expedition::render(&mut c);
        impacts::render(&mut c);
        c.check();
        check_score(&c, &[("expedition", expedition::BPM)]);
        assert_eq!(c.0.len(), 30);
        escape::render(&mut c);
        c.check();
        check_score(&c, &[("escape", escape::BPM)]);
        assert_eq!(c.0.len(), 51);
        letters_extra::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 66);
        for (id, moves) in [
            ("eclipse", &["cage_drop", "cage_swing", "cage_open"][..]),
            ("letter_t", &["club"][..]),
            ("letter_d", &["toss"][..]),
            ("letter_z", &["smash"][..]),
        ] {
            for verb in ["call", "hit", "down"] {
                assert_eq!(c.0[&format!("{id}_{verb}")].0, 1);
            }
            for action in moves {
                for moment in ["prep", "cast"] {
                    assert_eq!(c.0[&format!("{id}_{action}_{moment}")].0, 1);
                }
            }
        }
        assert_ne!(c.0["dark_step_a"].1, c.0["dark_step_b"].1);
        for id in [
            "dark_step_a",
            "dark_step_b",
            "flare_launch",
            "flare_glow",
            "blind_scroll",
            "blind_potion",
            "cage_shift",
            "cage_lock",
            "cage_free",
            "amulet",
            "exit_stair",
        ] {
            assert_eq!(c.0[id].0, 1);
        }
        for route in [
            "step", "boss", "level", "relic", "camp", "event", "wave", "mark",
        ] {
            assert_eq!(c.0[&format!("route_{route}")].0, 1);
        }
        for school in ["volley", "blast", "guard", "dig", "frost", "flight", "heal"] {
            let mut previous: &[f32] = &[];
            for level in 1..=3 {
                let key = format!("hit_{school}_{level}");
                let (channels, pcm) = &c.0[&key];
                assert_eq!(*channels, 1);
                assert_ne!(pcm, previous);
                previous = pcm;
                let mut mix = vec![0.; SR + pcm.len()];
                for i in 0..15 {
                    let at = i * SR / 15;
                    let gain = match i % 5 {
                        0 => 0.74,
                        1 => 0.41,
                        _ => 0.33,
                    };
                    for (out, x) in mix[at..].iter_mut().zip(pcm) {
                        *out += gain * x;
                    }
                }
                assert!(peak(&mix) < 0.96, "{key} {}", peak(&mix));
            }
        }
    }
    #[test]
    fn orchard_cues() {
        let mut c = Collection::default();
        orchard::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 59);
        for (a, b) in [
            ("flag_call", "flag_false_call"),
            ("flag_save_point_prep", "flag_false_snap_prep"),
        ] {
            assert_eq!(c.0[a].1, c.0[b].1, "audible disguise");
        }
        assert_ne!(c.0["flag_save_point_cast"].1, c.0["flag_false_snap_cast"].1);
        assert_ne!(c.0["roller_shell"].1, c.0["roller_soft"].1);
        assert_ne!(c.0["crown_fruit_up_prep"].1, c.0["crown_fruit_down_prep"].1);
        assert!(c.0["fruit_splat"].1.len() < SR * 2 / 5);
        grove::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 61);
        check_score(&c, &grove::SCORES);
    }
    #[test]
    fn tower_cues() {
        let mut c = Collection::default();
        tower::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 60);
        assert!(c.0["clock_chime"].1.len() > 2 * SR);
        assert!(c.0["clock_tick"].1.len() < SR / 4);
        assert!(c.0["heart_spike"].1.len() < SR / 5);
        assert_ne!(c.0["glob_split_cast"].1, c.0["glob_mid_split_cast"].1);
        ascent::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 65);
        check_score(&c, &ascent::SCORES);
        let mut prev = f32::INFINITY;
        for &(id, _) in &ascent::SCORES[..4] {
            let v = &c.0[id].1;
            let power = v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32;
            assert!(power < prev, "{id} {power} {prev}");
            prev = power;
        }
    }
    #[test]
    fn letter_cues() {
        let mut c = Collection::default();
        letters::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 73);
        for name in [
            "mirror_copy_two_cast",
            "mirror_brick",
            "thief_escape",
            "medusa_petrify",
            "mimic_ambush_cast",
            "flytrap_grip_cast",
            "nymph_recover_cast",
            "leprechaun_recover_cast",
        ] {
            assert_eq!(c.0[name].0, 1);
        }
        assert!(c.0["mirror_copy_two_cast"].1.len() < SR * 3 / 4);
        pulse::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 75);
        check_score(&c, &[("letters", 114.), ("letters_boss", 143.)]);
    }
    #[test]
    fn temple_cues() {
        let mut c = Collection::default();
        temple::render(&mut c);
        c.check();
        assert_eq!(c.0.len(), 76);
        assert!(c.0["younger_pebbles_cast"].1.len() < SR / 3);
        for id in [
            "drake_inhale_cast",
            "drake_breathe_cast",
            "drake_gust_cast",
            "drake_pant_cast",
        ] {
            assert!(c.0[id].1.len() > SR / 2);
        }
        ruins::render(&mut c);
        c.check();
        check_score(&c, &[("temple", 94.), ("temple_boss", 129.)]);
    }
    fn check_score(c: &Collection, scores: &[(&str, f32)]) {
        for &(id, bpm) in scores {
            let (channels, pcm) = &c.0[id];
            assert_eq!(*channels, 2);
            assert_eq!(pcm.len(), 2 * samples(60. / bpm * 128.));
            for ch in 0..2 {
                assert!((pcm[ch] - pcm[pcm.len() - 2 + ch]).abs() < 0.15);
            }
        }
    }
    #[test]
    fn generated_cues() {
        let mut c = Collection::default();
        common::render(&mut c);
        bestiary::render(&mut c, bestiary::JUNGLE);
        c.check();
        for key in ["charge", "fly", "wind"] {
            let p = &c.0[key].1;
            assert!((p[0] - p[p.len() - 1]).abs() < 0.08);
            assert!(p.len() > SR / 2)
        }
    }
}
