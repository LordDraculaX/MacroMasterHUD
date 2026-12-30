//! Platform-neutral representation of Macro Master HUD macro files.
//!
//! The JSON layout matches what `MacroMasterHUD.ps1` writes on Windows
//! (`Name`, `Duration`, `Events` with `At`, `Kind`, `Code`, `Down`, and optional
//! `X`/`Y`), so macros recorded there can be loaded directly on Linux.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Schema version written by Linux-side tools. Windows 1.0 ignores unknown fields.
pub const SCHEMA_VERSION: u32 = 1;
/// Matches the event ceiling enforced by `Import-MacroRecord`.
pub const MAX_EVENTS: usize = 1_000_000;

/// Event kind numbers used by the Windows recorder and playback engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
#[repr(u16)]
pub enum EventKind {
    MouseLeft = 1,
    MouseRight = 2,
    MouseMiddle = 3,
    MouseSide1 = 4,
    MouseSide2 = 5,
    Wheel = 6,
    Move = 7,
    End = 8,
    Key = 100,
}

impl EventKind {
    pub fn from_u16(value: u16) -> Option<Self> {
        match value {
            1 => Some(Self::MouseLeft),
            2 => Some(Self::MouseRight),
            3 => Some(Self::MouseMiddle),
            4 => Some(Self::MouseSide1),
            5 => Some(Self::MouseSide2),
            6 => Some(Self::Wheel),
            7 => Some(Self::Move),
            8 => Some(Self::End),
            100 => Some(Self::Key),
            _ => None,
        }
    }

    pub fn is_mouse_button(self) -> bool {
        matches!(
            self,
            Self::MouseLeft
                | Self::MouseRight
                | Self::MouseMiddle
                | Self::MouseSide1
                | Self::MouseSide2
        )
    }

    pub fn is_input(self) -> bool {
        self != Self::End
    }
}

impl From<EventKind> for u16 {
    fn from(kind: EventKind) -> Self {
        kind as u16
    }
}

impl TryFrom<u16> for EventKind {
    type Error = InvalidEventKind;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::from_u16(value).ok_or(InvalidEventKind(value))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidEventKind(pub u16);

impl fmt::Display for InvalidEventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unsupported macro event kind: {}", self.0)
    }
}

impl std::error::Error for InvalidEventKind {}

/// A single timestamped input event. `At` is milliseconds from recording start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroEvent {
    #[serde(rename = "At", alias = "at")]
    pub at: i64,
    #[serde(rename = "Kind", alias = "kind")]
    pub kind: EventKind,
    #[serde(rename = "Code", alias = "code")]
    pub code: i32,
    #[serde(rename = "Down", alias = "down")]
    pub down: bool,
    #[serde(rename = "X", alias = "x", default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(rename = "Y", alias = "y", default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
}

impl MacroEvent {
    pub fn input(at: i64, kind: EventKind, code: i32, down: bool) -> Self {
        Self {
            at,
            kind,
            code,
            down,
            x: None,
            y: None,
        }
    }

    pub fn move_to(at: i64, x: i32, y: i32) -> Self {
        Self {
            at,
            kind: EventKind::Move,
            code: 0,
            down: true,
            x: Some(x),
            y: Some(y),
        }
    }

    pub fn end(at: i64) -> Self {
        Self::input(at, EventKind::End, 0, true)
    }
}

/// A saved macro file. Serializes in the exact PascalCase layout used by Windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroFile {
    #[serde(rename = "Name", alias = "name")]
    pub name: String,
    #[serde(rename = "Duration", alias = "duration")]
    pub duration: i64,
    #[serde(rename = "Events", alias = "events")]
    pub events: Vec<MacroEvent>,
    #[serde(
        rename = "SchemaVersion",
        alias = "schema_version",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub schema_version: Option<u32>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("macro contains no events")]
    EmptyEvents,
    #[error("macro has more than {MAX_EVENTS} events")]
    TooManyEvents,
    #[error("event {index}: At must be non-negative (got {at})")]
    NegativeTime { index: usize, at: i64 },
    #[error("event {index}: events are out of chronological order ({prev} > {at})")]
    OutOfOrder { index: usize, prev: i64, at: i64 },
    #[error("event {index}: keyboard virtual-key code must be 1..=255 (got {code})")]
    InvalidKeyCode { index: usize, code: i32 },
    #[error("event {index}: move events require integer X and Y coordinates")]
    MissingCoordinates { index: usize },
    #[error("macro contains no input events (only an end marker)")]
    NoInputEvents,
}

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("failed to read macro file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse macro JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("macro validation failed: {0}")]
    Validation(#[from] ValidationError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    pub event_count: usize,
    pub input_count: usize,
    pub last_event_at: i64,
    pub has_end_marker: bool,
    pub warnings: Vec<String>,
}

/// Validate the same invariants enforced by `Import-MacroRecord` on Windows.
pub fn validate(macro_file: &MacroFile) -> Result<ValidationReport, ValidationError> {
    if macro_file.events.is_empty() {
        return Err(ValidationError::EmptyEvents);
    }
    if macro_file.events.len() > MAX_EVENTS {
        return Err(ValidationError::TooManyEvents);
    }

    let mut last_at = 0_i64;
    let mut input_count = 0_usize;
    let mut has_end_marker = false;
    let mut end_before_last = false;

    for (index, event) in macro_file.events.iter().enumerate() {
        if event.at < 0 {
            return Err(ValidationError::NegativeTime {
                index,
                at: event.at,
            });
        }
        if event.at < last_at {
            return Err(ValidationError::OutOfOrder {
                index,
                prev: last_at,
                at: event.at,
            });
        }
        last_at = event.at;

        if event.kind == EventKind::Key && !(1..=255).contains(&event.code) {
            return Err(ValidationError::InvalidKeyCode {
                index,
                code: event.code,
            });
        }
        if event.kind == EventKind::Move && (event.x.is_none() || event.y.is_none()) {
            return Err(ValidationError::MissingCoordinates { index });
        }
        if event.kind == EventKind::End {
            has_end_marker = true;
            if index + 1 != macro_file.events.len() {
                end_before_last = true;
            }
        } else {
            input_count += 1;
        }
    }

    if input_count == 0 {
        return Err(ValidationError::NoInputEvents);
    }

    let mut warnings = Vec::new();
    if !has_end_marker {
        warnings.push(
            "no terminal end marker (Kind 8); Windows importer appends one using Duration"
                .to_owned(),
        );
    }
    if end_before_last {
        warnings.push("end marker is not the last event".to_owned());
    }
    if macro_file.duration < 0 {
        warnings.push("Duration is negative".to_owned());
    }

    Ok(ValidationReport {
        event_count: macro_file.events.len(),
        input_count,
        last_event_at: last_at,
        has_end_marker,
        warnings,
    })
}

pub fn parse_macro_json(json: &str) -> Result<MacroFile, LoadError> {
    let macro_file: MacroFile = serde_json::from_str(json)?;
    validate(&macro_file)?;
    Ok(macro_file)
}

pub fn load_macro(path: impl AsRef<Path>) -> Result<MacroFile, LoadError> {
    let text = fs::read_to_string(path)?;
    parse_macro_json(&text)
}

pub fn to_json_pretty(macro_file: &MacroFile) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(macro_file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_windows_json() -> &'static str {
        r#"{
          "Name": "Click and type",
          "Duration": 3,
          "Events": [
            { "At": 0, "Kind": 7, "Code": 0, "Down": true, "X": 320, "Y": 240 },
            { "At": 50, "Kind": 1, "Code": 0, "Down": true },
            { "At": 110, "Kind": 1, "Code": 0, "Down": false },
            { "At": 300, "Kind": 100, "Code": 65, "Down": true },
            { "At": 380, "Kind": 100, "Code": 65, "Down": false },
            { "At": 3000, "Kind": 8, "Code": 0, "Down": true }
          ]
        }"#
    }

    #[test]
    fn parses_windows_macro_and_validates() {
        let macro_file = parse_macro_json(sample_windows_json()).unwrap();
        assert_eq!(macro_file.name, "Click and type");
        assert_eq!(macro_file.duration, 3);
        let report = validate(&macro_file).unwrap();
        assert_eq!(report.event_count, 6);
        assert_eq!(report.input_count, 5);
        assert!(report.has_end_marker);
        assert!(report.warnings.is_empty());
    }

    #[test]
    fn round_trip_matches_windows_field_names() {
        let macro_file = parse_macro_json(sample_windows_json()).unwrap();
        let json = to_json_pretty(&macro_file).unwrap();
        assert!(json.contains("\"Name\""));
        assert!(json.contains("\"Duration\""));
        assert!(json.contains("\"At\""));
        assert!(json.contains("\"Kind\""));
        assert!(json.contains("\"Down\""));
        assert!(json.contains("\"X\""));
        assert_eq!(parse_macro_json(&json).unwrap(), macro_file);
    }

    #[test]
    fn rejects_out_of_order_events() {
        let json = r#"{"Name":"bad","Duration":1,"Events":[
            {"At":500,"Kind":1,"Code":0,"Down":true},
            {"At":400,"Kind":1,"Code":0,"Down":false}
        ]}"#;
        assert!(matches!(
            parse_macro_json(json),
            Err(LoadError::Validation(ValidationError::OutOfOrder { index: 1, .. }))
        ));
    }

    #[test]
    fn rejects_invalid_key_code() {
        let json = r#"{"Name":"bad","Duration":1,"Events":[
            {"At":0,"Kind":100,"Code":300,"Down":true}
        ]}"#;
        assert!(matches!(
            parse_macro_json(json),
            Err(LoadError::Validation(ValidationError::InvalidKeyCode { index: 0, code: 300 }))
        ));
    }

    #[test]
    fn rejects_move_without_coordinates() {
        let json = r#"{"Name":"bad","Duration":1,"Events":[
            {"At":0,"Kind":7,"Code":0,"Down":true}
        ]}"#;
        assert!(matches!(
            parse_macro_json(json),
            Err(LoadError::Validation(ValidationError::MissingCoordinates { index: 0 }))
        ));
    }

    #[test]
    fn warns_when_end_marker_missing() {
        let json = r#"{"Name":"legacy","Duration":2,"Events":[
            {"At":0,"Kind":1,"Code":0,"Down":true}
        ]}"#;
        let report = validate(&parse_macro_json(json).unwrap()).unwrap();
        assert!(!report.has_end_marker);
        assert_eq!(report.warnings.len(), 1);
    }

    #[test]
    fn rejects_empty_and_end_only() {
        assert_eq!(
            validate(&MacroFile {
                name: "x".into(),
                duration: 0,
                events: vec![],
                schema_version: None,
            }),
            Err(ValidationError::EmptyEvents)
        );
        assert_eq!(
            validate(&MacroFile {
                name: "x".into(),
                duration: 0,
                events: vec![MacroEvent::end(0)],
                schema_version: None,
            }),
            Err(ValidationError::NoInputEvents)
        );
    }
}
