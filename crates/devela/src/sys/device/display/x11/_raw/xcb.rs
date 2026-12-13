//
//! from `xcb.h`, `xcb_ext.h`, `xproto.h`.
//
// DOC LINKS:
// - https://www.x.org/releases/current/doc/man/man3/
// - https://xcb.freedesktop.org/manual/group__XCB____API.html
//
// TOC
// * basic protocol scalar types
//   - xcb_window_t
//   - xcb_gcontext_t
//   - xcb_keycode_t
//   - xcb_timestamp_t
// * extension protocol types
//   - xcb_extension_t
// * connection
//   - xcb_connection_t
//   - xcb_connect()
//   - xcb_connection_has_error()
//   - xcb_disconnect()
//   - xcb_flush()
//   - xcb_generate_id()
// * setup
//   - xcb_setup_t
//   - xcb_screen_t
//   - xcb_screen_iterator_t
//   - xcb_format_t
//   - xcb_format_iterator_t
//   - xcb_depth_t
//   - xcb_depth_iterator_t
//   - xcb_visualtype_t
//   - xcb_visualtype_iterator_t
//   - xcb_get_setup()
//   - xcb_setup_roots_iterator()
//   - xcb_setup_pixmap_formats_iterator()
//   - xcb_screen_allowed_depths_iterator()
//   - xcb_depth_next()
//   - xcb_depth_visuals_iterator()
//   - xcb_visualtype_next()
// * window/gc
//   - xcb_create_gc()
//   - xcb_free_gc()
//   - xcb_create_window()
//   - xcb_destroy_window()
//   - xcb_map_window()
//   - xcb_change_property()
// * image/rectangle
//   - xcb_rectangle_t
//   - xcb_poly_fill_rectangle()
//   - xcb_put_image()
// * atom/intern
//   - xcb_void_cookie_t
//   - xcb_intern_atom_cookie_t
//   - xcb_intern_atom_reply_t
//   - xcb_intern_atom()
//   - xcb_intern_atom_reply()
// * error/event
//   - xcb_generic_error_t
//   - xcb_generic_event_t
//   - xcb_key_press_event_t
//     - xcb_button_press_event_t (alias)
//     - xcb_motion_notify_event_t (alias)
//   - xcb_client_message_event_t
//   - xcb_client_message_data_t
//   - xcb_configure_notify_event_t
//   - xcb_poll_for_event()
//   - xcb_wait_for_event()

#![allow(non_camel_case_types)]

use crate::{Extent, Position, c_char, c_int};

/* basic protocol scalar types */

/// X11 window identifier.
pub(crate) type xcb_window_t = u32;
/// X11 drawable identifier.
pub(crate) type xcb_drawable_t = u32;
/// X11 graphics context identifier.
pub(crate) type xcb_gcontext_t = u32;
/// X11 keycode (hardware scancode). Example: 24 is 'q' on US layout.
pub(crate) type xcb_keycode_t = u8;
/// X11 timestamp in milliseconds.
pub(crate) type xcb_timestamp_t = u32;

/* extension protocol types */

#[doc = crate::_tags!(unix ffi)]
/// XCB extension descriptor.
/// - <https://xcb.freedesktop.org/manual/structxcb__extension__t.html>
#[repr(C)]
#[derive(Debug)]
pub(crate) struct xcb_extension_t {
    name: *const c_char,
    global_id: c_int,
}

/* connection */

#[doc = crate::_tags!(unix ffi)]
/// - <https://xcb.freedesktop.org/manual/structxcb__connection__t.html>
#[repr(C)]
#[derive(Debug)]
pub(crate) struct xcb_connection_t {
    _private: [u8; 0],
}
#[link(name = "xcb")]
unsafe extern "C" {
    /// Connects to the X server.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_connect>
    pub(crate) fn xcb_connect(display: *const c_char, screen: *mut c_int) -> *mut xcb_connection_t;

    /// Test whether the connection has shut down due to a fatal error.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_connection_has_error>
    pub(crate) fn xcb_connection_has_error(c: *mut xcb_connection_t) -> c_int;
    #[cfg(all(feature = "time", feature = "std", target_os = "linux"))]
    pub(crate) fn xcb_get_file_descriptor(c: *mut xcb_connection_t) -> c_int;

    /// Closes the connection.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_disconnect>
    pub(crate) fn xcb_disconnect(c: *mut xcb_connection_t);

    /// Forces any buffered output to be written to the server.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_flush>
    pub(crate) fn xcb_flush(c: *mut xcb_connection_t) -> c_int;

    /// Allocates an XID for a new object.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_generate_id>
    pub(crate) fn xcb_generate_id(c: *mut xcb_connection_t) -> u32;
}

/* setup structs */

#[doc = crate::_tags!(unix ffi)]
/// Xcb setup.
/// - <https://xcb.freedesktop.org/manual/structxcb__setup__t.html>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct xcb_setup_t {
    pub status: u8,
    _pad0: u8,
    pub protocol_major_version: u16,
    pub protocol_minor_version: u16,
    pub length: u16,
    pub release_number: u32,
    pub resource_id_base: u32,
    pub resource_id_mask: u32,
    pub motion_buffer_size: u32,
    pub vendor_len: u16,
    pub maximum_request_length: u16,
    pub roots_len: u8,
    pub pixmap_formats_len: u8,
    pub image_byte_order: u8,
    pub bitmap_format_bit_order: u8,
    pub bitmap_format_scanline_unit: u8,
    pub bitmap_format_scanline_pad: u8,
    pub min_keycode: u8,
    pub max_keycode: u8,
    _pad1: [u8; 4],
}

#[doc = crate::_tags!(unix ffi)]
/// A screen descriptor.
/// - <https://xcb.freedesktop.org/manual/structxcb__screen__t.html>
#[repr(C)]
#[derive(Debug)]
pub(crate) struct xcb_screen_t {
    pub root: xcb_window_t,
    pub default_colormap: u32, // xcb_colormap_t
    pub white_pixel: u32,
    pub black_pixel: u32,
    pub current_input_masks: u32,
    pub width_in_pixels: u16,
    pub height_in_pixels: u16,
    pub width_in_millimeters: u16,
    pub height_in_millimeters: u16,
    pub min_installed_maps: u16,
    pub max_installed_maps: u16,
    pub root_visual: u32, // xcb_visualid_t
    pub backing_stores: u8,
    pub save_unders: u8,
    pub root_depth: u8,
    pub allowed_depths_len: u8,
}

#[doc = crate::_tags!(unix ffi iterator)]
/// A screen iterator.
///
/// Returned by [`xcb_setup_roots_iterator`].
/// - <https://xcb.freedesktop.org/manual/structxcb__screen__iterator__t.html>
#[repr(C)]
#[derive(Debug)]
pub(crate) struct xcb_screen_iterator_t {
    pub(in super::super) data: *mut xcb_screen_t,
    pub(in super::super) rem: c_int,
    pub(in super::super) index: c_int,
}

#[doc = crate::_tags!(unix ffi)]
/// X11 pixmap format descriptor.
/// - <https://xcb.freedesktop.org/manual/structxcb__format__t.html>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct xcb_format_t {
    pub depth: u8,
    pub bits_per_pixel: u8,
    pub scanline_pad: u8,
    _pad0: [u8; 5],
}

#[doc = crate::_tags!(unix ffi)]
/// Iterator over X11 pixmap formats.
/// - <https://xcb.freedesktop.org/manual/structxcb__format__iterator__t.html>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct xcb_format_iterator_t {
    pub data: *mut xcb_format_t,
    pub rem: c_int,
    pub index: c_int,
}

#[doc = crate::_tags!(unix ffi)]
/// A depth descriptor.
///
/// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_depth_t.html>
#[repr(C)]
#[derive(Debug)]
pub(crate) struct xcb_depth_t {
    pub depth: u8,
    pub _pad0: u8,
    pub visuals_len: u16,
    pub _pad1: [u8; 4],
}

#[doc = crate::_tags!(unix ffi iterator)]
/// A depth iterator.
///
/// Returned by [`xcb_screen_allowed_depths_iterator`].
/// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_depth_iterator_t.html>
#[repr(C)]
#[derive(Debug)]
pub(crate) struct xcb_depth_iterator_t {
    pub(in super::super) data: *mut xcb_depth_t,
    pub(in super::super) rem: c_int,
    pub(in super::super) index: c_int,
}

#[doc = crate::_tags!(unix ffi)]
/// A visual type descriptor.
/// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_visualtype_t.html>
#[repr(C)]
pub(crate) struct xcb_visualtype_t {
    pub visual_id: u32,
    pub _class: u8,
    pub bits_per_rgb_value: u8,
    pub colormap_entries: u16,
    pub red_mask: u32,
    pub green_mask: u32,
    pub blue_mask: u32,
    pub _pad0: [u8; 4],
}

#[doc = crate::_tags!(unix ffi iterator)]
/// A visual type iterator.
/// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_visualtype_iterator_t.html>
#[repr(C)]
pub(crate) struct xcb_visualtype_iterator_t {
    pub data: *mut xcb_visualtype_t,
    pub rem: c_int,
    pub index: c_int,
}

#[link(name = "xcb")]
unsafe extern "C" {
    /// Access the data returned by the server.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_get_setup>
    pub(crate) fn xcb_get_setup(c: *mut xcb_connection_t) -> *const xcb_setup_t;

    /// Returns an iterator for the roots field inside the `xcb_setup_t` struct.
    /// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_setup_roots_iterator.html>
    pub(crate) fn xcb_setup_roots_iterator(setup: *const xcb_setup_t) -> xcb_screen_iterator_t;

    /// Returns an iterator over the allowed depths.
    /// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_screen_allowed_depths_iterator.html>
    pub(crate) fn xcb_screen_allowed_depths_iterator(
        screen: *const xcb_screen_t,
    ) -> xcb_depth_iterator_t;

    /// Advances a depth iterator to its next element.
    /// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_depth_next.html>
    pub(crate) fn xcb_depth_next(iter: *mut xcb_depth_iterator_t);

    /// Returns an iterator over the visuals of a depth.
    /// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_depth_visuals_iterator.html>
    pub(crate) fn xcb_depth_visuals_iterator(
        depth: *const xcb_depth_t,
    ) -> xcb_visualtype_iterator_t;

    /// Advances a visual-type iterator to its next element.
    /// - <https://xcb-d.dpldocs.info/xcb.xproto.xcb_visualtype_next.html>
    pub(crate) fn xcb_visualtype_next(iter: *mut xcb_visualtype_iterator_t);

    /// Returns an iterator over the setup pixmap formats.
    /// - <https://xcb.freedesktop.org/manual/group__XCB____API.html#:~:text=xcb_setup_pixmap_formats_iterator>
    pub(crate) fn xcb_setup_pixmap_formats_iterator(
        setup: *const xcb_setup_t,
    ) -> xcb_format_iterator_t;

    /// Advances a pixmap-format iterator by one entry.
    /// - <https://xcb.freedesktop.org/manual/group__XCB____API.html#:~:text=xcb_format_next>
    pub(crate) fn xcb_format_next(iter: *mut xcb_format_iterator_t);
}

/* window / graphics context */

#[link(name = "xcb")]
unsafe extern "C" {
    /// Creates a graphics context.
    /// - <https://www.x.org/releases/current/doc/man/man3/xcb_create_gc.3.xhtml>
    pub(crate) fn xcb_create_gc(
        c: *mut xcb_connection_t,
        cid: xcb_gcontext_t,
        drawable: xcb_window_t,
        value_mask: u32,
        value_list: *const u32,
    );

    /// Destroys a graphics context.
    ///
    /// Destroys the specified gc and all associated storage.
    /// - https://www.x.org/releases/current/doc/man/man3/xcb_free_gc.3.xhtml
    pub(crate) fn xcb_free_gc(conn: *mut xcb_connection_t, gc: xcb_gcontext_t);

    /// Creates a window.
    /// - <https://www.x.org/releases/current/doc/man/man3/xcb_create_window.3.xhtml>
    pub(crate) fn xcb_create_window(
        c: *mut xcb_connection_t,
        depth: u8,
        wid: xcb_window_t,
        parent: xcb_window_t,
        x: i16,
        y: i16,
        width: u16,
        height: u16,
        border_width: u16,
        class: u16,
        visual: u32,
        value_mask: u32,
        value_list: *const u32,
    );

    /// Destroys the specified window and all of its subwindows.
    ///
    /// A DestroyNotify event is generated for each destroyed window
    /// (a DestroyNotify event is first generated for any given window's inferiors).
    /// If the window was mapped, it will be automatically unmapped before destroying.
    ///
    /// - <https://www.x.org/releases/current/doc/man/man3/xcb_destroy_window.3.xhtml>
    pub(crate) fn xcb_destroy_window(conn: *mut xcb_connection_t, window: xcb_window_t);

    /// Makes a window visible.
    /// - <https://www.x.org/releases/current/doc/man/man3/xcb_map_window.3.xhtml>
    pub(crate) fn xcb_map_window(c: *mut xcb_connection_t, window: xcb_window_t) -> u32;

    /// Changes a window property.
    ///
    /// Returns an xcb_void_cookie_t. Errors (if any) have to be handled in the event loop.
    /// - <https://www.x.org/releases/current/doc/man/man3/xcb_change_property.3.xhtml>
    pub(crate) fn xcb_change_property(
        c: *mut xcb_connection_t,
        mode: u8,
        window: u32,
        property: u32,
        type_: u32,
        format: u8,
        data_len: u32,
        data: *const u8,
    );
}

/* image/rectangle */

#[doc = crate::_tags!(unix ffi)]
/// A rectangle.
/// - <https://xcb.freedesktop.org/manual/structxcb__rectangle__t.html>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct xcb_rectangle_t {
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
}
impl xcb_rectangle_t {
    pub fn new(pos: Position<i16, 2>, ext: Extent<u16, 2>) -> Self {
        Self {
            x: pos.x(),
            y: pos.y(),
            width: ext.w(),
            height: ext.h(),
        }
    }
}

#[link(name = "xcb")]
unsafe extern "C" {
    /// Fills rectangles.
    /// - <https://www.x.org/releases/current/doc/man/man3/xcb_poly_fill_rectangle.3.xhtml>
    pub(crate) fn xcb_poly_fill_rectangle(
        c: *mut xcb_connection_t,
        drawable: xcb_window_t,
        gc: xcb_gcontext_t,
        rectangles_len: u32,
        rectangles: *const xcb_rectangle_t,
    );

    /// Puts an image.
    /// - <https://www.x.org/releases/current/doc/man/man3/xcb_put_image.3.xhtml>.
    pub(crate) fn xcb_put_image(
        c: *mut xcb_connection_t,
        format: u8,
        drawable: xcb_window_t,
        gc: xcb_gcontext_t,
        width: u16,
        height: u16,
        dst_x: i16,
        dst_y: i16,
        left_pad: u8,
        depth: u8,
        data_len: u32,
        data: *const u8,
    );
}

/* atom/intern */

/// Cookie returned by `xcb_intern_atom`, used to retrieve the reply.
pub(crate) type xcb_intern_atom_cookie_t = u32;

#[doc = crate::_tags!(unix ffi)]
/// Generic cookie.
///
/// - <https://xcb.freedesktop.org/manual/structxcb__void__cookie__t.html>
#[repr(C)]
#[derive(Debug)]
pub(crate) struct xcb_void_cookie_t {
    sequence: u32,
}

#[doc = crate::_tags!(unix ffi)]
/// - <https://xcb.freedesktop.org/manual/structxcb__intern__atom__reply__t.html>
#[repr(C)]
#[derive(Debug)]
pub struct xcb_intern_atom_reply_t {
    pub response_type: u8,
    _pad0: u8,
    pub sequence: u16,
    pub length: u32,
    pub atom: u32, // xcb_atom_t
}

#[link(name = "xcb")]
unsafe extern "C" {
    /// Get atom identifier by name.
    // - <https://www.x.org/releases/current/doc/man/man3/xcb_intern_atom.3.xhtml> LINK ERROR
    /// - <https://man.archlinux.org/man/xcb_intern_atom.3.en>
    pub(crate) fn xcb_intern_atom(
        c: *mut xcb_connection_t,
        only_if_exists: u8,
        name_len: u16,
        name: *const u8,
    ) -> xcb_intern_atom_cookie_t;

    /// Returns the reply of the request asked by.
    /// - <https://man.archlinux.org/man/xcb_intern_atom.3.en>
    pub(crate) fn xcb_intern_atom_reply(
        c: *mut xcb_connection_t,
        cookie: xcb_intern_atom_cookie_t,
        e: *mut *mut xcb_generic_error_t,
    ) -> *mut xcb_intern_atom_reply_t;
}

/* error / event */

#[doc = crate::_tags!(unix ffi error)]
/// A generic error.
/// - <https://xcb.freedesktop.org/manual/structxcb__generic__error__t.html>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct xcb_generic_error_t {
    pub response_type: u8,
    pub error_code: u8,
    pub sequence: u16,
    pub resource_id: u32,
    pub minor_code: u16,
    pub major_code: u8,
    _pad0: u8,
    _pad1: [u32; 5],
    pub full_sequence: u32,
}

#[doc = crate::_tags!(unix ffi event)]
/// A generic event.
/// - <https://xcb.freedesktop.org/manual/structxcb__generic__event__t.html>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct xcb_generic_event_t {
    pub response_type: u8,
    _pad0: u8,
    pub sequence: u16,
    _pad1: [u32; 7],
    pub full_sequence: u32,
}

#[doc = crate::_tags!(unix ffi event)]
/// A key was pressed/released.
/// - <https://man.archlinux.org/man/xcb_key_press_event_t.3.en.txt>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct xcb_key_press_event_t {
    /// The type of this event, in this case XCB_KEY_RELEASE
    pub response_type: u8,
    /// The keycode (a number representing a physical key on the keyboard)
    /// of the key which was pressed.
    pub detail: xcb_keycode_t, // u8
    /// The sequence number of the last request processed by the X11 server.
    pub sequence: u16,
    /// Time when the event was generated (in milliseconds).
    pub time: xcb_timestamp_t, // u32
    /// The root window of child.
    pub root: xcb_window_t, // u32
    //
    pub event: xcb_window_t, // u32
    //
    pub child: xcb_window_t, // u32
    /// The X coordinate of the pointer relative to the root window at the time of the event.
    pub root_x: i16,
    /// The Y coordinate of the pointer relative to the root window at the time of the event.
    pub root_y: i16,
    /// If same_screen is true, this is the X coordinate relative to
    /// the event window's origin. Otherwise, event_x will be set to zero.
    pub event_x: i16,
    /// If same_screen is true, this is the Y coordinate relative to
    /// the event window's origin. Otherwise, event_y will be set to zero.
    pub event_y: i16,
    /// The logical state of the pointer buttons and modifier keys just prior to the event.
    pub state: u16,
    /// Whether the event window is on the same screen as the root window.
    pub same_screen: u8,
    _pad0: u8,
}

// these have the same representation:
pub type xcb_button_press_event_t = xcb_key_press_event_t;
pub type xcb_motion_notify_event_t = xcb_key_press_event_t;

#[doc = crate::_tags!(unix ffi event)]
/// A window was exposed (damaged).
/// - <https://man.archlinux.org/man/xcb_expose_event_t.3.en.txt>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct xcb_expose_event_t {
    /// The type of this event, in this case `XCB_EXPOSE`.
    pub response_type: u8,
    _pad0: u8,
    /// The sequence number of the last request processed by the X11 server.
    pub sequence: u16,
    /// The exposed (damaged) window.
    pub window: xcb_window_t, // u32
    /// The X coordinate of the left-upper corner of the exposed
    /// rectangle, relative to the window's origin.
    pub x: u16,
    /// The Y coordinate of the left-upper corner of the exposed
    /// rectangle, relative to the window's origin
    pub y: u16,
    /// The width of the exposed rectangle.
    pub width: u16,
    /// The height of the exposed rectangle
    pub height: u16,
    /// The amount of Expose events following this one.
    ///
    /// Simple applications that do not want to optimize redisplay by
    /// distinguishing between subareas of its window can just ignore
    /// all Expose events with nonzero counts and perform full
    /// redisplays on events with zero counts.
    pub count: u16,
    _pad1: [u8; 2],
}

#[doc = crate::_tags!(unix ffi event)]
/// The pointer is in a different window.
/// - <https://man.archlinux.org/man/xcb_enter_notify_event_t.3.en.txt>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct xcb_enter_notify_event_t {
    /// The type of this event, in this case `XCB_ENTER_NOTIFY`.
    pub response_type: u8,
    //
    pub detail: u8,
    /// The sequence number of the last request processed by the X11 server.
    pub sequence: u16,
    /// Time when the event was generated (in milliseconds).
    pub time: xcb_timestamp_t, // u32
    /// The root window for the final cursor position.
    pub root: xcb_window_t, // u32
    /// The window on which the event was generated.
    pub event: xcb_window_t, // u32
    /// If the event window has subwindows and the final pointer position is in one of them,
    /// then child is set to that subwindow, XCB_WINDOW_NONE otherwise.
    pub child: xcb_window_t, // u32
    /// The pointer X coordinate relative to root's origin at the time of the event.
    pub root_x: i16,
    /// The pointer Y coordinate relative to root's origin at the time of the event.
    pub root_y: i16,
    /// If event is on the same screen as root,
    /// this is the pointer X coordinate relative to the event window's origin.
    pub event_x: i16,
    /// If event is on the same screen as root,
    /// this is the pointer Y coordinate relative to the event window's origin.
    pub event_y: i16,
    //
    pub state: u16,
    //
    pub mode: u8,
    // Probably: Whether the event window is on the same screen as the root window.
    pub same_screen_focus: u8,
    _pad1: [u8; 3],
}
/// The pointer is in a different window.
///
/// The only things that change are:
/// - response_type is `XCB_LEAVE_NOTIFY`.
pub type xcb_leave_notify_event_t = xcb_enter_notify_event_t;

#[doc = crate::_tags!(unix ffi event)]
/// A window was mapped.
/// - <https://man.archlinux.org/man/xcb_map_notify_event_t.3.en.txt>
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct xcb_map_notify_event_t {
    /// The type of this event, in this case `XCB_MAP_NOTIFY`.
    pub response_type: u8,
    _pad0: u8,
    /// The sequence number of the last request processed by the X11 server.
    pub sequence: u16,
    /// The window which was mapped or its parent, depending on
    /// whether StructureNotify or SubstructureNotify was selected.
    pub event: xcb_window_t, // u32
    /// The window that was mapped.
    pub window: xcb_window_t, // u32
    /// Window managers should ignore this window if override_redirect is 1.
    pub override_redirect: u8,
    _pad1: [u8; 3],
}
#[doc = crate::_tags!(unix ffi event)]
/// A window is unmapped.
/// - <https://man.archlinux.org/man/xcb_unmap_notify_event_t.3.en.txt>
///
/// The only 2 things that change are:
/// - response_type is `XCB_UNMAP_NOTIFY`.
/// - the field `override_redirect` should be named `from_configure`, and it
///   will be Set to 1 if the event was generated as a result of a resizing
///   of the window's parent when window had a win_gravity of UnmapGravity.
pub type xcb_unmap_notify_event_t = xcb_map_notify_event_t;

#[doc = crate::_tags!(unix ffi event)]
/// A `ClientMessage` event sent by other clients or the window manager.
/// - <https://man.archlinux.org/man/xcb_client_message_event_t.3.en.txt>
///
/// The `format` field tells you which union member of `data` is valid:
/// - 8  → interpret as `data8`
/// - 16 → interpret as `data16`
/// - 32 → interpret as `data32`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct xcb_client_message_event_t {
    /// The type of this event, in this case `XCB_CLIENT_MESSAGE`.
    pub response_type: u8,
    /// Specifies how to interpret data. Can be either 8, 16 or 32.
    pub format: u8,
    /// The sequence number of the last request processed by the X11 server.
    pub sequence: u16,
    ///
    pub window: xcb_window_t, // u32
    /// An atom which indicates how the data should be interpreted by the receiving client.
    pub type_: u32, // xcb_atom_t
    /// The data itself (20 bytes max).
    pub data: xcb_client_message_data_t,
}

#[doc = crate::_tags!(unix ffi)]
/// Data from a client message.
/// - <https://xcb.freedesktop.org/manual/unionxcb__client__message__data__t.html>.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) union xcb_client_message_data_t {
    pub data8: [u8; 20],
    pub data16: [u16; 10],
    pub data32: [u32; 5],
}
crate::impl_trait! { fmt::Debug for xcb_client_message_data_t |self,f|
    f.write_str("xcb_client_message_data_t { … }")
}

#[doc = crate::_tags!(unix ffi event)]
/// Geometry update for a window: includes new x/y, width/height, and stacking info.
/// - <https://man.archlinux.org/man/xcb_configure_notify_event_t.3.en.txt>
///
/// Emitted when:
/// - the window is moved,
/// - the window is resized,
/// - its border width changes,
/// - stacking order changes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct xcb_configure_notify_event_t {
    /// The type of this event, in this case `XCB_CONFIGURE_NOTIFY`.
    pub response_type: u8,
    _pad0: u8,
    /// The sequence number of the last request processed by the X11 server.
    pub sequence: u16,
    /// The reconfigured window or its parent, depending on whether
    /// StructureNotify or SubstructureNotify was selected.
    pub event: xcb_window_t, // u32
    /// The window whose size, position, border, and/or stacking order was changed.
    pub window: xcb_window_t, // u32
    /// If XCB_NONE, the window is on the bottom of the stack with respect to sibling windows.
    /// However, if set to a sibling window, the window is placed on top of this sibling window.
    pub above_sibling: xcb_window_t, // u32
    /// The X coordinate of the upper-left outside corner of window,
    /// relative to the parent window's origin.
    pub x: i16,
    /// The Y coordinate of the upper-left outside corner of window,
    /// relative to the parent window's origin.
    pub y: i16,
    /// The inside width of window, not including the border.
    pub width: u16,
    /// The inside height of window, not including the border.
    pub height: u16,
    /// The border width of window.
    pub border_width: u16,
    /// Window managers should ignore this window if override_redirect is 1.
    pub override_redirect: u8,
    _pad1: u8,
}

#[link(name = "xcb")]
unsafe extern "C" {
    /// Returns the next event or error from the server.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_poll_for_event>
    ///
    /// - Looks first at the client-side queue,
    /// - if empty, it will flush the socket and try to read from the server to fetch more events.
    /// - Non-blocking: returns NULL if no queued and no newly-received events.
    pub(crate) fn xcb_poll_for_event(c: *mut xcb_connection_t) -> *mut xcb_generic_event_t;

    /// Returns the next event without reading from the connection.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_poll_for_queued_event>
    ///
    /// - Looks ONLY at the client-side queue,
    /// - Never reads from the server socket.
    /// - Non-blocking: returns NULL if the queue is empyt.
    pub(crate) fn xcb_poll_for_queued_event(c: *mut xcb_connection_t) -> *mut xcb_generic_event_t;

    /// Returns the next event or error from the server.
    /// - <https://xcb.freedesktop.org/manual/group__XCB__Core__API.html#:~:text=xcb_wait_for_event>
    pub(crate) fn xcb_wait_for_event(c: *mut xcb_connection_t) -> *mut xcb_generic_event_t;
}
