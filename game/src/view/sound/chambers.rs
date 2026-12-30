//! Trigger the sounds of moving mechanisms on the corresponding cue,
//! even when several cue boundaries pass in one spectator frame.
use super::*;
use crate::{Playback, timeline::Cue};
use serde_json::Value;

fn signal(event: &Value) -> Option<&str> {
    let kind = tag(event, "kind");
    Some(match kind {
        "ballast_drop" | "ballast_even" | "lamp_lit" | "lamp_out" | "shell_phrase" => kind,
        "lamplight" if event["value"] == 1 => "lamplight",
        "shell_ring" if event["ok"] == false => "shell_error",
        "shell_ring" => match event["pitch"].as_u64()? {
            1 => "shell_1",
            2 => "shell_2",
            3 => "shell_3",
            _ => return None,
        },
        _ => match tag(event, "signal") {
            "kiln_dim" => "kiln_brick",
            "kiln_wick" | "kiln_glaze" | "kiln_spend" | "kiln_empty" | "kiln_stoke"
            | "kiln_miss" => tag(event, "signal"),
            _ => return None,
        },
    })
}

// Give the note room above the dull blast and any extra pellets that land
// with it. Keep ordinary shots at their normal level, even in the same room.
pub(super) fn near_accent(s: &Playback, hit: &Cue) -> bool {
    s.before.actor().human()
        && matches!(s.before.map().surface.as_str(), "kiln" | "harbor")
        && s.cues
            .iter()
            .any(|cue| (cue.end - hit.end).abs() <= 0.24 * s.rate && signal(&cue.event).is_some())
}

// The last note of a phrase can land on the final frame of a fast turn.
pub(super) fn rings_out(key: &str) -> bool {
    matches!(
        key,
        "ballast_drop"
            | "ballast_even"
            | "shell_1"
            | "shell_2"
            | "shell_3"
            | "shell_error"
            | "shell_phrase"
    )
}

impl Mixer {
    pub(super) fn chamber(&mut self, cue: &Cue, s: &Playback, pan: f32) {
        if let Some(key) = signal(&cue.event) {
            // A resolving chord must leave the last pitch audible. These
            // delays are in output time and hold even during fast playback.
            let (level, delay) = match key {
                "shell_phrase" => (0.73, 0.265),
                "ballast_drop" => (0.89, 0.065),
                "ballast_even" => (0.81, 0.195),
                "lamplight" => (0.36, 0.08),
                "lamp_out" | "kiln_spend" => (0.46, 0.),
                "shell_1" | "shell_2" | "shell_3" | "shell_error" => (0.96, 0.07),
                _ => (0.69, 0.),
            };
            self.play(key, level, pan, 1., delay, false, false);
        } else if cue.kind() == "explosion" && s.before.actor().kind == "wick_heron" {
            self.once("kiln_brick", 0.53, pan);
        }
    }
}

#[cfg(test)]
#[test]
fn a_wrong_shell_never_plays_the_requested_note() {
    use serde_json::json;
    for (i, key) in ["shell_1", "shell_2", "shell_3"].iter().enumerate() {
        let mut note = json!({"kind":"shell_ring","ok":true,"pitch":i+1});
        assert_eq!(signal(&note), Some(*key));
        note["ok"] = false.into();
        assert_eq!(signal(&note), Some("shell_error"));
    }
    assert_eq!(signal(&json!({"kind":"lamplight","value":0})), None);
}

#[test]
fn real_instrument_hits_leave_the_note_clear_at_all_speeds() {
    use ddt_core::{Action, Data, Facing, Game};
    let _ = crate::tests::duel();
    for stage in [1, 2] {
        let mut data = Data::load("harbor").unwrap();
        data.isolate(stage).unwrap();
        let mut g = Game::new(data, false, 3, 127);
        while g.selecting() {
            g.choose(0).unwrap();
        }
        g.wind = 0.;
        for (i, u) in g.units.iter_mut().enumerate() {
            u.x = if i == g.current {
                2.5
            } else if i == g.seats {
                5.
            } else {
                8. + 2. * i as f64
            };
        }
        let before = g.clone();
        g.act(&Action::Shoot {
            facing: Facing::Right,
            angle: 6,
            power: 75,
        })
        .unwrap();
        for speed in [1., 2., 4.] {
            let show = Playback::from_action(before.clone(), &g, speed, true);
            let blast = show.cues.iter().find(|c| c.kind() == "explosion").unwrap();
            assert!(near_accent(&show, blast));
            let mut mix = Mixer::default();
            for cue in &show.cues {
                if let Some(key) = signal(&cue.event) {
                    let file = voxel::assets().join(format!("sound/{key}.wav"));
                    let clip = decode(&std::fs::read(file).unwrap()).unwrap();
                    mix.library.insert(key.into(), clip);
                    mix.chamber(cue, &show, 0.);
                }
            }
            assert!(mix.voices.iter().any(|v| rings_out(&v.key) && v.at < 0.));
            let audio = mix.mix((RATE / 3) as usize, [1.; 3]);
            assert!(audio.iter().any(|v| *v != 0));
        }
    }
}
