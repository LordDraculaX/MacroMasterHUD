//! Shared application state, settings, and hotkey conventions mirroring
//! `MacroMasterHUD.ps1` so Windows and Linux behave consistently.

use macro_schema::EventKind;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Macro,
    Clicker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Idle,
    Recording,
    Playing,
    Paused,
    Clicking,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LoopMode {
    #[default]
    Infinite,
    Count,
    OnePass,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClickOrder {
    #[default]
    Simultaneous,
    InSequence,
}

/// A clicker target: Windows virtual key or mouse action.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum Target {
    Key(u8),
    Mouse(u16), // EventKind as u16 (1..=6)
}

impl Target {
    pub fn label(&self) -> String {
        match self {
            Target::Key(vk) => keysym_label(*vk),
            Target::Mouse(kind) => match *kind {
                1 => "LEFT CLICK".into(),
                2 => "RIGHT CLICK".into(),
                3 => "MIDDLE CLICK".into(),
                6 => "SCROLL UP".into(),
                4 => "M4 SIDE BUTTON".into(),
                5 => "M5 SIDE BUTTON".into(),
                other => format!("MOUSE {other}"),
            },
        }
    }
}

/// Persisted settings. Field names match Windows `settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(rename = "recordKey", alias = "Record", alias = "record", default = "default_record_key")]
    pub record_key: String,
    #[serde(rename = "playbackKey", alias = "Playback", alias = "playback", default = "default_playback_key")]
    pub playback_key: String,
    #[serde(rename = "abortKey", alias = "Abort", alias = "abort", default = "default_abort_key")]
    pub abort_key: String,
    #[serde(rename = "startKey", alias = "Start", alias = "start", default = "default_record_key")]
    pub start_key: String,
    #[serde(rename = "stopKey", alias = "Stop", alias = "stop", default = "default_abort_key")]
    pub stop_key: String,
    #[serde(rename = "theme", alias = "Theme", default = "default_theme")]
    pub theme: String,
    #[serde(rename = "duration", alias = "Duration", default = "default_duration")]
    pub duration: i64,
    #[serde(rename = "loopMode", alias = "LoopMode", default)]
    pub loop_mode: LoopMode,
    #[serde(rename = "loopCount", alias = "LoopCount", default = "default_loop_count")]
    pub loop_count: usize,
    #[serde(rename = "speed", alias = "Speed", default = "default_speed")]
    pub speed: f64,
    #[serde(rename = "recordMouseMovement", alias = "RecordMouseMovement", default = "default_true")]
    pub record_mouse_movement: bool,
    #[serde(rename = "recordClicksScrolls", alias = "RecordClicksScrolls", default = "default_true")]
    pub record_clicks_scrolls: bool,
    #[serde(rename = "recordKeyboard", alias = "RecordKeyboard", default = "default_true")]
    pub record_keyboard: bool,
    #[serde(rename = "cps", alias = "Cps", default = "default_cps")]
    pub cps: u32,
    #[serde(rename = "turbo", alias = "Turbo", default)]
    pub turbo: bool,
    #[serde(rename = "clickerDuration", alias = "ClickerDuration", default)]
    pub clicker_duration: i64,
    #[serde(rename = "clickOrder", alias = "ClickOrder", default)]
    pub click_order: ClickOrder,
    #[serde(rename = "targets", alias = "Targets", default)]
    pub targets: Vec<Target>,
    #[serde(rename = "hotkeysEnabled", alias = "HotkeysEnabled", default = "default_true")]
    pub hotkeys_enabled: bool,
}

fn default_record_key() -> String { "F6".into() }
fn default_playback_key() -> String { "F8".into() }
fn default_abort_key() -> String { "ESC".into() }
fn default_theme() -> String { "Dark".into() }
fn default_duration() -> i64 { 3600 }
fn default_loop_count() -> usize { 1 }
fn default_speed() -> f64 { 1.0 }
fn default_cps() -> u32 { 10 }
fn default_true() -> bool { true }

impl Default for Settings {
    fn default() -> Self {
        Self {
            record_key: default_record_key(),
            playback_key: default_playback_key(),
            abort_key: default_abort_key(),
            start_key: default_record_key(),
            stop_key: default_abort_key(),
            theme: default_theme(),
            duration: default_duration(),
            loop_mode: LoopMode::Infinite,
            loop_count: default_loop_count(),
            speed: default_speed(),
            record_mouse_movement: default_true(),
            record_clicks_scrolls: default_true(),
            record_keyboard: default_true(),
            cps: default_cps(),
            turbo: false,
            clicker_duration: 0,
            click_order: ClickOrder::Simultaneous,
            targets: Vec::new(),
            hotkeys_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub name: String,
    pub path: String,
    pub duration: i64,
    pub input_count: usize,
}

/// Serializable UI snapshot of the whole app state.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub mode: Mode,
    pub phase: Phase,
    pub status: String,
    pub status_detail: String,
    pub settings: Settings,
    pub elapsed_ms: u64,
    pub duration_sec: i64,
    pub current_macro: Option<String>,
    pub recorded_inputs: usize,
    pub active_keys: Vec<u8>,
    pub active_mouse: Vec<u16>,
    pub selected_targets: Vec<Target>,
    pub history: Vec<HistoryEntry>,
    pub hotkeys: Vec<String>,
}

/// A hotkey can be a plain key (`F6`) or a combo (`CTRL+ALT+F6`).
/// Modifiers are matched as: Ctrl, Shift, Alt, Win/Meta.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hotkey {
    pub vk: u8,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

pub fn parse_hotkey(value: &str) -> Option<Hotkey> {
    let mut ctrl = false;
    let mut shift = false;
    let mut alt = false;
    let mut meta = false;
    let mut main: Option<u8> = None;
    for raw in value.split('+') {
        let part = normalize_hotkey(raw);
        if part.is_empty() { continue; }
        match part.as_str() {
            "CTRL" | "CONTROL" => ctrl = true,
            "SHIFT" => shift = true,
            "ALT" => alt = true,
            "WIN" | "META" | "SUPER" => meta = true,
            other => {
                main = vk_from_label(other);
            }
        }
    }
    main.map(|vk| Hotkey { vk, ctrl, shift, alt, meta })
}

pub fn hotkey_label(hk: &Hotkey) -> String {
    let mut parts = Vec::new();
    if hk.ctrl { parts.push("CTRL".to_owned()); }
    if hk.shift { parts.push("SHIFT".to_owned()); }
    if hk.alt { parts.push("ALT".to_owned()); }
    if hk.meta { parts.push("WIN".to_owned()); }
    parts.push(keysym_label(hk.vk));
    parts.join("+")
}

/// Mirrors `Normalize-Hotkey` and `Get-VirtualKeyCode` in `MacroMasterHUD.ps1`.
pub fn normalize_hotkey(value: &str) -> String {
    let key = value.trim().to_ascii_uppercase();
    match key.as_str() {
        "ESCAPE" => "ESC".into(),
        "SPACEBAR" => "SPACE".into(),
        "RETURN" => "ENTER".into(),
        "BACK" => "BACKSPACE".into(),
        _ => key,
    }
}

pub fn vk_from_label(value: &str) -> Option<u8> {
    let key = normalize_hotkey(value);
    if key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase() {
        return Some(key.as_bytes()[0]);
    }
    if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() {
        return Some(0x30 + key.as_bytes()[0] - b'0');
    }
    if let Some(num) = key.strip_prefix('F') {
        if let Ok(n) = num.parse::<u8>() {
            if (1..=24).contains(&n) {
                return Some(0x70 + n - 1);
            }
        }
    }
    let numpad = key
        .strip_prefix("NUMPAD")
        .or_else(|| key.strip_prefix("NUM"))
        .filter(|s| s.len() == 1 && s.as_bytes()[0].is_ascii_digit());
    if let Some(digit) = numpad {
        return Some(0x60 + digit.as_bytes()[0] - b'0');
    }
    let map: &[(&str, u8)] = &[
        ("ESC", 0x1B), ("SPACE", 0x20), ("ENTER", 0x0D), ("TAB", 0x09),
        ("BACKSPACE", 0x08), ("DEL", 0x2E), ("LEFT", 0x25), ("UP", 0x26),
        ("RIGHT", 0x27), ("DOWN", 0x28), ("HOME", 0x24), ("END", 0x23),
        ("PAGEUP", 0x21), ("PAGEDOWN", 0x22), ("INSERT", 0x2D),
        ("CAPSLOCK", 0x14), ("NUMLOCK", 0x90), ("SCROLLLOCK", 0x91),
        ("PRINTSCREEN", 0x2C), ("PAUSE", 0x13), ("CTRL", 0x11),
        ("SHIFT", 0x10), ("ALT", 0x12), ("WIN", 0x5B), ("MENU", 0x5D),
        ("NUMADD", 0x6B), ("NUMSUBTRACT", 0x6D), ("NUMMULTIPLY", 0x6A),
        ("NUMDIVIDE", 0x6F), ("NUMDECIMAL", 0x6E),
        ("-", 0xBD), ("=", 0xBB), ("[", 0xDB), ("]", 0xDD),
        ("\\", 0xDC), (";", 0xBA), ("'", 0xDE), (",", 0xBC),
        (".", 0xBE), ("/", 0xBF), ("~", 0xC0),
    ];
    map.iter()
        .find(|(name, _)| *name == key)
        .map(|(_, vk)| *vk)
}

/// Reverse of `vk_from_label` for the virtual keyboard and clicker target list.
pub fn keysym_label(vk: u8) -> String {
    if (b'A'..=b'Z').contains(&vk) || (b'0'..=b'9').contains(&vk) {
        return (vk as char).to_string();
    }
    if (0x70..=0x87).contains(&vk) {
        return format!("F{}", vk - 0x70 + 1);
    }
    if (0x60..=0x69).contains(&vk) {
        return format!("NUM{}", vk - 0x60);
    }
    let map: &[(u8, &str)] = &[
        (0x1B, "ESC"), (0x20, "SPACE"), (0x0D, "ENTER"), (0x09, "TAB"),
        (0x08, "BACKSPACE"), (0x2E, "DEL"), (0x25, "LEFT"), (0x26, "UP"),
        (0x27, "RIGHT"), (0x28, "DOWN"), (0x24, "HOME"), (0x23, "END"),
        (0x21, "PAGEUP"), (0x22, "PAGEDOWN"), (0x2D, "INSERT"),
        (0x14, "CAPSLOCK"), (0x90, "NUMLOCK"), (0x91, "SCROLLLOCK"),
        (0x2C, "PRINTSCREEN"), (0x13, "PAUSE"), (0x11, "CTRL"),
        (0x10, "SHIFT"), (0x12, "ALT"), (0x5B, "WIN"), (0x5D, "MENU"),
        (0x6B, "NUMADD"), (0x6D, "NUMSUBTRACT"), (0x6A, "NUMMULTIPLY"),
        (0x6F, "NUMDIVIDE"), (0x6E, "NUMDECIMAL"),
        (0xBD, "-"), (0xBB, "="), (0xDB, "["), (0xDD, "]"),
        (0xDC, "\\"), (0xBA, ";"), (0xDE, "'"), (0xBC, ","),
        (0xBE, "."), (0xBF, "/"), (0xC0, "~"),
    ];
    map.iter()
        .find(|(code, _)| *code == vk)
        .map(|(_, label)| (*label).to_owned())
        .unwrap_or_else(|| format!("VK{vk}"))
}

pub fn parse_hotkey_main_vk(value: &str) -> Option<u8> {
    parse_hotkey(value).map(|h| h.vk)
}

/// Mirrors `Get-PlaybackRepeatTarget`: -1 = infinite, >0 = count, 1 = one pass.
pub fn loop_target(settings: &Settings) -> i64 {
    match settings.loop_mode {
        LoopMode::Infinite => -1,
        LoopMode::OnePass => 1,
        LoopMode::Count => settings.loop_count.clamp(1, 99_999) as i64,
    }
}

/// Mirrors `Get-LoopAction`.
pub fn should_repeat(iteration: usize, target: i64) -> bool {
    iteration >= 1 && target != 0 && (target < 0 || (iteration as i64) < target)
}

/// CPS to interval in ms: Turbo = 1 ms, otherwise max(1, round(1000 / cps)).
pub fn click_interval_ms(cps: u32, turbo: bool) -> u64 {
    if turbo {
        1
    } else {
        (1000.0 / cps.clamp(1, 100) as f64).round().max(1.0) as u64
    }
}

pub fn active_hotkey_vks(settings: &Settings, mode: Mode) -> HashSet<u8> {
    let labels = match mode {
        Mode::Macro => vec![
            settings.record_key.clone(),
            settings.playback_key.clone(),
            settings.abort_key.clone(),
            "F9".into(),
        ],
        Mode::Clicker => vec![settings.start_key.clone(), settings.stop_key.clone()],
    };
    labels.iter().filter_map(|l| parse_hotkey_main_vk(l)).collect()
}

pub fn is_input_kind(kind: EventKind) -> bool {
    kind.is_input()
}
