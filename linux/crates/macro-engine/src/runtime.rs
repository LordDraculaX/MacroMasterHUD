//! Application state machine shared by all buttons, hotkeys, and background loops.
//! Mirrors the runtime behavior of `MacroMasterHUD.ps1`.

use crate::config;
use crate::state::{
    click_interval_ms, keysym_label, loop_target, should_repeat, HistoryEntry, Mode, Phase,
    Settings, Snapshot, Target,
};
use crate::backend::AnySink;
use crate::InputSink;
use macro_schema::{load_macro, validate, EventKind, MacroEvent, MacroFile};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("no recorded macro to play")]
    NoMacro,
    #[error("select at least one key or mouse button")]
    NoTargets,
    #[error("set a valid duration above zero (00-59 minutes/seconds)")]
    InvalidDuration,
    #[error("macro error: {0}")]
    Macro(#[from] macro_schema::LoadError),
    #[error("validation error: {0}")]
    Validation(#[from] macro_schema::ValidationError),
    #[error("storage error: {0}")]
    Config(#[from] config::ConfigError),
    #[error("input backend error: {0}")]
    Backend(String),
}

/// High-precision recorded event used for in-memory replay (Windows JSON uses ms).
#[derive(Debug, Clone)]
struct PreciseEvent {
    at: Duration,
    event: MacroEvent,
}

/// Playback item with sub-millisecond timestamp.
#[derive(Debug, Clone)]
struct PlaybackEvent {
    at: Duration,
    event: MacroEvent,
}

struct Inner {
    mode: Mode,
    phase: Phase,
    status: String,
    status_detail: String,
    settings: Settings,
    elapsed_ms: u64,
    current_macro: Option<String>,
    recorded_events: Vec<MacroEvent>,
    precise_events: Vec<PreciseEvent>,
    recorded_down: HashSet<String>,
    record_start: Option<Instant>,
    active_keys: HashSet<u8>,
    active_mouse: HashSet<u16>,
    history: Vec<HistoryEntry>,
}

impl Inner {
    fn new() -> Self {
        let settings = config::load_settings();
        let history = config::list_macros();
        Self {
            mode: Mode::Macro,
            phase: Phase::Idle,
            status: "●  IDLE / READY".into(),
            status_detail: "Press F6 to record".into(),
            settings,
            elapsed_ms: 0,
            current_macro: None,
            recorded_events: Vec::new(),
            precise_events: Vec::new(),
            recorded_down: HashSet::new(),
            record_start: None,
            active_keys: HashSet::new(),
            active_mouse: HashSet::new(),
            history,
        }
    }

    fn duration_sec(&self) -> i64 {
        match self.mode {
            Mode::Macro => self.settings.duration,
            Mode::Clicker => self.settings.clicker_duration,
        }
    }

    fn stop_work(&mut self) {
        self.phase = Phase::Idle;
        self.status = "●  IDLE / READY".into();
        self.status_detail = match self.mode {
            Mode::Macro => "Press F6 to record".into(),
            Mode::Clicker => "Press F6 to start clicking".into(),
        };
    }
}

type ChangeListener = Arc<dyn Fn() + Send + Sync>;

fn notify_listeners(listeners: &Arc<Mutex<Vec<ChangeListener>>>) {
    let list = listeners.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for listener in list {
        listener();
    }
}

#[derive(Clone)]
pub struct Runtime {
    inner: Arc<Mutex<Inner>>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    persist: bool,
    /// Inputs injected by the playback worker that are currently held down.
    held_by_sink: Arc<Mutex<HashSet<(u16, i32)>>>,
    listeners: Arc<Mutex<Vec<ChangeListener>>>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime {
    pub fn new() -> Self {
        Self::with_persist(true)
    }

    /// Subscribe to state changes (UI can push a snapshot immediately).
    pub fn on_change(&self, listener: impl Fn() + Send + Sync + 'static) {
        self.listeners
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(Arc::new(listener));
    }

    fn notify(&self) {
        notify_listeners(&self.listeners);
    }

    /// For tests: no disk reads/writes.
    pub fn new_ephemeral() -> Self {
        Self::with_persist(false)
    }

    fn with_persist(persist: bool) -> Self {
        let inner = if persist {
            Inner::new()
        } else {
            Inner {
                mode: Mode::Macro,
                phase: Phase::Idle,
                status: "●  IDLE / READY".into(),
                status_detail: "Press F6 to record".into(),
                settings: Settings::default(),
                elapsed_ms: 0,
                current_macro: None,
                recorded_events: Vec::new(),
                precise_events: Vec::new(),
                recorded_down: HashSet::new(),
                record_start: None,
                active_keys: HashSet::new(),
                active_mouse: HashSet::new(),
                history: Vec::new(),
            }
        };
        Self {
            inner: Arc::new(Mutex::new(inner)),
            cancel: Arc::new(AtomicBool::new(false)),
            pause: Arc::new(AtomicBool::new(false)),
            persist,
            held_by_sink: Arc::new(Mutex::new(HashSet::new())),
            listeners: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let hotkeys = crate::state::active_hotkey_vks(&inner.settings, inner.mode)
            .into_iter()
            .map(keysym_label)
            .collect();
        Snapshot {
            mode: inner.mode,
            phase: inner.phase,
            status: inner.status.clone(),
            status_detail: inner.status_detail.clone(),
            settings: inner.settings.clone(),
            elapsed_ms: inner.elapsed_ms,
            duration_sec: inner.duration_sec(),
            current_macro: inner.current_macro.clone(),
            recorded_inputs: inner.recorded_events.iter().filter(|e| e.kind.is_input()).count(),
            active_keys: inner.active_keys.iter().copied().collect(),
            active_mouse: inner.active_mouse.iter().copied().collect(),
            selected_targets: inner.settings.targets.clone(),
            history: inner.history.clone(),
            hotkeys,
        }
    }

    pub fn set_mode(&self, mode: Mode) -> Result<(), RuntimeError> {
        self.stop();
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.mode = mode;
        inner.elapsed_ms = 0;
        inner.stop_work();
        config::log_diagnostic(&format!("mode switched to {mode:?}"));
        drop(inner);
        self.notify();
        Ok(())
    }

    pub fn update_settings(&self, settings: Settings) -> Result<(), RuntimeError> {
        if self.persist {
            config::save_settings(&settings)?;
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.settings = settings;
        drop(inner);
        self.notify();
        Ok(())
    }

    pub fn reset(&self) -> Result<(), RuntimeError> {
        self.stop();
        let settings = Settings::default();
        if self.persist {
            config::save_settings(&settings)?;
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.settings = settings;
        inner.elapsed_ms = 0;
        inner.recorded_events.clear();
        inner.current_macro = None;
        inner.stop_work();
        config::log_diagnostic("settings reset to defaults");
        drop(inner);
        self.notify();
        Ok(())
    }

    pub fn refresh_history(&self) {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.history = config::list_macros();
        drop(inner);
        self.notify();
    }

    pub fn timer_reset(&self) {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.elapsed_ms = 0;
        drop(inner);
        self.notify();
    }

    pub fn start_recording(&self) -> Result<(), RuntimeError> {
        self.stop();
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.recorded_events.clear();
        inner.precise_events.clear();
        inner.recorded_down.clear();
        inner.current_macro = None;
        inner.phase = Phase::Recording;
        inner.elapsed_ms = 0;
        inner.record_start = Some(Instant::now());
        inner.status = "●  RECORDING".into();
        inner.status_detail = "Press Record again or F6 to stop".into();
        config::log_diagnostic("recording started");
        drop(inner);
        self.notify();
        Ok(())
    }

    pub fn stop_recording(&self) -> Result<(), RuntimeError> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.phase != Phase::Recording {
            return Ok(());
        }
        let elapsed = inner
            .record_start
            .map(|s| s.elapsed().as_millis() as i64)
            .unwrap_or(0);
        let precise_at = inner.precise_events.last().map(|e| e.at).unwrap_or(Duration::from_millis(elapsed.max(0) as u64));
        inner.recorded_events.push(MacroEvent::end(elapsed));
        inner.precise_events.push(PreciseEvent { at: precise_at, event: MacroEvent::end(elapsed) });
        inner.record_start = None;
        let inputs = inner.recorded_events.iter().filter(|e| e.kind.is_input()).count();
        inner.phase = Phase::Idle;
        inner.status = format!("●  READY · {inputs} INPUTS");
        inner.status_detail = "Use Save Current to keep this recording".into();
        config::log_diagnostic(&format!("recording stopped inputs={inputs}"));
        drop(inner);
        self.notify();
        Ok(())
    }

    /// Called by the input monitor for every observed key/button/motion event.
    pub fn handle_observed(&self, kind: EventKind, code: i32, down: bool, x: Option<i32>, y: Option<i32>) {
        self.handle_observed_at(kind, code, down, x, y, None);
    }

    /// Same as `handle_observed`, with a precise timestamp relative to recording start
    /// (e.g. from evdev kernel events) for sub-millisecond in-memory replay.
    pub fn handle_observed_at(
        &self,
        kind: EventKind,
        code: i32,
        down: bool,
        x: Option<i32>,
        y: Option<i32>,
        precise_at: Option<Duration>,
    ) {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        match kind {
            EventKind::Key => {
                if down {
                    inner.active_keys.insert(code as u8);
                } else {
                    inner.active_keys.remove(&(code as u8));
                }
            }
            _ if kind.is_mouse_button() || kind == EventKind::Wheel => {
                let kind_id = kind as u16;
                if down {
                    inner.active_mouse.insert(kind_id);
                } else {
                    inner.active_mouse.remove(&kind_id);
                }
            }
            _ => {}
        }

        if inner.phase != Phase::Recording {
            return;
        }
        let allowed = match kind {
            EventKind::Move => inner.settings.record_mouse_movement,
            EventKind::Wheel | EventKind::MouseLeft
            | EventKind::MouseRight | EventKind::MouseMiddle
            | EventKind::MouseSide1 | EventKind::MouseSide2 => inner.settings.record_clicks_scrolls,
            EventKind::Key => inner.settings.record_keyboard,
            EventKind::End => false,
        };
        if !allowed {
            return;
        }
        let at_duration = precise_at.unwrap_or_else(|| {
            inner.record_start.map(|s| s.elapsed()).unwrap_or_default()
        });
        let at = at_duration.as_millis().min(i64::MAX as u128) as i64;
        inner.elapsed_ms = at.max(0) as u64;

        let event = if kind == EventKind::Move {
            MacroEvent {
                at,
                kind,
                code: 0,
                down: true,
                x,
                y,
            }
        } else {
            let id = format!("{}:{}", kind as u16, code);
            if down {
                if !inner.recorded_down.insert(id) {
                    return;
                }
                MacroEvent::input(at, kind, code, true)
            } else {
                if !inner.recorded_down.remove(&id) {
                    return;
                }
                MacroEvent::input(at, kind, code, false)
            }
        };
        inner.precise_events.push(PreciseEvent { at: at_duration, event: event.clone() });
        inner.recorded_events.push(event);
    }

    pub fn save_current_macro(&self, name: &str) -> Result<PathBuf, RuntimeError> {
        let events = {
            let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if inner.recorded_events.is_empty() {
                return Err(RuntimeError::NoMacro);
            }
            inner.recorded_events.clone()
        };
        let mut last_at = 0;
        let mut has_end = false;
        for event in &events {
            last_at = last_at.max(event.at);
            if event.kind == EventKind::End {
                has_end = true;
            }
        }
        let mut events = events;
        if !has_end {
            events.push(MacroEvent::end(last_at));
        }
        let duration = (last_at as f64 / 1000.0).ceil().max(0.0) as i64;
        let name = if name.trim().is_empty() {
            format!("Macro {}", config::chrono_stamp())
        } else {
            name.trim().to_owned()
        };
        let file = MacroFile {
            name,
            duration,
            events,
            schema_version: Some(macro_schema::SCHEMA_VERSION),
        };
        let path = config::save_macro(&file)?;
        config::log_diagnostic(&format!("macro saved path={}", path.display()));
        self.refresh_history();
        self.notify();
        Ok(path)
    }

    pub fn rename_macro(&self, path: &str, name: &str) -> Result<(), RuntimeError> {
        config::rename_macro(path, name)?;
        self.refresh_history();
        self.notify();
        Ok(())
    }

    pub fn delete_macro(&self, path: &str) -> Result<(), RuntimeError> {
        config::delete_macro(path)?;
        self.refresh_history();
        self.notify();
        Ok(())
    }

    pub fn start_playback(&self, path: Option<String>) -> Result<(), RuntimeError> {
        self.stop();
        let (file, events): (MacroFile, Vec<PlaybackEvent>) = match path {
            Some(path) => {
                let file = load_macro(&path)?;
                let events = file.events.iter().map(|e| PlaybackEvent {
                    at: Duration::from_millis(e.at.max(0) as u64),
                    event: e.clone(),
                }).collect();
                (file, events)
            }
            None => {
                let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                if inner.recorded_events.is_empty() {
                    return Err(RuntimeError::NoMacro);
                }
                let events = if inner.precise_events.is_empty() {
                    inner.recorded_events.iter().map(|e| PlaybackEvent {
                        at: Duration::from_millis(e.at.max(0) as u64),
                        event: e.clone(),
                    }).collect()
                } else {
                    inner.precise_events.clone().into_iter().map(|e| PlaybackEvent {
                        at: e.at,
                        event: e.event,
                    }).collect()
                };
                let file = MacroFile {
                    name: "Current recording".into(),
                    duration: (inner.recorded_events.iter().map(|e| e.at).max().unwrap_or(0) as f64 / 1000.0).ceil() as i64,
                    events: inner.recorded_events.clone(),
                    schema_version: None,
                };
                (file, events)
            }
        };
        validate(&file)?;
        if !file.events.iter().any(|e| e.kind.is_input()) {
            return Err(RuntimeError::NoMacro);
        }
        let settings = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.phase = Phase::Playing;
            inner.current_macro = Some(file.name.clone());
            inner.elapsed_ms = 0;
            inner.status = "●  PLAYING".into();
            inner.status_detail = format!("{} · {}x", file.name, inner.settings.speed);
            inner.settings.clone()
        };
        self.cancel.store(false, Ordering::Release);
        self.pause.store(false, Ordering::Release);
        config::log_diagnostic(&format!("playback started name={} events={}", file.name, events.len()));
        let worker = PlaybackWorker {
            inner: Arc::clone(&self.inner),
            cancel: Arc::clone(&self.cancel),
            pause: Arc::clone(&self.pause),
            held_by_sink: Arc::clone(&self.held_by_sink),
            listeners: Arc::clone(&self.listeners),
            events,
            name: file.name,
            settings,
        };
        thread::spawn(move || worker.run());
        self.notify();
        Ok(())
    }

    pub fn toggle_pause(&self) -> Result<(), RuntimeError> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        match inner.phase {
            Phase::Playing => {
                self.pause.store(true, Ordering::Release);
                inner.phase = Phase::Paused;
                inner.status = "Ⅱ  PAUSED".into();
            }
            Phase::Paused => {
                self.pause.store(false, Ordering::Release);
                inner.phase = Phase::Playing;
                inner.status = "●  PLAYING".into();
            }
            _ => {}
        }
        drop(inner);
        self.notify();
        Ok(())
    }

    pub fn toggle_target(&self, target: Target) -> Result<(), RuntimeError> {
        let settings = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(pos) = inner.settings.targets.iter().position(|t| t == &target) {
                inner.settings.targets.remove(pos);
            } else {
                inner.settings.targets.push(target);
            }
            inner.settings.clone()
        };
        if self.persist {
            config::save_settings(&settings)?;
        }
        self.notify();
        Ok(())
    }

    pub fn start_clicker(&self) -> Result<(), RuntimeError> {
        self.stop();
        let (settings, duration_sec) = {
            let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (inner.settings.clone(), inner.settings.clicker_duration)
        };
        if settings.targets.is_empty() {
            return Err(RuntimeError::NoTargets);
        }
        if duration_sec < 0 || (settings.clicker_duration > 0 && duration_sec == 0) {
            return Err(RuntimeError::InvalidDuration);
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.phase = Phase::Clicking;
        inner.elapsed_ms = 0;
        inner.status = "RUNNING".into();
        inner.status_detail = "●  CLICKING · 0s".into();
        drop(inner);
        self.cancel.store(false, Ordering::Release);
        self.pause.store(false, Ordering::Release);
        config::log_diagnostic(&format!(
            "clicker started targets={} cps={} turbo={}",
            settings.targets.len(),
            settings.cps,
            settings.turbo
        ));
        let worker = ClickerWorker {
            inner: Arc::clone(&self.inner),
            cancel: Arc::clone(&self.cancel),
            pause: Arc::clone(&self.pause),
            listeners: Arc::clone(&self.listeners),
            settings,
        };
        thread::spawn(move || worker.run());
        self.notify();
        Ok(())
    }

    /// Force stop: cancels active work and releases every currently held input.
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Release);
        self.pause.store(false, Ordering::Release);
        let (active_keys, active_mouse, sink_held) = {
            let held_by_sink: Vec<(u16, i32)> = self
                .held_by_sink
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .drain()
                .collect();
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if inner.phase == Phase::Recording {
                let elapsed = inner
                    .record_start
                    .map(|s| s.elapsed().as_millis() as i64)
                    .unwrap_or(0);
                let precise_at = inner.precise_events.last().map(|e| e.at).unwrap_or(Duration::from_millis(elapsed.max(0) as u64));
                inner.recorded_events.push(MacroEvent::end(elapsed));
                inner.precise_events.push(PreciseEvent { at: precise_at, event: MacroEvent::end(elapsed) });
                inner.record_start = None;
            }
            let keys: Vec<u8> = inner.active_keys.drain().collect();
            let mouse: Vec<u16> = inner.active_mouse.drain().collect();
            inner.stop_work();
            (keys, mouse, held_by_sink)
        };
        if let Ok(mut sink) = AnySink::connect() {
            for vk in active_keys {
                let _ = sink.send(crate::InputAction::KeyUp(vk));
            }
            for kind in active_mouse {
                if let Some(kind) = EventKind::from_u16(kind) {
                    if kind.is_mouse_button() {
                        let _ = sink.send(crate::InputAction::MouseUp(kind));
                    }
                }
            }
            release_actions(&mut sink, &sink_held.into_iter().collect());
        }
        config::log_diagnostic("work stopped");
        self.notify();
    }

    /// Last-resort release for panic hook / process exit.
    pub fn emergency_release(&self) {
        self.stop();
    }

    /// Invoke the global hotkey bound to a VK code (called by the X11 hotkey manager).
    pub fn invoke_hotkey(&self, vk: u8) {
        let (mode, settings, phase) = {
            let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (inner.mode, inner.settings.clone(), inner.phase)
        };
        let label = keysym_label(vk);
        let matches = |binding: &str| crate::state::parse_hotkey_main_vk(binding) == Some(vk);
        match mode {
            Mode::Macro => {
                if matches(&settings.record_key) {
                    let _ = match phase {
                        Phase::Recording => self.stop_recording(),
                        _ => self.start_recording(),
                    };
                } else if matches(&settings.playback_key) {
                    match phase {
                        Phase::Playing | Phase::Paused => self.stop(),
                        _ => { let _ = self.start_playback(None); }
                    }
                } else if matches(&settings.abort_key) {
                    self.stop();
                } else if vk == 0x78 {
                    let _ = self.toggle_pause();
                }
            }
            Mode::Clicker => {
                if matches(&settings.start_key) {
                    if phase == Phase::Clicking { self.stop(); } else { let _ = self.start_clicker(); }
                } else if matches(&settings.stop_key) {
                    self.stop();
                }
            }
        }
        config::log_diagnostic(&format!("hotkey invoked label={label} mode={mode:?}"));
    }
}

use std::path::PathBuf;

fn sleep_slice(
    duration: Duration,
    cancel: &AtomicBool,
    pause: &AtomicBool,
) -> Option<Duration> {
    let chunk = duration.min(Duration::from_millis(2));
    if pause.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(10));
        return None;
    }
    thread::sleep(chunk);
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    Some(chunk)
}

fn event_action(event: &MacroEvent) -> Option<crate::InputAction> {
    use crate::InputAction;
    match event.kind {
        EventKind::Key => Some(if event.down {
            InputAction::KeyDown(event.code as u8)
        } else {
            InputAction::KeyUp(event.code as u8)
        }),
        EventKind::MouseLeft
        | EventKind::MouseRight
        | EventKind::MouseMiddle
        | EventKind::MouseSide1
        | EventKind::MouseSide2 => Some(if event.down {
            InputAction::MouseDown(event.kind)
        } else {
            InputAction::MouseUp(event.kind)
        }),
        EventKind::Wheel => Some(InputAction::Wheel(event.code)),
        EventKind::Move => Some(InputAction::Move {
            x: event.x.unwrap_or_default(),
            y: event.y.unwrap_or_default(),
        }),
        EventKind::End => None,
    }
}

fn release_actions(sink: &mut AnySink, held: &HashSet<(u16, i32)>) {
    for &(kind, code) in held {
        if let Some(kind) = EventKind::from_u16(kind) {
            match kind {
                EventKind::Key => {
                    let _ = sink.send(crate::InputAction::KeyUp(code as u8));
                }
                EventKind::MouseLeft
                | EventKind::MouseRight
                | EventKind::MouseMiddle
                | EventKind::MouseSide1
                | EventKind::MouseSide2 => {
                    let _ = sink.send(crate::InputAction::MouseUp(kind));
                }
                _ => {}
            }
        }
    }
}

struct PlaybackWorker {
    inner: Arc<Mutex<Inner>>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    held_by_sink: Arc<Mutex<HashSet<(u16, i32)>>>,
    listeners: Arc<Mutex<Vec<ChangeListener>>>,
    events: Vec<PlaybackEvent>,
    name: String,
    settings: Settings,
}

impl PlaybackWorker {
    fn run(self) {
        let mut sink = match AnySink::connect() {
            Ok(sink) => sink,
            Err(err) => {
                let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.status = format!("●  INPUT BACKEND ERROR: {err}");
                inner.stop_work();
                return;
            }
        };
        let target = loop_target(&self.settings);
        let speed = self.settings.speed.clamp(0.2, 3.0);
        let limit_ms = if self.settings.duration > 0 {
            Some(self.settings.duration as u64 * 1000)
        } else {
            None
        };
        let mut active_ms: u64 = 0;
        let mut iteration = 1usize;
        let held = Arc::clone(&self.held_by_sink);

        'outer: loop {
            if self.cancel.load(Ordering::Relaxed) {
                break;
            }
            let iter_start = Instant::now();
            for playback in &self.events {
                let event = &playback.event;
                let offset = Duration::from_secs_f64((playback.at.as_secs_f64() / speed).max(0.0).min(u32::MAX as f64));
                loop {
                    if self.cancel.load(Ordering::Relaxed)
                        || limit_ms.is_some_and(|limit| active_ms >= limit)
                    {
                        break 'outer;
                    }
                    if self.pause.load(Ordering::Relaxed) {
                        thread::sleep(Duration::from_millis(10));
                        continue;
                    }
                    let target_time = iter_start + offset;
                    let now = Instant::now();
                    if now >= target_time {
                        break;
                    }
                    match sleep_slice(target_time - now, &self.cancel, &self.pause) {
                        Some(slept) => active_ms += slept.as_millis() as u64,
                        None => {
                            if self.cancel.load(Ordering::Relaxed) {
                                break 'outer;
                            }
                        }
                    }
                }
                if let Some(action) = event_action(event) {
                    let key = (event.kind as u16, event.code);
                    {
                        let mut set = held.lock().unwrap_or_else(|e| e.into_inner());
                        if event.down {
                            set.insert(key);
                        } else {
                            set.remove(&key);
                        }
                    }
                    if let Err(err) = sink.send(action) {
                        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                        inner.status = format!("●  INPUT FAILED: {err}");
                        break 'outer;
                    }
                }
                if active_ms % 100 < 20 {
                    let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    inner.elapsed_ms = active_ms;
                }
            }
            if !should_repeat(iteration, target) {
                break;
            }
            iteration += 1;
        }

        let held_snapshot: HashSet<(u16, i32)> = held
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain()
            .collect();
        release_actions(&mut sink, &held_snapshot);
        let cancelled = self.cancel.load(Ordering::Relaxed);
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.elapsed_ms = active_ms;
        inner.stop_work();
        inner.status = if cancelled {
            "●  STOPPED".into()
        } else {
            "●  PLAYBACK FINISHED".into()
        };
        config::log_diagnostic(&format!("playback ended name={} elapsedMs={active_ms}", self.name));
        notify_listeners(&self.listeners);
    }
}

fn target_action(target: &Target, down: bool) -> Option<crate::InputAction> {
    use crate::InputAction;
    match target {
        Target::Key(vk) => Some(if down {
            InputAction::KeyDown(*vk)
        } else {
            InputAction::KeyUp(*vk)
        }),
        Target::Mouse(kind) => EventKind::from_u16(*kind).map(|k| {
            if down {
                InputAction::MouseDown(k)
            } else {
                InputAction::MouseUp(k)
            }
        }),
    }
}

struct ClickerWorker {
    inner: Arc<Mutex<Inner>>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    listeners: Arc<Mutex<Vec<ChangeListener>>>,
    settings: Settings,
}

impl ClickerWorker {
    fn run(self) {
        let mut sink = match AnySink::connect() {
            Ok(sink) => sink,
            Err(err) => {
                let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                inner.status = format!("●  INPUT BACKEND ERROR: {err}");
                inner.stop_work();
                return;
            }
        };
        let interval = Duration::from_millis(click_interval_ms(self.settings.cps, self.settings.turbo));
        let limit_ms = if self.settings.clicker_duration > 0 {
            Some(self.settings.clicker_duration as u64 * 1000)
        } else {
            None
        };
        let targets = self.settings.targets.clone();
        let mut active_ms: u64 = 0;
        let mut sequence_index = 0usize;
        let mut held: HashSet<Target> = HashSet::new();

        loop {
            if self.cancel.load(Ordering::Relaxed)
                || limit_ms.is_some_and(|limit| active_ms >= limit)
            {
                break;
            }
            if self.pause.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            match self.settings.click_order {
                crate::state::ClickOrder::Simultaneous => {
                    for target in &targets {
                        if let Some(action) = target_action(target, true) {
                            let _ = sink.send(action);
                            held.insert(target.clone());
                        }
                    }
                    for target in &targets {
                        if let Some(action) = target_action(target, false) {
                            let _ = sink.send(action);
                            held.remove(target);
                        }
                    }
                }
                crate::state::ClickOrder::InSequence => {
                    if let Some(target) = targets.get(sequence_index % targets.len()) {
                        if let (Some(down), Some(up)) =
                            (target_action(target, true), target_action(target, false))
                        {
                            let _ = sink.send(down);
                            let _ = sink.send(up);
                        }
                    }
                    sequence_index += 1;
                }
            }
            match sleep_slice(interval, &self.cancel, &self.pause) {
                Some(slept) => active_ms += slept.as_millis() as u64,
                None => break,
            }
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.elapsed_ms = active_ms;
        }

        for target in &held {
            if let Some(action) = target_action(target, false) {
                let _ = sink.send(action);
            }
        }
        let cancelled = self.cancel.load(Ordering::Relaxed);
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.elapsed_ms = active_ms;
        inner.stop_work();
        inner.status = if cancelled {
            "READY".into()
        } else {
            "TIME UP".into()
        };
        config::log_diagnostic(&format!("clicker ended elapsedMs={active_ms}"));
        notify_listeners(&self.listeners);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_observed_events_with_capture_toggles() {
        let rt = Runtime::new_ephemeral();
        rt.start_recording().unwrap();
        rt.handle_observed(EventKind::Key, 65, true, None, None);
        rt.handle_observed(EventKind::Key, 65, false, None, None);
        rt.handle_observed(EventKind::Move, 0, true, Some(10), Some(20));
        rt.stop_recording().unwrap();
        let snap = rt.snapshot();
        assert_eq!(snap.recorded_inputs, 3);
        assert_eq!(snap.phase, Phase::Idle);
    }

    #[test]
    fn toggle_target_preserves_selection_order() {
        let rt = Runtime::new_ephemeral();
        rt.toggle_target(Target::Key(65)).unwrap();
        rt.toggle_target(Target::Mouse(1)).unwrap();
        rt.toggle_target(Target::Key(66)).unwrap();
        assert_eq!(
            rt.snapshot().settings.targets,
            vec![Target::Key(65), Target::Mouse(1), Target::Key(66)]
        );
        rt.toggle_target(Target::Mouse(1)).unwrap();
        assert_eq!(
            rt.snapshot().settings.targets,
            vec![Target::Key(65), Target::Key(66)]
        );
    }

    #[test]
    fn precise_timestamps_are_kept_for_replay_and_quantized_for_json() {
        let rt = Runtime::new_ephemeral();
        rt.start_recording().unwrap();
        rt.handle_observed_at(EventKind::Key, 65, true, None, None, Some(Duration::from_micros(1500)));
        rt.handle_observed_at(EventKind::Key, 65, false, None, None, Some(Duration::from_micros(2500)));
        rt.stop_recording().unwrap();
        let inner = rt.inner.lock().unwrap();
        assert_eq!(inner.precise_events[0].at, Duration::from_micros(1500));
        assert_eq!(inner.precise_events[1].at, Duration::from_micros(2500));
        assert_eq!(inner.recorded_events[0].at, 1);
        assert_eq!(inner.recorded_events[1].at, 2);
    }

    #[test]
    fn start_clicker_requires_targets() {
        let rt = Runtime::new_ephemeral();
        assert!(matches!(rt.start_clicker(), Err(RuntimeError::NoTargets)));
    }
}
