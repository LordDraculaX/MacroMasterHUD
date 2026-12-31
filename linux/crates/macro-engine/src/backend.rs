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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub uinput_writable: bool,
    pub evdev_devices: usize,
    pub x11_display: bool,
    pub in_input_group: bool,
    pub injection: String,
    pub capture: String,
    pub hint: String,
}

fn input_group_gid() -> Option<u32> {
    let content = std::fs::read_to_string("/etc/group").ok()?;
    content.lines().find_map(|line| {
        let mut parts = line.split(':');
        let name = parts.next()?;
        if name == "input" {
            parts.next()?.trim().parse().ok()
        } else {
            None
        }
    })
}

fn in_input_group() -> bool {
    let Some(gid) = input_group_gid() else { return false; };
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status.lines().find(|l| l.starts_with("Groups:")).map_or(false, |line| {
        line.split_whitespace().skip(1).any(|g| g.parse::<u32>().ok() == Some(gid))
    })
}

/// Capability snapshot for startup diagnostics and setup hints.
pub fn capabilities() -> Capabilities {
    let uinput_writable = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/uinput")
        .is_ok();
    let evdev_devices = std::fs::read_dir("/dev/input")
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
    let x11_display = std::env::var_os("DISPLAY").is_some();
    let in_input_group = in_input_group();

    let hint = if !uinput_writable || evdev_devices == 0 {
        format!(
            "For full Wayland support: sudo usermod -aG input $USER, then log out/in{}",
            if in_input_group { " (group membership active; if not, check udev/logind uaccess)" } else { "" }
        )
    } else {
        String::new()
    };
    Capabilities {
        uinput_writable,
        evdev_devices,
        x11_display,
        in_input_group,
        injection: backend_status(),
        capture: if evdev_devices > 0 {
            format!("evdev ({evdev_devices} devices)")
        } else if x11_display {
            "X11 fallback".into()
        } else {
            "unavailable".into()
        },
        hint,
    }
}

/// Human-readable capture permission status for diagnostics/UI.
pub fn capture_status() -> String {
    capabilities().capture
}
