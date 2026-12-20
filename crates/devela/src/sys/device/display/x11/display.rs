//
//! Defines [`XDisplay`].
//

#![allow(unused)]

#[cfg(ffi_xcb_shm··)]
use super::XShmCaps;
use super::{
    _raw, KeyRepeatFilter, XAtoms, XError, XEvent, XImageFormat, XVisualFormat, XWindowState,
    XkbState,
};
use crate::{ConstInit, Extent, Libc, Position, Ptr, Vec, c_int, is, lets, vec_ as vec};
use crate::{
    Event, EventButton, EventButtonState, EventButtons, EventKind, EventMouse, EventQueue,
    EventWheel, EventWheelUnit, EventWindow, KeyMods,
};

/// Describes which parts of a window configuration changed.
///
/// Produced when a `ConfigureNotify` event is applied to the cached state of a registered window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct XWindowConfigureDelta {
    /// Whether the window position changed.
    pub(crate) moved: bool,
    /// Whether the window size changed.
    pub(crate) resized: bool,
}

#[doc = crate::_tags!(unix runtime guard)]
/// A connection to an X11 display server.
#[doc = crate::_doc_meta!{
    location("sys/device/display/x11", struct XDisplay),
    #[cfg(all(target_pointer_width = "64", ffi_xcb_shm··))]
    test_size_of(XDisplay = 272|2176; niche Option),
    #[cfg(all(target_pointer_width = "64", not(ffi_xcb_shm··)))]
    test_size_of(XDisplay = 264|2112; niche Option),
}]
/// Wraps an `xcb_connection_t` and its associated screen information.
/// Represents the root environment required to create windows and interact with the X server.
#[derive(Debug)]
pub struct XDisplay {
    pub(super) conn: *mut _raw::xcb_connection_t,
    pub(super) screen: *const _raw::xcb_screen_t,
    screen_num: c_int,
    pub(super) depth: u8,
    pub(super) image_format: XImageFormat,
    pub(super) visual_format: XVisualFormat,
    #[cfg(ffi_xcb_shm··)]
    pub(super) shm_caps: Option<XShmCaps>,
    xkb: XkbState,
    pub(super) atoms: XAtoms,
    /* repeat detection */
    pub(super) pending: Option<*mut _raw::xcb_generic_event_t>,
    pub(super) repeat_filter: KeyRepeatFilter,
    pub(super) windows: Vec<(u32, XWindowState)>,
    // custom synthetic event queue
    queue: EventQueue<2>,
}

#[rustfmt::skip]
impl XDisplay {
    /// Opens the default X11 display and retrieves its first screen.
    pub fn open() -> Result<Self, XError> {
        // open connection
        let mut screen_num = 0;
        let conn = unsafe { _raw::xcb_connect(Ptr::null(), &mut screen_num as *mut c_int) };
        is! { conn.is_null(), return Err(XError::ConnectionFailed) }
        if unsafe { _raw::xcb_connection_has_error(conn) } != 0 {
            unsafe { _raw::xcb_disconnect(conn) };
            return Err(XError::ConnectionFailed);
        }
        // get setup
        let setup = unsafe { _raw::xcb_get_setup(conn) };
        if setup.is_null() {
            unsafe { _raw::xcb_disconnect(conn) };
            return Err(XError::SetupFailed);
        }
        let iter = unsafe { _raw::xcb_setup_roots_iterator(setup) };
        if iter.data.is_null() {
            unsafe { _raw::xcb_disconnect(conn) };
            return Err(XError::NoScreensFound);
        }
        let screen: *const _raw::xcb_screen_t = iter.data;
        let depth = unsafe { (*screen).root_depth };
        let byte_order = unsafe { (*setup).image_byte_order };
        let image_format = Self::query_image_format(setup, depth, byte_order)?;
        let visual_format = Self::query_visual_format(screen)?;
        // eprintln!("image:  {image_format:?}"); // DEBUG
        // eprintln!("visual: {visual_format:?}"); // DEBUG
        #[cfg(ffi_xcb_shm··)]
        let shm_caps = Self::query_shm_caps(conn);

        // extension setup hand-shake
        lets![mut major = 0, mut minor = 0, mut ev = 0, mut err = 0];
        let ok = unsafe {
            _raw::xkb_x11_setup_xkb_extension(
                conn, 1, 0, 0, &mut major, &mut minor, &mut ev, &mut err,
            )
        };
        if ok <= 0 {
            unsafe { _raw::xcb_disconnect(conn) };
            return Err(XError::ExtensionUnavailable("xkb-setup"));
        }
        let xkb = XkbState::new(conn)?;
        let atoms = XAtoms::new(conn);

        // repeat
        let pending = None;
        let repeat_filter = KeyRepeatFilter::new();

        let windows = vec![];
        let queue = EventQueue::new();

        Ok(Self { conn, screen, screen_num, depth, image_format, visual_format,
            #[cfg(ffi_xcb_shm··)]
            shm_caps,
            xkb, pending, repeat_filter, atoms, windows, queue, })
    }

    /// Returns the root depth of the default screen.
    pub fn depth(&self) -> u8 {
        self.depth
    }
    ///
    pub const fn bits_per_pixel(&self) -> u8 { self.image_format.bits_per_pixel }
    ///
    pub const fn scanline_pad_bits(&self) -> u8 { self.image_format.scanline_pad_bits }
    ///
    pub const fn bytes_per_line(&self, width: u16) -> u32 {
        self.image_format.bytes_per_line(width)
    }

    /// Returns whether MIT-SHM is available on this display.
    #[cfg(ffi_xcb_shm··)]
    pub const fn has_shm(&self) -> bool { self.shm_caps.is_some() }

    /// Polls the next event without blocking.
    ///
    /// If a raw event is available, it is processed through `handle_raw_event`
    /// and returned as a high-level [`Event`].
    /// If no event is pending, returns [`Event::None`].
    ///
    /// This is suitable for rendering loops or cooperative schedulers where
    /// the program must remain responsive without waiting.
    pub fn poll_event(&mut self) -> Event {
        is![let Some(ev) = self.queue.pop(), return ev]; // return pending events first
        is![let Some(raw) = self.poll_raw_event(), return self.handle_raw_event(raw)];
        Event::None
    }

    /// Waits for the next event, blocking until one is available.
    ///
    /// Raw events that do not directly produce a public event are consumed internally.
    /// Returns [`Event::None`] only if the X connection enters an error state.
    ///
    /// This is the blocking counterpart of [`poll_event`][Self::poll_event], used when the
    /// application should sleep until user input or a window notification arrives.
    pub fn wait_event(&mut self) -> Event {
        loop {
            is! { let Some(event) = self.queue.pop(), return event }
            let Some(raw) = self.wait_raw_event() else { return Event::None; };
            let event = self.handle_raw_event(raw);
            is! { !event.is_none(), return event }
        }
    }

    /// Flushes pending XCB commands.
    pub fn flush(&self) { unsafe { _raw::xcb_flush(self.conn); } }
}

// Internal methods
//
// - windows
// - capabilities
// - events
impl XDisplay {
    /// Returns the underlying XCB connection.
    pub(crate) fn conn(&self) -> *mut _raw::xcb_connection_t {
        self.conn
    }

    /// Returns the default screen for this display.
    pub(crate) fn screen(&self) -> &_raw::xcb_screen_t {
        unsafe { &*self.screen }
    }

    /* windows */

    /// Returns `true` if the requested window is registered.
    fn has_window(&self, window_id: u32) -> bool {
        self.windows.iter().any(|&(id, _)| id == window_id)
    }
    // fn window_ids(&self) -> impl Iterator<Item = u32> { todo![] }

    /// Returns a shared reference to the requested inner window state.
    fn window_state(&self, window_id: u32) -> Option<&XWindowState> {
        self.windows.iter().find(|&&(id, _)| id == window_id).map(|(_, state)| state)
    }
    /// Returns an exclusive reference to the requested inner window state.
    fn window_state_mut(&mut self, window_id: u32) -> Option<&mut XWindowState> {
        self.windows.iter_mut().find(|(id, _)| *id == window_id).map(|(_, state)| state)
    }

    /// Registers a window.
    pub(crate) fn window_register(&mut self, window_id: u32, state: XWindowState) {
        debug_assert!(!self.has_window(window_id), "window already registered: {window_id}");
        self.windows.push((window_id, state));
    }
    /// Unregisters a window.
    fn window_unregister(&mut self, window_id: u32) -> Option<XWindowState> {
        let index = self.windows.iter().position(|&(id, _)| id == window_id)?;
        Some(self.windows.swap_remove(index).1)
    }
    /// Destroys a registered window and removes its cached state.
    ///
    /// This sends a destroy request to the X server, frees the associated
    /// graphics context, unregisters the window from this display, and flushes
    /// the connection.
    ///
    /// Returns `true` if the window was registered and a destroy request was sent.
    pub(crate) fn window_destroy(&mut self, window_id: u32, gc: u32) -> bool {
        let Some(_) = self.window_unregister(window_id) else {
            return false;
        };
        unsafe {
            _raw::xcb_free_gc(self.conn, gc);
            _raw::xcb_destroy_window(self.conn, window_id);
        }
        self.flush();
        true
    }

    /// Returns the dimensions of the window `(width, height)`.
    pub(crate) fn window_extent(&self, window_id: u32) -> Option<Extent<u16, 2>> {
        let state = self.window_state(window_id)?;
        Some(Extent::new([state.width, state.height]))
    }
    /// Returns the dimensions of the window.
    pub(crate) fn window_position(&self, window_id: u32) -> Option<Position<i16, 2>> {
        let state = self.window_state(window_id)?;
        Some(Position::new([state.x, state.y]))
    }
    /// Returns whether this window is currently marked for redraw.
    ///
    /// The flag is stored in [`XDisplay`] as part of the cached runtime state for this window.
    pub(crate) fn window_needs_redraw(&self, window_id: u32) -> bool {
        if let Some(state) = self.window_state(window_id) {
            state.needs_redraw
        } else {
            false
        }
    }
    /// Marks the requested window as needing redraw.
    ///
    /// Returns `true` if the window was found and updated.
    fn window_mark_redraw(&mut self, window_id: u32) -> bool {
        if let Some(state) = self.window_state_mut(window_id) {
            state.needs_redraw = true;
            true
        } else {
            false
        }
    }
    /// Clears the redraw flag of the requested window.
    ///
    /// Returns `true` if the window was found and updated.
    pub(crate) fn window_clear_redraw(&mut self, window_id: u32) -> bool {
        if let Some(state) = self.window_state_mut(window_id) {
            state.needs_redraw = false;
            true
        } else {
            false
        }
    }

    /// Updates the requested window size and/or position and returns its delta.
    fn window_update_configure(
        &mut self,
        window_id: u32,
        x: i16,
        y: i16,
        width: u16,
        height: u16,
    ) -> Option<XWindowConfigureDelta> {
        let state = self.window_state_mut(window_id)?;
        let moved = state.x != x || state.y != y;
        let resized = state.width != width || state.height != height;
        state.x = x;
        state.y = y;
        state.width = width;
        state.height = height;
        is! { resized, state.needs_redraw = true }
        Some(XWindowConfigureDelta { moved, resized })
    }

    /* capabilties */

    fn query_image_format(
        setup: *const _raw::xcb_setup_t,
        depth: u8,
        byte_order: u8,
    ) -> Result<XImageFormat, XError> {
        let mut it = unsafe { _raw::xcb_setup_pixmap_formats_iterator(setup) };
        while it.rem > 0 && !it.data.is_null() {
            let fmt = unsafe { &*it.data };
            if fmt.depth == depth {
                return Ok(XImageFormat::new(
                    fmt.depth,
                    fmt.bits_per_pixel,
                    fmt.scanline_pad,
                    byte_order,
                ));
            }
            unsafe { _raw::xcb_format_next(&mut it) };
        }
        Err(XError::Other("no pixmap format for root depth"))
    }
    fn query_visual_format(screen: *const _raw::xcb_screen_t) -> Result<XVisualFormat, XError> {
        let screen = unsafe { &*screen };
        let mut depths = unsafe { _raw::xcb_screen_allowed_depths_iterator(screen) };
        while depths.rem > 0 && !depths.data.is_null() {
            let mut visuals = unsafe { _raw::xcb_depth_visuals_iterator(depths.data) };
            while visuals.rem > 0 && !visuals.data.is_null() {
                let visual = unsafe { &*visuals.data };
                if visual.visual_id == screen.root_visual {
                    return Ok(XVisualFormat {
                        visual_id: visual.visual_id,
                        class: visual._class,
                        bits_per_rgb: visual.bits_per_rgb_value,
                        red_mask: visual.red_mask,
                        green_mask: visual.green_mask,
                        blue_mask: visual.blue_mask,
                    });
                }
                unsafe { _raw::xcb_visualtype_next(&mut visuals) };
            }
            unsafe { _raw::xcb_depth_next(&mut depths) };
        }
        Err(XError::Other("root visual not found"))
    }
    #[cfg(ffi_xcb_shm··)]
    fn query_shm_caps(conn: *mut _raw::xcb_connection_t) -> Option<XShmCaps> {
        unsafe {
            let cookie = _raw::xcb_shm_query_version(conn);
            let mut err = core::ptr::null_mut();
            let reply = _raw::xcb_shm_query_version_reply(conn, cookie, &mut err);
            if !err.is_null() || reply.is_null() {
                return None;
            }
            let caps = XShmCaps {
                major_version: (*reply).major_version,
                minor_version: (*reply).minor_version,
                shared_pixmaps: (*reply).shared_pixmaps != 0,
                pixmap_format: (*reply).pixmap_format,
            };
            Libc::free(reply.cast());
            Some(caps)
        }
    }

    /* events */

    /// Interprets a raw X11 event and converts it into a high-level [`Event`].
    ///
    /// This handles:
    /// - key translation (press/release, repeat filtering, semantic mapping),
    /// - basic pointer and window-related notifications,
    /// - special cases such as synthetic key releases.
    ///
    /// It never performs I/O. The caller supplies the raw event pointer; the method returns
    /// the corresponding high-level `Event` or `Event::None` if the event is ignored.
    #[rustfmt::skip]
    fn handle_raw_event(&mut self, xev: XEvent) -> Event {
        use {EventKind as Kind, EventWindow as Win};
        if let Some((window, gained)) = xev.focus_change() {
            if !gained { self.repeat_filter = KeyRepeatFilter::new(); }
            let event = if gained { Win::FocusGained } else { Win::FocusLost };
            return Event::from_window(window, Kind::Window(event), None);
        }
        if let Some(ev) = xev.as_raw_key() {
            let keycode = unsafe { ev.detail };
            let time_ms = unsafe { ev.time };
            if xev.is_key_release() {
                let real = self.classify_release(keycode, time_ms);
                is! { !real, return Event::default() } // skip fake release
            }
            let key = xev.to_event_key(&self.xkb, &mut self.repeat_filter);
            return Event::from_window(ev.event, Kind::Key(key), xev.timestamp());
        } else if let Some(ev) = xev.as_raw_button() {
            let x = ev.event_x.into();
            let y = ev.event_y.into();
            let timestamp = xev.timestamp();
            let buttons = XEvent::map_button_mask(ev.state);
            let mods = self.xkb.key_mods(ev.state);
            let unit = EventWheelUnit::Step;
            // X11 raw button 4..7 become EventWheel { unit: Step, ... }
            match ev.detail {
                4 => { return Event::from_window(ev.event, Kind::Wheel(
                        EventWheel::new(0, -1, unit, x, y, buttons, mods)), timestamp); }
                5 => { return Event::from_window(ev.event, Kind::Wheel(
                        EventWheel::new(0, 1, unit, x, y, buttons, mods)), timestamp); }
                6 => { return Event::from_window(ev.event, Kind::Wheel(
                        EventWheel::new(-1, 0, unit, x, y, buttons, mods)), timestamp); }
                7 => { return Event::from_window(ev.event, Kind::Wheel(
                        EventWheel::new(1, 0, unit, x, y, buttons, mods)), timestamp); }
                _ => {
                    let button = XEvent::map_button(ev.detail);
                    let state = xev.map_button_state();
                    return Event::from_window(ev.event, Kind::Mouse(
                        EventMouse { x, y, button: Some(button), state, buttons, mods }),
                        timestamp,
                    );
                }
            }
        } else if let Some(ev) = xev.as_raw_motion() {
            let buttons = XEvent::map_button_mask(ev.state);
            let button = EventButton::from_one_bit_mask(buttons);
            let mods = self.xkb.key_mods(ev.state);
            return Event::from_window(
                ev.event,
                Kind::Mouse(EventMouse {
                    x: ev.event_x.into(),
                    y: ev.event_y.into(),
                    button,
                    state: EventButtonState::Moved,
                    buttons,
                    mods,
                }),
                xev.timestamp(),
            );
        } else if let Some(cm) = xev.as_raw_client_message() {
            let proto = unsafe { cm.data.data32[0] };
            if proto == self.atoms.wm_delete_window {
                return Event::from_window(
                    cm.window,
                    Kind::Window(Win::CloseRequested),
                    xev.timestamp(),
                );
            }
        } else if let Some(ev) = xev.as_raw_enter() {
            return Event::from_window(ev.event, Kind::Window(Win::Entered), xev.timestamp());
        } else if let Some(ev) = xev.as_raw_leave() {
            return Event::from_window(ev.event, Kind::Window(Win::Left), xev.timestamp());
        } else if let Some(ev) = xev.as_raw_expose() {
            self.window_mark_redraw(ev.window);
            return Event::from_window(
                ev.window,
                Kind::Window(Win::RedrawRequested),
                xev.timestamp(),
            );
        } else if let Some(ev) = xev.as_raw_configure() {
            let window_id = ev.window;
            let (x, y, w, h) = (ev.x, ev.y, ev.width, ev.height);
            let ts = xev.timestamp();
            if let Some(delta) = self.window_update_configure(window_id, x, y, w, h) {
                if delta.moved {
                    let position = Position::<i32, 2>::new([x as i32, y as i32]);
                    self.queue.push(Event::from_window(
                        window_id,
                        EventKind::Window(EventWindow::Moved(Some(position))),
                        ts,
                    ));
                }
                if delta.resized {
                    let extent = Extent::<u32, 2>::new([w as u32, h as u32]);
                    self.queue.push(Event::from_window(
                        window_id,
                        EventKind::Window(EventWindow::Resized(Some(extent))),
                        ts,
                    ));
                }
            }
            return Event::None;
        } else {
            // eprintln!("(OTHER): {} {:?}", xev.response_type(), xev.timestamp());
        }
        Event::None
    }

    /// Returns the next raw X11 event pointer, if available.
    ///
    /// Consumes a previously buffered event if one exists; otherwise polls
    /// the connection with `xcb_poll_for_event`. Returns `None` if no event
    /// is available at this time.
    fn next_raw_event(&mut self) -> Option<*mut _raw::xcb_generic_event_t> {
        is! { let Some(ev) = self.pending.take(), return Some(ev) }
        let ev = unsafe { _raw::xcb_poll_for_event(self.conn) };
        if ev.is_null() { None } else { Some(ev) }
    }

    /// Peeks at the next raw X11 event without consuming it.
    ///
    /// If no event is currently buffered, attempts a non-blocking poll and,
    /// if successful, stores the event in the internal `pending` slot.
    /// Returns the buffered pointer, or `None` if no event is available.
    fn peek_raw_event(&mut self) -> Option<*mut _raw::xcb_generic_event_t> {
        if self.pending.is_none() {
            let ev = unsafe { _raw::xcb_poll_for_event(self.conn) };
            is! { !ev.is_null(), self.pending = Some(ev) }
        }
        self.pending
    }

    /// Retrieves the next X11 event, if any.
    ///
    /// Returns an `XEvent` wrapper around a raw XCB event pointer.
    /// Uses any internally buffered event before polling the X server.
    fn poll_raw_event(&mut self) -> Option<XEvent> {
        let ev = self.next_raw_event()?;
        Some(XEvent { raw: ev })
    }

    /// Blocks until the next raw X11 event is available.
    ///
    /// Returns a pointer to the raw `xcb_generic_event_t`.
    /// If a previously buffered event exists, it is returned first.
    /// Otherwise the call blocks until the X server sends a new event.
    ///
    /// Only returns `None` if the connection is in an error state.
    fn wait_raw_event(&mut self) -> Option<XEvent> {
        is! { let Some(ev) = self.pending.take(), return Some(XEvent { raw: ev }) }
        let ev = unsafe { _raw::xcb_wait_for_event(self.conn) };
        if ev.is_null() { None } else { Some(XEvent { raw: ev }) }
    }

    /// Determines whether a key release is genuine or part of an auto-repeat sequence.
    ///
    /// X11 synthesizes a "fake" release immediately followed by a press when a key auto-repeats.
    /// This method looks ahead at the next pending event and classifies the release as:
    /// - `false`: synthetic release (auto-repeat).
    /// - `true`:  real physical release.
    ///
    /// The classification is based on matching keycode and timestamp.
    fn classify_release(&mut self, keycode: u8, timestamp: u32) -> bool {
        if let Some(next) = self.peek_raw_event() {
            unsafe {
                let ty = (*next).response_type & 0x7F;
                if ty == _raw::xcb_event_code::XCB_KEY_PRESS as u8 {
                    let kpev = next as *const _raw::xcb_key_press_event_t;
                    is! { (*kpev).detail == keycode && (*kpev).time == timestamp, return false }
                }
            }
        }
        true
    }
}

impl Drop for XDisplay {
    fn drop(&mut self) {
        unsafe { _raw::xcb_disconnect(self.conn) }
    }
}

#[cfg(all(feature = "time", feature = "std", target_os = "linux"))]
mod wait {
    use super::{_raw, Event, XDisplay, XError};
    use crate::{Duration, SystemInstant, TimeDeadline};

    #[repr(C)]
    struct PollFd {
        fd: i32,
        events: i16,
        revents: i16,
    }

    // X11 links libc independently of devela's raw Linux syscall feature.
    unsafe extern "C" {
        fn poll(fds: *mut PollFd, count: crate::c_ulong, millis: i32) -> i32;
    }

    fn wait_readable(fd: i32, remaining: Option<Duration>) -> Result<(), XError> {
        let mut p = PollFd { fd, events: 1, revents: 0 };
        let ms =
            remaining.map_or(-1, |d| d.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as i32);
        // SAFETY: one writable pollfd. The connection owns the borrowed descriptor.
        let n = unsafe { poll(&mut p, 1, ms) };
        if n < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                return Ok(());
            }
            return Err(XError::Other("X11 poll failed"));
        }
        if p.revents & 1 == 0 && p.revents & (8 | 16 | 32) != 0 {
            return Err(XError::ConnectionFailed);
        }
        Ok(())
    }

    impl crate::RunWait<SystemInstant> for XDisplay {
        type Source = SystemInstant;
        type Event = Event;
        type Error = XError;
        fn wait_config(&self) {}
        fn wait_event_until(
            &mut self,
            deadline: TimeDeadline<SystemInstant>,
        ) -> Result<Option<Event>, XError> {
            XDisplay::wait_event_until(self, deadline)
        }
    }

    impl XDisplay {
        /// Waits for one X11 event or an absolute [`SystemInstant`] deadline.
        /// Returns `Ok(None)` only on expiry. Pending input survives expiry.
        pub fn wait_event_until(
            &mut self,
            deadline: TimeDeadline<SystemInstant>,
        ) -> Result<Option<Event>, XError> {
            if deadline.remaining::<SystemInstant>() == Some(Duration::ZERO) {
                return Ok(None);
            }
            // SAFETY: the display owns the connection throughout this call.
            let fd = unsafe { _raw::xcb_get_file_descriptor(self.conn) };
            if fd < 0 {
                return Err(XError::ConnectionFailed);
            }
            self.flush();
            loop {
                if deadline.remaining::<SystemInstant>() == Some(Duration::ZERO) {
                    return Ok(None);
                }
                if let Some(ev) = self.queue.pop() {
                    return Ok(Some(ev));
                }
                if let Some(raw) = self.poll_raw_event() {
                    let event = self.handle_raw_event(raw);
                    if !event.is_none() {
                        return Ok(Some(event));
                    }
                    // Internal events may have populated the semantic queue.
                    continue;
                }
                // SAFETY: the display still owns the connection.
                if unsafe { _raw::xcb_connection_has_error(self.conn) } != 0 {
                    return Err(XError::ConnectionFailed);
                }
                wait_readable(fd, deadline.remaining::<SystemInstant>())?;
            }
        }
    }

    #[test]
    #[cfg(all(test, not(miri)))]
    fn readiness_timeout_and_disconnect() {
        use std::{io::Write, os::fd::AsRawFd};
        let (mut reader, mut writer) = std::io::pipe().unwrap();
        let fd = reader.as_raw_fd();
        let start = SystemInstant::now();
        wait_readable(fd, Some(Duration::from_millis(2))).unwrap();
        assert!(start.elapsed() >= Duration::from_millis(2));
        writer.write_all(&[1]).unwrap();
        wait_readable(fd, Some(Duration::from_secs(2))).unwrap();
        assert!(start.elapsed() < Duration::from_secs(2));
        drop(writer);
        std::io::Read::read_exact(&mut reader, &mut [0]).unwrap();
        assert!(wait_readable(fd, Some(Duration::ZERO)).is_err());
    }
}
