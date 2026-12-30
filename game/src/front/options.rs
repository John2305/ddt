use super::*;
use bevy::input::keyboard::KeyCode::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const DEFAULTS: [KeyCode; 22] = [
    ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Space, KeyF, KeyP, Tab, Digit1, Digit2, Digit3,
    Digit4, Digit5, KeyZ, KeyX, KeyC, KeyV, KeyL, KeyI, ShiftLeft, KeyH, KeyG,
];
pub const COMMANDS: [&str; 22] = [
    "walk_left",
    "walk_right",
    "aim_higher",
    "aim_lower",
    "fire",
    "plane",
    "skip",
    "hints",
    "double",
    "fork",
    "damage",
    "ice",
    "heal",
    "help",
    "attack",
    "box",
    "wait",
    "xp_flare",
    "xp_journal",
    "xp_hurry",
    "xp_hand",
    "xp_paint",
];
const LEGAL: &[KeyCode] = &[
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Space,
    Tab,
    Backspace,
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    BracketLeft,
    BracketRight,
    Comma,
    Period,
    Minus,
    Equal,
    Slash,
    Semicolon,
    Quote,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
];
pub fn label(code: KeyCode) -> String {
    match code {
        ArrowLeft => "←",
        ArrowRight => "→",
        ArrowUp => "↑",
        ArrowDown => "↓",
        ShiftLeft => "LShift",
        ShiftRight => "RShift",
        ControlLeft => "LCtrl",
        ControlRight => "RCtrl",
        BracketLeft => "[",
        BracketRight => "]",
        Comma => ",",
        Period => ".",
        Minus => "-",
        Equal => "=",
        Slash => "/",
        Semicolon => ";",
        Quote => "'",
        Backspace => "Bksp",
        PageDown => "PgDn",
        PageUp => "PgUp",
        _ => {
            return format!("{code:?}")
                .replace("Key", "")
                .replace("Digit", "")
                .replace("Numpad", "N");
        }
    }
    .into()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bindings(pub [KeyCode; 22]);
impl Default for Bindings {
    fn default() -> Self {
        Self(DEFAULTS)
    }
}
impl Bindings {
    pub fn set(&mut self, index: usize, key: KeyCode) -> bool {
        if index >= self.0.len() || !LEGAL.contains(&key) {
            return false;
        }
        if let Some(other) = self.0.iter().position(|k| *k == key) {
            self.0.swap(index, other);
        } else {
            self.0[index] = key;
        }
        true
    }
    pub fn key(&self, index: usize) -> String {
        label(self.0[index])
    }
    pub fn map(&self, raw: &ButtonInput<KeyCode>, watching: bool) -> ButtonInput<KeyCode> {
        // Reconstruct both edges, including a press and release during one frame.
        let mut k = ButtonInput::default();
        for (&physical, &logical) in self
            .0
            .iter()
            .zip(DEFAULTS.iter())
            .chain([Escape, Enter, F5].iter().map(|key| (key, key)))
        {
            if watching && matches!(logical, Digit1 | Digit2 | Digit3 | Digit4 | Digit5) {
                continue;
            }
            if raw.pressed(physical) || raw.just_pressed(physical) || raw.just_released(physical) {
                k.press(logical);
                if !raw.just_pressed(physical) {
                    k.clear_just_pressed(logical);
                }
                if raw.just_released(physical) && !raw.pressed(physical) {
                    k.release(logical);
                }
            }
        }
        if self.0[19] == ShiftLeft && !self.0.contains(&ShiftRight) && raw.pressed(ShiftRight) {
            k.press(ShiftLeft);
        }
        if watching {
            for key in [Digit1, Digit2, Digit4] {
                // A number assigned to another live action belongs to that
                // action. It must never signal and change speed at once.
                let occupied = self
                    .0
                    .iter()
                    .position(|v| *v == key)
                    .is_some_and(|i| !(8..=12).contains(&i));
                if !occupied && raw.just_pressed(key) {
                    k.press(key)
                }
            }
        }
        k
    }
}

#[derive(Clone)]
pub struct Preferences {
    pub language: Language,
    pub read_only: bool,
    original: serde_json::Map<String, Value>,
    pub volume: [i32; 3],
    pub full: bool,
    pub quality: u8,
    pub shake: bool,
    pub pace: usize,
    pub friendly_ice: bool,
    pub keys: Bindings,
    pub scores: BTreeMap<String, (usize, u64)>,
}
impl Preferences {
    pub fn defaults(r: &Rules) -> Self {
        Self {
            language: Language::Zh,
            read_only: false,
            original: Default::default(),
            volume: [84, 56, 87],
            full: true,
            quality: 2,
            shake: true,
            pace: 1,
            friendly_ice: r.friendly_ice,
            keys: Bindings::default(),
            scores: BTreeMap::new(),
        }
    }
    pub fn score(&mut self, id: &str, clears: usize, turn: u64) -> bool {
        if clears == 0 {
            return false;
        }
        let best = self.scores.get(id).copied();
        if best.is_none_or(|(a, b)| clears > a || clears == a && turn < b) {
            self.scores.insert(id.into(), (clears, turn));
            true
        } else {
            false
        }
    }
    pub fn export(&self) -> Value {
        let mut changed = json!({"language":self.language.code(),"volume":self.volume,"fullscreen":self.full,"quality":self.quality,"shake":self.shake,
         "pace":self.pace,"friendly_ice":self.friendly_ice,"keys":self.keys.0.map(|k|format!("{k:?}")),"records":self.scores});
        if let Some(fields) = changed.as_object_mut() {
            for (k, v) in &self.original {
                fields.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        changed
    }
    pub fn read(&mut self, v: &Value) {
        self.original = v.as_object().cloned().unwrap_or_default();
        if let Some(language) = v["language"].as_str().and_then(Language::parse) {
            self.language = language;
        }
        for (i, vol) in self.volume.iter_mut().enumerate() {
            if let Some(n) = v["volume"][i].as_i64() {
                *vol = n.clamp(0, 100) as i32;
            }
        }
        self.full = v["fullscreen"].as_bool().unwrap_or(self.full);
        self.shake = v["shake"].as_bool().unwrap_or(self.shake);
        self.quality = v["quality"].as_u64().unwrap_or(self.quality as u64).min(2) as u8;
        self.pace = v["pace"].as_u64().unwrap_or(self.pace as u64).min(2) as usize;
        self.friendly_ice = v["friendly_ice"].as_bool().unwrap_or(self.friendly_ice);
        for i in 0..DEFAULTS.len() {
            if let Some(name) = v["keys"][i].as_str()
                && let Some(&key) = LEGAL.iter().find(|key| format!("{key:?}") == name)
            {
                self.keys.set(i, key);
            }
        }
        if let Ok(records) = serde_json::from_value(v["records"].clone()) {
            self.scores = records;
        }
    }
    pub fn apply(&self, h: &mut Hud, canvas: &mut Canvas) {
        canvas.change_language(self.language);
        h.volume = self.volume.map(|v| v as f32 / 100.);
        h.bindings = self.keys;
        canvas.lens.speed = [0.68, 1., 1.45][self.pace];
        canvas.lens.shake = self.shake;
    }
}

const LOCAL: &str = "ddt.local.json";
impl Client {
    pub fn restore_settings(&mut self) {
        self.restore_data(std::fs::read(LOCAL));
    }
    fn restore_data(&mut self, file: std::io::Result<Vec<u8>>) {
        self.menu.local = true;
        self.menu.prefs.language = Language::system();
        let parsed = match file {
            Ok(bytes) => {
                let data = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
                serde_json::from_slice::<serde_json::Map<String, Value>>(data)
                    .map(|v| Some(Value::Object(v)))
                    .map_err(|e| e.to_string())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
        };
        // An unreadable settings file must never be overwritten. Match
        // recording remains independent and can still use the replay folder.
        self.menu.prefs.read_only = parsed.is_err();
        match parsed {
            Ok(Some(v)) => self.menu.prefs.read(&v),
            Ok(None) => (),
            Err(e) => self.error = Some(format!("{LOCAL}  {e}")),
        }
        self.menu.prefs.apply(&mut self.h, &mut self.canvas);
    }
    pub fn keep_settings(&self) -> Result<(), String> {
        if self.menu.local && !self.menu.prefs.read_only {
            let data =
                serde_json::to_vec_pretty(&self.menu.prefs.export()).map_err(|e| e.to_string())?;
            let path = format!("{LOCAL}.writing");
            std::fs::write(&path, data)
                .and_then(|_| std::fs::rename(&path, LOCAL))
                .map_err(|e| format!("{LOCAL}  {e}"))?;
        }
        Ok(())
    }
}

#[test]
fn damaged_settings_are_read_only_and_recording_stays_enabled() {
    let g = crate::tests::duel();
    let mut client = Client::new(g.r());
    for file in [
        Ok(vec![255, 254]),
        Ok(b"{broken".to_vec()),
        Ok(b"null".to_vec()),
        Err(std::io::ErrorKind::PermissionDenied.into()),
    ] {
        client.restore_data(file);
        assert!(client.menu.local && client.menu.prefs.read_only);
        assert!(client.error.take().unwrap().starts_with(LOCAL));
    }
    client.restore_data(Err(std::io::ErrorKind::NotFound.into()));
    assert!(!client.menu.prefs.read_only);
    assert!(client.error.is_none());
    let bytes = b"\xef\xbb\xbf{\"language\":\"ja\",\"extra\":8}";
    client.restore_data(Ok(bytes.to_vec()));
    assert!(!client.menu.prefs.read_only);
    assert_eq!(client.menu.prefs.language, Language::Ja);
    client.menu.prefs.language = Language::En;
    let saved = client.menu.prefs.export();
    assert_eq!(saved["language"], "en");
    assert_eq!(saved["extra"], 8);
}
