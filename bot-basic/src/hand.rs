//! Decide with the same public hand and previews shown to a player.
use super::*;

fn value(pattern: &Value) -> u8 {
    match pattern.as_str().unwrap_or_default() {
        "hand_straight_flush" => 8,
        "hand_four" => 7,
        "hand_full" => 6,
        name if name.starts_with("hand_flush_") => 5,
        "hand_straight" => 4,
        "hand_three" => 3,
        "hand_two_pair" => 2,
        "hand_pair" => 1,
        _ => 0,
    }
}

// Resolve ties and multi-card overflow by retaining runs, suits and sets.
// Count distinct ranks for straights. An ace may also be the high end.
fn potential(cards: &[Value], omit: usize) -> (usize, usize, usize) {
    let mut ranks = [0usize; 14];
    let mut suits = [0usize; 4];
    let mut mask = 0u16;
    for (i, c) in cards.iter().enumerate() {
        if i == omit {
            continue;
        }
        if let Some(n @ 1..=13) = c["rank"].as_u64() {
            ranks[n as usize] += 1;
            mask |= 1 << n;
        }
        if let Some(s) = ["spade", "heart", "diamond", "club"]
            .iter()
            .position(|&s| c["suit"] == s)
        {
            suits[s] += 1;
        }
    }
    mask |= (mask & 2) << 13;
    let run = (1..=10)
        .map(|lo| ((mask >> lo) & 31).count_ones() as usize)
        .max()
        .unwrap_or_default();
    let flush = suits.into_iter().max().unwrap_or_default();
    let sets = ranks.into_iter().map(|n| n * n).sum();
    (run.max(flush), sets, run + flush)
}

fn choose(hand: &Value, urgent: bool) -> Option<Action> {
    let cards = hand["cards"].as_array()?;
    let action = |command: &str, index| Action::Hand {
        command: command.into(),
        index,
    };
    if hand["discard"].as_u64().unwrap_or_default() > 0 {
        // Prefer the earlier slot in a tie. The host reindexes the remaining
        // cards and sends the updated preview before another discard.
        let index = (0..cards.len())
            .rev()
            .max_by_key(|&i| (value(&hand["play_after_discard"][i]), potential(cards, i)))?;
        return Some(action("discard", index));
    }
    if !hand["pending"].is_null() {
        return None;
    }
    let score = value(&hand["play"]);
    if hand["paint"] == true
        && let Some(options) = hand["play_after_paint"].as_array()
        && let Some((index, best)) = options
            .iter()
            .take(cards.len())
            .enumerate()
            .max_by_key(|(_, p)| value(p))
        && value(best) > score
    {
        return Some(action("paint", index));
    }
    if score == 0 {
        return None;
    }
    // Spend on a boss or under pressure. Otherwise keep the blank and
    // four-card draws long enough to finish a bigger combination.
    let full = cards.len() >= hand["limit"].as_u64().unwrap_or(5) as usize;
    let hold = (hand["blank"] == true && cards.len() < 3) || potential(cards, usize::MAX).0 >= 4;
    if urgent || full || score >= 3 || !hold {
        return Some(action("play", 0));
    }
    None
}

pub(super) fn decide(t: &Turn, _r: &Rules, run: &Value) -> Option<Action> {
    let me = t.actors.get(t.you)?;
    if !me.alive() || t.error.is_some() {
        return None;
    }
    let urgent = me.hp <= me.hp_max / 3 || t.monsters.iter().any(|u| u.boss && u.alive());
    choose(&run["hand"], urgent)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(hand: &Value, urgent: bool) -> (String, usize) {
        match choose(hand, urgent) {
            Some(Action::Hand { command, index }) => (command, index),
            _ => panic!("expected a hand decision"),
        }
    }

    #[test]
    fn keeps_a_made_hand_and_discards_one_card_at_a_time() {
        let mut hand = json!({
            "cards":[{"rank":13},{"rank":2},{"rank":3},{"rank":4},{"rank":5},{"rank":6},{"rank":9}],
            "discard":2
        });
        assert_eq!(action(&hand, false), ("discard".into(), 0));
        hand["cards"].as_array_mut().unwrap().remove(0);
        hand["discard"] = json!(1);
        hand["play_after_discard"] = json!([null, null, null, null, null, "hand_straight"]);
        assert_eq!(action(&hand, false), ("discard".into(), 5));
    }

    #[test]
    fn spends_paint_only_on_an_improvement_then_plays() {
        let mut hand = json!({
            "cards":[{},{},{},{},{}],"play":"hand_straight","paint":true,
            "play_after_paint":["hand_straight","hand_straight_flush",null,null,null]
        });
        assert_eq!(action(&hand, false), ("paint".into(), 1));
        hand["play"] = json!("hand_straight_flush");
        assert_eq!(action(&hand, false), ("play".into(), 0));
        hand["pending"] = json!("hand_straight_flush");
        assert!(choose(&hand, true).is_none());
    }

    #[test]
    fn saves_the_blank_until_a_boss_or_a_threat() {
        let hand = json!({"cards":[{"rank":4}],"play":"hand_pair","blank":true});
        assert!(choose(&hand, false).is_none());
        assert_eq!(action(&hand, true), ("play".into(), 0));
        assert!(choose(&Value::Null, true).is_none());
    }
}
