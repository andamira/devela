//
//! Digital transitions over a caller-defined interval.
//

use crate::{ConstInit, EventButton, EventButtonState, EventButtons, GamepadButton, KeyState};

#[doc = crate::_tags!(event interaction)]
/// Digital presses and releases observed during one interval.
#[doc = crate::_doc_meta!{
    location("ui/event", struct ButtonChanges),
    test_size_of2(ButtonChanges = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
/// Keep one accumulator per device and group of up to 32 controls.
/// A short tap sets both bits even if the button is up at the end.
/// Clear the changes at the next update boundary, retaining held state.
/// Keep the original events when order or multiplicity matters.
///
/// Use [`GamepadState::apply_with`][crate::GamepadState::apply_with] for a gamepad.
/// For keyboard input assign each tracked key a distinct bit. On focus loss
/// reset both held state and changes without synthesizing releases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ButtonChanges {
    /// Bits that transitioned from up to down.
    pub pressed: u32,
    /// Bits that transitioned from down to up.
    pub released: u32,
}
impl ConstInit for ButtonChanges {
    const INIT: Self = Self::new();
}

impl ButtonChanges {
    /// Starts an empty interval.
    #[must_use]
    pub const fn new() -> Self {
        Self { pressed: 0, released: 0 }
    }

    /// Discards all observed transitions.
    pub const fn clear(&mut self) {
        *self = Self::new();
    }

    /// Records successive held masks. Call once per change to retain short taps.
    pub const fn record(&mut self, before: u32, after: u32) {
        self.pressed |= !before & after;
        self.released |= before & !after;
    }

    /// Combines adjacent intervals sharing the same mapping and continuous held state.
    /// Start a new accumulation after cancellation, remapping or disconnection.
    pub const fn merge(&mut self, other: Self) {
        self.pressed |= other.pressed;
        self.released |= other.released;
    }

    /// Updates the caller's held mask for a key reporting both presses and releases.
    /// A repeat restores missing held bits without reporting a fresh press.
    /// For press-only sources, record occurrences directly in [`Self::pressed`].
    pub const fn apply_key(&mut self, held: &mut u32, mask: u32, state: KeyState) {
        let before = *held;
        match state {
            KeyState::Press => *held |= mask,
            KeyState::Release => *held &= !mask,
            KeyState::Repeat => {
                *held |= mask;
                return;
            }
        }
        self.record(before, *held);
    }

    /// Applies the explicit button change from a mouse or pointer event.
    /// Motion and buttons without a normalized role leave the mask unchanged.
    pub const fn apply_button(
        &mut self,
        held: &mut EventButtons,
        button: Option<EventButton>,
        state: EventButtonState,
    ) {
        let Some(button) = button else { return };
        let before = held.bits();
        match state {
            EventButtonState::Pressed => *held = held.with(button.to_mask()),
            EventButtonState::Released => held.remove(button.to_mask()),
            EventButtonState::Moved => return,
        }
        self.record(before as u32, held.bits() as u32);
    }

    /// Whether this normalized mouse or pointer button went down.
    #[must_use]
    pub const fn button_pressed(&self, button: EventButton) -> bool {
        self.pressed & button.to_mask().bits() as u32 != 0
    }

    /// Whether this normalized mouse or pointer button went up.
    #[must_use]
    pub const fn button_released(&self, button: EventButton) -> bool {
        self.released & button.to_mask().bits() as u32 != 0
    }

    /// Whether this gamepad button went down during the interval.
    #[must_use]
    pub const fn gamepad_pressed(&self, button: GamepadButton) -> bool {
        self.pressed & (1 << button as u8) != 0
    }

    /// Whether this gamepad button went up during the interval.
    #[must_use]
    pub const fn gamepad_released(&self, button: GamepadButton) -> bool {
        self.released & (1 << button as u8) != 0
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::{EventGamepad as G, GamepadState};

    #[test]
    fn button_changes_splits() {
        // Every six-event press/release trace, including duplicates and short taps.
        for trace in 0..64 {
            for split in 0..=6 {
                let mut pad = GamepadState::new();
                let mut mouse = EventButtons::new();
                let mut keys = 0;
                let mut all = ButtonChanges::new();
                let mut first = ButtonChanges::new();
                let mut last = ButtonChanges::new();
                let mut buttons = ButtonChanges::new();
                for i in 0..6 {
                    let down = trace & (1 << i) != 0;
                    let g = if down { G::Pressed } else { G::Released };
                    pad.apply_with(g(GamepadButton::South), &mut all);
                    let part = if i < split { &mut first } else { &mut last };
                    part.apply_key(
                        &mut keys,
                        1,
                        if down { KeyState::Press } else { KeyState::Release },
                    );
                    let state =
                        if down { EventButtonState::Pressed } else { EventButtonState::Released };
                    buttons.apply_button(&mut mouse, Some(EventButton::Left), state);
                }
                first.merge(last);
                assert_eq![first, all];
                assert_eq![buttons, all];
                assert_eq![keys, mouse.bits() as u32];
                assert_eq![keys != 0, pad.is_held(GamepadButton::South)];
            }
        }
    }

    #[test]
    fn button_changes_pointer() {
        let mut held = EventButtons::new();
        let mut changes = ButtonChanges::new();
        let right = Some(EventButton::Right);
        changes.apply_button(&mut held, right, EventButtonState::Pressed);
        changes.apply_button(&mut held, None, EventButtonState::Moved);
        assert_eq![held, EventButton::Right.to_mask()];
        changes.apply_button(&mut held, right, EventButtonState::Released);
        assert![changes.button_pressed(EventButton::Right)];
        assert![changes.button_released(EventButton::Right)];
        assert![!changes.button_pressed(EventButton::Left)];
    }

    #[test]
    fn button_changes_boundaries() {
        const TAP: ButtonChanges = {
            let mut pad = GamepadState::new();
            let mut changes = ButtonChanges::new();
            pad.apply_with(G::Pressed(GamepadButton::Guide), &mut changes);
            pad.apply_with(G::Released(GamepadButton::Guide), &mut changes);
            changes
        };
        assert![TAP.gamepad_pressed(GamepadButton::Guide)];
        assert![TAP.gamepad_released(GamepadButton::Guide)];
        let mut changes = TAP;
        let mut pad = GamepadState::new();
        pad.apply_with(G::Remapped, &mut changes);
        pad.apply_with(G::Repeated(GamepadButton::East), &mut changes);
        assert![pad.is_held(GamepadButton::East)];
        let mut held = 0;
        changes.apply_key(&mut held, 2, KeyState::Repeat);
        assert_eq![held, 2];
        assert_eq![changes, ButtonChanges::new()];
        changes.apply_key(&mut held, 1, KeyState::Press);
        changes.clear();
        changes.apply_key(&mut held, 2, KeyState::Release);
        assert_eq![held, 1];
        assert_eq![changes, ButtonChanges { pressed: 0, released: 2 }];
    }
}
