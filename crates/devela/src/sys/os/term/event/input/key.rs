//
//! Parses CSI key sequences, both the common ones and those of the Kitty keyboard protocol.
//

use crate::{EventKey, Key, KeyMedia, KeyMod, KeyMods, KeyPad, KeyState, TermInputParser};
use crate::{TermParsedCsi, is, whilst};

/// The numbers of a CSI key sequence: `code : shifted : base ; mods : event ; text`.
///
/// The ones that are missing or empty are 0.
struct CsiKey {
    /// How many fields there are, from 1.
    fields: usize,
    code: u32,
    /// The character of the key with Shift.
    shifted: u32,
    /// The character of the key in the US layout, if different from `code`.
    base: u32,
    /// The modifiers plus 1.
    mods: u32,
    event: u32,
    /// The text that the key produces, if it's a single character.
    text: u32,
}
impl CsiKey {
    /// Returns `None` if there's anything other than numbers and their separators.
    const fn new(args: &[u8]) -> Option<Self> {
        let mut fields = [[0u32; 3]; 3];
        let (mut field, mut sub, mut texts) = (0, 0, 1);
        whilst! { i in 0..args.len(); {
            match args[i] {
                b @ b'0'..=b'9' => if field < 3 && sub < 3 {
                    let n = &mut fields[field][sub];
                    *n = n.saturating_mul(10).saturating_add((b - b'0') as u32);
                },
                b':' => {
                    sub += 1;
                    is! { field == 2, texts += 1 }
                }
                b';' => (field, sub) = (field + 1, 0),
                _ => return None,
            }
        }}
        let [[code, shifted, base], [mods, event, _], [text, ..]] = fields;
        let text = is![texts == 1, text, 0];
        Some(Self {
            fields: field + 1,
            code,
            shifted,
            base,
            mods,
            event,
            text,
        })
    }
    const fn mods(&self) -> KeyMods {
        let bits = self.mods.saturating_sub(1);
        let mut mods = KeyMods::new();
        is! { bits & 1 != 0, mods.set_shift() }
        is! { bits & 2 != 0, mods.set_alt() }
        is! { bits & 4 != 0, mods.set_control() }
        is! { bits & 8 != 0, mods.set_super() }
        // 16 and 32 are Hyper and Meta
        is! { bits & 64 != 0, mods.set_caps_lock() }
        is! { bits & 128 != 0, mods.set_num_lock() }
        mods
    }
    const fn event(&self, semantic: Key, physical: Key) -> TermParsedCsi {
        let state = match self.event {
            0 | 1 => KeyState::Press,
            2 => KeyState::Repeat,
            3 => KeyState::Release,
            _ => return TermParsedCsi::Unknown,
        };
        TermParsedCsi::Key(EventKey::new(semantic, physical, self.mods(), state))
    }
}

impl TermInputParser {
    /// Maps CSI keyboard sequences to keys.
    pub(super) const fn parse_csi_key(args: &[u8], final_byte: u8) -> TermParsedCsi {
        use Key as K;
        let Some(csi) = CsiKey::new(args) else { return TermParsedCsi::Continue };
        // only the keys with `u` can have text, or leave the modifiers empty
        if final_byte != b'u' && (csi.fields > 2 || csi.fields == 2 && csi.mods == 0) {
            return TermParsedCsi::Continue;
        }
        let key = match (csi.code, final_byte) {
            (_, b'u') => return Self::csi_u_key(csi),

            (0 | 1, b'A') => K::Up,
            (0 | 1, b'B') => K::Down,
            (0 | 1, b'C') => K::Right,
            (0 | 1, b'D') => K::Left,
            (0 | 1, b'E') => K::Pad(KeyPad::Num5),
            (0 | 1, b'F') => K::End,
            (0 | 1, b'H') => K::Home,
            (0 | 1, b'P') => K::Fn(1),
            (0 | 1, b'Q') => K::Fn(2),
            // It can also be a cursor-position reply for the first row, but the parser
            // doesn't ask for it. The Kitty protocol sends `13~` instead.
            (1, b'R') if csi.mods >= 2 && csi.mods <= 16 => K::Fn(3),
            (0 | 1, b'S') => K::Fn(4),

            (1 | 7, b'~') => K::Home,
            (2, b'~') => K::Insert,
            (3, b'~') => K::Delete,
            (4 | 8, b'~') => K::End,
            (5, b'~') => K::PageUp,
            (6, b'~') => K::PageDown,
            (n @ 11..=15, b'~') => K::Fn(n as u8 - 10),
            (n @ 17..=21, b'~') => K::Fn(n as u8 - 11),
            (n @ 23..=24, b'~') => K::Fn(n as u8 - 12),

            _ => return TermParsedCsi::Continue,
        };
        csi.event(key, key)
    }

    /// Maps the keys identified by a Unicode scalar, or by a private one if they have no text.
    const fn csi_u_key(csi: CsiKey) -> TermParsedCsi {
        if let Some((semantic, physical)) = Self::named_key(csi.code) {
            return csi.event(semantic, physical);
        }
        // the text already has the layout and every modifier applied
        let semantic = if csi.text >= 0x20 {
            csi.text
        } else if csi.shifted != 0 && csi.mods().has_shift() {
            csi.shifted
        } else {
            csi.code
        };
        let semantic = match char::from_u32(semantic) {
            Some(' ') => Key::Space,
            Some(c) if c >= ' ' => Key::Char(c),
            _ => return TermParsedCsi::Unknown,
        };
        csi.event(semantic, Self::us_key(is![csi.base != 0, csi.base, csi.code]))
    }

    #[rustfmt::skip]
    /// Returns the semantic and physical keys of the codes that aren't text.
    const fn named_key(code: u32) -> Option<(Key, Key)> {
        use {Key as K, KeyMedia as Me, KeyMod as Mo, KeyPad as P};
        let key = match code {
            8 | 127 => K::Backspace, 9 => K::Tab, 13 => K::Enter, 27 => K::Escape, 32 => K::Space,
            57358 => K::CapsLock, 57359 => K::ScrollLock, 57360 => K::NumLock,
            57361 => K::PrintScreen, 57362 => K::Pause, 57363 => K::Menu,
            57376..=57398 => K::Fn((code - 57376) as u8 + 13),
            // keypad
            57399 => K::Pad(P::Num0), 57400 => K::Pad(P::Num1), 57401 => K::Pad(P::Num2),
            57402 => K::Pad(P::Num3), 57403 => K::Pad(P::Num4), 57404 => K::Pad(P::Num5),
            57405 => K::Pad(P::Num6), 57406 => K::Pad(P::Num7), 57407 => K::Pad(P::Num8),
            57408 => K::Pad(P::Num9), 57409 => K::Pad(P::Decimal), 57410 => K::Pad(P::Divide),
            57411 => K::Pad(P::Multiply), 57412 => K::Pad(P::Subtract), 57413 => K::Pad(P::Add),
            57414 => K::Pad(P::Enter), 57415 => K::Pad(P::Equal), 57416 => K::Pad(P::Comma),
            // keypad without Num Lock
            57417 => return Some((K::Left, K::Pad(P::Num4))),
            57418 => return Some((K::Right, K::Pad(P::Num6))),
            57419 => return Some((K::Up, K::Pad(P::Num8))),
            57420 => return Some((K::Down, K::Pad(P::Num2))),
            57421 => return Some((K::PageUp, K::Pad(P::Num9))),
            57422 => return Some((K::PageDown, K::Pad(P::Num3))),
            57423 => return Some((K::Home, K::Pad(P::Num7))),
            57424 => return Some((K::End, K::Pad(P::Num1))),
            57425 => return Some((K::Insert, K::Pad(P::Num0))),
            57426 => return Some((K::Delete, K::Pad(P::Decimal))),
            57427 => K::Pad(P::Num5),
            // media
            57428 => K::Media(Me::Play), 57429 => K::Media(Me::Pause),
            57430 => K::Media(Me::PlayPause), 57431 => K::Media(Me::Reverse),
            57432 => K::Media(Me::Stop), 57433 => K::Media(Me::FastForward),
            57434 => K::Media(Me::Rewind), 57435 => K::Media(Me::Next),
            57436 => K::Media(Me::Previous), 57437 => K::Media(Me::Record),
            57438 => K::Media(Me::LowerVolume), 57439 => K::Media(Me::RaiseVolume),
            57440 => K::Media(Me::MuteVolume),
            // modifiers
            57441 => K::Mod(Mo::LeftShift), 57442 => K::Mod(Mo::LeftControl),
            57443 => K::Mod(Mo::LeftAlt), 57444 => K::Mod(Mo::LeftSuper),
            57447 => K::Mod(Mo::RightShift), 57448 => K::Mod(Mo::RightControl),
            57449 => K::Mod(Mo::RightAlt), 57450 => K::Mod(Mo::RightSuper),
            57453 => K::Mod(Mo::AltGr), 57454 => K::Mod(Mo::IsoLevel5Shift),
            // the rest of the range, like Hyper and Meta
            57344..=57475 => K::Unknown,
            _ => return None,
        };
        Some((key, key))
    }

    #[rustfmt::skip]
    /// Returns the physical key that has this character in the US layout.
    const fn us_key(code: u32) -> Key {
        use Key as K;
        is! { code > 0x7F, return K::Unknown }
        match code as u8 {
            b'a' => K::A, b'b' => K::B, b'c' => K::C, b'd' => K::D, b'e' => K::E, b'f' => K::F,
            b'g' => K::G, b'h' => K::H, b'i' => K::I, b'j' => K::J, b'k' => K::K, b'l' => K::L,
            b'm' => K::M, b'n' => K::N, b'o' => K::O, b'p' => K::P, b'q' => K::Q, b'r' => K::R,
            b's' => K::S, b't' => K::T, b'u' => K::U, b'v' => K::V, b'w' => K::W, b'x' => K::X,
            b'y' => K::Y, b'z' => K::Z,
            b'1' => K::Digit1, b'2' => K::Digit2, b'3' => K::Digit3, b'4' => K::Digit4,
            b'5' => K::Digit5, b'6' => K::Digit6, b'7' => K::Digit7, b'8' => K::Digit8,
            b'9' => K::Digit9, b'0' => K::Digit0,
            b'`' => K::Backquote, b'-' => K::Minus, b'=' => K::Equal,
            b'[' => K::BracketLeft, b']' => K::BracketRight, b'\\' => K::Backslash,
            b';' => K::Semicolon, b'\'' => K::Quote,
            b',' => K::Comma, b'.' => K::Dot, b'/' => K::Slash,
            _ => K::Unknown,
        }
    }
}
