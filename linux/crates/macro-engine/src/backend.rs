//! Backend selection: prefer uinput (Wayland+X11) then fall back to X11 XTEST.

use crate::uinput::UInputSink;
use crate::{EngineError, InputAction, InputSink};
#[cfg(feature = "x11")]
use crate::x11::X11Sink;

pub enum AnySink {
    UInput {
        sink: UInputSink,
        #[cfg(feature = "x11")]
        x11_move: Option<X11Sink<x11rb::rust_connection::RustConnection>>,
    },
    #[cfg(feature = "x11")]
    X11(X11Sink<x11rb::rust_connection::RustConnection>),
}

impl AnySink {
    pub fn connect() -> Result<Self, EngineError> {
        match UInputSink::connect() {
            Ok(sink) => {
                #[cfg(feature = "x11")]
                let x11_move = X11Sink::connect().ok();
                return Ok(Self::UInput {
                    sink,
                    #[cfg(feature = "x11")]
                    x11_move,
                });
            }
            Err(uerr) => {
                #[cfg(feature = "x11")]
                {
                    if std::env::var_os("DISPLAY").is_some() {
                        return X11Sink::connect().map(Self::X11).map_err(|xerr| {
                            EngineError::Backend(format!("uinput unavailable ({uerr}); X11 unavailable ({xerr})"))
                        });
                    }
                }
                Err(uerr)
            }
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::UInput { .. } => "uinput (/dev/uinput, Wayland+X11)",
            #[cfg(feature = "x11")]
            Self::X11(_) => "X11 XTEST (x11rb)",
        }
    }
}

impl InputSink for AnySink {
    fn send(&mut self, action: InputAction) -> Result<(), EngineError> {
        match self {
            Self::UInput { sink, #[cfg(feature = "x11")] x11_move } => {
                // Absolute pointer moves aren't supported by this minimal uinput backend;
                // use X11 for Move when available (works for XWayland/X11 targets).
                #[cfg(feature = "x11")]
                if matches!(action, InputAction::Move { .. }) {
                    if let Some(x11) = x11_move.as_mut() {
                        return x11.send(action);
                    }
                }
                sink.send(action)
            }
            #[cfg(feature = "x11")]
            Self::X11(s) => s.send(action),
        }
    }
}

pub fn backend_status() -> String {
    // Report what's likely to work.
    let uinput = std::fs::OpenOptions::new().read(true).write(true).open("/dev/uinput").is_ok();
    let x11 = std::env::var_os("DISPLAY").is_some();
    match (uinput, x11) {
        (true, _) => "uinput (/dev/uinput, Wayland+X11)".into(),
        (false, true) => "X11 XTEST (x11rb) — uinput not accessible".into(),
        (false, false) => "No backend (need /dev/uinput access or X11 DISPLAY)".into(),
    }
}
