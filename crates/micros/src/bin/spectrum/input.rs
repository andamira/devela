//
//! Physical host keys held across emulated frames.
//

use devela_micros::devela::{Key, KeyMod, KeyState};
use devela_micros::{SpectrumKey as K, SpectrumKeys};

#[derive(Default)]
pub(super) struct Keyboard {
    keys: SpectrumKeys,
    shift: [bool; 2],
    control: [bool; 2],
}

impl Keyboard {
    pub(super) fn snapshot(&self) -> SpectrumKeys {
        let mut keys = self.keys;
        if self.shift.contains(&true) {
            keys = keys.with(K::CapsShift);
        }
        if self.control.contains(&true) {
            keys = keys.with(K::SymbolShift);
        }
        keys
    }

    #[rustfmt::skip]
    pub(super) fn update(&mut self, key: Key, state: KeyState) {
        let down = state != KeyState::Release;
        let key = match key {
            Key::Mod(KeyMod::LeftShift) => { self.shift[0] = down; return; }
            Key::Mod(KeyMod::RightShift) => { self.shift[1] = down; return; }
            Key::Mod(KeyMod::LeftControl) => { self.control[0] = down; return; }
            Key::Mod(KeyMod::RightControl) => { self.control[1] = down; return; }
            Key::Enter => K::Enter, Key::Space => K::Space,
            Key::Digit1 => K::Num1, Key::Digit2 => K::Num2, Key::Digit3 => K::Num3,
            Key::Digit4 => K::Num4, Key::Digit5 => K::Num5, Key::Digit6 => K::Num6,
            Key::Digit7 => K::Num7, Key::Digit8 => K::Num8, Key::Digit9 => K::Num9,
            Key::Digit0 => K::Num0,
            Key::A => K::A, Key::B => K::B, Key::C => K::C, Key::D => K::D, Key::E => K::E,
            Key::F => K::F, Key::G => K::G, Key::H => K::H, Key::I => K::I, Key::J => K::J,
            Key::K => K::K, Key::L => K::L, Key::M => K::M, Key::N => K::N, Key::O => K::O,
            Key::P => K::P, Key::Q => K::Q, Key::R => K::R, Key::S => K::S, Key::T => K::T,
            Key::U => K::U, Key::V => K::V, Key::W => K::W, Key::X => K::X, Key::Y => K::Y,
            Key::Z => K::Z,
            _ => return,
        };
        self.keys = if down { self.keys.with(key) } else { self.keys.without(key) };
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn held_chord() {
        let mut keyboard = Keyboard::default();
        keyboard.update(Key::Mod(KeyMod::LeftShift), KeyState::Press);
        keyboard.update(Key::Mod(KeyMod::RightShift), KeyState::Press);
        keyboard.update(Key::Digit2, KeyState::Press);
        keyboard.update(Key::Mod(KeyMod::LeftShift), KeyState::Release);
        assert!(keyboard.snapshot().is_pressed(K::CapsShift));
        assert!(keyboard.snapshot().is_pressed(K::Num2));
        keyboard.update(Key::Digit2, KeyState::Release);
        keyboard.update(Key::Mod(KeyMod::RightShift), KeyState::Release);
        assert_eq!(keyboard.snapshot(), SpectrumKeys::NONE);
    }
}
