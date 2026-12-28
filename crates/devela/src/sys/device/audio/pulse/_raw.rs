//
//! Raw PulseAudio bindings.
//
// LINKS
// - https://freedesktop.org/software/pulseaudio/doxygen/simple_8h.html
// - https://freedesktop.org/software/pulseaudio/doxygen/sample_8h.html
// - https://freedesktop.org/software/pulseaudio/doxygen/channelmap_8h.html
// - https://freedesktop.org/software/pulseaudio/doxygen/introspect_8h.html

#![allow(nonstandard_style)]
// some are only used by the callback stream
#![cfg_attr(not(feature = "alloc"), allow(dead_code))]

use crate::{c_char, c_int, c_void};

/// A connection of the simple API.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_simple {
    _unused: [u8; 0],
}

/// The sample format, rate and channel count of a stream.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_sample_spec {
    pub format: pa_sample_format_t,
    pub rate: u32,
    pub channels: u8,
}

/// The position of each channel of a stream.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_channel_map {
    pub channels: u8,
    pub map: [pa_channel_position_t; PA_CHANNELS_MAX],
}

/// Buffering attributes, in bytes. `u32::MAX` asks for the server default.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_buffer_attr {
    pub maxlength: u32,
    pub tlength: u32,
    pub prebuf: u32,
    pub minreq: u32,
    pub fragsize: u32,
}

/// The event loop of the asynchronous API.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_mainloop {
    _unused: [u8; 0],
}
/// The interface of an event loop.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_mainloop_api {
    _unused: [u8; 0],
}
/// A connection of the asynchronous API.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_context {
    _unused: [u8; 0],
}
/// An event loop that runs in its own thread.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_threaded_mainloop {
    _unused: [u8; 0],
}
/// A stream of the asynchronous API.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_stream {
    _unused: [u8; 0],
}
/// A pending request to the server.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_operation {
    _unused: [u8; 0],
}

/// The leading fields shared by `pa_sink_info` and `pa_source_info`.
///
/// The library owns the whole struct, and only appends new fields at its end.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub(crate) struct pa_device_info {
    pub name: *const c_char,
    pub index: u32,
    pub description: *const c_char,
}

/// Called once per listed device, and once more with a nonzero `eol` to end the list.
pub(crate) type pa_device_info_cb_t =
    unsafe extern "C" fn(*mut pa_context, *const pa_device_info, c_int, *mut c_void);

/// Called when the state of a context changes.
pub(crate) type pa_context_notify_cb_t = Option<unsafe extern "C" fn(*mut pa_context, *mut c_void)>;
/// Called when something changes in a stream.
pub(crate) type pa_stream_notify_cb_t = Option<unsafe extern "C" fn(*mut pa_stream, *mut c_void)>;
/// Called when a stream wants the given number of bytes.
pub(crate) type pa_stream_request_cb_t =
    Option<unsafe extern "C" fn(*mut pa_stream, usize, *mut c_void)>;
/// Called to release written data that the library didn't copy.
pub(crate) type pa_free_cb_t = Option<unsafe extern "C" fn(*mut c_void)>;

/* constants */

/// The encoding of one sample.
pub(crate) type pa_sample_format_t = c_int;
pub(crate) const PA_SAMPLE_U8: pa_sample_format_t = 0;
pub(crate) const PA_SAMPLE_S16LE: pa_sample_format_t = 3;
pub(crate) const PA_SAMPLE_S16BE: pa_sample_format_t = 4;
pub(crate) const PA_SAMPLE_FLOAT32LE: pa_sample_format_t = 5;
pub(crate) const PA_SAMPLE_FLOAT32BE: pa_sample_format_t = 6;
pub(crate) const PA_SAMPLE_S32LE: pa_sample_format_t = 7;
pub(crate) const PA_SAMPLE_S32BE: pa_sample_format_t = 8;
pub(crate) const PA_SAMPLE_S24LE: pa_sample_format_t = 9;
pub(crate) const PA_SAMPLE_S24BE: pa_sample_format_t = 10;

/// The direction of a stream.
pub(crate) type pa_stream_direction_t = c_int;
pub(crate) const PA_STREAM_PLAYBACK: pa_stream_direction_t = 1;
pub(crate) const PA_STREAM_RECORD: pa_stream_direction_t = 2;

/// The state of a connection.
pub(crate) type pa_context_state_t = c_int;
pub(crate) const PA_CONTEXT_READY: pa_context_state_t = 4;
pub(crate) const PA_CONTEXT_FAILED: pa_context_state_t = 5;
pub(crate) const PA_CONTEXT_TERMINATED: pa_context_state_t = 6;

/// The state of a stream.
pub(crate) type pa_stream_state_t = c_int;
pub(crate) const PA_STREAM_READY: pa_stream_state_t = 2;
pub(crate) const PA_STREAM_FAILED: pa_stream_state_t = 3;
pub(crate) const PA_STREAM_TERMINATED: pa_stream_state_t = 4;

/// The options of a stream.
pub(crate) type pa_stream_flags_t = c_int;
pub(crate) const PA_STREAM_INTERPOLATE_TIMING: pa_stream_flags_t = 0x0002;
pub(crate) const PA_STREAM_AUTO_TIMING_UPDATE: pa_stream_flags_t = 0x0008;
pub(crate) const PA_STREAM_ADJUST_LATENCY: pa_stream_flags_t = 0x2000;

/// Where written data goes.
pub(crate) type pa_seek_mode_t = c_int;
pub(crate) const PA_SEEK_RELATIVE: pa_seek_mode_t = 0;

/// The state of a pending request.
pub(crate) type pa_operation_state_t = c_int;
pub(crate) const PA_OPERATION_RUNNING: pa_operation_state_t = 0;

pub(crate) const PA_CHANNELS_MAX: usize = 32;

/// The speaker a channel is meant for.
pub(crate) type pa_channel_position_t = c_int;
pub(crate) const PA_CHANNEL_POSITION_MONO: pa_channel_position_t = 0;
pub(crate) const PA_CHANNEL_POSITION_FRONT_LEFT: pa_channel_position_t = 1;
pub(crate) const PA_CHANNEL_POSITION_FRONT_RIGHT: pa_channel_position_t = 2;
pub(crate) const PA_CHANNEL_POSITION_FRONT_CENTER: pa_channel_position_t = 3;
pub(crate) const PA_CHANNEL_POSITION_REAR_LEFT: pa_channel_position_t = 5;
pub(crate) const PA_CHANNEL_POSITION_REAR_RIGHT: pa_channel_position_t = 6;
pub(crate) const PA_CHANNEL_POSITION_LFE: pa_channel_position_t = 7;
pub(crate) const PA_CHANNEL_POSITION_SIDE_LEFT: pa_channel_position_t = 10;
pub(crate) const PA_CHANNEL_POSITION_SIDE_RIGHT: pa_channel_position_t = 11;

/* functions */

#[cfg(ffi_pulse··)]
#[link(name = "pulse-simple")]
unsafe extern "C" {
    /// Connect to a server and open a stream, or return null and set `error`.
    pub(crate) fn pa_simple_new(
        server: *const c_char,
        name: *const c_char,
        dir: pa_stream_direction_t,
        dev: *const c_char,
        stream_name: *const c_char,
        ss: *const pa_sample_spec,
        map: *const pa_channel_map,
        attr: *const pa_buffer_attr,
        error: *mut c_int,
    ) -> *mut pa_simple;
    /// Close and free a stream.
    pub(crate) fn pa_simple_free(s: *mut pa_simple);
    /// Write bytes, blocking until the server has taken them.
    pub(crate) fn pa_simple_write(
        s: *mut pa_simple,
        data: *const c_void,
        bytes: usize,
        error: *mut c_int,
    ) -> c_int;
    /// Read bytes, blocking until the buffer is full.
    pub(crate) fn pa_simple_read(
        s: *mut pa_simple,
        data: *mut c_void,
        bytes: usize,
        error: *mut c_int,
    ) -> c_int;
    /// Block until the written data has played.
    pub(crate) fn pa_simple_drain(s: *mut pa_simple, error: *mut c_int) -> c_int;
    /// Discard the buffered data.
    pub(crate) fn pa_simple_flush(s: *mut pa_simple, error: *mut c_int) -> c_int;
    /// Return the stream latency in microseconds, `u64::MAX` on error.
    pub(crate) fn pa_simple_get_latency(s: *mut pa_simple, error: *mut c_int) -> u64;
}

#[cfg(ffi_pulse··)]
#[link(name = "pulse")]
unsafe extern "C" {
    /// Returns a string describing a PulseAudio error code.
    pub(crate) fn pa_strerror(error: c_int) -> *const c_char;

    /// Allocate an event loop.
    pub(crate) fn pa_mainloop_new() -> *mut pa_mainloop;
    /// Free an event loop.
    pub(crate) fn pa_mainloop_free(m: *mut pa_mainloop);
    /// Return the interface of an event loop, to create a context on it.
    pub(crate) fn pa_mainloop_get_api(m: *mut pa_mainloop) -> *mut pa_mainloop_api;
    /// Run one round of the event loop, waiting for events if `block` is nonzero.
    pub(crate) fn pa_mainloop_iterate(
        m: *mut pa_mainloop,
        block: c_int,
        retval: *mut c_int,
    ) -> c_int;

    /// Create a connection context, under the given application name.
    pub(crate) fn pa_context_new(
        mainloop: *mut pa_mainloop_api,
        name: *const c_char,
    ) -> *mut pa_context;
    /// Release a reference to a context.
    pub(crate) fn pa_context_unref(c: *mut pa_context);
    /// Start connecting to a server, a null one meaning the default.
    pub(crate) fn pa_context_connect(
        c: *mut pa_context,
        server: *const c_char,
        flags: c_int,
        api: *const c_void,
    ) -> c_int;
    /// Disconnect from the server.
    pub(crate) fn pa_context_disconnect(c: *mut pa_context);
    /// Return the state of the connection.
    pub(crate) fn pa_context_get_state(c: *const pa_context) -> pa_context_state_t;
    /// Return the last error code of the context.
    pub(crate) fn pa_context_errno(c: *const pa_context) -> c_int;

    // Both callbacks receive a struct that starts like `pa_device_info`.

    /// Request the list of sinks, the playback devices.
    pub(crate) fn pa_context_get_sink_info_list(
        c: *mut pa_context,
        cb: pa_device_info_cb_t,
        userdata: *mut c_void,
    ) -> *mut pa_operation;
    /// Request the list of sources, the capture devices.
    pub(crate) fn pa_context_get_source_info_list(
        c: *mut pa_context,
        cb: pa_device_info_cb_t,
        userdata: *mut c_void,
    ) -> *mut pa_operation;

    /// Return the state of a pending request.
    pub(crate) fn pa_operation_get_state(o: *const pa_operation) -> pa_operation_state_t;
    /// Release a reference to a pending request.
    pub(crate) fn pa_operation_unref(o: *mut pa_operation);

    /// Allocate an event loop that will run in its own thread.
    pub(crate) fn pa_threaded_mainloop_new() -> *mut pa_threaded_mainloop;
    /// Free a stopped event loop.
    pub(crate) fn pa_threaded_mainloop_free(m: *mut pa_threaded_mainloop);
    /// Start the thread of an event loop.
    pub(crate) fn pa_threaded_mainloop_start(m: *mut pa_threaded_mainloop) -> c_int;
    /// Stop and join the thread, called without holding the lock.
    pub(crate) fn pa_threaded_mainloop_stop(m: *mut pa_threaded_mainloop);
    /// Lock the event loop, to use its objects from another thread.
    pub(crate) fn pa_threaded_mainloop_lock(m: *mut pa_threaded_mainloop);
    /// Unlock the event loop.
    pub(crate) fn pa_threaded_mainloop_unlock(m: *mut pa_threaded_mainloop);
    /// Release the lock until a callback signals, and take it again.
    pub(crate) fn pa_threaded_mainloop_wait(m: *mut pa_threaded_mainloop);
    /// Wake the threads that are waiting, called from a callback.
    pub(crate) fn pa_threaded_mainloop_signal(m: *mut pa_threaded_mainloop, wait_for_accept: c_int);
    /// Return the interface of the event loop, to create a context on it.
    pub(crate) fn pa_threaded_mainloop_get_api(
        m: *mut pa_threaded_mainloop,
    ) -> *mut pa_mainloop_api;

    /// Set what is called when the state of the context changes.
    pub(crate) fn pa_context_set_state_callback(
        c: *mut pa_context,
        cb: pa_context_notify_cb_t,
        userdata: *mut c_void,
    );

    /// Create a stream that is not connected yet.
    pub(crate) fn pa_stream_new(
        c: *mut pa_context,
        name: *const c_char,
        ss: *const pa_sample_spec,
        map: *const pa_channel_map,
    ) -> *mut pa_stream;
    /// Release a reference to a stream.
    pub(crate) fn pa_stream_unref(s: *mut pa_stream);
    /// Return the state of a stream.
    pub(crate) fn pa_stream_get_state(s: *const pa_stream) -> pa_stream_state_t;
    /// Set what is called when the state of the stream changes.
    pub(crate) fn pa_stream_set_state_callback(
        s: *mut pa_stream,
        cb: pa_stream_notify_cb_t,
        userdata: *mut c_void,
    );
    /// Set what is called when the server wants more data.
    pub(crate) fn pa_stream_set_write_callback(
        s: *mut pa_stream,
        cb: pa_stream_request_cb_t,
        userdata: *mut c_void,
    );
    /// Start connecting a stream to a sink, a null one meaning the default.
    ///
    /// The volume is a `pa_cvolume`, null for the default one.
    pub(crate) fn pa_stream_connect_playback(
        s: *mut pa_stream,
        dev: *const c_char,
        attr: *const pa_buffer_attr,
        flags: pa_stream_flags_t,
        volume: *const c_void,
        sync_stream: *mut pa_stream,
    ) -> c_int;
    /// Disconnect a stream from the server.
    pub(crate) fn pa_stream_disconnect(s: *mut pa_stream) -> c_int;
    /// Queue data to be played.
    pub(crate) fn pa_stream_write(
        s: *mut pa_stream,
        data: *const c_void,
        nbytes: usize,
        free_cb: pa_free_cb_t,
        offset: i64,
        seek: pa_seek_mode_t,
    ) -> c_int;
    /// Get the stream latency in microseconds.
    pub(crate) fn pa_stream_get_latency(
        s: *mut pa_stream,
        usec: *mut u64,
        negative: *mut c_int,
    ) -> c_int;
}
