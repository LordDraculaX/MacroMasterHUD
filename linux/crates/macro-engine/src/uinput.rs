//! Linux uinput output backend.
//!
//! Creates a virtual keyboard+mouse via `/dev/uinput`. This works on both X11
//! and Wayland, but requires write access to `/dev/uinput` (usually `input`
//! group + udev rule / logind uaccess).

use crate::{EngineError, InputAction, InputSink};
use macro_schema::EventKind;
use std::fs::OpenOptions;
use std::io::Write;
use std::mem::size_of;
use std::os::unix::io::AsRawFd;

const UINPUT_MAX_NAME_SIZE: usize = 80;

// ioctl encoding for x86_64 Linux
type IoctlReq = std::os::raw::c_ulong;
type IoctlArg = std::os::raw::c_int;
unsafe extern "C" {
    fn ioctl(fd: std::os::raw::c_int, req: IoctlReq, ...) -> std::os::raw::c_int;
}

const UI_SET_EVBIT: IoctlReq = 0x4004_5564; // _IOW('U', 100, int)
const UI_SET_KEYBIT: IoctlReq = 0x4004_5565;
const UI_SET_RELBIT: IoctlReq = 0x4004_5566;
const UI_SET_ABSBIT: IoctlReq = 0x4004_5567;
const UI_DEV_SETUP: IoctlReq = 0x405c_5503; // _IOW('U', 3, uinput_setup)
const UI_ABS_SETUP: IoctlReq = 0x401c_5504; // _IOW('U', 4, uinput_abs_setup)
const UI_DEV_CREATE: IoctlReq = 0x5501; // _IO('U', 1)
const UI_DEV_DESTROY: IoctlReq = 0x5502;

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const EV_REL: u16 = 0x02;
const EV_ABS: u16 = 0x03;
const SYN_REPORT: u16 = 0;
const REL_WHEEL: u16 = 8;
const ABS_X: u16 = 0;
const ABS_Y: u16 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct InputId {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct UinputSetup {
    id: InputId,
    name: [u8; UINPUT_MAX_NAME_SIZE],
    ff_effects_max: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct InputAbsinfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct UinputAbsSetup {
    code: u16,
    absinfo: InputAbsinfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InputEvent {
    tv_sec: i64,
    tv_usec: i64,
    type_: u16,
    code: u16,
    value: i32,
}

pub struct UInputSink {
    file: std::fs::File,
}

impl UInputSink {
    pub fn connect() -> Result<Self, EngineError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/uinput")
            .map_err(|e| EngineError::Backend(format!(
                "open /dev/uinput failed: {e} (fix: sudo usermod -aG input $USER, then log out/in; or run with uaccess/udev rule)"
            )))?;
        let fd = file.as_raw_fd();
        unsafe {
            if ioctl(fd, UI_SET_EVBIT, EV_KEY as IoctlArg) < 0 {
                return Err(EngineError::Backend("UI_SET_EVBIT(EV_KEY) failed".into()));
            }
            if ioctl(fd, UI_SET_EVBIT, EV_REL as IoctlArg) < 0 {
                return Err(EngineError::Backend("UI_SET_EVBIT(EV_REL) failed".into()));
            }
            if ioctl(fd, UI_SET_EVBIT, EV_ABS as IoctlArg) < 0 {
                return Err(EngineError::Backend("UI_SET_EVBIT(EV_ABS) failed".into()));
            }
            // Enable common keyboard keys and mouse buttons.
            for code in 1u16..=248 {
                let _ = ioctl(fd, UI_SET_KEYBIT, code as IoctlArg);
            }
            for code in [272u16, 273, 274, 275, 276, 277] {
                let _ = ioctl(fd, UI_SET_KEYBIT, code as IoctlArg);
            }
            for rel in [REL_WHEEL] {
                let _ = ioctl(fd, UI_SET_RELBIT, rel as IoctlArg);
            }
            for abs in [ABS_X, ABS_Y] {
                let _ = ioctl(fd, UI_SET_ABSBIT, abs as IoctlArg);
            }

            // Configure absolute axes (covers common desktop resolutions; values are clamped).
            for code in [ABS_X, ABS_Y] {
                let setup = UinputAbsSetup {
                    code,
                    absinfo: InputAbsinfo {
                        value: 0,
                        minimum: 0,
                        maximum: 65535,
                        fuzz: 0,
                        flat: 0,
                        resolution: 0,
                    },
                };
                if ioctl(fd, UI_ABS_SETUP, &setup as *const UinputAbsSetup) < 0 {
                    return Err(EngineError::Backend(format!("UI_ABS_SETUP({code}) failed")));
                }
            }

            let mut setup = UinputSetup {
                id: InputId { bustype: 0x03, vendor: 0x1234, product: 0x5678, version: 1 },
                name: [0; UINPUT_MAX_NAME_SIZE],
                ff_effects_max: 0,
            };
            let name = b"MacroMasterHUD Virtual Input";
            let n = name.len().min(UINPUT_MAX_NAME_SIZE - 1);
            setup.name[..n].copy_from_slice(&name[..n]);
            if ioctl(fd, UI_DEV_SETUP, &setup as *const UinputSetup) < 0 {
                return Err(EngineError::Backend("UI_DEV_SETUP failed".into()));
            }
            if ioctl(fd, UI_DEV_CREATE) < 0 {
                return Err(EngineError::Backend("UI_DEV_CREATE failed".into()));
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
        Ok(Self { file })
    }

    fn write_event(&mut self, type_: u16, code: u16, value: i32) -> Result<(), EngineError> {
        let ev = InputEvent { tv_sec: 0, tv_usec: 0, type_, code, value };
        let bytes = unsafe {
            std::slice::from_raw_parts((&ev as *const InputEvent) as *const u8, size_of::<InputEvent>())
        };
        self.file
            .write_all(bytes)
            .map_err(|e| EngineError::Backend(format!("uinput write failed: {e}")))
    }

    fn syn(&mut self) -> Result<(), EngineError> {
        self.write_event(EV_SYN, SYN_REPORT, 0)
    }
}

impl Drop for UInputSink {
    fn drop(&mut self) {
        unsafe {
            let _ = ioctl(self.file.as_raw_fd(), UI_DEV_DESTROY);
        }
    }
}

fn vk_to_keycode(vk: u8) -> Option<u16> {
    // Windows VK -> Linux KEY_* (input-event-codes.h)
    Some(match vk {
        0x08 => 14, // BACKSPACE
        0x09 => 15, // TAB
        0x0D => 28, // ENTER
        0x10 => 42, // SHIFT
        0x11 => 29, // CTRL
        0x12 => 56, // ALT
        0x13 => 119, // PAUSE
        0x14 => 58, // CAPSLOCK
        0x1B => 1,  // ESC
        0x20 => 57, // SPACE
        0x21 => 104, // PAGEUP
        0x22 => 109, // PAGEDOWN
        0x23 => 107, // END
        0x24 => 102, // HOME
        0x25 => 105, // LEFT
        0x26 => 103, // UP
        0x27 => 106, // RIGHT
        0x28 => 108, // DOWN
        0x2C => 99,  // SYSRQ/PRINT
        0x2D => 110, // INSERT
        0x2E => 111, // DELETE
        0x30 => 11, // 0
        0x31 => 2, 0x32 => 3, 0x33 => 4, 0x34 => 5, 0x35 => 6,
        0x36 => 7, 0x37 => 8, 0x38 => 9, 0x39 => 10, // 1..9
        b'A' => 30, b'B' => 48, b'C' => 46, b'D' => 32, b'E' => 18, b'F' => 33, b'G' => 34,
        b'H' => 35, b'I' => 23, b'J' => 36, b'K' => 37, b'L' => 38, b'M' => 50, b'N' => 49,
        b'O' => 24, b'P' => 25, b'Q' => 16, b'R' => 19, b'S' => 31, b'T' => 20, b'U' => 22,
        b'V' => 47, b'W' => 17, b'X' => 45, b'Y' => 21, b'Z' => 44,
        0x5B => 125, // LEFTMETA
        0x5D => 127, // COMPOSE/MENU
        0x60 => 82, // NUMPAD0
        0x61 => 79, 0x62 => 80, 0x63 => 81, // KP1..3
        0x64 => 75, 0x65 => 76, 0x66 => 77, // KP4..6
        0x67 => 71, 0x68 => 72, 0x69 => 73, // KP7..9
        0x6A => 55, // KP*
        0x6B => 78, // KP+
        0x6D => 74, // KP-
        0x6E => 83, // KP.
        0x6F => 98, // KP/
        0x70 => 59, 0x71 => 60, 0x72 => 61, 0x73 => 62, 0x74 => 63, 0x75 => 64,
        0x76 => 65, 0x77 => 66, 0x78 => 67, 0x79 => 68, 0x7A => 87, 0x7B => 88, // F1..F12
        0x90 => 69, // NUMLOCK
        0x91 => 70, // SCROLLLOCK
        0xBA => 39, // ;
        0xBB => 13, // =
        0xBC => 51, // ,
        0xBD => 12, // -
        0xBE => 52, // .
        0xBF => 53, // /
        0xC0 => 41, // `
        0xDB => 26, // [
        0xDC => 43, // backslash
        0xDD => 27, // ]
        0xDE => 40, // '
        _ => return None,
    })
}

fn mouse_button_code(kind: EventKind) -> Option<u16> {
    Some(match kind {
        EventKind::MouseLeft => 272,
        EventKind::MouseRight => 273,
        EventKind::MouseMiddle => 274,
        EventKind::MouseSide1 => 275,
        EventKind::MouseSide2 => 276,
        _ => return None,
    })
}

impl InputSink for UInputSink {
    fn send(&mut self, action: InputAction) -> Result<(), EngineError> {
        match action {
            InputAction::KeyDown(vk) => {
                let code = vk_to_keycode(vk)
                    .ok_or_else(|| EngineError::Backend(format!("no linux keycode for VK {vk}")))?;
                self.write_event(EV_KEY, code, 1)?;
                self.syn()?;
            }
            InputAction::KeyUp(vk) => {
                let code = vk_to_keycode(vk)
                    .ok_or_else(|| EngineError::Backend(format!("no linux keycode for VK {vk}")))?;
                self.write_event(EV_KEY, code, 0)?;
                self.syn()?;
            }
            InputAction::MouseDown(kind) => {
                let code = mouse_button_code(kind)
                    .ok_or_else(|| EngineError::Backend("unsupported mouse button".into()))?;
                self.write_event(EV_KEY, code, 1)?;
                self.syn()?;
            }
            InputAction::MouseUp(kind) => {
                let code = mouse_button_code(kind)
                    .ok_or_else(|| EngineError::Backend("unsupported mouse button".into()))?;
                self.write_event(EV_KEY, code, 0)?;
                self.syn()?;
            }
            InputAction::Wheel(delta) => {
                let value = if delta >= 0 { 1 } else { -1 };
                self.write_event(EV_REL, REL_WHEEL, value)?;
                self.syn()?;
            }
            InputAction::Move { x, y } => {
                // Absolute move in virtual device coordinates (0..65535).
                let x = x.clamp(0, 65535);
                let y = y.clamp(0, 65535);
                self.write_event(EV_ABS, ABS_X, x)?;
                self.write_event(EV_ABS, ABS_Y, y)?;
                self.syn()?;
            }
        }
        Ok(())
    }
}
