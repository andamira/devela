//
//! Mapped gamepad input.
//

use crate::{DeviceId, Event, EventKind, EventTarget, EventTimestamp};

#[rustfmt::skip]
#[doc = crate::_tags!(event interaction)]
/// A physical control on a mapped gamepad.
#[doc = crate::_doc_meta!{
    location("ui/event", enum GamepadButton),
    test_size_of2(GamepadButton = 1 align 1; niche Option),
}]
/// Face buttons use positions so printed labels and confirm/cancel bindings
/// can vary independently. Stick buttons represent clicks.
#[repr(u8)]
#[non_exhaustive]
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GamepadButton {
    South, East, West, North,
    DPadUp, DPadDown, DPadLeft, DPadRight,
    LeftShoulder, RightShoulder,
    LeftTrigger, RightTrigger,
    LeftStick, RightStick,
    Back, Start, Guide,
}

#[rustfmt::skip]
#[doc = crate::_tags!(event interaction)]
/// A centered stick axis. Positive motion is rightward or downward.
#[doc = crate::_doc_meta!{
    location("ui/event", enum GamepadAxis),
    test_size_of2(GamepadAxis = 1 align 1; niche Option),
}]
#[repr(u8)]
#[non_exhaustive]
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GamepadAxis {
    LeftX, LeftY, RightX, RightY,
}

#[doc = crate::_tags!(event interaction)]
/// A mapped gamepad change, routed through [`EventTarget::Device`].
#[doc = crate::_doc_meta!{
    location("ui/event", enum EventGamepad),
    test_size_of2(EventGamepad = {
        64: 4 align 2, 32: 4 align 2, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche Option),
}]
/// Pressure and digital edges are independent. A trigger can produce pressure
/// alone. Apply thresholds, dead zones and action bindings at the consumer.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventGamepad {
    /// A gamepad became available.
    Connected,
    /// The device left. Discard its held controls.
    Disconnected,
    /// The device mapping changed. Refresh its control state.
    Remapped,
    /// A button became pressed.
    Pressed(GamepadButton),
    /// A held button repeated.
    Repeated(GamepadButton),
    /// A button was released.
    Released(GamepadButton),
    /// Signed deflection over the full i16 range, centered at zero.
    Axis(GamepadAxis, i16),
    /// Button travel from zero (rest) to u16::MAX (fully depressed).
    Pressure(GamepadButton, u16),
}

impl EventGamepad {
    /// Converts normalized stick motion to the full signed range.
    /// Rounds to nearest, saturating outside `[-1, 1]`. NaN maps to center.
    #[must_use]
    pub const fn axis_f32(axis: GamepadAxis, value: f32) -> Self {
        let v = value as f64;
        let scaled = if v < 0.0 { v * 32768.0 - 0.5 } else { v * 32767.0 + 0.5 };
        Self::Axis(axis, scaled as i16)
    }

    /// Converts normalized travel to the full unsigned range.
    /// Rounds to nearest, saturating outside `[0, 1]`. NaN maps to rest.
    #[must_use]
    pub const fn pressure_f32(button: GamepadButton, value: f32) -> Self {
        Self::Pressure(button, (value as f64 * 65535.0 + 0.5) as u16)
    }

    /// Attaches device identity and an optional backend timestamp.
    #[must_use]
    pub const fn into_event(self, device: DeviceId, emitted: Option<EventTimestamp>) -> Event {
        Event::new_with(EventTarget::Device(device), EventKind::Gamepad(self), emitted)
    }
}
impl From<EventGamepad> for EventKind {
    fn from(value: EventGamepad) -> Self {
        Self::Gamepad(value)
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::{EventTag, EventTagSet};

    #[test]
    fn gamepad_routing() {
        const PAD: EventGamepad = EventGamepad::Pressed(GamepadButton::South);
        const E: Event = PAD.into_event(DeviceId(42), None);
        assert_eq![E.target, EventTarget::Device(DeviceId(42))];
        assert_eq![E.some_gamepad(), Some(&PAD)];
        assert![E.is_gamepad() && E.has_tag(EventTag::Gamepad)];
        assert![E.is_in(EventTagSet::INPUT)];
        assert![!E.is_in(EventTagSet::POINTING)];
        assert![EventKind::None.some_gamepad().is_none()];
    }
    #[test]
    fn gamepad_ranges() {
        use EventGamepad as G;
        use GamepadAxis::LeftY;
        use GamepadButton::LeftTrigger;
        for (v, n) in [(-1., i16::MIN), (0., 0), (1., i16::MAX), (2., i16::MAX), (f32::NAN, 0)] {
            assert_eq![G::axis_f32(LeftY, v), G::Axis(LeftY, n)];
        }
        for (v, n) in [(-1., 0), (0., 0), (0.5, 32768), (1., u16::MAX), (f32::NAN, 0)] {
            assert_eq![G::pressure_f32(LeftTrigger, v), G::Pressure(LeftTrigger, n)];
        }
    }
}
