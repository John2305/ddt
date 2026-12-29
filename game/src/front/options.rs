use super::*;
use bevy::input::keyboard::KeyCode::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const DEFAULTS: [KeyCode; 17] = [
    ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Space, KeyF, KeyP, Tab, Digit1, Digit2, Digit3,
    Digit4, Digit5, KeyZ, KeyX, KeyC, KeyV,
];
pub const COMMANDS: [&str; 17] = [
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
pub struct Bindings(pub [KeyCode; 17]);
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
        if watching {
            for key in [Digit1, Digit2, Digit4] {
                if raw.just_pressed(key) {
                    k.press(key)
                }
            }
        }
        k
    }
}

#[derive(Clone)]
pub struct Preferences {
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
        json!({"volume":self.volume,"fullscreen":self.full,"quality":self.quality,"shake":self.shake,
         "pace":self.pace,"friendly_ice":self.friendly_ice,"keys":self.keys.0.map(|k|format!("{k:?}")),"records":self.scores})
    }
    pub fn read(&mut self, v: &Value) {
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
        h.volume = self.volume.map(|v| v as f32 / 100.);
        h.bindings = self.keys;
        canvas.lens.speed = [0.68, 1., 1.45][self.pace];
        canvas.lens.shake = self.shake;
    }
}

const LOCAL: &str = "ddt.local.json";
impl Client {
    pub fn restore_settings(&mut self) {
        self.menu.local = true;
        if let Ok(s) = std::fs::read_to_string(LOCAL) {
            match serde_json::from_str(&s) {
                Ok(v) => self.menu.prefs.read(&v),
                Err(e) => {
                    // Leave an unreadable file intact until it has been repaired.
                    self.menu.local = false;
                    self.error = Some(format!("{LOCAL}  {e}"));
                }
            }
        }
        self.menu.prefs.apply(&mut self.h, &mut self.canvas);
    }
    pub fn keep_settings(&self) -> Result<(), String> {
        if self.menu.local {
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
