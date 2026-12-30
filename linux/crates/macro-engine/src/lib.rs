//! Headless playback engine: turns a validated `MacroFile` into timed input
//! actions and drives an `InputSink` (X11 XTEST now, uinput/Wayland later).

use macro_schema::{validate, EventKind, MacroFile};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use thiserror::Error;

#[cfg(feature = "x11")]
pub mod x11;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("invalid macro: {0}")]
    InvalidMacro(#[from] macro_schema::ValidationError),
    #[error("playback cancelled")]
    Cancelled,
    #[error("input backend error: {0}")]
    Backend(String),
}

/// Platform-independent input action emitted by the playback scheduler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    KeyDown(u8),
    KeyUp(u8),
    MouseDown(EventKind),
    MouseUp(EventKind),
    Wheel(i32),
    Move { x: i32, y: i32 },
    End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedAction {
    pub at_ms: i64,
    pub action: InputAction,
}

#[derive(Debug, Clone)]
pub struct PlaybackPlan {
    pub name: String,
    pub actions: Vec<TimedAction>,
}

impl PlaybackPlan {
    pub fn from_macro(macro_file: &MacroFile) -> Result<Self, EngineError> {
        validate(macro_file)?;
        let actions = macro_file
            .events
            .iter()
            .map(|event| TimedAction {
                at_ms: event.at,
                action: match event.kind {
                    EventKind::Key => {
                        let vk = event.code as u8;
                        if event.down {
                            InputAction::KeyDown(vk)
                        } else {
                            InputAction::KeyUp(vk)
                        }
                    }
                    EventKind::MouseLeft
                    | EventKind::MouseRight
                    | EventKind::MouseMiddle
                    | EventKind::MouseSide1
                    | EventKind::MouseSide2 => {
                        if event.down {
                            InputAction::MouseDown(event.kind)
                        } else {
                            InputAction::MouseUp(event.kind)
                        }
                    }
                    EventKind::Wheel => InputAction::Wheel(event.code),
                    EventKind::Move => InputAction::Move {
                        x: event.x.unwrap_or_default(),
                        y: event.y.unwrap_or_default(),
                    },
                    EventKind::End => InputAction::End,
                },
            })
            .collect();
        Ok(Self {
            name: macro_file.name.clone(),
            actions,
        })
    }
}

/// Implemented by each OS/native input backend.
pub trait InputSink {
    fn send(&mut self, action: InputAction) -> Result<(), EngineError>;
}

/// Replay a plan with millisecond timing. `cancel` can stop playback promptly.
pub fn replay(
    plan: &PlaybackPlan,
    sink: &mut impl InputSink,
    cancel: &AtomicBool,
) -> Result<(), EngineError> {
    let start = Instant::now();
    for timed in &plan.actions {
        if cancel.load(Ordering::Relaxed) {
            return Err(EngineError::Cancelled);
        }
        let target = Duration::from_millis(timed.at_ms.max(0) as u64);
        if let Some(wait) = target.checked_sub(start.elapsed()) {
            thread::sleep(wait);
        }
        sink.send(timed.action.clone())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use macro_schema::MacroEvent;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct RecordingSink {
        seen: Rc<RefCell<Vec<InputAction>>>,
    }

    impl InputSink for RecordingSink {
        fn send(&mut self, action: InputAction) -> Result<(), EngineError> {
            self.seen.borrow_mut().push(action);
            Ok(())
        }
    }

    #[test]
    fn builds_ordered_plan_and_replays() {
        let macro_file = MacroFile {
            name: "test".into(),
            duration: 0,
            events: vec![
                MacroEvent::move_to(0, 10, 20),
                MacroEvent::input(5, EventKind::MouseLeft, 0, true),
                MacroEvent::input(10, EventKind::MouseLeft, 0, false),
                MacroEvent::input(15, EventKind::Key, 65, true),
                MacroEvent::input(20, EventKind::Key, 65, false),
                MacroEvent::input(25, EventKind::Wheel, -120, true),
                MacroEvent::end(30),
            ],
            schema_version: None,
        };
        let plan = PlaybackPlan::from_macro(&macro_file).unwrap();
        assert_eq!(plan.actions.len(), 7);
        let sink = RecordingSink::default();
        let seen = sink.seen.clone();
        replay(&plan, &mut { sink }, &AtomicBool::new(false)).unwrap();
        assert_eq!(
            seen.borrow().as_slice(),
            &[
                InputAction::Move { x: 10, y: 20 },
                InputAction::MouseDown(EventKind::MouseLeft),
                InputAction::MouseUp(EventKind::MouseLeft),
                InputAction::KeyDown(65),
                InputAction::KeyUp(65),
                InputAction::Wheel(-120),
                InputAction::End,
            ]
        );
    }

    #[test]
    fn respects_cancellation() {
        let macro_file = MacroFile {
            name: "slow".into(),
            duration: 10,
            events: vec![
                MacroEvent::input(0, EventKind::MouseLeft, 0, true),
                MacroEvent::end(10_000),
            ],
            schema_version: None,
        };
        let plan = PlaybackPlan::from_macro(&macro_file).unwrap();
        let cancel = AtomicBool::new(true);
        let result = replay(&plan, &mut RecordingSink::default(), &cancel);
        assert!(matches!(result, Err(EngineError::Cancelled)));
    }
}
