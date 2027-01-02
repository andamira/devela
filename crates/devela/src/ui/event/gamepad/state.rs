//
//! Accumulates mapped controls for one gamepad.
//

use crate::{ButtonChanges, ConstInit, EventGamepad, GamepadAxis, GamepadButton};

// Controls are dense, zero-based indices.
const AXES: usize = GamepadAxis::RightY as usize + 1; // 4
const BUTTONS: usize = GamepadButton::Guide as usize + 1; // 17
const _: () = assert!(BUTTONS <= u32::BITS as usize);

#[doc = crate::_tags!(event interaction)]
/// The latest known controls of one mapped gamepad.
#[doc = crate::_doc_meta!{
    location("ui/event", struct GamepadState),
    test_size_of2(GamepadState = {
        64: 48 align 4, 32: 48 align 4, 16a1: 46 align 1, 16a2: 46 align 2,
    }; niche !Option),
}]
/// Route each device's [changes][EventGamepad] to its own state in order.
/// Unobserved controls start at rest. Connection status and device identity
/// belong to the caller.
///
/// A button can have pressure without being held, or be held without reporting
/// pressure. Apply thresholds and dead zones when reading the controls.
///
/// Keep the original events for transitions such as a press and release
/// between two samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GamepadState {
    held: u32,
    axes: [i16; AXES],
    pressure: [u16; BUTTONS],
}

impl ConstInit for GamepadState {
    const INIT: Self = Self::new();
}
impl Default for GamepadState {
    fn default() -> Self {
        Self::new()
    }
}

impl GamepadState {
    /// Returns a gamepad with all controls at rest.
    #[must_use]
    pub const fn new() -> Self {
        Self { held: 0, axes: [0; AXES], pressure: [0; BUTTONS] }
    }

    /// Returns all controls to rest.
    pub const fn clear(&mut self) {
        *self = Self::new();
    }

    /// Applies a change from this gamepad.
    ///
    /// A repeat confirms a held button. Connection, disconnection and
    /// remapping clear all controls to prevent stale input.
    pub const fn apply(&mut self, event: EventGamepad) {
        use EventGamepad as G;
        match event {
            G::Connected | G::Disconnected | G::Remapped => self.clear(),
            G::Pressed(b) | G::Repeated(b) => self.held |= 1 << b as u8,
            G::Released(b) => self.held &= !(1 << b as u8),
            G::Axis(a, v) => self.axes[a as usize] = v,
            G::Pressure(b, v) => self.pressure[b as usize] = v,
        }
    }

    /// Applies an event and records digital transitions for this interval.
    ///
    /// Repeats repair held state silently. Device lifecycle events discard
    /// earlier changes so they cannot leak into a new mapping or connection.
    pub const fn apply_with(&mut self, event: EventGamepad, changes: &mut ButtonChanges) {
        use EventGamepad as G;
        let before = self.held;
        self.apply(event);
        match event {
            G::Pressed(_) | G::Released(_) => changes.record(before, self.held),
            G::Connected | G::Disconnected | G::Remapped => changes.clear(),
            G::Repeated(_) | G::Axis(..) | G::Pressure(..) => {}
        }
    }

    /// Whether the button is digitally held.
    #[must_use]
    pub const fn is_held(&self, button: GamepadButton) -> bool {
        self.held & (1 << button as u8) != 0
    }

    /// Returns button travel from zero at rest to `u16::MAX` at full pressure.
    #[must_use]
    pub const fn pressure(&self, button: GamepadButton) -> u16 {
        self.pressure[button as usize]
    }

    /// Returns signed stick deflection, positive rightward or downward.
    #[must_use]
    pub const fn axis(&self, axis: GamepadAxis) -> i16 {
        self.axes[axis as usize]
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use {EventGamepad as G, GamepadAxis as A, GamepadButton as B};

    #[test]
    fn gamepad_independent_controls() {
        const PAD: GamepadState = {
            let mut pad = GamepadState::new();
            pad.apply(G::Pressure(B::LeftTrigger, 32768));
            pad.apply(G::Pressed(B::Guide));
            pad.apply(G::Axis(A::RightY, i16::MIN));
            pad
        };
        let mut pad = PAD;
        assert![!pad.is_held(B::LeftTrigger)];
        assert_eq![pad.pressure(B::Guide), 0];
        pad.apply(G::Pressed(B::LeftTrigger));
        assert![pad.is_held(B::LeftTrigger)];
        pad.apply(G::Released(B::LeftTrigger));
        assert_eq![pad, PAD];
        pad.apply(G::Repeated(B::South));
        assert![pad.is_held(B::South) && pad.is_held(B::Guide)];
        assert_eq![pad.pressure(B::LeftTrigger), 32768];
        assert_eq![pad.axis(A::RightY), i16::MIN];
        assert_eq![pad.axis(A::LeftY), 0];
    }

    #[test]
    fn gamepad_lifecycle() {
        for event in [G::Connected, G::Disconnected, G::Remapped] {
            let mut pad = GamepadState::INIT;
            pad.apply(G::Pressed(B::Start));
            pad.apply(G::Pressure(B::Guide, u16::MAX));
            pad.apply(G::Axis(A::LeftX, i16::MAX));
            pad.apply(event);
            assert_eq![pad, GamepadState::default()];
        }
    }
}
