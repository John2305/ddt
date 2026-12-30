//! One number per target at the end of the wave. Loss and healing can
//! cancel out. Absorption is a separate mark, never a second HP loss.
use super::*;
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Default, PartialEq, Debug)]
struct Balance {
    damage: i64,
    heal: i64,
    blocked: i64,
}

fn totals(cues: &[Cue]) -> BTreeMap<&str, Balance> {
    let mut targets = BTreeMap::<&str, Balance>::new();
    for cue in cues {
        let e = &cue.event;
        if cue.kind() == "wave_end" {
            // Newer replays include the accounting even if individual
            // impacts are omitted. Prefer that row without counting it twice.
            for row in e["totals"].as_array().into_iter().flatten() {
                let Some(id) = row["id"].as_str() else {
                    continue;
                };
                let t = targets.entry(id).or_default();
                t.damage = row["damage"].as_i64().unwrap_or(t.damage);
                t.heal = row["heal"].as_i64().unwrap_or(t.heal);
                t.blocked = row["blocked"].as_i64().unwrap_or(t.blocked);
            }
            break;
        }
        if !matches!(cue.kind(), "damage" | "heal") {
            continue;
        }
        let id = e["id"]
            .as_str()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| cue.target());
        if id.is_empty() {
            continue;
        }
        let t = targets.entry(id).or_default();
        let amount = e["value"].as_i64().unwrap_or_default();
        if cue.kind() == "heal" {
            t.heal += amount;
        } else {
            t.damage += amount;
            t.blocked += e["blocked"].as_i64().unwrap_or_default();
        }
    }
    targets
}

pub(super) fn draw(
    c: &mut Canvas,
    g: &Game,
    h: &Hud,
    s: &Playback,
    tags: &mut crate::view::tags::Names,
) {
    let end = s
        .cues
        .iter()
        .position(|cue| cue.kind() == "wave_end")
        .or_else(|| {
            s.cues
                .iter()
                .rposition(|cue| matches!(cue.kind(), "damage" | "heal"))
        });
    let Some(i) = end.filter(|&i| i < s.next) else {
        return;
    };
    let t = s.elapsed(&s.cues[i]);
    if t > 0.9 {
        return;
    }
    for (id, balance) in totals(&s.cues[..=i]) {
        let Some(u) = g.units.iter().find(|u| u.id == id) else {
            continue;
        };
        let net = balance.heal - balance.damage;
        let cue = Cue {
            at: u.feet(),
            start: s.cues[i].end,
            end: s.cues[i].end,
            facing: Some(u.facing),
            event: json!({
                "kind": if net > 0 { "heal" } else { "damage" },
                "target": id, "value":net.abs(), "blocked":balance.blocked, "wave_total":true
            }),
        };
        numbers(c, g, h, &cue, t, tags, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(event: serde_json::Value) -> Cue {
        Cue {
            at: [0., 0.],
            start: 0.,
            end: 0.,
            facing: None,
            event,
        }
    }

    #[test]
    fn replay_uses_one_balance_per_unit_even_with_partial_or_missing_totals() {
        let cues = [
            cue(json!({"kind":"damage","target":"a","value":32,"blocked":10})),
            cue(json!({"kind":"damage","target":"b","value":0,"blocked":40})),
            cue(json!({"kind":"damage","id":"a","value":19})),
            cue(json!({"kind":"heal","id":"a","value":11})),
            cue(json!({"kind":"wave_end","totals":[{"id":"a","damage":54,"blocked":10}]})),
        ];
        let old = totals(&cues[..4]);
        assert_eq!(old["a"].damage - old["a"].heal, 40);
        let current = totals(&cues);
        assert_eq!(current.len(), 2);
        assert_eq!(
            current["a"],
            Balance {
                damage: 54,
                heal: 11,
                blocked: 10
            }
        );
        assert_eq!(
            current["b"],
            Balance {
                damage: 0,
                heal: 0,
                blocked: 40
            }
        );
    }
}
