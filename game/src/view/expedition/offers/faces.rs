use super::*;

/// The eight paintings can repeat. Always retain the public colour swatch
/// and the full colour name, including any second band of colour.
pub fn mystery_icon(v: &Value) -> String {
    let mut parts = id(&v["id"]).split('_');
    let form = if parts.next() == Some("scroll") {
        "scroll"
    } else {
        "potion"
    };
    let slot = match parts.next() {
        Some("ruby") => 0,
        Some("amber" | "coral") => 1,
        Some("gold") => 2,
        Some("jade" | "lime") => 3,
        Some("silver") => 4,
        Some("azure" | "indigo") => 5,
        Some("violet" | "ink") => 6,
        _ => 7,
    };
    format!("unknown/{form}_{slot}")
}

pub fn find_label(c: &Canvas, v: &Value) -> String {
    let mut parts = id(&v["id"]).split('_');
    let form = if parts.next() == Some("scroll") {
        "scroll"
    } else {
        "potion"
    };
    let colors = parts
        .map(|s| c.localized(&format!("xpo_tint_{s}"), "?"))
        .collect::<Vec<_>>();
    word(c, form).replace("{0}", &colors.join(" / "))
}

pub fn throw_tip(c: &Canvas, item: &Value) -> String {
    if item["identified"] != true {
        return word(c, "throw_tip");
    }
    let effect = match (id(&item["card"]), id(&item["school"])) {
        ("letters_potion_tar", _) | (_, "dig") => "tar",
        ("letters_potion_numb", _) | (_, "frost") => "numb",
        (_, "volley") => "mark",
        (_, "blast") => "corrode",
        (_, "flight") => "beacon",
        _ => "weaken",
    };
    word(c, &format!("throw_{effect}"))
}

fn pigment(item: &Value) -> Option<Ink> {
    let raw = id(&item["color"]).strip_prefix('#')?;
    (raw.len() == 6)
        .then(|| u32::from_str_radix(raw, 16).ok())
        .flatten()
}

fn event_icon(key: &str) -> &'static str {
    match key {
        "file_long" => "item/double",
        "file_cross" => "item/fork",
        "fan_in" => "relic/winch",
        "fan_out" => "relic/bellows",
        "full_plate" | "build_rail" => "status/shield",
        "take_spring" => "relic/coil",
        "pick_drill" => "boost/drill",
        "pick_lever" => "relic/chisel",
        "fine_ice" => "item/ice",
        "block_ice" => "status/frozen",
        "fold_wings" => "box/plane",
        "wrap_ballast" => "boost/rough_landing",
        "upper_drawer" => "item/heal",
        "lower_drawer" => "boost/medic",
        "long_stock" => "boost/strong",
        "short_stock" => "boost/quick",
        "pay_breath" => "box/stamina",
        "pay_health" => "box/heal",
        "build_ramp" => "boost/ricochet",
        "long_string" => "relic/firecrackers",
        "short_string" => "relic/shard_hammer",
        "fine_stamp" => "status/marked",
        "bold_stamp" => "item/damage",
        _ => "route/event",
    }
}

pub struct Face {
    pub name: String,
    pub tip: String,
    pub tag: String,
    pub icon: String,
    pub tint: Ink,
    pub school: String,
    pub swatch: Option<Ink>,
}

impl Face {
    fn new(name: String, tip: String, tag: String, icon: String, tint: Ink) -> Self {
        Self {
            name,
            tip,
            tag,
            icon,
            tint,
            school: String::new(),
            swatch: None,
        }
    }

    fn card(c: &Canvas, v: &Value, key: &str, data: &Value) -> Self {
        let disguised = matches!(id(&data["form"]), "potion" | "scroll");
        if disguised && data["identified"] != true {
            let mut face = Self::new(
                find_label(c, data),
                word(c, "unknown_tip"),
                word(c, "unknown"),
                mystery_icon(data),
                MINT,
            );
            face.swatch = pigment(data);
            return face;
        }
        let card = if disguised { id(&data["card"]) } else { key };
        let class = id(&data["school"]);
        let n = count(&v["school_counts"][class]);
        let extra = match id(&data["rarity"]) {
            "common" => word(c, "common"),
            "uncommon" => word(c, "uncommon"),
            "rare" => word(c, "rare"),
            _ => String::new(),
        };
        let mut tag = if disguised {
            find_label(c, data)
        } else {
            school(c, class)
        };
        if !extra.is_empty() {
            tag = format!("{tag}  ·  {extra}");
        }
        if n == 2 {
            tag = format!("{tag}  +  {}", word(c, "major"));
        }
        let icon = if disguised {
            mystery_icon(data)
        } else if class.is_empty() {
            "status/buff".into()
        } else {
            format!("school/{class}")
        };
        let mut face = Self::new(perk(c, card), tip(c, card), tag, icon, shade(class));
        face.school = class.to_owned();
        face.swatch = pigment(data);
        face
    }

    fn use_item(c: &Canvas, v: &Value, key: &str) -> Self {
        let item = &v["mystery"];
        let throwing = key == "throw";
        let scroll = item["form"] == "scroll";
        let known = item["identified"] == true;
        let action = if throwing {
            "throw"
        } else if scroll {
            "read"
        } else {
            "drink"
        };
        let effect = if throwing {
            throw_tip(c, item)
        } else if known {
            tip(c, id(&item["card"]))
        } else {
            word(c, "drink_tip")
        };
        let mut face = Self::new(
            word(c, action),
            effect,
            word(c, if throwing { "next_foe" } else { "team" }),
            if throwing {
                "signal/attack".into()
            } else {
                mystery_icon(item)
            },
            if throwing { ROSE } else { MINT },
        );
        if !throwing {
            face.swatch = pigment(item);
            if known {
                face.school = id(&item["school"]).to_string();
            }
        }
        face
    }

    fn elite(c: &Canvas, v: &Value, key: &str) -> Self {
        if key == "plain" {
            return Self::new(
                word(c, "elite_normal"),
                word(c, "elite_normal_tip"),
                word(c, "reward_normal"),
                hazard_icon(c, "route/elite_plain"),
                MINT,
            );
        }
        let code = id(&v["elite_curse"]);
        let (name, effect) = if c.words.contains_key(&format!("xp_curse_{code}")) {
            (
                c.word(&format!("xp_curse_{code}")),
                c.word(&format!("xp_curse_{code}_tip")),
            )
        } else {
            (word(c, "elite_hard"), word(c, "elite_hard_tip"))
        };
        let narrow = code == "narrow" || array(&v["curses"]).iter().any(|key| key == "narrow");
        let reward = if narrow {
            "reward_narrow"
        } else {
            "reward_hard"
        };
        Self::new(
            name,
            effect,
            word(c, reward),
            hazard_icon(c, "route/elite_gamble"),
            ROSE,
        )
    }

    pub fn for_choice(c: &Canvas, v: &Value, key: &str) -> Self {
        let data = array(&v["perks"])
            .iter()
            .find(|p| p["id"] == key)
            .unwrap_or(&Value::Null);
        match id(&v["choice"]) {
            "card" => Self::card(c, v, key, data),
            "use" => Self::use_item(c, v, key),
            "elite" => Self::elite(c, v, key),
            "rest" if key == "recover" => Self::new(
                word(c, "recover"),
                word(c, "recover_tip"),
                word(c, "now"),
                "box/heal".into(),
                MINT,
            ),
            "rest" => Self::new(
                word(c, "upgrade"),
                word(c, "upgrade_tip"),
                word(c, "run"),
                "boost/strong".into(),
                BRASS,
            ),
            "upgrade" => Self::new(
                c.word(key),
                word(c, &format!("upgrade_{key}")),
                word(c, "run"),
                item_icon(key),
                BRASS,
            ),
            "event" => Self::new(
                perk(c, key),
                tip(c, key),
                word(c, "event"),
                event_icon(key).into(),
                MINT,
            ),
            "relic" | "toll" => {
                let toll = v["choice"] == "toll";
                let risky = data["risky"] == true;
                let tag = if toll {
                    "surrender"
                } else if risky {
                    "risk"
                } else {
                    "relic"
                };
                Self::new(
                    perk(c, key),
                    tip(c, key),
                    word(c, tag),
                    format!("relic/{key}"),
                    if toll || risky { ROSE } else { BRASS },
                )
            }
            _ => Self::new(
                perk(c, key),
                tip(c, key),
                word(c, "team"),
                "route/event".into(),
                MINT,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn masked_items_have_no_school_rarity_or_hidden_description() {
        let _ = crate::tests::duel();
        let mut c = Canvas::new();
        let v = json!({
            "choice": "card",
            "perks": [{
                "id": "scroll_jade", "form": "scroll", "identified": false,
                "card": "private", "school": "frost", "rarity": "rare", "description": "private"
            }]
        });
        for lang in Language::ALL {
            c.change_language(lang);
            let face = Face::for_choice(&c, &v, "scroll_jade");
            assert!(face.school.is_empty());
            assert_eq!(face.tag, word(&c, "unknown"));
            assert_eq!(face.tip, word(&c, "unknown_tip"));
            assert_eq!(face.icon, "unknown/scroll_3");
            assert!(!face.name.contains("private"));
        }
    }

    #[test]
    fn public_choice_ids_distinguish_wagers_tolls_and_risky_prizes() {
        let _ = crate::tests::duel();
        let mut c = Canvas::new();
        for lang in Language::ALL {
            c.change_language(lang);
            let mut v = json!({"choice":"elite","elite_curse":"storm","curses":[]});
            let bet = Face::for_choice(&c, &v, "gamble");
            assert_eq!(bet.name, c.word("xp_curse_storm"));
            assert_eq!(bet.tip, c.word("xp_curse_storm_tip"));
            assert_eq!(bet.tag, word(&c, "reward_hard"));
            assert_eq!(bet.icon, "route/elite_gamble");
            assert_eq!(Face::for_choice(&c, &v, "plain").icon, "route/elite_plain");
            assert_eq!(
                Face::for_choice(&c, &v, "plain").tag,
                word(&c, "reward_normal")
            );
            v["curses"] = json!(["narrow"]);
            assert_eq!(
                Face::for_choice(&c, &v, "gamble").tag,
                word(&c, "reward_narrow")
            );
            let mut v = json!({"choice":"relic","perks":[{"id":"ballast","risky":true}]});
            assert_eq!(Face::for_choice(&c, &v, "ballast").tag, word(&c, "risk"));
            v["choice"] = json!("toll");
            let toll = Face::for_choice(&c, &v, "ballast");
            assert_eq!(toll.tag, word(&c, "surrender"));
            assert_eq!(toll.name, c.word("xp_perk_ballast"));
        }
    }
}
