//! X11 global hotkey grabs and hardware input observation.
//!
//! Key grabs use `ASYNC` mode so normal input still reaches the focused app.
//! Mouse buttons and pointer movement are observed via `query_pointer` polling
//! at ~50 Hz (no root permissions or evdev group required), matching the
//! polling fallback used by the Windows app.

use crate::config;
use crate::runtime::Runtime;
use crate::state::{vk_from_label, Mode, Phase};
use crate::x11::vk_to_keysym;
use macro_schema::EventKind;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{self, ConnectionExt as _, GrabMode, ModMask};
use x11rb::rust_connection::RustConnection;

#[derive(Debug, thiserror::Error)]
pub enum MonitorError {
    #[error("X11 connection failed: {0}")]
    Connect(String),
    #[error("X11 request failed: {0}")]
    X11(String),
    #[error("input capture unavailable: {0}")]
    Capture(String),
}

/// Unified global input monitor: prefers evdev (Wayland + X11), falls back to X11.
pub enum InputMonitor {
    #[cfg(feature = "evdev")]
    Evdev(crate::evdev::EvdevMonitor),
    #[cfg(feature = "x11")]
    X11(X11Monitor),
}

impl InputMonitor {
    pub fn start(runtime: Runtime) -> Result<Self, MonitorError> {
        #[cfg(feature = "evdev")]
        match crate::evdev::EvdevMonitor::start(runtime.clone()) {
            Ok(monitor) => return Ok(Self::Evdev(monitor)),
            Err(err) => config::log_diagnostic(&format!("evdev capture unavailable, using X11: {err}")),
        }
        #[cfg(feature = "x11")]
        {
            return X11Monitor::start(runtime).map(Self::X11);
        }
        #[cfg(not(feature = "x11"))]
        Err(MonitorError::Capture("no capture backend enabled".into()))
    }

    pub fn refresh(&self) {
        match self {
            #[cfg(feature = "evdev")]
            Self::Evdev(m) => m.refresh(),
            #[cfg(feature = "x11")]
            Self::X11(m) => m.refresh(),
        }
    }

    pub fn stop(&mut self) {
        match self {
            #[cfg(feature = "evdev")]
            Self::Evdev(m) => m.stop(),
            #[cfg(feature = "x11")]
            Self::X11(m) => m.stop(),
        }
    }

    pub fn backend_name(&self) -> &'static str {
        match self {
            #[cfg(feature = "evdev")]
            Self::Evdev(_) => "evdev (/dev/input/event*)",
            #[cfg(feature = "x11")]
            Self::X11(_) => "X11 grabs + pointer poll",
        }
    }
}

impl Drop for InputMonitor {
    fn drop(&mut self) {
        self.stop();
    }
}

pub struct X11Monitor {
    stop: Arc<AtomicBool>,
    dirty: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl X11Monitor {
    pub fn start(runtime: Runtime) -> Result<Self, MonitorError> {
        let (conn, screen_num) =
            x11rb::connect(None).map_err(|err| MonitorError::Connect(err.to_string()))?;
        let root = conn
            .setup()
            .roots
            .get(screen_num)
            .ok_or_else(|| MonitorError::Connect("X11 screen not found".into()))?
            .root;
        let keycode_to_vk = build_keycode_to_vk(&conn)?;
        let stop = Arc::new(AtomicBool::new(false));
        let dirty = Arc::new(AtomicBool::new(true));
        let stop_flag = Arc::clone(&stop);
        let dirty_flag = Arc::clone(&dirty);
        let handle = thread::spawn(move || {
            monitor_loop(conn, root, keycode_to_vk, runtime, stop_flag, dirty_flag);
        });
        Ok(Self {
            stop,
            dirty,
            handle: Some(handle),
        })
    }

    pub fn refresh(&self) {
        self.dirty.store(true, Ordering::Release);
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for X11Monitor {
    fn drop(&mut self) {
        self.stop();
    }
}

fn build_keycode_to_vk(conn: &RustConnection) -> Result<HashMap<u8, u8>, MonitorError> {
    let min = conn.setup().min_keycode;
    let max = conn.setup().max_keycode;
    let count = max.saturating_sub(min).saturating_add(1);
    let reply = conn
        .get_keyboard_mapping(min, count)
        .map_err(|e| MonitorError::X11(e.to_string()))?
        .reply()
        .map_err(|e| MonitorError::X11(e.to_string()))?;
    let stride = reply.keysyms_per_keycode as usize;
    let mut keysym_to_keycode = HashMap::new();
    if stride > 0 {
        for (index, keysym) in reply.keysyms.iter().enumerate() {
            if *keysym != 0 {
                let keycode = min + (index / stride) as u8;
                keysym_to_keycode.entry(*keysym).or_insert(keycode);
            }
        }
    }
    let mut keycode_to_vk = HashMap::new();
    for vk in 1_u8..=255 {
        if let Some(keysym) = vk_to_keysym(vk) {
            if let Some(&keycode) = keysym_to_keycode.get(&keysym) {
                keycode_to_vk.entry(keycode).or_insert(vk);
            }
        }
    }
    Ok(keycode_to_vk)
}

fn grab_hotkeys(
    conn: &RustConnection,
    root: xproto::Window,
    runtime: &Runtime,
    keycode_to_vk: &HashMap<u8, u8>,
    grabbed: &mut Vec<u8>,
) {
    for &keycode in keycode_to_vk.keys() {
        let _ = conn.ungrab_key(keycode, root, ModMask::ANY);
    }
    grabbed.clear();
    let snap = runtime.snapshot();
    let labels = if !snap.settings.hotkeys_enabled {
        match snap.mode {
            Mode::Macro => vec![snap.settings.abort_key.clone()],
            Mode::Clicker => vec![snap.settings.stop_key.clone()],
        }
    } else {
        match snap.mode {
            Mode::Macro => vec![
                snap.settings.record_key.clone(),
                snap.settings.playback_key.clone(),
                snap.settings.abort_key.clone(),
                "F9".into(),
            ],
            Mode::Clicker => vec![snap.settings.start_key.clone(), snap.settings.stop_key.clone()],
        }
    };
    for label in labels {
        if let Some(vk) = vk_from_label(&label) {
            if let Some(keysym) = vk_to_keysym(vk) {
                for (&keycode, &mapped_vk) in keycode_to_vk {
                    if mapped_vk == vk || vk_to_keysym(vk) == Some(keysym) {
                        let _ = conn.grab_key(
                            false,
                            root,
                            ModMask::ANY,
                            keycode,
                            GrabMode::ASYNC,
                            GrabMode::ASYNC,
                        );
                        grabbed.push(keycode);
                    }
                }
            }
        }
    }
    let _ = conn.flush();
}

fn grab_all_keys(
    conn: &RustConnection,
    root: xproto::Window,
    keycode_to_vk: &HashMap<u8, u8>,
    grabbed: &mut Vec<u8>,
) {
    for &keycode in keycode_to_vk.keys() {
        let _ = conn.grab_key(
            false,
            root,
            ModMask::ANY,
            keycode,
            GrabMode::ASYNC,
            GrabMode::ASYNC,
        );
        grabbed.push(keycode);
    }
    let _ = conn.flush();
}

fn ungrab_keys(conn: &RustConnection, root: xproto::Window, grabbed: &mut Vec<u8>) {
    for &keycode in grabbed.iter() {
        let _ = conn.ungrab_key(keycode, root, ModMask::ANY);
    }
    grabbed.clear();
    let _ = conn.flush();
}

fn mask_has(mask: u16, bit: u16) -> bool { (mask & bit) != 0 }

fn mods_from_mask(mask: u16) -> (bool, bool, bool, bool) {
    let ctrl = mask_has(mask, u16::from(xproto::KeyButMask::CONTROL));
    let shift = mask_has(mask, u16::from(xproto::KeyButMask::SHIFT));
    let alt = mask_has(mask, u16::from(xproto::KeyButMask::MOD1));
    let meta = mask_has(mask, u16::from(xproto::KeyButMask::MOD4));
    (ctrl, shift, alt, meta)
}

fn hotkey_matches(binding: &str, vk: u8, ctrl: bool, shift: bool, alt: bool, meta: bool) -> bool {
    let Some(hk) = crate::state::parse_hotkey(binding) else { return false; };
    hk.vk == vk && hk.ctrl == ctrl && hk.shift == shift && hk.alt == alt && hk.meta == meta
}

fn drain_events(
    conn: &RustConnection,
    runtime: &Runtime,
    keycode_to_vk: &HashMap<u8, u8>,
) {
    while let Ok(Some(event)) = conn.poll_for_event() {
        match event {
            Event::KeyPress(ev) => {
                if let Some(&vk) = keycode_to_vk.get(&ev.detail) {
                    let snap = runtime.snapshot();
                    let (ctrl, shift, alt, meta) = mods_from_mask(u16::from(ev.state));
                    let enabled = snap.settings.hotkeys_enabled;
                    let abort = match snap.mode {
                        Mode::Macro => hotkey_matches(&snap.settings.abort_key, vk, ctrl, shift, alt, meta),
                        Mode::Clicker => hotkey_matches(&snap.settings.stop_key, vk, ctrl, shift, alt, meta),
                    };
                    let is_hotkey = if !enabled {
                        abort
                    } else {
                        match snap.mode {
                            Mode::Macro => {
                                hotkey_matches(&snap.settings.record_key, vk, ctrl, shift, alt, meta)
                                    || hotkey_matches(&snap.settings.playback_key, vk, ctrl, shift, alt, meta)
                                    || abort
                                    || vk == 0x78 // F9 pause/resume
                            }
                            Mode::Clicker => {
                                hotkey_matches(&snap.settings.start_key, vk, ctrl, shift, alt, meta)
                                    || abort
                            }
                        }
                    };
                    let control_during_record = snap.phase == Phase::Recording && (
                        (enabled && hotkey_matches(&snap.settings.record_key, vk, ctrl, shift, alt, meta))
                        || abort
                    );
                    let control_during_click = snap.phase == Phase::Clicking && (
                        (enabled && hotkey_matches(&snap.settings.start_key, vk, ctrl, shift, alt, meta))
                        || abort
                    );
                    if (is_hotkey && snap.phase != Phase::Recording) || control_during_record || control_during_click {
                        runtime.invoke_hotkey(vk);
                    } else {
                        runtime.handle_observed(EventKind::Key, vk as i32, true, None, None);
                    }
                }
            }
            Event::KeyRelease(ev) => {
                if let Some(&vk) = keycode_to_vk.get(&ev.detail) {
                    let snap = runtime.snapshot();
                    let (ctrl, shift, alt, meta) = mods_from_mask(u16::from(ev.state));
                    let enabled = snap.settings.hotkeys_enabled;
                    let abort = match snap.mode {
                        Mode::Macro => hotkey_matches(&snap.settings.abort_key, vk, ctrl, shift, alt, meta),
                        Mode::Clicker => hotkey_matches(&snap.settings.stop_key, vk, ctrl, shift, alt, meta),
                    };
                    let control_during_record = snap.phase == Phase::Recording && (
                        (enabled && hotkey_matches(&snap.settings.record_key, vk, ctrl, shift, alt, meta))
                        || abort
                    );
                    let control_during_click = snap.phase == Phase::Clicking && (
                        (enabled && hotkey_matches(&snap.settings.start_key, vk, ctrl, shift, alt, meta))
                        || abort
                    );
                    if control_during_record || control_during_click {
                        // Swallow release for control keys.
                    } else {
                        runtime.handle_observed(EventKind::Key, vk as i32, false, None, None);
                    }
                }
            }
            _ => {}
        }
    }
}

fn mouse_mask_to_kinds(mask: u16) -> Vec<EventKind> {
    let mapping: &[(u16, EventKind)] = &[
        (xproto::ButtonMask::M1.into(), EventKind::MouseLeft),
        (xproto::ButtonMask::M2.into(), EventKind::MouseMiddle),
        (xproto::ButtonMask::M3.into(), EventKind::MouseRight),
        (xproto::ButtonMask::M4.into(), EventKind::MouseSide1),
        (xproto::ButtonMask::M5.into(), EventKind::MouseSide2),
    ];
    mapping
        .iter()
        .filter(|(bit, _)| (mask & bit) != 0)
        .map(|(_, kind)| *kind)
        .collect()
}

fn monitor_loop(
    conn: RustConnection,
    root: xproto::Window,
    keycode_to_vk: HashMap<u8, u8>,
    runtime: Runtime,
    stop: Arc<AtomicBool>,
    dirty: Arc<AtomicBool>,
) {
    let mut grabbed = Vec::new();
    let mut last_snapshot = runtime.snapshot();
    grab_hotkeys(&conn, root, &runtime, &keycode_to_vk, &mut grabbed);

    let mut last_pointer: Option<(i16, i16, u16)> = None;
    let mut last_poll = Instant::now();
    let mut last_config_change = Instant::now();

    while !stop.load(Ordering::Relaxed) {
        drain_events(&conn, &runtime, &keycode_to_vk);

        let now = Instant::now();
        if dirty.swap(false, Ordering::AcqRel)
            || last_snapshot.mode != runtime.snapshot().mode
            || now.duration_since(last_config_change) > Duration::from_secs(1)
        {
            last_snapshot = runtime.snapshot();
            grab_hotkeys(&conn, root, &runtime, &keycode_to_vk, &mut grabbed);
            last_config_change = now;
        }

        let recording = last_snapshot.phase == Phase::Recording;
        if recording && grabbed.len() < keycode_to_vk.len() {
            grab_all_keys(&conn, root, &keycode_to_vk, &mut grabbed);
        } else if !recording && grabbed.len() >= keycode_to_vk.len() {
            grab_hotkeys(&conn, root, &runtime, &keycode_to_vk, &mut grabbed);
        }

        if recording && now.duration_since(last_poll) >= Duration::from_millis(20) {
            last_poll = now;
            let ptr = conn
                .query_pointer(root)
                .map_err(|e| e.to_string())
                .and_then(|c| c.reply().map_err(|e| e.to_string()));
            if let Ok(reply) = ptr {
                let current = (reply.root_x, reply.root_y, u16::from(reply.mask));
                if let Some((px, py, pmask)) = last_pointer {
                    let before = mouse_mask_to_kinds(pmask);
                    let after = mouse_mask_to_kinds(current.2);
                    for kind in &before {
                        if !after.contains(kind) {
                            runtime.handle_observed(*kind, 0, false, None, None);
                        }
                    }
                    for kind in &after {
                        if !before.contains(kind) {
                            runtime.handle_observed(*kind, 0, true, None, None);
                        }
                    }
                    if (px, py) != (current.0, current.1) {
                        runtime.handle_observed(
                            EventKind::Move,
                            0,
                            true,
                            Some(current.0 as i32),
                            Some(current.1 as i32),
                        );
                    }
                }
                last_pointer = Some(current);
            }
        } else if !recording {
            last_pointer = None;
        }

        thread::sleep(Duration::from_millis(5));
    }
    ungrab_keys(&conn, root, &mut grabbed);
}
