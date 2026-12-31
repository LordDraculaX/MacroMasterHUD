//! Global input capture via Linux evdev (`/dev/input/event*`).
//!
//! Reads hardware key, button, wheel and motion events directly, so it works on
//! Wayland and X11 with real event timing and no X11 key grabs. Requires read
//! access to `/dev/input/event*` (typically `input` group membership).

use crate::config;
use crate::runtime::Runtime;
use crate::state::{parse_hotkey, Mode, Phase, Settings};
use crate::uinput::{keycode_to_vk, mouse_button_to_kind, scale_from_abs, scale_to_abs};
use evdev::{Device, EventType, KeyCode, RelativeAxisCode};
use macro_schema::EventKind;
use std::collections::HashSet;
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

#[derive(Debug, Default, Clone, Copy)]
struct Mods {
    ctrl: bool,
    shift: bool,
    alt: bool,
    meta: bool,
}

impl Mods {
    fn update(&mut self, code: u16, down: bool) {
        match code {
            29 | 97 => self.ctrl = down,
            42 | 54 => self.shift = down,
            56 | 100 => self.alt = down,
            125 | 126 => self.meta = down,
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
struct ActiveHotkeys {
    record: crate::state::Hotkey,
    playback: crate::state::Hotkey,
    abort: crate::state::Hotkey,
    start: crate::state::Hotkey,
    stop: crate::state::Hotkey,
}

fn active_hotkeys(settings: &Settings) -> ActiveHotkeys {
    let fallback = |s: &str| parse_hotkey(s).unwrap_or(crate::state::Hotkey {
        vk: 0,
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
    });
    ActiveHotkeys {
        record: fallback(&settings.record_key),
        playback: fallback(&settings.playback_key),
        abort: fallback(&settings.abort_key),
        start: fallback(&settings.start_key),
        stop: fallback(&settings.stop_key),
    }
}

fn matches(hk: &crate::state::Hotkey, vk: u8, mods: Mods) -> bool {
    hk.vk == vk
        && hk.ctrl == mods.ctrl
        && hk.shift == mods.shift
        && hk.alt == mods.alt
        && hk.meta == mods.meta
}

/// Returns true if this key press is a configured control hotkey (and should be
/// dispatched to the runtime rather than recorded as input).
fn is_control(
    hk: &ActiveHotkeys,
    mode: Mode,
    phase: Phase,
    vk: u8,
    mods: Mods,
    hotkeys_enabled: bool,
) -> bool {
    // Even with global hotkeys disabled, keep the emergency abort/stop key active.
    if !hotkeys_enabled {
        return match mode {
            Mode::Macro => matches(&hk.abort, vk, mods),
            Mode::Clicker => matches(&hk.stop, vk, mods),
        };
    }
    if mode == Mode::Macro && vk == 0x78 {
        // F9 pause/resume
        return true;
    }
    let binding = match (mode, phase) {
        (Mode::Macro, Phase::Recording) => {
            matches(&hk.record, vk, mods) || matches(&hk.abort, vk, mods)
        }
        (Mode::Macro, _) => {
            matches(&hk.record, vk, mods)
                || matches(&hk.playback, vk, mods)
                || matches(&hk.abort, vk, mods)
        }
        (Mode::Clicker, _) => matches(&hk.start, vk, mods) || matches(&hk.stop, vk, mods),
    };
    binding
}

fn open_devices() -> Result<Vec<Device>, String> {
    let mut devices = Vec::new();
    for (_, dev) in evdev::enumerate() {
        if dev
            .name()
            .map(|n| n.contains("MacroMasterHUD"))
            .unwrap_or(false)
        {
            continue;
        }
        let keyboard = dev
            .supported_keys()
            .map(|k| k.contains(KeyCode::KEY_A))
            .unwrap_or(false);
        let pointer = dev
            .supported_relative_axes()
            .map(|a| a.contains(RelativeAxisCode::REL_X))
            .unwrap_or(false)
            || dev
                .supported_keys()
                .map(|k| k.contains(KeyCode::BTN_LEFT))
                .unwrap_or(false);
        if keyboard || pointer {
            devices.push(dev);
        }
    }
    if devices.is_empty() {
        return Err("no readable /dev/input/event* devices (need input group)".into());
    }
    Ok(devices)
}

pub struct EvdevMonitor {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl EvdevMonitor {
    pub fn start(runtime: Runtime) -> Result<Self, String> {
        let devices = open_devices()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            monitor_loop(devices, runtime, stop_flag);
        });
        Ok(Self {
            stop,
            handle: Some(handle),
        })
    }

    /// evdev reads live kernel events; no grab refresh needed.
    pub fn refresh(&self) {}

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for EvdevMonitor {
    fn drop(&mut self) {
        self.stop();
    }
}

fn screen_size() -> (i32, i32) {
    #[cfg(feature = "x11")]
    if let Some(size) = crate::x11::screen_size() {
        if size.0 > 0 && size.1 > 0 {
            return size;
        }
    }
    (1920, 1080)
}

fn monitor_loop(mut devices: Vec<Device>, runtime: Runtime, stop: Arc<AtomicBool>) {
    let screen = screen_size();
    let mut fds: Vec<libc::pollfd> = devices
        .iter()
        .map(|dev| libc::pollfd {
            fd: dev.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        })
        .collect();
    let mut mods = Mods::default();
    let mut swallowed: HashSet<u8> = HashSet::new();
    // Keep cursor in 0..65535 evdev/uinput absolute space; convert to/from pixels
    // so recorded JSON stays screen-pixel based (Windows-compatible).
    #[cfg(feature = "x11")]
    let mut cursor = crate::x11::pointer_position()
        .map(|(x, y)| scale_to_abs(x, y, screen))
        .unwrap_or((0, 0));
    #[cfg(not(feature = "x11"))]
    let mut cursor = (0_i32, 0_i32);
    let mut last_move = Instant::now();
    let mut wheel_pulse: Option<(Instant, i32)> = None;
    let mut record_start_wall: Option<SystemTime> = None;
    let mut was_recording = false;

    while !stop.load(Ordering::Relaxed) {
        let recording = runtime.snapshot().phase == Phase::Recording;
        if recording && !was_recording {
            record_start_wall = Some(SystemTime::now());
        }
        was_recording = recording;
        let ready = unsafe {
            libc::poll(
                fds.as_mut_ptr(),
                fds.len() as libc::nfds_t,
                50,
            )
        };
        if ready < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            config::log_diagnostic(&format!("evdev poll error: {err}"));
            thread::sleep(Duration::from_millis(100));
            continue;
        }

        for (index, pfd) in fds.iter().enumerate() {
            if pfd.revents & (libc::POLLIN | libc::POLLERR | libc::POLLHUP) == 0 {
                continue;
            }
            let Ok(events) = devices[index].fetch_events() else {
                continue;
            };
            for event in events {
                let precise_at = record_start_wall
                    .and_then(|start| event.timestamp().duration_since(start).ok());
                match event.event_type() {
                    EventType::KEY => {
                        let code = event.code();
                        let value = event.value();
                        let down = value != 0;
                        if down {
                            mods.update(code, true);
                        }

                        let snap = runtime.snapshot();
                        let hk = active_hotkeys(&snap.settings);

                        if let Some(kind) = mouse_button_to_kind(code) {
                            // EV_REPEAT (2) ignored for buttons.
                            if value != 2 {
                                runtime.handle_observed_at(kind, 0, down, None, None, precise_at);
                            }
                        } else if let Some(vk) = keycode_to_vk(code) {
                            if value == 2 {
                                // Ignore OS key-repeat when recording.
                                continue;
                            }
                            let control = is_control(
                                &hk,
                                snap.mode,
                                snap.phase,
                                vk,
                                mods,
                                snap.settings.hotkeys_enabled,
                            );
                            if down {
                                if control {
                                    swallowed.insert(vk);
                                    runtime.invoke_hotkey(vk);
                                } else {
                                    runtime.handle_observed_at(EventKind::Key, vk as i32, true, None, None, precise_at);
                                }
                            } else if swallowed.remove(&vk) {
                                // Swallow the release of a control hotkey.
                            } else {
                                runtime.handle_observed_at(EventKind::Key, vk as i32, false, None, None, precise_at);
                            }
                        }
                        if !down {
                            mods.update(code, false);
                        }
                    }
                    EventType::RELATIVE => match event.code() {
                        0 => cursor.0 = cursor.0.saturating_add(event.value()).clamp(0, 65535),
                        1 => cursor.1 = cursor.1.saturating_add(event.value()).clamp(0, 65535),
                        8 if event.value() != 0 => {
                            let delta = if event.value() > 0 { 120 } else { -120 };
                            let snap = runtime.snapshot();
                            runtime.handle_observed_at(EventKind::Wheel, delta, true, None, None, precise_at);
                            if snap.phase != Phase::Recording {
                                wheel_pulse = Some((Instant::now(), delta));
                            }
                        }
                        _ => {}
                    },
                    EventType::ABSOLUTE => match event.code() {
                        0 => cursor.0 = event.value().clamp(0, 65535),
                        1 => cursor.1 = event.value().clamp(0, 65535),
                        _ => {}
                    },
                    _ => {}
                }

                // Throttled motion recording (~50 Hz) from relative/absolute changes.
                let snap = runtime.snapshot();
                if snap.phase == Phase::Recording
                    && snap.settings.record_mouse_movement
                    && last_move.elapsed() >= Duration::from_millis(20)
                    && matches!(
                        event.event_type(),
                        EventType::RELATIVE | EventType::ABSOLUTE
                    )
                {
                    last_move = Instant::now();
                    let (px, py) = scale_from_abs(cursor.0, cursor.1, screen);
                    runtime.handle_observed_at(
                        EventKind::Move,
                        0,
                        true,
                        Some(px),
                        Some(py),
                        precise_at,
                    );
                }
            }
        }

        // Clear the wheel highlight shortly after a tick (outside recording).
        if let Some((when, delta)) = wheel_pulse {
            if when.elapsed() >= Duration::from_millis(80) {
                runtime.handle_observed(EventKind::Wheel, delta, false, None, None);
                wheel_pulse = None;
            }
        }
    }
}
