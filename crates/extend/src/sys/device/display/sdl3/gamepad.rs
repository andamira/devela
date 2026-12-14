//! SDL owns the event queue. Hold an open handle for each mapped instance.
use ::sdl3::{
    GamepadSubsystem,
    event::Event as E,
    gamepad::{Axis as A, Button as B, Gamepad},
};
use devela::{
    DeviceId, Event, EventGamepad as G, GamepadAxis as Axis, GamepadButton as Button, IoError,
    IoResult,
};
use std::collections::BTreeMap;

pub(super) struct Pads {
    active: BTreeMap<u32, Gamepad>,
    subsystem: GamepadSubsystem,
}

impl Pads {
    pub(super) fn open() -> IoResult<Self> {
        // SDL queues GamepadAdded for existing controllers at initialization.
        let subsystem = ::sdl3::init().and_then(|s| s.gamepad()).map_err(IoError::other)?;
        Ok(Self { active: BTreeMap::new(), subsystem })
    }

    pub(super) fn translate(&mut self, raw: E) -> IoResult<Option<Event>> {
        let (id, event) = match raw {
            E::GamepadAdded { which, .. } if !self.active.contains_key(&which.raw()) => {
                match self.subsystem.open(which) {
                    Ok(pad) => {
                        self.active.insert(which.raw(), pad);
                    }
                    Err(_) if !self.subsystem.is_gamepad(which) => return Ok(None),
                    Err(e) => return Err(IoError::other(e)),
                }
                (which, G::Connected)
            }
            E::GamepadRemoved { which, .. } if self.active.remove(&which.raw()).is_some() => {
                (which, G::Disconnected)
            }
            E::GamepadRemapped { which, .. } if self.active.contains_key(&which.raw()) => {
                (which, G::Remapped)
            }
            E::GamepadAxisMotion { which, axis, value, .. }
                if self.active.contains_key(&which.raw()) =>
            {
                (which, Self::axis(axis, value))
            }
            E::GamepadButtonDown { which, button, .. }
            | E::GamepadButtonUp { which, button, .. }
                if self.active.contains_key(&which.raw()) =>
            {
                let Some(b) = Self::button(button) else { return Ok(None) };
                (
                    which,
                    if matches!(raw, E::GamepadButtonDown { .. }) {
                        G::Pressed(b)
                    } else {
                        G::Released(b)
                    },
                )
            }
            _ => return Ok(None),
        };
        Ok(Some(event.into_event(DeviceId(id.raw()), None)))
    }

    fn axis(axis: A, value: i16) -> G {
        match axis {
            A::LeftX => G::Axis(Axis::LeftX, value),
            A::LeftY => G::Axis(Axis::LeftY, value),
            A::RightX => G::Axis(Axis::RightX, value),
            A::RightY => G::Axis(Axis::RightY, value),
            A::TriggerLeft | A::TriggerRight => {
                let b =
                    if axis == A::TriggerLeft { Button::LeftTrigger } else { Button::RightTrigger };
                let v = value.max(0) as u16;
                G::Pressure(b, (v << 1) | (v >> 14))
            }
        }
    }

    fn button(b: B) -> Option<Button> {
        Some(match b {
            B::South => Button::South,
            B::North => Button::North,
            B::East => Button::East,
            B::West => Button::West,
            B::LeftShoulder => Button::LeftShoulder,
            B::RightShoulder => Button::RightShoulder,
            B::LeftStick => Button::LeftStick,
            B::RightStick => Button::RightStick,
            B::Back => Button::Back,
            B::Start => Button::Start,
            B::Guide => Button::Guide,
            B::DPadLeft => Button::DPadLeft,
            B::DPadRight => Button::DPadRight,
            B::DPadUp => Button::DPadUp,
            B::DPadDown => Button::DPadDown,
            _ => return None,
        })
    }
}

#[test]
fn sdl3_controls() {
    assert_eq!(Pads::axis(A::LeftY, i16::MIN), G::Axis(Axis::LeftY, i16::MIN));
    assert_eq!(Pads::axis(A::TriggerRight, i16::MAX), G::Pressure(Button::RightTrigger, u16::MAX));
    assert_eq!(Pads::axis(A::TriggerLeft, -1), G::Pressure(Button::LeftTrigger, 0));
    assert_eq!(Pads::button(B::LeftShoulder), Some(Button::LeftShoulder));
}
