//
//! Defines [`XEvent`].
//

use super::{_raw, KeyRepeatFilter, XkbState, xcb_event_code};
use crate::{EventButton, EventButtonState, EventButtons, EventKey, EventTimestamp, KeyState};
use crate::{Libc, bitwise, c_void, unwrap};
// use crate::{EventKind, EventWindow};

#[doc = crate::_tags!(unix event)]
/// Wrapper for an XCB event.
#[doc = crate::_doc_meta!{
    location("sys/device/display/x11", struct XEvent),
    #[cfg(target_pointer_width = "64")]
    test_size_of(XEvent = 8|64),
}]
#[derive(Debug)]
pub struct XEvent {
    pub(super) raw: *mut _raw::xcb_generic_event_t,
}

#[rustfmt::skip]
impl XEvent {
    /// Returns the X11 response type (event code).
    pub fn response_type(&self) -> u8 { unsafe { (*self.raw).response_type & !0x80 } }

    /// Returns the event timestamp in backend-specific milliseconds, if present.
    pub fn timestamp(&self) -> Option<EventTimestamp> {
        type XcbAnyInputEvent = _raw::xcb_key_press_event_t;
        if self.is_key() | self.is_button() | self.is_motion() | self.is_enter() | self.is_leave() {
            let ev = self.raw as *const XcbAnyInputEvent;
            Some(EventTimestamp::from_millis_u32((unsafe { *ev }).time))
        } else {
            None
        }
    }

    // TODO
    // pub fn event_kind(&self) -> EventKind {
    //     match self.response_type() {
    //         _raw::XCB_EXPOSE => EventKind::Window(EventWindow::RedrawRequested),
    //         _ => EventKind::None,
    //     }
    // }

    /// Returns the window ID associated with this event, if any.
    pub fn window_id(&self) -> Option<u32> {
        if let Some((id, _)) = self.focus_change() { return Some(id); }
        if let Some(ev) = self.as_raw_key() { return Some(ev.event); }
        if let Some(ev) = self.as_raw_button() { return Some(ev.event); }
        if let Some(ev) = self.as_raw_motion() { return Some(ev.event); }
        if let Some(ev) = self.as_raw_enter() { return Some(ev.event); }
        if let Some(ev) = self.as_raw_leave() { return Some(ev.event); }
        if let Some(ev) = self.as_raw_expose() { return Some(ev.window); }
        if let Some(ev) = self.as_raw_configure() { return Some(ev.window); }
        if let Some(ev) = self.as_raw_client_message() { return Some(ev.window); }
        if let Some(ev) = self.as_raw_map() { return Some(ev.window); }
        if let Some(ev) = self.as_raw_unmap() { return Some(ev.window); }
        None
    }

    /// Window and direction of a FocusIn or FocusOut notification.
    pub(super) fn focus_change(&self) -> Option<(u32, bool)> {
        let kind = self.response_type();
        let gained = kind == xcb_event_code::XCB_FOCUS_IN as u8;
        if !gained && kind != xcb_event_code::XCB_FOCUS_OUT as u8 { return None; }
        // SAFETY: both XCB focus packets have a u32 event window at offset 4,
        // immediately following response_type, detail and sequence.
        let id = unsafe { self.raw.cast::<u8>().add(4).cast::<u32>().read_unaligned() };
        Some((id, gained))
    }

    /// Whether this is a key event.
    pub fn is_key(&self) -> bool { self.is_key_press() || self.is_key_release() }

    /// Whether this is a key-press event.
    pub fn is_key_press(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_KEY_PRESS as u8
    }
    /// Whether this is a key-release event.
    pub fn is_key_release(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_KEY_RELEASE as u8
    }

    /// Whether this is a button event.
    pub fn is_button(&self) -> bool { self.is_button_press() || self.is_button_release() }

    /// Whether this is a button-press event.
    pub fn is_button_press(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_BUTTON_PRESS as u8
    }
    /// Whether this is a button-release event.
    pub fn is_button_release(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_BUTTON_RELEASE as u8
    }

    /// Whether this is a motion event.
    pub fn is_motion(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_MOTION_NOTIFY as u8
    }

    /// Whether this is an enter event.
    pub fn is_enter(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_ENTER_NOTIFY as u8
    }
    /// Whether this is a leave event.
    pub fn is_leave(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_LEAVE_NOTIFY as u8
    }
    /// Whether this is an expose (repaint) event.
    pub fn is_expose(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_EXPOSE as u8
    }
    /// Whether this is a client message.
    pub fn is_client_message(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_CLIENT_MESSAGE as u8
    }
    /// Whether this is a configure notification.
    pub fn is_configure(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_CONFIGURE_NOTIFY as u8
    }
    /// Whether this is a map event.
    pub fn is_map(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_MAP_NOTIFY as u8
    }
    /// Whether this is an unmap event.
    pub fn is_unmap(&self) -> bool {
        self.response_type() == xcb_event_code::XCB_UNMAP_NOTIFY as u8
    }

    /* internals */

    /// Return some key event, if that's the kind.
    pub(crate) fn as_raw_key(&self) -> Option<&_raw::xcb_key_press_event_t> {
        if self.is_key() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_key_press_event_t) })
        } else { None }
    }
    /// Return some button event, if that's the kind.
    pub(crate) fn as_raw_button(&self) -> Option<&_raw::xcb_button_press_event_t> {
        if self.is_button() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_button_press_event_t) })
        } else { None }
    }
    /// Return some motion event, if that's the kind.
    pub(crate) fn as_raw_motion(&self) -> Option<&_raw::xcb_motion_notify_event_t> {
        if self.is_motion() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_motion_notify_event_t) })
        } else { None }
    }
    /// Return some enter event, if that's the kind.
    pub(crate) fn as_raw_enter(&self) -> Option<&_raw::xcb_enter_notify_event_t> {
        if self.is_enter() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_enter_notify_event_t) })
        } else { None }
    }
    /// Return some leave event, if that's the kind.
    pub(crate) fn as_raw_leave(&self) -> Option<&_raw::xcb_leave_notify_event_t> {
        if self.is_leave() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_leave_notify_event_t) })
        } else { None }
    }

    /// Return some expose event, if that's the kind.
    pub(crate) fn as_raw_expose(&self) -> Option<&_raw::xcb_expose_event_t> {
        if self.is_expose() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_expose_event_t) })
        } else { None }
    }

    /// Return some client message, if that's the kind.
    pub(crate) fn as_raw_client_message(&self) -> Option<&_raw::xcb_client_message_event_t> {
        if self.is_client_message() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_client_message_event_t) })
        } else { None }
    }
    /// Return some configure notification, if that's the kind.
    pub(crate) fn as_raw_configure(&self) -> Option<&_raw::xcb_configure_notify_event_t> {
        if self.is_configure() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_configure_notify_event_t) })
        } else { None }
    }

    /// Return some map event, if that's the kind.
    pub(crate) fn as_raw_map(&self) -> Option<&_raw::xcb_map_notify_event_t> {
        if self.is_map() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_map_notify_event_t) })
        } else { None }
    }

    /// Return some unmap event, if that's the kind.
    pub(crate) fn as_raw_unmap(&self) -> Option<&_raw::xcb_unmap_notify_event_t> {
        if self.is_unmap() {
            Some(unsafe { &*(self.raw as *const _raw::xcb_unmap_notify_event_t) })
        } else { None }
    }

    //

    /// Converts this X11 key event into a generic `EventKey` using XKB.
    pub(crate) fn to_event_key(&self, xkb: &XkbState, repeat: &mut KeyRepeatFilter) -> EventKey {
        let ev = self.raw as *const _raw::xcb_key_press_event_t;
        let (keycode, state_raw) = unsafe { ((*ev).detail, (*ev).state) };
        let is_press = self.is_key_press();

        // filter before touching XKB
        let state = repeat.filter(keycode, is_press);

        // update XKB only for real events (Press/Repeat/Release)
        let dir = match state {
            KeyState::Press | KeyState::Repeat => _raw::xkb_key_direction::XKB_KEY_DOWN,
            KeyState::Release => _raw::xkb_key_direction::XKB_KEY_UP,
        };
        xkb.update(keycode, dir);

        // translate key after both filter + update
        let info = xkb.translate_key(keycode, state_raw);
        // WAIT: until libxkbcommon ≥ 1.12 becomes widely deployed.
        // let info = xkb.translate_key(keycode);

        EventKey::new(info.semantic, info.physical, info.mods, state)
    }

    /// Converts this X11 button event into an `EventButton`.
    pub(crate) const fn map_button(detail: u8) -> EventButton {
        unwrap![some EventButton::new(detail)]
    }
    /// Converts this X11 button state into an `EventButtons` bitmask.
    pub(crate) const fn map_button_mask(state: u16) -> EventButtons {
        use EventButtons as B;
        let mut buttons = B::new();
        if bitwise![any state; mask _raw::XCB_KEY_BUT_MASK_BUTTON_1] { buttons.insert(B::LEFT); }
        if bitwise![any state; mask _raw::XCB_KEY_BUT_MASK_BUTTON_3] { buttons.insert(B::RIGHT); }
        if bitwise![any state; mask _raw::XCB_KEY_BUT_MASK_BUTTON_2] { buttons.insert(B::MIDDLE); }
        buttons
    }

    /// Converts this X11 button state into an `EventButtonState`.
    pub(crate) fn map_button_state(&self) -> EventButtonState {
        if self.is_button_press() { EventButtonState::Pressed }
        else if self.is_button_release() { EventButtonState::Released }
        else { EventButtonState::Moved }
    }
}

impl Drop for XEvent {
    fn drop(&mut self) {
        unsafe { Libc::free(self.raw as *mut c_void) };
    }
}
