use super::*;
use ddt_core::Game;

#[derive(Default)]
pub(super) struct Offer {
    actor: Option<(usize, usize)>,
    age: f32,
}

pub(super) fn effect(c: &Canvas, g: &Game, key: &str) -> String {
    let props = &g.r().boosts[key];
    let spec: &[(&str, f64)] = match key {
        "big_crater" => &[("crater", 100.)],
        "strong" => &[("damage", 100.)],
        "cheap_double" => &[("double_cost", -1.)],
        "endurance" => &[("stamina", 1.)],
        "quick" => &[("speed", 1.)],
        "extra_plane" => &[("planes", 1.)],
        "fast_plane" => &[("interval", -1.)],
        "medic" => &[("healing", 100.), ("heal_cost", -1.)],
        "sight" => &[("preview", 100.)],
        "steady" => &[("wind", -100.)],
        "padded" => &[("start_shield", 1.)],
        "opener" => &[("first_damage", 100.)],
        "lucky" => &[("box_period", 1.)],
        "ricochet" => &[("bounce", 1.)],
        "breather" => &[("skip_heal", 1.)],
        "light_feet" => &[("free_walk", 1.)],
        "mole" => &[("pit_guard", 100.)],
        "hunter" => &[("kill_early", 100.)],
        "drill" => &[("drill", 1.)],
        "sticky" => &[("hit_late", 100.)],
        "guardian" => &[("heal_shield", 1.)],
        "rough_landing" => &[("landing_damage", 1.)],
        "stubborn" => &[("hold_hp", 1.)],
        _ => &[],
    };
    let mut line = c
        .words
        .get(&format!("boost_{key}"))
        .cloned()
        .unwrap_or_else(|| c.word("boost_default"));
    for (j, (k, scale)) in spec.iter().enumerate() {
        let n = props.get(*k).copied().unwrap_or(0.) * scale;
        let amount = if n.fract().abs() > 1e-6 {
            format!("{n:.1}")
        } else {
            format!("{n:.0}")
        };
        line = line.replace(&format!("{{{j}}}"), &amount);
    }
    line
}
impl Offer {
    pub fn draw(&mut self, c: &mut Canvas, g: &Game, h: &Hud, dt: f32) {
        let key = (g.stage, g.current);
        if self.actor != Some(key) {
            self.actor = Some(key);
            self.age = 0.;
        }
        self.age += dt * h.speed.max(1) as f32;
        c.dim(162);
        c.panel("wood", 420, 38, 440, 81);
        let title = format!("{}   ·   {}", info::stage(c, g), c.word("boost"));
        c.centered(640, 57, 388, 28, 0xfff4cf, &title);
        let name = tags::name(c, h, g, g.current);
        let local = !h.watching && !h.replay && h.controllers[g.current].is_empty();
        let operator = h.operator(c, g.current);
        let progress = format!("{} {}/{}", c.word("chosen_count"), g.chosen.len(), g.seats);
        let line = format!(
            "{name} · {operator}   {}     {progress}",
            c.word("choose_for")
        );
        c.centered(640, 133, 1100, 21, 0xfff2ce, &line);
        if !g.map().hint.is_empty() {
            c.centered(640, 606, 1152, 16, 0xffefcb, &info::stage_hint(c, g));
        }
        let count = g.options.len() as i32;
        let spacing = 286.min(1180 / count.max(1));
        let width = spacing - 26;
        for (j, id) in g.options.iter().enumerate() {
            let center = 640 + (2 * j as i32 + 1 - count) * spacing / 2;
            if local {
                c.zone(center - width / 2, 176, width, 316, Hit::Row(j, 0));
            }
            let active = local && h.card == j;
            let z = ((self.age - j as f32 * 0.066) / 0.36).clamp(0., 1.);
            let z = z * z * (3. - 2. * z);
            let face = z >= 0.5;
            let turn = (z * std::f32::consts::PI).cos().abs();
            let w = (turn * width as f32).round() as i32;
            let y = 185 + (11. * (1. - z)) as i32 - if active { 7 } else { 0 };
            let x = center - w / 2;
            if active && face {
                c.round(x - 5, y - 5, w + 10, 310, 20, 0xffdb65);
            }
            c.panel_scaled(if face { "card" } else { "back" }, x, y, w, 300, width, 300);
            if !face {
                c.panel_scaled("seal", center - w / 5, y + 98, w * 2 / 5, 104, 104, 104);
                continue;
            }
            if turn > 0.78 {
                c.panel("coin", center - 62, y + 30, 124, 124);
                c.round(center - 54, y + 38, 108, 108, 54, 0x214543);
                c.icon(center - 66, y + 25, 132, &format!("boost/{id}"));
            }
            if turn < 0.96 {
                continue;
            }
            c.centered(center, y + 163, width - 34, 22, 0x492c26, &c.word(id));
            let text = effect(c, g, id);
            let (a, b) = c.pair(&text, width - 34, 17);
            let line = if b.is_empty() { 211 } else { 198 };
            c.centered(center, y + line, width - 34, 17, 0x62422d, a);
            if !b.is_empty() {
                c.centered(center, y + line + 21, width - 34, 17, 0x62422d, b);
            }
            if local && (!h.pad || h.card == j) {
                let key = if h.pad {
                    "A".into()
                } else {
                    h.key(8 + j.min(4))
                };
                c.key(center - (c.width(&key, 14) + 12).max(23) / 2, y + 248, &key);
            }
        }
        let span = 292;
        for i in 0..g.seats {
            let x = 640 + (2 * i as i32 - g.seats as i32) * span / 2;
            c.panel("slate", x + 6, 521, span - 12, 76);
            c.icon(x + 19, 528, 60, &battle::icon(g, h, i));
            c.words_fit(x + 86, 532, 140, 17, TEAM[i], &tags::name(c, h, g, i));
            if let Some(id) = g.chosen.get(i) {
                c.words_fit(x + 86, 558, 135, 16, 0xffecc1, &c.word(id));
                c.icon(x + 218, 538, 44, &format!("boost/{id}"));
            } else {
                c.text(
                    x + 86,
                    558,
                    16,
                    if i == g.current { GOLD } else { MUTED },
                    &c.word(if i == g.current { "current" } else { "waiting" }),
                );
            }
        }
        c.round(390, 640, 500, 41, 20, 0x13252b);
        let tip = if local {
            c.word("boost_tip")
                .replace("{0}", &format!("{} {}", h.key(0), h.key(1)))
        } else if h.replay {
            c.word("replay_choice")
        } else {
            c.word("auto_choice").replace("{0}", &operator)
        };
        c.centered(640, 647, 475, 17, 0xffecd1, &tip);
    }
}

#[test]
fn every_offered_boost_has_an_icon_and_a_resolved_description() {
    let g = crate::tests::duel();
    let client = crate::Client::new(g.r());
    let c = &client.canvas;
    for k in g.r().boosts.keys() {
        assert!(
            crate::voxel::assets()
                .join(format!("icons/boost/{k}.png"))
                .exists(),
            "{k}"
        );
        assert!(c.words.contains_key(k), "{k}");
        let message = effect(c, &g, k);
        assert_ne!(message, c.word("boost_default"), "{k}");
        assert!(!message.contains('{'), "{k} {message}");
        if k == "drill" {
            assert!(message.contains("0.5"))
        }
    }
}
