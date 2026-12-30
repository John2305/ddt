//! Numbers on mechanisms are the actual counters, not a guessed turn cycle.
use super::*;
use ddt_core::Unit;

pub(in crate::view) fn heat(u: &Unit) -> (bool, i32) {
    let high = u.status("stoke") == 1;
    (
        high,
        u.value(if high { "hard_min" } else { "soft_max" }) as i32,
    )
}

fn score(u: &Unit) -> String {
    let tune = u.value("melody");
    let beat = u.status("beat");
    [100, 10, 1]
        .into_iter()
        .enumerate()
        .map(|(i, div)| {
            let note = tune / div % 10;
            if i as i64 == beat {
                format!("[{note}]")
            } else {
                note.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("  ")
}

pub(in crate::view) fn badge(u: &Unit) -> Option<&'static str> {
    if !u.alive() {
        return None;
    }
    Some(match u.kind.as_str() {
        "tide_pan" if u.status("light_pan") == 1 => "light_pan",
        "tide_pan" => "ballast",
        "bell_shell" => match u.status("pitch") {
            1 => "pitch_1",
            2 => "pitch_2",
            _ => "pitch_3",
        },
        "harbor_lamp" if u.status("lit") == 1 => "harbor_lit",
        "bisque_elephant" => match u.status("glaze") {
            1 => "glaze",
            2 => "glaze_2",
            3.. => "glaze_3",
            _ => return None,
        },
        "kiln_maw" => {
            if heat(u).0 {
                "stoke_hard"
            } else {
                "stoke_soft"
            }
        }
        _ if u.status("wick") == 1 => "wick",
        _ if u.status("lamplight") == 1 => "lamplight",
        _ if u.status("mist") == 1 => "mist",
        _ => return None,
    })
}

pub(in crate::view) fn instrument(u: &Unit) -> bool {
    matches!(
        u.kind.as_str(),
        "glaze_jar" | "tide_pan" | "bell_shell" | "harbor_lamp"
    )
}

pub(in crate::view) fn counter(c: &Canvas, u: &Unit) -> Option<String> {
    Some(match u.kind.as_str() {
        "glaze_jar" => c.word("glaze"),
        "tide_pan" => format!(
            "{} {}",
            if u.status("light_pan") == 1 {
                "↑"
            } else {
                "×"
            },
            u.status("ballast")
        ),
        "bell_shell" => u.status("pitch").to_string(),
        "harbor_lamp" => c.word(if u.status("lit") == 1 {
            "lamp_lit"
        } else {
            "lamp_out"
        }),
        _ => return None,
    })
}

// A distant mechanism needs its state once. Give distance a place on
// the second line so the number never gets cut off behind the name.
pub(in crate::view) fn edge(
    c: &Canvas,
    u: &Unit,
    name: &str,
    dir: &str,
    distance: Option<f64>,
    nearest: bool,
) -> (String, String) {
    let full = format!("{dir} {}", label(c, u, name.into()));
    let line = if instrument(u) || c.width(&full, 12) > 133 {
        format!("{dir} {name}")
    } else {
        full
    };
    let mut details = counter(c, u).unwrap_or_else(|| format!("{}/{}", u.hp, u.hp_max));
    if let Some(d) = distance {
        let value = format!("{d:.1}{}", c.word("distance"));
        let with_near = format!("{details}  {} {value}", c.word("nearest"));
        details = if nearest && c.width(&with_near, 12) <= 133 {
            with_near
        } else {
            format!("{details}  {value}")
        };
    }
    (line, details)
}

pub(in crate::view) fn label(c: &Canvas, u: &Unit, text: String) -> String {
    match u.kind.as_str() {
        "baton" => format!("{text}  {}", score(u)),
        "kiln_maw" => {
            let (high, limit) = heat(u);
            format!("{text}  {}{limit}", if high { "≥" } else { "≤" })
        }
        "bisque_elephant" => format!("{text}  {} ×{}", c.word("glaze"), u.status("glaze")),
        _ if u.status("wick") == 1 => format!("{text}  {}", c.word("wick")),
        "glaze_jar" => text,
        _ => {
            if let Some(n) = counter(c, u) {
                format!("{text}  {n}")
            } else {
                text
            }
        }
    }
}

pub(super) fn hint(c: &Canvas, g: &Game, p: Option<&Playback>) -> Option<Hint> {
    let find = |id: &str| g.units.iter().find(|u| u.alive() && u.kind == id);
    let recent = |key: &str| {
        p.is_some_and(|s| {
            s.recent()
                .any(|e| e.kind() == key || e.event["signal"] == key)
        })
    };
    let result = match g.map().name.as_str() {
        "kiln_wick" => {
            let lamp = g
                .units
                .iter()
                .find(|u| u.alive() && u.status("wick") == 1)?;
            let dark = recent("kiln_dim");
            let head = if dark {
                c.word("kiln_dim")
            } else {
                c.word(&format!("enemy_{}", lamp.kind))
            };
            ("status/wick".into(), head, c.word("kiln_follow"), dark)
        }
        "kiln_glaze" => {
            let u = find("bisque_elephant")?;
            let drops = u.status("glaze");
            let head = if recent("kiln_empty") {
                c.word("kiln_empty")
            } else {
                c.word("kiln_glaze_count")
                    .replace("{0}", &drops.to_string())
                    .replace("{1}", &u.value("glaze_max").to_string())
            };
            let icon =
                badge(u).map_or_else(|| "portrait/glaze_jar".into(), |id| format!("status/{id}"));
            (
                icon,
                head,
                c.word(if drops == 0 {
                    "kiln_refill"
                } else {
                    "kiln_spend"
                }),
                drops == 0,
            )
        }
        "kiln_fire" => {
            let u = find("kiln_maw")?;
            let (high, limit) = heat(u);
            let id = badge(u)?;
            let miss = recent("kiln_miss");
            (
                format!("status/{id}"),
                c.word(if miss { "kiln_wrong" } else { id }),
                c.word(if high {
                    "kiln_fire_high"
                } else {
                    "kiln_fire_low"
                })
                .replace("{0}", &limit.to_string()),
                miss,
            )
        }
        "harbor_balance" => {
            let mut pans = g.units.iter().filter(|u| u.kind == "tide_pan");
            let (a, b) = (pans.next()?, pans.next()?);
            let (l, r) = if a.x < b.x { (a, b) } else { (b, a) };
            let head = if recent("ballast_even") {
                c.word("harbor_even")
            } else {
                format!("← {}   /   {} →", l.status("ballast"), r.status("ballast"))
            };
            (
                "status/light_pan".into(),
                head,
                c.word("harbor_balance_tip"),
                false,
            )
        }
        "harbor_melody" => {
            let u = find("baton")?;
            let pitch = u.status("next_pitch");
            let off = p.is_some_and(|s| {
                s.recent()
                    .any(|e| e.kind() == "shell_ring" && e.event["ok"] == false)
            });
            let head = if off {
                c.word("harbor_restart")
            } else if recent("shell_phrase") {
                c.word("harbor_complete")
            } else {
                score(u)
            };
            (
                format!("status/pitch_{pitch}"),
                head,
                c.word("harbor_next").replace("{0}", &pitch.to_string()),
                off,
            )
        }
        "harbor_mist" => {
            let whale = find("fog_whale")?;
            let outside = g.actor().status("mist") == 1;
            let sweep = g.actor().kind == "fog_whale"
                && super::super::info::acting_skill(g, whale, p) == "tail_wave";
            let key = if sweep {
                "harbor_tail"
            } else if outside {
                "harbor_move"
            } else {
                "harbor_aim"
            };
            let id = if outside {
                "mist"
            } else if g.actor().human() {
                "lamplight"
            } else {
                "harbor_lit"
            };
            (
                format!("status/{id}"),
                c.word(id),
                c.word(key),
                outside || sweep,
            )
        }
        _ => return None,
    };
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chamber_counters_come_from_the_rules_for_all_party_sizes() {
        let _ = crate::tests::duel();
        for seats in 1..=3 {
            for (id, stage) in [
                ("harbor", 1),
                ("harbor", 2),
                ("harbor", 3),
                ("kiln", 1),
                ("kiln", 2),
                ("kiln", 3),
            ] {
                let mut data = Data::load(id).unwrap();
                data.isolate(stage).unwrap();
                let mut g = Game::new(data, false, seats, 819);
                while g.selecting() {
                    g.choose(0).unwrap();
                }
                let mut c = crate::Client::new(g.r());
                c.h.reset(&g);
                let (icon, head, body, _) = hint(&c.canvas, &g, None).unwrap();
                assert!(
                    crate::voxel::assets()
                        .join(format!("icons/{icon}.png"))
                        .is_file(),
                    "{icon}"
                );
                assert!(!head.contains(['_', '{']) && !body.contains(['_', '{']));
                if seats == 3 {
                    for lang in crate::Language::ALL {
                        c.canvas.change_language(lang);
                        for (i, u) in g.units.iter().enumerate().skip(seats) {
                            let name = crate::view::tags::name(&c.canvas, &c.h, &g, i);
                            let (title, details) = edge(&c.canvas, u, &name, "←", Some(23.9), true);
                            for line in [title, details] {
                                assert!(c.canvas.width(&line, 12) <= 133, "{lang:?} {line}");
                            }
                        }
                    }
                }
                for u in &g.units {
                    assert_eq!(u.passive, instrument(u), "{}", u.kind);
                    if let Some(key) = badge(u) {
                        assert!(
                            crate::voxel::assets()
                                .join(format!("icons/status/{key}.png"))
                                .is_file(),
                            "{key}"
                        );
                    }
                    if u.kind == "baton" {
                        let next = u.status("next_pitch");
                        assert!(
                            head.contains(&format!("[{next}]")) && body.contains(&next.to_string())
                        );
                    }
                    if u.kind == "kiln_maw" {
                        let mut maw = u.clone();
                        assert_eq!(heat(&maw), (false, 60));
                        maw.statuses.insert("stoke".into(), 1);
                        assert_eq!(heat(&maw), (true, 70));
                    }
                }
            }
        }
    }
}
