//! Potion and scroll labels are local to a run. Only the host knows the
//! contents until the party commits to using the item or throwing it.
use super::*;

const TINTS: [(&str, &str, &str); 12] = [
    ("amber", "琥珀", "#E29825"),
    ("azure", "天青", "#4AACE6"),
    ("jade", "碧玉", "#39AC89"),
    ("violet", "紫罗兰", "#9864D1"),
    ("rose", "玫瑰", "#E26995"),
    ("coral", "珊瑚", "#F16D48"),
    ("indigo", "靛蓝", "#5560C4"),
    ("lime", "青柠", "#9DBD36"),
    ("silver", "月白", "#CEDCEA"),
    ("ink", "墨黑", "#414151"),
    ("gold", "金黄", "#F3CC39"),
    ("ruby", "石榴红", "#BB3548"),
];

fn shuffle<T>(pool: &mut [T], state: &mut u64) {
    for i in (1..pool.len()).rev() {
        *state = state.wrapping_add(0x9e3779b97f4a7c15);
        pool.swap(i, (crate::mix(*state) % (i as u64 + 1)) as usize);
    }
}

fn splash(perk: &Perk) -> (&'static str, &'static str) {
    match (perk.id.as_str(), perk.school.as_str()) {
        ("letters_potion_tar", _) | (_, "dig") => ("tar", "黏住敌人，速度降低四分之一。"),
        ("letters_potion_numb", _) | (_, "frost") => ("numb", "冻住敌人一次。对首领改为降低攻击。"),
        (_, "volley") => ("mark", "叠 6 层印记，最多叠到引爆前一层。"),
        (_, "blast") => ("corrode", "消去护盾，叠 3 层印记。"),
        (_, "flight") => ("beacon", "速度降低 15%，照亮落点 4 轮。"),
        _ => ("weaken", "削弱敌人的攻击。"),
    }
}

impl Expedition {
    pub(super) fn disguise(&mut self) {
        if !matches!(self.theme.as_str(), "letters" | "mixed") {
            return;
        }
        // A separate stream keeps the route, offers and firing RNG unchanged.
        let mut state = crate::mix(self.rng ^ 0x8f6321b1c4a997d3);
        let mut bottles = Vec::new();
        let mut scrolls = Vec::new();
        let mut risks = Vec::new();
        for p in self.catalog.cards.iter().filter(|p| !p.major) {
            if p.id.starts_with("letters_scroll_") {
                scrolls.push(p.id.clone());
            } else if p.id.starts_with("letters_") {
                bottles.push(p.id.clone());
            } else if self.theme == "letters"
                && self.schools.contains(&p.school)
                && p.effects.iter().any(|(key, &n)| match key.as_str() {
                    "lob" | "wild" => true,
                    "hp_pct" | "damage_pct" | "stamina" | "single_pct" | "planes" => n < 0,
                    _ => false,
                })
            {
                risks.push(p.id.clone());
            }
        }
        shuffle(&mut risks, &mut state);
        bottles.extend(risks.into_iter().take(3));
        for (form, mut cards) in [("potion", bottles), ("scroll", scrolls)] {
            let mut tints = TINTS;
            shuffle(&mut tints, &mut state);
            shuffle(&mut cards, &mut state);
            for (i, id) in cards.into_iter().enumerate() {
                // If a pack outgrows the palette, use a second band of color.
                let mut label = form.to_owned();
                let mut index = i;
                loop {
                    label.push('_');
                    label.push_str(tints[index % tints.len()].0);
                    if index < tints.len() {
                        break;
                    }
                    index = index / tints.len() - 1;
                }
                self.disguises.insert(id, label);
            }
        }
    }

    pub(super) fn mask_offer(&self, options: &mut [String]) {
        for id in options {
            if let Some(label) = self.disguises.get(id) {
                *id = label.clone();
            }
        }
    }

    pub(super) fn contents(&self, label: &str) -> Option<&Perk> {
        let (id, _) = self.disguises.iter().find(|(_, v)| v.as_str() == label)?;
        self.catalog.card(id)
    }

    fn item_view(&self, label: &str) -> Value {
        let mut words = label.split('_');
        let form = words.next().unwrap_or_default();
        let mut title = String::new();
        let mut color = "";
        for word in words {
            if let Some(&(_, name, hex)) = TINTS.iter().find(|t| t.0 == word) {
                title.push_str(name);
                color = hex;
            }
        }
        title.push_str(if form == "scroll" { "卷轴" } else { "药水" });
        let mut item = json!({
            "id":label, "form":form, "label":title, "title":title, "color":color,
            "identified":false, "description":"尚未鉴定。使用或掷出后，本趟就能认出它。"
        });
        if let Some(id) = self.identified.get(label)
            && let Some(perk) = self.catalog.card(id)
        {
            item["identified"] = json!(true);
            item["card"] = json!(id);
            item["title"] = json!(perk.title);
            item["description"] = json!(perk.description);
            item["school"] = json!(perk.school);
            item["effects"] = json!(perk.effects);
            item["throw_description"] = json!(splash(perk).1);
        }
        item
    }

    pub(super) fn mystery(&self) -> Value {
        if self.choice == "use" {
            self.item_view(&self.pending_perk)
        } else {
            Value::Null
        }
    }

    pub(super) fn journal(&self) -> Value {
        Value::Array(
            self.identified
                .keys()
                .map(|label| self.item_view(label))
                .collect(),
        )
    }

    pub(super) fn public_perks(&self, options: &[String]) -> Value {
        match self.choice.as_str() {
            "card" => Value::Array(
                options
                    .iter()
                    .filter_map(|id| {
                        if let Some(label) = self.disguises.get(id) {
                            Some(self.item_view(label))
                        } else if self.contents(id).is_some() {
                            Some(self.item_view(id))
                        } else {
                            self.catalog.card(id).map(|p| json!(p))
                        }
                    })
                    .collect(),
            ),
            "use" => {
                let use_title = if self.pending_perk.starts_with("scroll_") {
                    "读卷"
                } else {
                    "喝下"
                };
                let known = self
                    .identified
                    .get(&self.pending_perk)
                    .and_then(|id| self.catalog.card(id));
                json!([
                    {"id":"drink","title":use_title,"description":known.map_or("全队获得这件物品的效果，持续到本趟结束。可能有害。", |p| p.description.as_str())},
                    {"id":"throw","title":"投向敌人","description":known.map_or("下一场开战时，削弱最强的敌人并短暂照亮它。", |p| splash(p).1)}
                ])
            }
            _ => json!(self.perks(options)),
        }
    }
}

impl Game {
    pub(super) fn throw_bottles(&mut self) {
        // Keep the queue intact if this room has no enemy to target.
        let Some(target) = (self.seats..self.units.len())
            .filter(|&i| {
                let unit = &self.units[i];
                unit.role == "monster" && unit.alive() && !unit.passive && unit.visible()
            })
            .max_by_key(|&i| {
                let unit = &self.units[i];
                (unit.boss, unit.hp_max, unit.hp, std::cmp::Reverse(i))
            })
        else {
            return;
        };
        let Some(run) = self.data.expedition.as_deref_mut() else {
            return;
        };
        if run.thrown.is_empty() {
            return;
        }
        let thrown = std::mem::take(&mut run.thrown);
        let limit = run.settings.mark_limit;
        let mut duration = 2;
        for id in thrown {
            let Some(perk) = run.catalog.card(&id) else {
                continue;
            };
            let a = &mut self.units[target];
            // Bottles affect initiative, shields or marks. No direct HP change
            // can bypass a boss segment, even when several land together.
            let effect = splash(perk).0;
            match effect {
                "tar" => a.speed *= 0.75,
                "numb" if !a.boss => a.frozen = true,
                "mark" | "corrode" => {
                    let n = if effect == "corrode" {
                        a.shield = 0;
                        3
                    } else {
                        6
                    };
                    let mark = (a.status("mark") + n).min(limit - 1);
                    a.statuses.insert("mark".into(), mark);
                }
                "beacon" => {
                    duration = 4;
                    a.speed *= 0.85;
                }
                _ => {
                    let power = (a.status("attack_pct") - 25).max(-65);
                    a.statuses.insert("attack_pct".into(), power);
                }
            }
        }
        let point = self.units[target].feet();
        run.lights.push(Light {
            points: vec![point],
            rounds: duration,
            radius: run.settings.flare_radius,
        });
        self.effect("bottle", target, json!({"rounds":duration}));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_shuffles_every_letters_item_and_forgets_previous_identifications() {
        let pool = ExpeditionPool::load("mixed", &[]).unwrap();
        let draw = |seed| pool.draw(seed).unwrap().expedition.unwrap();
        let mut first = draw(9);
        let again = draw(9);
        assert_eq!(first.disguises, again.disguises);
        assert_ne!(first.disguises, draw(10).disguises);
        let labels = first
            .disguises
            .values()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(labels.len(), first.disguises.len());
        assert!(labels.iter().filter(|s| s.starts_with("potion_")).count() >= 7);
        assert!(labels.iter().filter(|s| s.starts_with("scroll_")).count() >= 7);
        let card = "letters_scroll_moth";
        let label = first.disguises[card].clone();
        first.identified.insert(label, card.into());
        assert_eq!(first.journal()[0]["card"], card);
        assert_eq!(again.journal(), json!([]));
        assert!(
            Data::expedition(9, "jungle", &[])
                .unwrap()
                .expedition
                .unwrap()
                .disguises
                .is_empty()
        );
    }
}
