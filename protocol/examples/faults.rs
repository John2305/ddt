use ddt_core::*;
use ddt_protocol::*;
use serde_json::{Value, json};
use std::{
    env,
    io::{self, BufRead},
    thread,
    time::Duration,
};

fn faulty(mode: &str) {
    let mut bad = true;
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let v: Value = serde_json::from_str(&line).unwrap();
        match v["type"].as_str().unwrap() {
            "hello" => println!("{}", json!({"type":"ready","name":"Fixture","version":"1"})),
            "turn" if bad => {
                bad = false;
                match mode {
                    "killed" => {
                        #[cfg(windows)]
                        unsafe {
                            use windows_sys::Win32::System::Threading::*;
                            TerminateProcess(GetCurrentProcess(), 9);
                        }
                        std::process::exit(9)
                    }
                    "stalled" => thread::sleep(Duration::from_secs(10)),
                    _ => println!("not-json"),
                }
            }
            "turn" => {
                assert_eq!(v["error"], "bad_response");
                println!(
                    "{}",
                    json!({"type":"do","action":{"kind":"skip"},"turn_id":v["turn_id"],"step":v["step"]})
                )
            }
            _ => (),
        }
    }
}
fn main() -> Result<(), String> {
    if let Some(mode) = env::args().nth(1) {
        faulty(&mode);
        return Ok(());
    }
    for mode in ["killed", "stalled", "garbage"] {
        let bot = Bot {
            name: "Fixture".into(),
            command: env::current_exe().unwrap().to_string_lossy().into_owned(),
            dir: env::current_dir().unwrap(),
            author: String::new(),
            version: "1".into(),
            args: vec![mode.into()],
        };
        let mut data = Data::load("jungle")?;
        data.r.think_ms = 250;
        let mut s = Session::open(
            Game::new(data, true, 2, 1),
            1,
            "jungle",
            vec![Some(bot), None],
            false,
            mode.into(),
        )?;
        assert_eq!(s.failures, 0);
        while s.game.current == 0 {
            s.poll(true, 20000)?;
        }
        assert_eq!(s.failures, usize::from(mode == "killed"));
        assert_eq!(s.game.stats[0].timeouts, usize::from(mode == "stalled"));
        s.submit(Input::play(Action::Skip))?;
        assert_eq!(s.game.turn, 3);
        println!("{mode}: next seat acted, turn 3 reached")
    }
    Ok(())
}
