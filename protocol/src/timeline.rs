use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
struct Playback {
    units: BTreeMap<String, (Point, i32)>,
    cells: Vec<u8>,
    width: usize,
    events: usize,
}
impl Playback {
    fn update(&mut self, g: &Game) {
        let mut tick = 0;
        let mut paths = BTreeMap::new();
        for e in &g.events {
            self.events += 1;
            let now = e["tick"].as_u64().unwrap() as usize;
            assert!(now >= tick && now <= g.tick);
            tick = now;
            assert!(e.get("source").is_some() && e.get("target").is_some());
            let p: Point = serde_json::from_value(e["at"].clone()).unwrap();
            let target = e["target"].as_str().unwrap_or("");
            let hp = || e["hp"].as_i64().unwrap() as i32;
            let shot = || e["shot"].as_u64().unwrap() as usize;
            match e["kind"].as_str().unwrap() {
                "stage" => {
                    self.units.clear();
                    let map: Terrain = serde_json::from_value(e["terrain"].clone()).unwrap();
                    self.width = map.width;
                    self.cells = map.decode().tiles;
                }
                "spawn" | "revive" => {
                    self.units.insert(target.into(), (p, hp()));
                }
                "damage" | "heal" | "down" | "escape" | "survive" => {
                    self.units.get_mut(target).unwrap().1 = hp()
                }
                "walk" | "float" | "push" | "jump" | "fall" | "touchdown" | "land" | "teleport" => {
                    self.units.get_mut(target).unwrap().0 = p
                }
                "dig" | "fill" => {
                    for cell in e["cells"].as_array().unwrap() {
                        let [x, y, before, after]: [usize; 4] =
                            serde_json::from_value(cell.clone()).unwrap();
                        let t = &mut self.cells[y * self.width + x];
                        assert_eq!(*t, before as u8);
                        *t = after as u8;
                    }
                }
                "fire" | "takeoff" => {
                    paths.insert(shot(), (tick, vec![p]));
                }
                "flight" => {
                    let (start, line) = paths.get_mut(&shot()).unwrap();
                    assert_eq!(tick, *start + line.len());
                    line.push(p);
                }
                _ => (),
            }
        }
        assert_eq!(paths.len(), g.motion.paths.len());
        for (n, path) in g.motion.paths.iter().enumerate() {
            assert_eq!(paths[&n].1, path.points);
        }
        assert_eq!(self.units.len(), g.units.len());
        for u in &g.units {
            assert_eq!(
                self.units[&u.id],
                (u.feet(), u.hp),
                "turn {} {}",
                g.turn,
                u.id
            )
        }
        assert!(self.cells == g.ground.tiles);
    }
}

// Run after generating seeds 1..=100 in each mode. Read only the tape,
// then compare an independent event consumer at every action boundary.
#[test]
#[ignore = "requires runner replays in the working directory"]
fn play_200_tapes() {
    let mut actions = 0;
    let mut events = 0;
    for mode in ["duel", "dungeon"] {
        for seed in 1..=100 {
            let tape = Tape::load(&format!("replays/{mode}-{seed}.json")).unwrap();
            let mut g = tape.start().unwrap();
            let mut index = 1;
            let mut view = Playback::default();
            view.update(&g);
            while g.result.is_none() {
                tape.next(&mut g, &mut index).unwrap();
                actions += 1;
                view.update(&g);
            }
            assert_eq!(index, tape.actions.len());
            events += view.events;
        }
    }
    println!("200 tapes, {actions} actions, {events} events");
}

#[test]
fn staggered_fork() {
    let mut g = Game::new(Data::load("jungle").unwrap(), true, 2, 2);
    let mut view = Playback::default();
    view.update(&g);
    for id in ["double", "fork"] {
        g.act(&Action::Item { id: id.into() }).unwrap();
        view.update(&g);
    }
    g.act(&Action::Shoot {
        angle: 9,
        power: 86,
        facing: Facing::Right,
    })
    .unwrap();
    view.update(&g);
    let shots = g
        .events
        .iter()
        .filter(|e| e["kind"] == "fire")
        .map(|e| e["tick"].as_u64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(shots, [0, 0, 0, 42, 42, 42]);
}
#[test]
fn interrupted_fall_and_terrain() {
    let mut g = Game::new(Data::load("jungle").unwrap(), true, 2, 12);
    let mut view = Playback::default();
    view.update(&g);
    g.act(&Action::Item { id: "fork".into() }).unwrap();
    g.act(&Action::Shoot {
        angle: 0,
        power: 1,
        facing: Facing::Right,
    })
    .unwrap();
    view.update(&g);
    let mut last = None;
    for e in g
        .events
        .iter()
        .filter(|e| e["kind"] == "fall" && e["target"] == "p0")
    {
        if let Some(prev) = last {
            assert_eq!(e["from"], prev);
        }
        last = Some(e["at"].clone());
    }
    assert!(last.is_some());
    g.act(&Action::Item {
        id: "damage".into(),
    })
    .unwrap();
    g.fill_soil([6., 4.], 0.5);
    g.push(1, 0.5);
    view.update(&g);
}
