//
//! Physical host keys held across emulated frames.
//

use devela::{EventKey, Key, KeyMod, KeyPad, KeyState};
use devela_micros::{SpectrumKey as K, SpectrumKeys};

// Keep each host key's contribution until that same physical key is released.
// Several keys can share one Spectrum matrix bit (e.g. Left and 5).
#[derive(Default)]
pub(super) struct Keyboard {
    held: Vec<(Key, K, Option<K>)>,
}

impl Keyboard {
    pub(super) fn snapshot(&self) -> SpectrumKeys {
        let mut keys = SpectrumKeys::NONE;
        // A host Shift used to produce punctuation must not accidentally turn
        // a synthesized Symbol Shift chord into Extended Mode.
        let symbol = self.held.iter().any(|&(_, _, extra)| extra == Some(K::SymbolShift));
        for &(_, key, extra) in &self.held {
            if symbol && key == K::CapsShift && extra.is_none() {
                continue;
            }
            keys = keys.with(key);
            if let Some(extra) = extra {
                keys = keys.with(extra);
            }
        }
        keys
    }

    pub(super) fn update(&mut self, event: EventKey) {
        let key = if event.physical == Key::Unknown { event.semantic } else { event.physical };
        let held = self.held.iter().position(|&(host, _, _)| host == key);
        if event.state == KeyState::Release {
            if let Some(i) = held {
                self.held.swap_remove(i);
            }
        } else if held.is_none()
            && let Some((primary, extra)) = mapping(key, event.semantic)
        {
            self.held.push((key, primary, extra));
        }
    }
}

// Alphanumerics stay positional to preserve the original keyboard and game
// controls. Punctuation positions use their layout-dependent character.
#[rustfmt::skip]
fn mapping(physical: Key, semantic: Key) -> Option<(K, Option<K>)> {
    let caps = |k| Some((k, Some(K::CapsShift)));
    let symbol = |k| Some((k, Some(K::SymbolShift)));
    let key = match physical {
        Key::Mod(KeyMod::LeftShift | KeyMod::RightShift) => K::CapsShift,
        Key::Mod(KeyMod::LeftControl | KeyMod::RightControl) => K::SymbolShift,
        Key::Backspace | Key::Delete => return caps(K::Num0),
        Key::Left => return caps(K::Num5),
        Key::Down => return caps(K::Num6),
        Key::Up => return caps(K::Num7),
        Key::Right => return caps(K::Num8),
        Key::Escape => return caps(K::Num1), // EDIT
        Key::CapsLock => return caps(K::Num2),
        Key::Pause => return caps(K::Space), // BREAK
        Key::Tab => return Some((K::SymbolShift, Some(K::CapsShift))),
        Key::Enter | Key::Pad(KeyPad::Enter) => K::Enter,
        Key::Space => K::Space,
        Key::Digit1 | Key::Pad(KeyPad::Num1) => K::Num1,
        Key::Digit2 | Key::Pad(KeyPad::Num2) => K::Num2,
        Key::Digit3 | Key::Pad(KeyPad::Num3) => K::Num3,
        Key::Digit4 | Key::Pad(KeyPad::Num4) => K::Num4,
        Key::Digit5 | Key::Pad(KeyPad::Num5) => K::Num5,
        Key::Digit6 | Key::Pad(KeyPad::Num6) => K::Num6,
        Key::Digit7 | Key::Pad(KeyPad::Num7) => K::Num7,
        Key::Digit8 | Key::Pad(KeyPad::Num8) => K::Num8,
        Key::Digit9 | Key::Pad(KeyPad::Num9) => K::Num9,
        Key::Digit0 | Key::Pad(KeyPad::Num0) => K::Num0,
        Key::Pad(KeyPad::Add) => return symbol(K::K),
        Key::Pad(KeyPad::Subtract) => return symbol(K::J),
        Key::Pad(KeyPad::Multiply) => return symbol(K::B),
        Key::Pad(KeyPad::Divide) => return symbol(K::V),
        Key::Pad(KeyPad::Equal) => return symbol(K::L),
        Key::Pad(KeyPad::Decimal) => return symbol(K::M),
        Key::Pad(KeyPad::Comma) => return symbol(K::N),
        Key::A => K::A, Key::B => K::B, Key::C => K::C, Key::D => K::D, Key::E => K::E,
        Key::F => K::F, Key::G => K::G, Key::H => K::H, Key::I => K::I, Key::J => K::J,
        Key::K => K::K, Key::L => K::L, Key::M => K::M, Key::N => K::N, Key::O => K::O,
        Key::P => K::P, Key::Q => K::Q, Key::R => K::R, Key::S => K::S, Key::T => K::T,
        Key::U => K::U, Key::V => K::V, Key::W => K::W, Key::X => K::X, Key::Y => K::Y,
        Key::Z => K::Z,
        _ => return symbol(punctuation(semantic)?),
    };
    Some((key, None))
}

#[rustfmt::skip]
fn punctuation(key: Key) -> Option<K> {
    Some(match key {
        Key::Char('!') => K::Num1, Key::Char('@') => K::Num2,
        Key::Char('#') => K::Num3, Key::Char('$') => K::Num4,
        Key::Char('%') => K::Num5, Key::Char('&') => K::Num6,
        Key::Char('\'') | Key::Quote => K::Num7,
        Key::Char('(') => K::Num8, Key::Char(')') => K::Num9,
        Key::Char('_') => K::Num0,
        Key::Char('<') => K::R, Key::Char('>') => K::T,
        Key::Char('^' | '↑') => K::H,
        Key::Char(';') | Key::Semicolon => K::O,
        Key::Char('"') => K::P,
        Key::Char('-') | Key::Minus => K::J,
        Key::Char('+') => K::K,
        Key::Char('=') | Key::Equal => K::L,
        Key::Char(':') => K::Z, Key::Char('£') => K::X, Key::Char('?') => K::C,
        Key::Char('/') | Key::Slash => K::V, Key::Char('*') => K::B,
        Key::Char(',') | Key::Comma => K::N, Key::Char('.') | Key::Dot => K::M,
        _ => return None,
    })
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela::KeyMods;

    fn press(k: Key) -> EventKey {
        EventKey::press(k)
    }
    fn release(k: Key) -> EventKey {
        press(k).with_state(KeyState::Release)
    }

    #[test]
    fn held_chord() {
        let mut keyboard = Keyboard::default();
        keyboard.update(press(Key::Mod(KeyMod::LeftShift)));
        keyboard.update(press(Key::Mod(KeyMod::RightShift)));
        keyboard.update(press(Key::Digit2));
        keyboard.update(release(Key::Mod(KeyMod::LeftShift)));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE.with(K::CapsShift).with(K::Num2));
        keyboard.update(release(Key::Digit2));
        keyboard.update(release(Key::Mod(KeyMod::RightShift)));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE);
    }

    #[test]
    fn special_keys_and_overlapping_chords() {
        let mut keyboard = Keyboard::default();
        for (host, key) in [
            (Key::Backspace, K::Num0),
            (Key::Delete, K::Num0),
            (Key::Left, K::Num5),
            (Key::Down, K::Num6),
            (Key::Up, K::Num7),
            (Key::Right, K::Num8),
            (Key::Escape, K::Num1),
            (Key::CapsLock, K::Num2),
            (Key::Pause, K::Space),
        ] {
            keyboard.update(press(host));
            assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE.with(K::CapsShift).with(key));
            keyboard.update(release(host));
            assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE);
        }
        keyboard.update(press(Key::Left));
        keyboard.update(press(Key::Digit5));
        keyboard.update(press(Key::Backspace));
        keyboard.update(release(Key::Left));
        assert_eq!(
            keyboard.snapshot(),
            SpectrumKeys::NONE.with(K::CapsShift).with(K::Num5).with(K::Num0)
        );
        keyboard.update(release(Key::Backspace));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE.with(K::Num5));
        keyboard.update(release(Key::Digit5));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE);
        keyboard.update(press(Key::Tab));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE.with(K::CapsShift).with(K::SymbolShift));
    }

    #[test]
    fn punctuation_and_keypad() {
        let mut keyboard = Keyboard::default();
        let shift = Key::Mod(KeyMod::LeftShift);
        keyboard.update(press(shift));
        // A Spanish physical slash is '-' or '_' rather than '/'.
        let event = EventKey::new(Key::Char('_'), Key::Slash, KeyMods::new(), KeyState::Press);
        keyboard.update(event);
        keyboard.update(event.with_state(KeyState::Repeat));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE.with(K::SymbolShift).with(K::Num0));
        keyboard.update(release(shift));
        // Release may have a different semantic character after releasing Shift.
        keyboard.update(EventKey::new(
            Key::Char('-'),
            Key::Slash,
            KeyMods::new(),
            KeyState::Release,
        ));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE);
        keyboard.update(press(Key::Pad(KeyPad::Num1)));
        keyboard.update(press(Key::Digit1));
        keyboard.update(release(Key::Pad(KeyPad::Num1)));
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE.with(K::Num1));
    }
    #[test]
    #[ignore = "requires the standard 48K SPECTRUM_ROM path"]
    fn basic_edit_with_rom() {
        use devela_micros::Spectrum48Machine;
        use std::{env, fs};
        let rom = fs::read(env::var_os("SPECTRUM_ROM").unwrap()).unwrap();
        let mut ram = [0; 49152];
        let mut guest = Spectrum48Machine::boot(rom.as_slice().try_into().unwrap(), &mut ram);
        let mut keyboard = Keyboard::default();
        for _ in 0..200 {
            guest.frame().unwrap();
        }
        // PRINT 2+4, delete 4, then enter 3 instead.
        for event in [
            press(Key::P),
            press(Key::Digit2),
            EventKey::new(Key::Char('+'), Key::BracketRight, KeyMods::new(), KeyState::Press),
            press(Key::Digit4),
            press(Key::Backspace),
            press(Key::Digit3),
            press(Key::Enter),
        ] {
            keyboard.update(event);
            guest.bus.keys = keyboard.snapshot();
            for _ in 0..5 {
                guest.frame().unwrap();
            }
            keyboard.update(event.with_state(KeyState::Release));
            guest.bus.keys = keyboard.snapshot();
            for _ in 0..5 {
                guest.frame().unwrap();
            }
        }
        let fingerprint = guest
            .bus
            .screen()
            .iter()
            .fold(0xCBF29CE484222325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001B3));
        assert_eq!(fingerprint, 0x2C3437B5F5E73A37);
    }
}
