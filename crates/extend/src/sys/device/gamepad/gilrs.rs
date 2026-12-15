//
//!
//

use ::gilrs::{Axis as A, Button as B, EventType as E, GamepadId, Gilrs};
use devela::{DeviceId, Event, EventGamepad as G, GamepadAxis as Axis, GamepadButton as Button};
#[cfg(not(target_arch = "wasm32"))]
use devela::{Duration, RunWait, SystemInstant, TimeDeadline};
use devela::{IoError, IoResult, RunBackend, VecDeque, is};

#[doc = crate::_tags!(platform runtime)]
/// Standalone gamepad input through [Gilrs](https://docs.rs/gilrs/0.11/gilrs/struct.Gilrs.html).
#[doc = crate::_doc_meta!{
    location("sys/device/gamepad", struct GilrsBackend),
    // test_size_of(GilrsBackend = ), // TODO
}]
/// Reports existing devices first as connected. IDs are local to this host and
/// may be reused after disconnection. Uses Gilrs' default input filters.
/// Blocking waits are available on native targets.
pub struct GilrsBackend {
    inner: Gilrs,
    initial: VecDeque<DeviceId>,
}

impl GilrsBackend {
    /// Discovers connected gamepads without opening a window.
    pub fn open() -> IoResult<Self> {
        let inner = Gilrs::new().map_err(|e| IoError::other(e.to_string()))?;
        let initial = inner.gamepads().map(|(id, _)| Self::id(id)).collect();
        Ok(Self { inner, initial })
    }
    /// Lists connected devices as of the last processed event.
    pub fn gamepads(&self) -> impl Iterator<Item = (DeviceId, String)> {
        self.inner.gamepads().map(|(id, pad)| (Self::id(id), pad.name().to_owned()))
    }
    /// Returns the next portable event without blocking.
    pub fn poll_event(&mut self) -> Option<Event> {
        if let Some(id) = self.initial.pop_front() {
            return Some(G::Connected.into_event(id, None));
        }
        loop {
            let raw = self.inner.next_event()?;
            is! { let Some(event) = Self::translate(raw), return Some(event) }
        }
    }

    fn id(id: GamepadId) -> DeviceId {
        DeviceId(usize::from(id) as u32)
    }

    fn translate(raw: ::gilrs::Event) -> Option<Event> {
        let event = match raw.event {
            E::Connected => G::Connected,
            E::Disconnected => G::Disconnected,
            E::ButtonPressed(b, _) => G::Pressed(Self::button(b)?),
            E::ButtonReleased(b, _) => G::Released(Self::button(b)?),
            E::ButtonRepeated(b, _) => G::Repeated(Self::button(b)?),
            E::ButtonChanged(b, v, _) => G::pressure_f32(Self::button(b)?, v),
            E::AxisChanged(a, v, _) => Self::axis(a, v)?,
            _ => return None,
        };
        Some(event.into_event(Self::id(raw.id), None))
    }
    const fn axis(a: A, v: f32) -> Option<G> {
        // Gilrs uses positive Y upwards.
        Some(match a {
            A::LeftStickX => G::axis_f32(Axis::LeftX, v),
            A::LeftStickY => G::axis_f32(Axis::LeftY, -v),
            A::RightStickX => G::axis_f32(Axis::RightX, v),
            A::RightStickY => G::axis_f32(Axis::RightY, -v),
            _ => return None,
        })
    }
    const fn button(b: B) -> Option<Button> {
        Some(match b {
            B::LeftTrigger => Button::LeftShoulder,
            B::RightTrigger => Button::RightShoulder,
            B::LeftTrigger2 => Button::LeftTrigger,
            B::RightTrigger2 => Button::RightTrigger,
            B::Select => Button::Back,
            B::Mode => Button::Guide,
            B::LeftThumb => Button::LeftStick,
            B::RightThumb => Button::RightStick,
            B::South => Button::South,
            B::North => Button::North,
            B::East => Button::East,
            B::West => Button::West,
            B::Start => Button::Start,
            B::DPadLeft => Button::DPadLeft,
            B::DPadRight => Button::DPadRight,
            B::DPadUp => Button::DPadUp,
            B::DPadDown => Button::DPadDown,
            _ => return None,
        })
    }
}

impl RunBackend for GilrsBackend {
    type Context<'a> = ();
    type Event = Event;
    type Error = IoError;
    fn context(&mut self) {}
    fn collect_events(&mut self, out: &mut [Event]) -> IoResult<usize> {
        for (i, slot) in out.iter_mut().enumerate() {
            let Some(event) = self.poll_event() else { return Ok(i) };
            *slot = event;
        }
        Ok(out.len())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl RunWait<SystemInstant> for GilrsBackend {
    type Source = SystemInstant;
    type Event = Event;
    type Error = IoError;
    fn wait_config(&self) {}
    fn wait_event_until(
        &mut self,
        deadline: TimeDeadline<SystemInstant>,
    ) -> IoResult<Option<Event>> {
        loop {
            let dt = deadline.remaining::<SystemInstant>();
            if dt == Some(Duration::ZERO) {
                return Ok(None);
            }
            if let Some(id) = self.initial.pop_front() {
                return Ok(Some(G::Connected.into_event(id, None)));
            }
            let timeout = dt.map(|d| {
                Duration::from_millis(d.as_nanos().div_ceil(1_000_000).min(3_600_000) as u64)
            });
            if let Some(raw) = self.inner.next_event_blocking(timeout) {
                if let Some(event) = Self::translate(raw) {
                    return Ok(Some(event));
                }
            }
        }
    }
}

#[test]
fn gilrs_controls() {
    assert_eq!(GilrsBackend::axis(A::LeftStickY, 1.), Some(G::Axis(Axis::LeftY, i16::MIN)));
    assert_eq!(GilrsBackend::axis(A::RightStickX, 1.), Some(G::Axis(Axis::RightX, i16::MAX)));
    assert_eq!(GilrsBackend::button(B::LeftTrigger), Some(Button::LeftShoulder));
    assert_eq!(GilrsBackend::button(B::RightTrigger2), Some(Button::RightTrigger));
    assert_eq!(GilrsBackend::button(B::Unknown), None);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a native Gilrs input service"]
fn gilrs_initial_events() -> IoResult<()> {
    let mut host = GilrsBackend::open()?;
    host.initial = [DeviceId(4), DeviceId(9)].into();
    let mut out = [Event::default()];
    assert_eq!(host.collect_events(&mut [])?, 0);
    assert_eq!(host.collect_events(&mut out)?, 1);
    assert_eq!(out[0], G::Connected.into_event(DeviceId(4), None));
    let expired = TimeDeadline::after::<SystemInstant>(Duration::ZERO).unwrap();
    assert!(host.wait_event_until(expired)?.is_none());
    let event = host.wait_event_until(TimeDeadline::Never)?;
    assert_eq!(event, Some(G::Connected.into_event(DeviceId(9), None)));
    Ok(())
}
