//! Backend selection: prefer uinput (Wayland+X11) then fall back to X11 XTEST.

use crate::uinput::UInputSink;
use crate::{EngineError, InputAction, InputSink};
#[cfg(feature = "x11")]
use crate::x11::X11Sink;

pub enum AnySink {
    UInput(UInputSink),
    #[cfg(feature = "x11")]
    X11(X11Sink<x11rb::rust_connection::RustConnection>),
}

impl AnySink {
    pub fn connect() -> Result<Self, EngineError> {
        match UInputSink::connect() {
            Ok(sink) => Ok(Self::UInput(sink)),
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
            Self::UInput(_) => "uinput (/dev/uinput, Wayland+X11)",
            #[cfg(feature = "x11")]
            Self::X11(_) => "X11 XTEST (x11rb)",
        }
    }
}

impl InputSink for AnySink {
    fn send(&mut self, action: InputAction) -> Result<(), EngineError> {
        match self {
            Self::UInput(s) => s.send(action),
            #[cfg(feature = "x11")]
            Self::X11(s) => s.send(action),
        }
    }
}

pub fn backend_status() -> String {
    let uinput = std::fs::OpenOptions::new().read(true).write(true).open("/dev/uinput").is_ok();
    let x11 = std::env::var_os("DISPLAY").is_some();
    match (uinput, x11) {
        (true, _) => "uinput (/dev/uinput, Wayland+X11)".into(),
        (false, true) => "X11 XTEST (x11rb) — uinput not accessible".into(),
        (false, false) => "No injection backend (need /dev/uinput access or X11 DISPLAY)".into(),
    }
}

/// Human-readable capture permission status for diagnostics/UI.
pub fn capture_status() -> String {
    let readable = std::fs::read_dir("/dev/input")
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    name.starts_with("event")
                        && std::fs::OpenOptions::new().read(true).open(e.path()).is_ok()
                })
                .count()
        })
        .unwrap_or(0);
    if readable > 0 {
        format!("evdev ({readable} readable /dev/input devices)")
    } else if std::env::var_os("DISPLAY").is_some() {
        "X11 capture fallback — add user to 'input' group for evdev".into()
    } else {
        "No capture backend — add user to 'input' group".into()
    }
}
