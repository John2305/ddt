use crate::*;

fn room(n: usize) -> Game {
    let mut data = Data::load("harbor").unwrap();
    data.isolate(n).unwrap();
    data.r.box_limit = 0;
    let mut g = Game::new(data, false, 3, 127);
    while g.selecting() {
        g.options = vec!["sight".into()];
        g.choose(0).unwrap();
    }
    for u in &mut g.units[g.seats..] {
        u.due = 10000.;
    }
    g
}

fn find(g: &Game, kind: &str) -> usize {
    g.units.iter().position(|u| u.kind == kind).unwrap()
}

fn hit(g: &mut Game, targets: &[usize]) {
    for &i in targets {
        g.hurt(i, 100., g.units[i].feet());
    }
    g.end_activation(g.current);
}

fn note(g: &Game, baton: usize) -> usize {
    let next = g.units[baton].status("next_pitch");
    g.units
        .iter()
        .position(|u| u.status("pitch") == next)
        .unwrap()
}

#[test]
fn six_impacts_trigger_one_contact_but_heal_and_ice_trigger_none() {
    for n in [1, 2] {
        let mut g = room(n);
        let key = if n == 1 { "ballast_drop" } else { "shell_ring" };
        for item in [&["heal"][..], &["ice"], &["double", "fork"]] {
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
            for &id in item {
                g.act(&Action::Item { id: id.into() }).unwrap();
            }
            g.act(&Action::Shoot {
                facing: Facing::Right,
                angle: 6,
                power: 75,
            })
            .unwrap();
            let count = |key: &str| g.events.iter().filter(|e| e["kind"] == key).count();
            assert_eq!(count("impact"), if item.len() == 2 { 6 } else { 1 });
            assert_eq!(count(key), usize::from(item.len() == 2));
            assert_eq!(g.units[g.seats].hp, 1);
        }
    }
}

#[test]
fn a_wave_hits_both_guards_then_switches_the_light_side() {
    let mut g = room(1);
    let a = find(&g, "tide_pan");
    let b = a + 1;
    let x = find(&g, "brass_crab");
    let y = find(&g, "balloon_ray");
    let damage = g.data.monsters["tide_pan"].traits[0].damage as i32;
    hit(&mut g, &[b, a]);
    assert_eq!(g.units[b].status("ballast"), 4);
    hit(&mut g, &[b]);
    assert_eq!(g.units[b].status("ballast"), 4);
    hit(&mut g, &[a, a, b]);
    hit(&mut g, &[a]);
    assert_eq!(g.units[a].status("ballast"), 3);
    assert_eq!(g.units[x].hp, g.units[x].hp_max);
    hit(&mut g, &[a]);
    assert_eq!(g.units[b].status("light_pan"), 1);
    assert_eq!(g.units[a].status("light_pan"), 0);
    for j in [x, y] {
        assert_eq!(g.units[j].hp, g.units[j].hp_max - damage);
    }
    assert_eq!(g.stats[g.current].damage, damage * 2);
}

#[test]
fn wrong_notes_reset_a_phrase_but_misses_and_landings_do_not() {
    let mut g = room(2);
    let j = find(&g, "baton");
    let melody = g.units[j].value("melody");
    let first = note(&g, j);
    let bell = &g.data.monsters["bell_shell"].traits[0];
    let damage = bell.damage as i32;
    let bonus = (bell.damage * bell.scale) as i32;
    hit(&mut g, &[first, first]);
    assert_eq!(g.units[j].status("beat"), 1);
    hit(&mut g, &[]);
    g.motion.plane = true;
    hit(&mut g, &[first]);
    g.motion.plane = false;
    assert_eq!(g.units[j].status("beat"), 1);
    hit(&mut g, &[first]);
    assert_eq!(g.units[j].status("beat"), 0);
    assert_eq!(g.units[j].value("melody"), melody);
    assert_eq!(g.units[j].hp, g.units[j].hp_max - damage);
    for divisor in [100, 10, 1] {
        let i = note(&g, j);
        assert_eq!(g.units[i].status("pitch"), melody / divisor % 10);
        hit(&mut g, &[i]);
    }
    assert_ne!(g.units[j].value("melody"), melody);
    assert_eq!(g.units[j].hp, g.units[j].hp_max - 4 * damage - bonus);
    assert_eq!(g.counts["shell_phrase"], 1);
    assert_eq!(g.counts["shell_error"], 1);
}

#[test]
fn walking_across_the_light_changes_both_the_preview_and_the_shot() {
    let mut g = room(3);
    let lamp = find(&g, "harbor_lamp");
    let whale = find(&g, "fog_whale");
    let edge = g.units[lamp].x + g.units[lamp].value("reach") as f64 / 1000.;
    let i = g.current;
    g.units[i].x = edge;
    g.intents();
    assert_eq!(g.units[i].status("lamplight"), 1);
    assert!(!g.units[whale].shadows.contains(&g.units[i].feet()));
    let before = g.units[whale].hp;
    g.hurt(whale, 100., g.units[whale].feet());
    assert_eq!(g.units[whale].hp, before - 100);
    g.act(&Action::Walk { dx: 0.5 }).unwrap();
    assert_eq!(g.units[i].status("mist"), 1);
    assert!(g.units[whale].shadows.contains(&g.units[i].feet()));
    g.hurt(whale, 100., g.units[whale].feet());
    assert!(before - g.units[whale].hp < 120);
    assert!(g.units[lamp].scenery());
}

#[test]
fn breath_resolves_before_the_switch_then_the_tail_sweeps_everyone() {
    let mut g = room(3);
    let lamp = find(&g, "harbor_lamp");
    let whale = find(&g, "fog_whale");
    g.units[whale].hp = g.units[whale].hp_max / 2 + 1;
    g.current = 0;
    g.hurt(whale, 100., g.units[whale].feet());
    assert_eq!(g.units[whale].status("rage"), 1);
    g.units[2].x = g.units[lamp + 1].x;
    g.current = whale;
    g.intents();
    assert_eq!(g.units[whale].shadows, vec![g.units[2].feet()]);
    let damage = g.units[whale].next_value;
    let hp = g.units[2].hp;
    g.start_action();
    g.monster_turn();
    assert_eq!(g.units[2].hp, hp - damage);
    assert_eq!(g.units[0].hp, g.units[0].hp_max);
    assert_eq!(g.units[2].status("lamplight"), 1);
    assert_eq!(g.units[lamp].status("lit"), 0);
    assert_eq!(g.units[lamp + 1].status("lit"), 1);
    g.intents();
    assert_eq!(g.units[whale].shadows.len(), 3);
    let tail = g.units[whale].next_value;
    g.start_action();
    g.monster_turn();
    assert_eq!(g.units[0].hp, g.units[0].hp_max - tail);
    assert_eq!(g.units[2].hp, hp - damage - tail);
    assert!(!g.counts.contains_key("unwarned"));
}
