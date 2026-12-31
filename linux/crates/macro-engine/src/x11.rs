//! X11 output backend using the XTEST extension via `x11rb`.
//!
//! Works on standard Xorg sessions. Wayland compositors generally block XTEST
//! and global key grabs; native Wayland/uinput support belongs in a later phase.

use crate::{EngineError, InputAction, InputSink};
use macro_schema::EventKind;
use std::collections::HashMap;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{self, ConnectionExt as _};
use x11rb::protocol::xtest;
use x11rb::rust_connection::RustConnection;

// XTEST event type numbers (from the X11 protocol specification).
const KEY_PRESS: u8 = 2;
const KEY_RELEASE: u8 = 3;
const BUTTON_PRESS: u8 = 4;
const BUTTON_RELEASE: u8 = 5;
const MOTION_NOTIFY: u8 = 6;

/// X11 keycodes discovered from the server's keyboard mapping.
pub struct X11Sink<C: Connection> {
    conn: C,
    root: xproto::Window,
    keysym_to_keycode: HashMap<u32, u8>,
}

impl X11Sink<RustConnection> {
    pub fn connect() -> Result<Self, EngineError> {
        let (conn, screen_num) =
            x11rb::connect(None).map_err(|err| EngineError::Backend(err.to_string()))?;
        Self::from_connection(conn, screen_num)
    }
}

/// Best-effort current pointer position from X11 (used to seed evdev relative motion).
pub fn pointer_position() -> Option<(i32, i32)> {
    let (conn, screen_num) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots.get(screen_num)?.root;
    let reply = conn.query_pointer(root).ok()?.reply().ok()?;
    Some((reply.root_x as i32, reply.root_y as i32))
}

/// Screen dimensions in pixels (including XWayland under Wayland sessions).
pub fn screen_size() -> Option<(i32, i32)> {
    let (conn, screen_num) = x11rb::connect(None).ok()?;
    let screen = conn.setup().roots.get(screen_num)?;
    Some((screen.width_in_pixels as i32, screen.height_in_pixels as i32))
}

impl<C: Connection> X11Sink<C> {
    pub fn from_connection(conn: C, screen_num: usize) -> Result<Self, EngineError> {
        let root = conn
            .setup()
            .roots
            .get(screen_num)
            .ok_or_else(|| EngineError::Backend("X11 screen not found".into()))?
            .root;

        let min = conn.setup().min_keycode;
        let max = conn.setup().max_keycode;
        let count = max.saturating_sub(min).saturating_add(1);
        let reply = conn
            .get_keyboard_mapping(min, count)
            .map_err(|err| EngineError::Backend(err.to_string()))?
            .reply()
            .map_err(|err| EngineError::Backend(err.to_string()))?;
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

        Ok(Self {
            conn,
            root,
            keysym_to_keycode,
        })
    }

    fn fake(
        &self,
        event_type: u8,
        detail: u8,
        root: xproto::Window,
        root_x: i16,
        root_y: i16,
    ) -> Result<(), EngineError> {
        xtest::fake_input(&self.conn, event_type, detail, 0, root, root_x, root_y, 0)
            .map_err(|err| EngineError::Backend(err.to_string()))?;
        self.conn
            .flush()
            .map_err(|err| EngineError::Backend(err.to_string()))
    }
}

/// Map a Windows virtual-key code (as recorded by `MacroMasterHUD.ps1`) to an
/// X11 keysym. Covers common letters, digits, modifiers, navigation, and F-keys.
pub fn vk_to_keysym(vk: u8) -> Option<u32> {
    const XK_BACKSPACE: u32 = 0xff08;
    const XK_TAB: u32 = 0xff09;
    const XK_RETURN: u32 = 0xff0d;
    const XK_ESCAPE: u32 = 0xff1b;
    const XK_HOME: u32 = 0xff50;
    const XK_LEFT: u32 = 0xff51;
    const XK_UP: u32 = 0xff52;
    const XK_RIGHT: u32 = 0xff53;
    const XK_DOWN: u32 = 0xff54;
    const XK_PAGE_UP: u32 = 0xff55;
    const XK_PAGE_DOWN: u32 = 0xff56;
    const XK_END: u32 = 0xff57;
    const XK_INSERT: u32 = 0xff63;
    const XK_DELETE: u32 = 0xffff;
    const XK_SHIFT_L: u32 = 0xffe1;
    const XK_CONTROL_L: u32 = 0xffe3;
    const XK_ALT_L: u32 = 0xffe9;
    const XK_SUPER_L: u32 = 0xffeb;

    // Windows VK codes that overlap ASCII values must be matched first.
    let keysym = match vk {
        0x08 => XK_BACKSPACE,
        0x09 => XK_TAB,
        0x0d => XK_RETURN,
        0x10 | 0xa0 | 0xa1 => XK_SHIFT_L,
        0x11 | 0xa2 | 0xa3 => XK_CONTROL_L,
        0x12 | 0xa4 | 0xa5 => XK_ALT_L,
        0x1b => XK_ESCAPE,
        0x21 => XK_PAGE_UP, // VK_PRIOR
        0x22 => XK_PAGE_DOWN, // VK_NEXT
        0x23 => XK_END,
        0x24 => XK_HOME,
        0x25 => XK_LEFT,
        0x26 => XK_UP,
        0x27 => XK_RIGHT,
        0x28 => XK_DOWN,
        0x2d => XK_INSERT,
        0x2e => XK_DELETE,
        0x5b => XK_SUPER_L, // VK_LWIN
        0x60..=0x69 => 0xffb0 + (vk - 0x60) as u32, // numpad 0..9 (XK_KP_0..KP_9)
        0x6a => 0xffaa, // KP_Multiply
        0x6b => 0xffab, // KP_Add
        0x6d => 0xffad, // KP_Subtract
        0x6e => 0xffae, // KP_Decimal
        0x6f => 0xffaf, // KP_Divide
        0x70..=0x7b => 0xffbe + (vk - 0x70) as u32, // F1..F12
        0x90 => 0xff7f, // NumLock
        0x91 => 0xff14, // ScrollLock
        0xba => 0x3b, // OEM_1: ;
        0xbb => 0x3d, // OEM_PLUS: =
        0xbc => 0x2c, // OEM_COMMA: ,
        0xbd => 0x2d, // OEM_MINUS: -
        0xbe => 0x2e, // OEM_PERIOD: .
        0xbf => 0x2f, // OEM_2: /
        0xc0 => 0x60, // OEM_3: `
        0xdb => 0x5b, // OEM_4: [
        0xdc => 0x5c, // OEM_5: \
        0xdd => 0x5d, // OEM_6: ]
        0xde => 0x27, // OEM_7: '
        0x20 | 0x30..=0x39 | 0x41..=0x5a => vk as u32, // space, digits, A-Z
        _ => return None,
    };
    Some(keysym)
}

fn button_for_kind(kind: EventKind) -> Option<u8> {
    match kind {
        EventKind::MouseLeft => Some(1),
        EventKind::MouseMiddle => Some(2),
        EventKind::MouseRight => Some(3),
        EventKind::MouseSide1 => Some(8),
        EventKind::MouseSide2 => Some(9),
        _ => None,
    }
}

impl<C: Connection> InputSink for X11Sink<C> {
    fn send(&mut self, action: InputAction) -> Result<(), EngineError> {
        match action {
            InputAction::KeyDown(vk) | InputAction::KeyUp(vk) => {
                let down = matches!(action, InputAction::KeyDown(_));
                let keysym = vk_to_keysym(vk)
                    .ok_or_else(|| EngineError::Backend(format!("unmapped virtual key: {vk}")))?;
                let keycode = *self.keysym_to_keycode.get(&keysym).ok_or_else(|| {
                    EngineError::Backend(format!("no X11 keycode for keysym 0x{keysym:x}"))
                })?;
                self.fake(
                    if down { KEY_PRESS } else { KEY_RELEASE },
                    keycode,
                    0_u32.into(),
                    0,
                    0,
                )
            }
            InputAction::MouseDown(kind) | InputAction::MouseUp(kind) => {
                let down = matches!(action, InputAction::MouseDown(_));
                let button = button_for_kind(kind)
                    .ok_or_else(|| EngineError::Backend("not a mouse button".into()))?;
                self.fake(
                    if down { BUTTON_PRESS } else { BUTTON_RELEASE },
                    button,
                    0_u32.into(),
                    0,
                    0,
                )
            }
            InputAction::Wheel(delta) => {
                let button = if delta >= 0 { 4 } else { 5 };
                self.fake(BUTTON_PRESS, button, 0_u32.into(), 0, 0)?;
                self.fake(BUTTON_RELEASE, button, 0_u32.into(), 0, 0)
            }
            InputAction::Move { x, y } => self.fake(
                MOTION_NOTIFY,
                0,
                self.root,
                x.clamp(i16::MIN as i32, i16::MAX as i32) as i16,
                y.clamp(i16::MIN as i32, i16::MAX as i32) as i16,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_common_windows_keys() {
        assert_eq!(vk_to_keysym(0x41), Some(0x41)); // VK_A -> 'a'
        assert_eq!(vk_to_keysym(0x30), Some(0x30)); // VK_0 -> '0'
        assert_eq!(vk_to_keysym(0x0d), Some(0xff0d)); // VK_RETURN
        assert_eq!(vk_to_keysym(0x70), Some(0xffbe)); // VK_F1
        assert_eq!(vk_to_keysym(0x25), Some(0xff51)); // VK_LEFT
        assert_eq!(vk_to_keysym(0xfe), None);
    }
}
