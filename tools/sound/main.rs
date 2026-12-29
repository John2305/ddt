//! Local, deterministic sound rendering. No output device is opened.
mod ascent;
mod bestiary;
mod common;
mod dub;
mod grove;
mod letters;
mod music;
mod orchard;
mod pulse;
mod ruins;
mod synth;
mod temple;
mod timbres;
mod tower;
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
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let dir = PathBuf::from("assets/sound");
    let mut c = Collection::default();
    match args.first().map(|s| s.as_str()) {
        Some("dub") if args.len() == 4 => {
            return dub::print(
                &dir,
                Path::new(&args[1]),
                Path::new(&args[2]),
                args[3].parse().unwrap(),
            );
        }
        Some("common") => common::render(&mut c),
        Some("orchard") => {
            orchard::render(&mut c);
            grove::render(&mut c);
        }
        Some("tower") => {
            tower::render(&mut c);
            ascent::render(&mut c);
        }
        Some("letters") => {
            letters::render(&mut c);
            pulse::render(&mut c);
        }
        Some("temple") => {
            temple::render(&mut c);
            ruins::render(&mut c);
        }
        Some("jungle") => {
            bestiary::render(&mut c, bestiary::JUNGLE);
            music::render(&mut c, music::START);
        }
        _ => panic!(
            "ddt-sound common | jungle | temple | letters | tower | orchard | dub SHEET OUTPUT.wav FRAMES"
        ),
    }
    c.render(&dir);
}
#[cfg(test)]
mod tests {
    use super::*;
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
