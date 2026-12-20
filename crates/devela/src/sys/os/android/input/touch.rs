//! Touchscreen motion projected into window coordinates.

use crate::EventPointer;
#[crate::macro_apply(crate::_android)]
use {
    super::_raw::*,
    crate::{
        EventButton, EventButtonState, EventButtons, EventPointerKind, KeyMods, c_void,
        f32bits_niche,
    },
};

#[doc = crate::_tags!(android event interaction)]
/// A touchscreen sample or cancellation of the current gesture.
#[doc = crate::_doc_meta!{
    location("sys/os/android", enum AndroidTouch),
    #[cfg(target_pointer_width = "32")]
    test_size_of(AndroidTouch = 40|320; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(AndroidTouch = 48|384; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AndroidTouch {
    /// A contact in window pixels. IDs persist across pointer index changes.
    Pointer {
        /// Current position and pressure. Deltas and modifiers are not tracked.
        event: EventPointer,
        /// Contacts in this packet, including a departing contact.
        count: usize,
    },
    /// Discard the gesture without committing a release.
    Cancel,
}

// SAFETY: event must remain live and owned by the queue for this call.
#[crate::macro_apply(crate::_android)]
pub(super) unsafe fn dispatch(
    event: *const c_void,
    handle: &mut impl FnMut(AndroidTouch) -> bool,
) -> bool {
    if unsafe { AInputEvent_getType(event) } != MOTION
        || unsafe { AInputEvent_getSource(event) } & TOUCHSCREEN != TOUCHSCREEN
    {
        return false;
    }
    // SAFETY: the event was checked to be a motion event above.
    let action = unsafe { AMotionEvent_getAction(event) };
    let count = unsafe { AMotionEvent_getPointerCount(event) };
    let kind = action & 0xff;
    const FLAG_CANCELED: i32 = 0x20;
    if kind == CANCEL
        || (matches!(kind, UP | POINTER_UP)
            && unsafe { AMotionEvent_getFlags(event) } & FLAG_CANCELED != 0)
    {
        return handle(AndroidTouch::Cancel);
    }
    let index = ((action >> 8) & 0xff) as usize;
    let (state, indices) = match kind {
        DOWN | POINTER_DOWN => (EventButtonState::Pressed, index..index + 1),
        UP | POINTER_UP => (EventButtonState::Released, index..index + 1),
        MOVE => (EventButtonState::Moved, 0..count),
        _ => return false,
    };
    if count == 0 || indices.end > count {
        return handle(AndroidTouch::Cancel);
    }
    let mut handled = false;
    for i in indices {
        // SAFETY: all indices are in this packet. Never use an ID as an index.
        let (id, x, y, pressure) = unsafe {
            (
                AMotionEvent_getPointerId(event, i),
                AMotionEvent_getX(event, i),
                AMotionEvent_getY(event, i),
                AMotionEvent_getPressure(event, i),
            )
        };
        if id < 0 || !x.is_finite() || !y.is_finite() {
            return handle(AndroidTouch::Cancel) | handled;
        }
        let pressed = state != EventButtonState::Released;
        let pressure = if pressed && pressure.is_finite() { pressure.clamp(0., 1.) } else { 0. };
        let pointer = EventPointer::new(
            EventPointerKind::Touch,
            id as u32,
            pixel(x),
            pixel(y),
            0,
            0,
            f32bits_niche::new(pressure),
            0,
            0,
            0,
            (state != EventButtonState::Moved).then_some(EventButton::Left),
            state,
            EventButtons::from_bits(u8::from(pressed)),
            KeyMods::new(),
        );
        handled |= handle(AndroidTouch::Pointer { event: pointer, count });
    }
    handled
}

// A contact just outside the leading edge must not become pixel zero.
#[crate::macro_apply(crate::_android)]
fn pixel(v: f32) -> i32 {
    let n = v as i32;
    if (n as f32) > v { n.saturating_sub(1) } else { n }
}
