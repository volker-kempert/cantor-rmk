//! German QWERTZ keymap for the Cantor, with a PC and a Mac set of layers.
//!
//! The keymap is a 4 x 12 grid over both halves. Columns 0 and 11 (the outer
//! pinky column) are not used. All key codes are US HID positions; the host's
//! German layout turns them into the characters noted in the comments.
//!
//! The toggle key on the num layer (left middle finger, bottom row) switches the
//! default layer between PC (0) and Mac (4) and saves it to flash.

use rmk::heapless::Vec;
use rmk::keyboard_macros::{MacroOperation, define_macro_sequences};
use rmk::types::action::{Action, KeyAction};
use rmk::types::keycode::{HidKeyCode, KeyCode};
use rmk::types::modifier::ModifierCombination as Mods;
use rmk::{a, k, layer, macros, mo, mt, pdf, shifted, th, wm};

pub const ROW: usize = 4;
pub const COL: usize = 12;
pub const NUM_LAYER: usize = 8;

/// Layers: 0 base, 1 symbols, 2 num/nav, 3 fn (shared), 4-6 the Mac versions
/// of 0-2, 7 Mac window tiling.
const TILE_MAC: u8 = 7;

const OPT_SHIFT: Mods = Mods::LALT.with_left_shift(true);
/// Window tiling shortcuts are bound to Ctrl+Option+Cmd+arrow in macOS settings.
const CTRL_OPT_CMD: Mods = Mods::LCTRL.with_left_alt(true).with_left_gui(true);

/// AltGr + key (PC symbols).
macro_rules! altgr {
    ($k:ident) => {
        wm!($k, Mods::RALT)
    };
}

/// Option + key (Mac symbols).
macro_rules! opt {
    ($k:ident) => {
        wm!($k, Mods::LALT)
    };
}

/// Tap: `$k` with `$tap_mods`, hold: `$hold`.
macro_rules! mtw {
    ($k:ident, $tap_mods:expr, $hold:expr) => {
        KeyAction::TapHold(
            Action::KeyWithModifier(HidKeyCode::$k, $tap_mods),
            Action::Modifier($hold),
            u8::MAX,
        )
    };
}

/// Tap: Ä, hold: window tiling layer.
const LT_TILE_QUOTE: KeyAction = KeyAction::TapHold(
    Action::Key(KeyCode::Hid(HidKeyCode::Quote)),
    Action::LayerOn(TILE_MAC),
    u8::MAX,
);

/// Hold-tap timing: 200 ms, decided by the timeout only (like keyberon's
/// `HoldTapConfig::Default`).
pub const HOLD_TIMEOUT_MS: u16 = 200;

/// Macro 0: `~` on macOS. Option+N is a dead key there, so a Space follows.
pub fn macro_sequences() -> [u8; rmk::types::constants::MACRO_SPACE_SIZE] {
    let mut tilde: Vec<MacroOperation, { rmk::types::constants::MACRO_SPACE_SIZE }> = Vec::new();
    for op in [
        MacroOperation::Press(HidKeyCode::LAlt),
        MacroOperation::Tap(HidKeyCode::N),
        MacroOperation::Release(HidKeyCode::LAlt),
        MacroOperation::Tap(HidKeyCode::Space),
    ] {
        let _ = tilde.push(op);
    }
    define_macro_sequences(&[tilde])
}

#[rustfmt::skip]
pub const fn get_default_keymap() -> [[[KeyAction; COL]; ROW]; NUM_LAYER] {
    [
        // 0: QWERTZ base (PC). Pinky: middle row hold Shift, bottom row hold Gui.
        layer!([
            [a!(No), k!(Q), k!(W), k!(E), k!(R), k!(T),   k!(Y), k!(U), k!(I), k!(O), k!(P), a!(No)],
            [a!(No), mt!(A, Mods::LSHIFT), k!(S), k!(D), k!(F), k!(G),   k!(H), k!(J), k!(K), k!(L), mt!(Semicolon, Mods::RSHIFT), a!(No)], // ; = Ö
            [a!(No), mt!(Z, Mods::LGUI), k!(X), k!(C), k!(V), k!(B),   k!(N), k!(M), k!(Comma), k!(Dot), mt!(Slash, Mods::RGUI), a!(No)], // Slash = -
            [a!(No), a!(No), a!(No), mt!(Escape, Mods::LCTRL), mt!(Enter, Mods::LALT), mo!(2),   mo!(1), mt!(Space, Mods::LALT), mt!(Tab, Mods::LCTRL), a!(No), a!(No), a!(No)]
        ]),
        // 1: symbols (PC)
        layer!([
            [a!(Transparent), altgr!(E), shifted!(Grave), altgr!(Kc8), altgr!(Kc9), k!(Grave),   shifted!(Kc1), k!(NonusBackslash), shifted!(NonusBackslash), shifted!(Kc0), shifted!(Kc6), a!(Transparent)], // € ° [ ] ^   ! < > = &
            [a!(Transparent), mtw!(Minus, Mods::RALT, Mods::LSHIFT), shifted!(Kc7), altgr!(Kc7), altgr!(Kc0), shifted!(RightBracket),   shifted!(Minus), shifted!(Kc8), shifted!(Kc9), k!(Slash), mtw!(Q, Mods::RALT, Mods::RSHIFT), a!(Transparent)], // \ / { } *   ? ( ) - @
            [a!(Transparent), mt!(NonusHash, Mods::LGUI), shifted!(Kc4), altgr!(NonusBackslash), altgr!(RightBracket), shifted!(Equal),   k!(RightBracket), shifted!(Kc5), shifted!(Kc2), shifted!(NonusHash), mtw!(Comma, Mods::LSHIFT, Mods::RGUI), a!(Transparent)], // # $ | ~ `   + % " ' ;
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), mo!(3),   a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)]
        ]),
        // 2: navigation and numbers (PC)
        layer!([
            [a!(Transparent), k!(PageUp), k!(Delete), k!(Up), k!(Backspace), k!(PageDown),   k!(LGui), k!(Kc7), k!(Kc8), k!(Kc9), k!(Minus), a!(Transparent)], // Minus = ß
            [a!(Transparent), mt!(Home, Mods::LSHIFT), k!(Left), k!(Down), k!(Right), k!(End),   k!(Kc0), k!(Kc4), k!(Kc5), k!(Kc6), mt!(LeftBracket, Mods::RSHIFT), a!(Transparent)], // LeftBracket = Ü
            [a!(Transparent), k!(LGui), k!(LGui), pdf!(4), k!(Enter), k!(CapsLock),   k!(RightBracket), k!(Kc1), k!(Kc2), k!(Kc3), mt!(Quote, Mods::RGUI), a!(Transparent)], // pdf!(4): to Mac; RightBracket = +, Quote = Ä
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent),   mo!(3), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)]
        ]),
        // 3: function and media (shared by PC and Mac), both thumb layer keys held
        layer!([
            [a!(No), a!(No), th!(MediaPlayPause, MediaNextTrack), k!(AudioVolUp), a!(No), a!(No),   k!(PrintScreen), k!(F7), k!(F8), k!(F9), k!(F10), a!(Transparent)],
            [a!(No), a!(No), k!(LCtrl), k!(AudioMute), k!(LAlt), a!(No),   k!(ScrollLock), k!(F4), k!(F5), k!(F6), k!(F11), a!(Transparent)],
            [a!(No), k!(A), a!(No), k!(AudioVolDown), a!(No), a!(No),   k!(Pause), k!(F1), k!(F2), k!(F3), k!(F12), a!(Transparent)],
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(No), a!(No),   a!(No), a!(No), a!(Transparent), a!(Transparent), k!(T), a!(Transparent)]
        ]),
        // 4: QWERTZ base (Mac), same as 0 but with the Mac symbol and num layers
        layer!([
            [a!(No), k!(Q), k!(W), k!(E), k!(R), k!(T),   k!(Y), k!(U), k!(I), k!(O), k!(P), a!(No)],
            [a!(No), mt!(A, Mods::LSHIFT), k!(S), k!(D), k!(F), k!(G),   k!(H), k!(J), k!(K), k!(L), mt!(Semicolon, Mods::RSHIFT), a!(No)],
            [a!(No), mt!(Z, Mods::LGUI), k!(X), k!(C), k!(V), k!(B),   k!(N), k!(M), k!(Comma), k!(Dot), mt!(Slash, Mods::RGUI), a!(No)],
            [a!(No), a!(No), a!(No), mt!(Escape, Mods::LCTRL), mt!(Enter, Mods::LALT), mo!(6),   mo!(5), mt!(Space, Mods::LALT), mt!(Tab, Mods::LCTRL), a!(No), a!(No), a!(No)]
        ]),
        // 5: symbols (Mac): AltGr symbols become Option combinations
        layer!([
            [a!(Transparent), opt!(E), shifted!(Grave), opt!(Kc5), opt!(Kc6), k!(Grave),   shifted!(Kc1), k!(NonusBackslash), shifted!(NonusBackslash), shifted!(Kc0), shifted!(Kc6), a!(Transparent)], // € ° [ ] ^   ! < > = &
            [a!(Transparent), mtw!(Kc7, OPT_SHIFT, Mods::LSHIFT), shifted!(Kc7), opt!(Kc8), opt!(Kc9), shifted!(RightBracket),   shifted!(Minus), shifted!(Kc8), shifted!(Kc9), k!(Slash), mtw!(L, Mods::LALT, Mods::RSHIFT), a!(Transparent)], // \ / { } *   ? ( ) - @
            [a!(Transparent), mt!(NonusHash, Mods::LGUI), shifted!(Kc4), opt!(Kc7), macros!(0), shifted!(Equal),   k!(RightBracket), shifted!(Kc5), shifted!(Kc2), shifted!(NonusHash), mtw!(Comma, Mods::LSHIFT, Mods::RGUI), a!(Transparent)], // # $ | ~ `   + % " ' ;
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), mo!(3),   a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)]
        ]),
        // 6: navigation and numbers (Mac): Pos1/End = Cmd+Left/Right,
        //    pinky bottom row opens the window tiling layer
        layer!([
            [a!(Transparent), k!(PageUp), k!(Delete), k!(Up), k!(Backspace), k!(PageDown),   k!(LGui), k!(Kc7), k!(Kc8), k!(Kc9), k!(Minus), a!(Transparent)],
            [a!(Transparent), mtw!(Left, Mods::LGUI, Mods::LSHIFT), k!(Left), k!(Down), k!(Right), wm!(Right, Mods::LGUI),   k!(Kc0), k!(Kc4), k!(Kc5), k!(Kc6), mt!(LeftBracket, Mods::RSHIFT), a!(Transparent)],
            [a!(Transparent), mo!(7), k!(LGui), pdf!(0), k!(Enter), k!(CapsLock),   k!(RightBracket), k!(Kc1), k!(Kc2), k!(Kc3), LT_TILE_QUOTE, a!(Transparent)], // pdf!(0): to PC
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent),   mo!(3), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)]
        ]),
        // 7: window tiling (Mac): arrows send Ctrl+Option+Cmd+arrow
        layer!([
            [a!(Transparent), a!(Transparent), a!(Transparent), wm!(Up, CTRL_OPT_CMD), a!(Transparent), a!(Transparent),   a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)],
            [a!(Transparent), a!(Transparent), wm!(Left, CTRL_OPT_CMD), wm!(Down, CTRL_OPT_CMD), wm!(Right, CTRL_OPT_CMD), a!(Transparent),   a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)],
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent),   a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)],
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent),   a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)]
        ]),
    ]
}
