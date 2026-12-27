//
//! Raw PulseAudio bindings.
//
// LINKS
// - https://freedesktop.org/software/pulseaudio/doxygen/simple_8h.html
// - https://freedesktop.org/software/pulseaudio/doxygen/sample_8h.html
// - https://freedesktop.org/software/pulseaudio/doxygen/channelmap_8h.html

#![allow(nonstandard_style)]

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

/* constants */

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

pub(crate) type pa_stream_direction_t = c_int;
pub(crate) const PA_STREAM_PLAYBACK: pa_stream_direction_t = 1;
pub(crate) const PA_STREAM_RECORD: pa_stream_direction_t = 2;

pub(crate) const PA_CHANNELS_MAX: usize = 32;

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
    pub(crate) fn pa_simple_free(s: *mut pa_simple);
    pub(crate) fn pa_simple_write(
        s: *mut pa_simple,
        data: *const c_void,
        bytes: usize,
        error: *mut c_int,
    ) -> c_int;
    pub(crate) fn pa_simple_read(
        s: *mut pa_simple,
        data: *mut c_void,
        bytes: usize,
        error: *mut c_int,
    ) -> c_int;
    pub(crate) fn pa_simple_drain(s: *mut pa_simple, error: *mut c_int) -> c_int;
    pub(crate) fn pa_simple_flush(s: *mut pa_simple, error: *mut c_int) -> c_int;
    pub(crate) fn pa_simple_get_latency(s: *mut pa_simple, error: *mut c_int) -> u64;
}

#[cfg(ffi_pulse··)]
#[link(name = "pulse")]
unsafe extern "C" {
    /// Returns a string describing a PulseAudio error code.
    pub(crate) fn pa_strerror(error: c_int) -> *const c_char;
}
