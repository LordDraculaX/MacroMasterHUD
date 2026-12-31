//! Macro playback and input backends.
//!
//! This crate intentionally contains no GUI code so the UI can change
//! (Tauri today, something else later) without touching timing or input logic.

pub mod backend;
pub mod config;
pub mod lock;
pub mod runtime;
pub mod state;
pub mod uinput;

#[cfg(feature = "evdev")]
pub mod evdev;
#[cfg(feature = "x11")]
pub mod hotkeys;
#[cfg(feature = "x11")]
pub mod x11;

use macro_schema::{EventKind, MacroFile};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("macro playback was cancelled")]
    Cancelled,
    #[error("invalid macro: {0}")]
    InvalidMacro(#[from] macro_schema::ValidationError),
    #[error("input backend error: {0}")]
    Backend(String),
}

/// A single action sent to an input backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    KeyDown(u8),
    KeyUp(u8),
    MouseDown(EventKind),
    MouseUp(EventKind),
    Wheel(i32),
    Move { x: i32, y: i32 },
}

pub trait InputSink {
    fn send(&mut self, action: InputAction) -> Result<(), EngineError>;
}

/// Events after validation, ready for a scheduler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledEvent {
    pub at: Duration,
    pub action: Option<InputAction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaybackPlan {
    pub name: String,
    pub duration: Duration,
    pub events: Vec<ScheduledEvent>,
}

impl PlaybackPlan {
    /// Convert a Windows JSON macro into a backend-agnostic plan.
    pub fn from_macro(file: &MacroFile) -> Result<Self, EngineError> {
        macro_schema::validate(file)?;
        let mut events = Vec::with_capacity(file.events.len());
        for event in &file.events {
            let action = match event.kind {
                EventKind::Key => Some(if event.down {
                    InputAction::KeyDown(event.code as u8)
                } else {
                    InputAction::KeyUp(event.code as u8)
                }),
                kind @ (EventKind::MouseLeft
                | EventKind::MouseRight
                | EventKind::MouseMiddle
                | EventKind::MouseSide1
                | EventKind::MouseSide2) => Some(if event.down {
                    InputAction::MouseDown(kind)
                } else {
                    InputAction::MouseUp(kind)
                }),
                EventKind::Wheel => Some(InputAction::Wheel(event.code)),
                EventKind::Move => Some(InputAction::Move {
                    x: event.x.unwrap_or_default(),
                    y: event.y.unwrap_or_default(),
                }),
                EventKind::End => None,
            };
            events.push(ScheduledEvent {
                at: Duration::from_millis(event.at.max(0) as u64),
                action,
            });
        }

        Ok(Self {
            name: file.name.clone(),
            duration: Duration::from_secs(file.duration.max(0) as u64),
            events,
        })
    }
}

/// Sleep until `target`, polling for cancellation so the GUI stop button is responsive.
pub fn sleep_until(target: Instant, cancel: &AtomicBool) -> Result<(), EngineError> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(EngineError::Cancelled);
        }
        let now = Instant::now();
        if now >= target {
            return Ok(());
        }
        let remaining = target - now;
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    }
}

/// Replay a macro into any backend implementing `InputSink`.
pub fn replay<S: InputSink>(
    plan: &PlaybackPlan,
    sink: &mut S,
    cancel: &AtomicBool,
) -> Result<(), EngineError> {
    let start = Instant::now();
    for event in &plan.events {
        sleep_until(start + event.at, cancel)?;
        if let Some(action) = event.action.clone() {
            sink.send(action)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use macro_schema::{parse_macro_json, MacroEvent};

    #[derive(Default)]
    struct MockSink {
        actions: Vec<InputAction>,
    }

    impl InputSink for MockSink {
        fn send(&mut self, action: InputAction) -> Result<(), EngineError> {
            self.actions.push(action);
            Ok(())
        }
    }

    #[test]
    fn builds_ordered_plan_and_replays() {
        let json = r#"{
            "Name":"Demo","Duration":1,
            "Events":[
                {"At":0,"Kind":100,"Code":65,"Down":true},
                {"At":5,"Kind":100,"Code":65,"Down":false},
                {"At":5,"Kind":8,"Code":0,"Down":true}
            ]
        }"#;
        let file = parse_macro_json(json).unwrap();
        let plan = PlaybackPlan::from_macro(&file).unwrap();
        let mut sink = MockSink::default();
        let cancel = AtomicBool::new(false);
        replay(&plan, &mut sink, &cancel).unwrap();
        assert_eq!(
            sink.actions,
            vec![InputAction::KeyDown(65), InputAction::KeyUp(65)]
        );
    }

    #[test]
    fn key_event_maps_to_input_action() {
        let file = MacroFile {
            name: "x".into(),
            duration: 0,
            events: vec![MacroEvent::input(0, EventKind::MouseLeft, 0, true)],
            schema_version: None,
        };
        let plan = PlaybackPlan::from_macro(&file).unwrap();
        assert_eq!(plan.events[0].action, Some(InputAction::MouseDown(EventKind::MouseLeft)));
    }
}
