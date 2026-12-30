use std::collections::BTreeMap;

pub const HELP: &str = "\
Usage: ddt-runner [OPTIONS]
       ddt-runner [--mode dungeon|duel|expedition] --list
       ddt-runner --replay FILE

  --mode MODE                 dungeon (default), duel or expedition
  --theme ID                  Expedition theme (default: letters)
  --curses IDS                Comma-separated expedition modifiers
  --dungeon ID [--stage N]    Select a dungeon and optionally one stage (first: 1)
  --difficulty normal|hard    Dungeon difficulty (default: normal)
  --map ID|random             Duel arena (default: mound)
  --swap on|off               Pair duels with seats reversed (default: on)
  --seats NAMES               Comma-separated bots (duel: 2, other modes: 1 to 3)
  --friendly-ice on|off       Override ice effects on allies
  --ignore TACTIC             Disable one Basic tactic (see docs/monsters.md)
  --seed N --games N --jobs N Starting seed, games and workers (default: 1 each)
  --summary on|off            Suppress per-game output when on (default: off)
  --list                      List dungeons, duel maps or expedition options
  --replay FILE               Verify a recorded game
  -h, --help                  Show this message without starting a game

Examples:
  ddt-runner --mode duel --map mound --seats Basic,Basic --games 2
  ddt-runner --mode expedition --theme letters --curses storm,blind
  ddt-runner --dungeon jungle --stage 1 --seats Basic,Basic,Basic
Find bot names in bots/*/bot.toml. --games counts individual games.
With --swap on, two consecutive duels share a seed. --games 1 plays just once.
Duel winner: current seat 0 or 1, or 2 for a draw. A -swap game reverses seats.
Duel wins: [first named bot, second named bot, draws] in the original --seats order.
Dungeon and expedition wins: [party, monsters, unused]. Player rates are team rates.
Repeat runs append -1, -2, ... to occupied replay names. Use --summary off for paths.
--jobs is capped at the available CPU count.";

pub type Args<'a> = BTreeMap<&'a str, &'a str>;

/// Check every token before reading configuration, starting bots or opening files.
pub fn parse(args: &[String]) -> Result<Args<'_>, String> {
    let mut parsed = Args::new();
    let mut tokens = args.iter().map(String::as_str);
    while let Some(raw) = tokens.next() {
        let key = if raw == "-h" { "--help" } else { raw };
        if parsed.contains_key(key) {
            return Err(format!("duplicate argument {key}"));
        }
        let value = match key {
            "--help" | "--list" => "",
            "--rank" => {
                return Err("unsupported --rank, choose expedition modifiers with --curses".into());
            }
            "--replay" | "--mode" | "--dungeon" | "--stage" | "--difficulty" | "--map"
            | "--swap" | "--seats" | "--friendly-ice" | "--ignore" | "--seed" | "--games"
            | "--jobs" | "--summary" | "--curses" | "--theme" => tokens
                .next()
                .filter(|v| {
                    !v.trim().is_empty()
                        && (!v.starts_with('-')
                            || (key == "--replay" && !v.starts_with("--") && *v != "-h"))
                })
                .ok_or_else(|| format!("missing value for {key}"))?,
            _ => return Err(format!("unknown argument {key:?}")),
        };
        parsed.insert(key, value);
    }
    if parsed.contains_key("--replay") && parsed.len() != 1 {
        return Err("use --replay FILE without other arguments".into());
    }
    if parsed.contains_key("--list")
        && let Some(key) = parsed.keys().find(|&&k| !matches!(k, "--list" | "--mode"))
    {
        return Err(format!("--list cannot be combined with {key}"));
    }
    let mode = parsed.get("--mode").copied().unwrap_or("dungeon");
    match mode {
        "duel" => {
            for key in ["--dungeon", "--stage", "--difficulty"] {
                if parsed.contains_key(key) {
                    return Err(format!("{key} requires --mode dungeon"));
                }
            }
        }
        "dungeon" => {
            for key in ["--map", "--swap"] {
                if parsed.contains_key(key) {
                    return Err(format!("{key} requires --mode duel"));
                }
            }
        }
        "expedition" => {
            for key in ["--swap", "--map", "--stage", "--dungeon", "--difficulty"] {
                if parsed.contains_key(key) {
                    return Err(format!("{key} cannot be used with --mode expedition"));
                }
            }
        }
        _ => {
            return Err(format!(
                "--mode expects dungeon, duel or expedition, got {mode:?}"
            ));
        }
    }
    if mode != "expedition" {
        for key in ["--theme", "--curses"] {
            if parsed.contains_key(key) {
                return Err(format!("{key} requires --mode expedition"));
            }
        }
    }
    if let Some(&value) = parsed.get("--curses")
        && value.split(',').any(|id| id.trim().is_empty())
    {
        return Err("--curses requires comma-separated IDs".into());
    }
    if let Some(&value) = parsed.get("--difficulty")
        && !matches!(value, "normal" | "hard")
    {
        return Err(format!(
            "--difficulty expects normal or hard, got {value:?}"
        ));
    }
    for key in ["--summary", "--swap", "--friendly-ice"] {
        if let Some(&value) = parsed.get(key)
            && !matches!(value, "on" | "off")
        {
            return Err(format!("{key} expects on or off, got {value:?}"));
        }
    }
    for key in ["--stage", "--games", "--jobs"] {
        if let Some(value) = parsed.get(key)
            && !matches!(value.parse::<usize>(), Ok(n) if n > 0)
        {
            return Err(format!("{key} expects a positive integer, got {value:?}"));
        }
    }
    if let Some(seed) = parsed.get("--seed")
        && seed.parse::<u64>().is_err()
    {
        return Err(format!("--seed expects an unsigned integer, got {seed:?}"));
    }
    Ok(parsed)
}

/// Worker processes are CPU-bound. Keep the requested match count and stride
/// in sync when the host has fewer execution slots than requested.
pub fn workers(requested: usize, rounds: usize) -> usize {
    let active = requested.min(rounds);
    let capacity = std::thread::available_parallelism().map_or(1, usize::from);
    if active > capacity {
        eprintln!("--jobs {requested}: using {capacity} workers (available CPU count)");
    }
    active.min(capacity)
}

#[test]
fn worker_count_never_exceeds_work_or_available_cpus() {
    assert_eq!(workers(usize::MAX, 1), 1);
    let capacity = std::thread::available_parallelism().map_or(1, usize::from);
    assert_eq!(workers(usize::MAX, usize::MAX), capacity);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str) -> Result<(), String> {
        let args: Vec<_> = text.split_whitespace().map(str::to_owned).collect();
        parse(&args).map(|_| ())
    }

    #[test]
    fn rejects_stray_flags_values_and_duplicates() {
        for (text, needle) in [
            ("--mapp steps", "--mapp"),
            ("--seed", "--seed"),
            ("--jobs --help", "--jobs"),
            ("--seed 7 8", "8"),
            ("--seed 1 --seed 2", "duplicate"),
            ("--help --typo", "--typo"),
            ("--replay some.json --help", "--replay"),
            ("--replay -h", "--replay"),
            ("--mode mistake --help", "--mode"),
            ("-x", "-x"),
            ("--list --mode", "--mode"),
            ("--list --seed 2", "--seed"),
            ("--stage 0", "--stage"),
            ("--swap off", "--mode duel"),
            ("--mode duel --swap of", "--swap"),
            ("--mode duel --dungeon jungle", "--dungeon"),
            ("--mode duel --stage 1", "--stage"),
            ("--summary yes", "--summary"),
            ("--replay a --mode duel", "--replay"),
            ("--games 0", "--games"),
            ("--jobs zero", "--jobs"),
            ("--difficulty lost", "--difficulty"),
            ("--mode expedition --swap on", "--swap"),
            ("--mode expedition --them letters", "--them"),
            ("--mode expedition --rank 1", "--curses"),
            ("--theme letters", "--mode expedition"),
            ("--mode duel --curses storm", "--mode expedition"),
        ] {
            let error = check(text).unwrap_err();
            assert!(error.contains(needle), "{text}: {error}");
        }
        assert!(parse(&["--seed".into(), "  ".into()]).is_err());
    }

    #[test]
    fn accepts_documented_forms() {
        for text in [
            "",
            "-h",
            "--help",
            "--list",
            "--mode duel --list",
            "--mode expedition --list",
            "--mode expedition --theme letters --curses storm,blind",
            "--mode duel --map random --swap off --games 2 --jobs 2 --seed 0",
            "--dungeon jungle --difficulty hard --stage 2 --seats Arc,Basic --ignore rescue",
            "--mode dungeon --friendly-ice on --summary off",
            "--replay original.json",
            "--replay -round.json",
        ] {
            check(text).unwrap();
        }
        assert!(parse(&["-h".into()]).unwrap().contains_key("--help"));
        assert!(parse(&["--replay".into(), "replay folder/round 1.json".into()]).is_ok());
    }
}
