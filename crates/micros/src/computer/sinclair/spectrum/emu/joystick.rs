//
//! Defines [`SpectrumJoystick`].
//

use crate::{SpectrumKey as K, is};
use devela::Key;

#[doc = crate::_tags!(hw interaction)]
/// The joysticks that a [`SpectrumKeyboard`][crate::SpectrumKeyboard] can act as.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", enum SpectrumJoystick),
    test_size_of(SpectrumJoystick = 1|8; niche Option),
}]
/// They are moved with the arrows of the host, and <kbd>Tab</kbd> is the fire button,
/// or with a gamepad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpectrumJoystick {
    /// The Kempston interface, that is read in its own port.
    Kempston,
    /// The first one of the Sinclair Interface 2,
    /// that presses the keys 6, 7, 8 and 9, and 0 to fire.
    Sinclair,
    /// The ones of Protek and AGF, that press the keys of the cursor
    /// without <kbd>Caps Shift</kbd>: 5, 6, 7 and 8, and 0 to fire.
    Cursor,
}

/// What a host key presses in the machine.
#[derive(Clone, Copy, Debug)]
pub(super) enum Pressed {
    /// One or two keys.
    Keys(K, Option<K>),
    /// A bit of the Kempston joystick.
    Kempston(u8),
}

impl SpectrumJoystick {
    /// Returns whether a host key is the fire button.
    pub(super) const fn is_fire(host: Key) -> bool {
        matches!(host, Key::Tab)
    }
    /// Returns whether a host key is one of the directions.
    pub(super) const fn is_direction(host: Key) -> bool {
        matches!(host, Key::Right | Key::Left | Key::Down | Key::Up)
    }
    /// Returns what a host key presses, if it's one of the joystick.
    pub(super) const fn press(self, host: Key) -> Option<Pressed> {
        Some(self.press_bit(match host {
            Key::Right => 0,
            Key::Left => 1,
            Key::Down => 2,
            Key::Up => 3,
            _ => is![Self::is_fire(host), 4, return None],
        }))
    }
    /// Returns what is pressed by each of the 5 bits of a Kempston joystick.
    pub(super) const fn press_bit(self, bit: usize) -> Pressed {
        match self {
            Self::Kempston => Pressed::Kempston(1 << bit),
            Self::Sinclair => {
                Pressed::Keys([K::Num7, K::Num6, K::Num8, K::Num9, K::Num0][bit], None)
            }
            Self::Cursor => Pressed::Keys([K::Num8, K::Num5, K::Num6, K::Num7, K::Num0][bit], None),
        }
    }
    /// Removes the directions that are opposite, impossible in the real one.
    pub(super) const fn without_opposites(mut bits: u8) -> u8 {
        is! { bits & 0b0011 == 0b0011, bits &= !0b0011 }
        is! { bits & 0b1100 == 0b1100, bits &= !0b1100 }
        bits
    }
}
