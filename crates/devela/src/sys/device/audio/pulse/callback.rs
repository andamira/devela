//
//! Defines [`PulseCallbackHandle`].
//
// TOC
// - struct PulseCallbackHandle
// - impl Pulse
// - native connection
// - native callbacks

#[cfg(all(ffi_pulse··, not(miri)))]
use super::{_raw, convert::latency_attr};
use crate::{Box, CStr, PcmSampleType, PcmSpec, Pulse, PulseConfig, PulseError};
#[cfg(all(ffi_pulse··, not(miri)))]
use crate::{PhantomData, Ptr, c_int, c_void};

/// The most samples asked from the data callback each time.
#[cfg(all(ffi_pulse··, not(miri)))]
const CALLBACK_SAMPLES: usize = 1024;

#[doc = crate::_tags!(audio linux guard)]
/// Owned PulseAudio playback stream that asks for its samples.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulseCallbackHandle),
    #[cfg(all(target_pointer_width = "32", all(ffi_pulse··, not(miri))))]
    test_size_of(PulseCallbackHandle = 28|224; niche Option),
    #[cfg(all(target_pointer_width = "32", any(miri, not(ffi_pulse··))))]
    test_size_of(PulseCallbackHandle = 8|64; niche Option),
    #[cfg(all(target_pointer_width = "64", all(ffi_pulse··, not(miri))))]
    test_size_of(PulseCallbackHandle = 48|384; niche Option),
    #[cfg(all(target_pointer_width = "64", any(miri, not(ffi_pulse··))))]
    test_size_of(PulseCallbackHandle = 8|64; niche Option),
}]
/// It is opened by [`Pulse::open_playback_callback`]. The library runs its own
/// thread, which calls back whenever the server needs more frames,
/// so neither threads nor `std` are needed to keep a sound playing.
///
/// Dropping it stops the thread and closes the connection, discarding what is
/// still queued. It must not be dropped from inside one of its own callbacks.
#[derive(Debug)]
pub struct PulseCallbackHandle {
    spec: PcmSpec,
    #[cfg(all(ffi_pulse··, not(miri)))]
    mainloop: *mut _raw::pa_threaded_mainloop,
    #[cfg(all(ffi_pulse··, not(miri)))]
    context: *mut _raw::pa_context,
    #[cfg(all(ffi_pulse··, not(miri)))]
    stream: *mut _raw::pa_stream,
    /// The boxed callbacks, only touched by the library thread once it runs.
    #[cfg(all(ffi_pulse··, not(miri)))]
    state: *mut dyn Erased,
}

// SAFETY: the callbacks are `Send`, and every operation on the library objects
// is made while holding the lock of their event loop.
unsafe impl Send for PulseCallbackHandle {}

impl PulseCallbackHandle {
    /// Returns the spec of the stream.
    pub const fn spec(&self) -> PcmSpec {
        self.spec
    }
    /// Returns how long until a frame asked for now is heard, in microseconds.
    ///
    /// # Errors
    /// Returns [`PulseError`] if the connection fails,
    /// or if there is no timing information yet.
    pub fn latency_micros(&mut self) -> Result<u64, PulseError> {
        self.native_latency()
    }
}

impl Pulse {
    /// Opens a playback stream that calls `data` whenever it needs more frames.
    ///
    /// The `id` is the name of a sink, or `None` for the default one.
    /// The slice given to `data` starts silent, and has to be filled with whole
    /// interleaved frames, in the order described in
    /// [`open_pcm_with`](Self::open_pcm_with).
    ///
    /// Both callbacks run in a thread of the library, so they should be quick.
    /// After opening, `error` is called if the stream stops working.
    /// A panic in either of them aborts the process.
    ///
    /// Set [`latency_ms`](PulseConfig::latency_ms), or the server may queue
    /// as much as two seconds.
    ///
    /// It waits until the server has accepted the stream.
    ///
    /// # Errors
    /// Returns [`PulseError`] if the spec is invalid or its sample encoding doesn't
    /// match `T`, if the server or the device can not be reached,
    /// or if the native library is not available.
    ///
    /// # Example
    /// ```no_run
    /// # use devela::{AudioChannels, ConstInit, PcmSample, PcmSpec, Pulse, PulseConfig, PulseError};
    /// # fn main() -> Result<(), PulseError> {
    /// let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, 48_000);
    /// let config = PulseConfig { latency_ms: Some(40), ..PulseConfig::INIT };
    /// let mut phase = 0_u32;
    /// let stream = Pulse::open_playback_callback(None, spec, config,
    ///     move |samples: &mut [i16]| for sample in samples {
    ///         phase = (phase + 440) % 48_000;
    ///         *sample = if phase < 24_000 { 4_000 } else { -4_000 };
    ///     },
    ///     |error| eprintln!("{error}"),
    /// )?;
    /// std::thread::sleep(std::time::Duration::from_secs(1));
    /// drop(stream); // stops the sound
    /// # Ok(()) }
    /// ```
    pub fn open_playback_callback<T, D, E>(
        id: Option<&CStr>,
        spec: PcmSpec,
        config: PulseConfig<'_>,
        data: D,
        error: E,
    ) -> Result<PulseCallbackHandle, PulseError>
    where
        T: PcmSampleType + 'static,
        D: FnMut(&mut [T]) + Send + 'static,
        E: FnMut(PulseError) + Send + 'static,
    {
        if !spec.is_valid() {
            return Err(PulseError::InvalidSpec(spec));
        }
        if spec.sample != T::SAMPLE {
            return Err(PulseError::SampleMismatch { pcm: spec.sample, ty: T::SAMPLE });
        }
        Self::connect_callback::<T, D, E>(id, spec, config, data, error)
    }

    #[cfg(any(miri, not(ffi_pulse··)))]
    fn connect_callback<T, D, E>(
        _id: Option<&CStr>,
        _spec: PcmSpec,
        _config: PulseConfig<'_>,
        _data: D,
        _error: E,
    ) -> Result<PulseCallbackHandle, PulseError> {
        Err(PulseError::Unavailable)
    }
}

#[cfg(any(miri, not(ffi_pulse··)))]
impl PulseCallbackHandle {
    fn native_latency(&mut self) -> Result<u64, PulseError> {
        Err(PulseError::Unavailable)
    }
}

/* native connection */

/// Any type, to own the state without naming its callbacks.
#[cfg(all(ffi_pulse··, not(miri)))]
trait Erased: core::fmt::Debug {}

/// What the callbacks of a stream need.
#[cfg(all(ffi_pulse··, not(miri)))]
struct State<T, D, E> {
    mainloop: *mut _raw::pa_threaded_mainloop,
    context: *mut _raw::pa_context,
    channels: usize,
    /// Whether it has been opened, and so the errors have to be told to `error`.
    open: bool,
    data: D,
    error: E,
    sample: PhantomData<fn(&mut [T])>,
}
#[cfg(all(ffi_pulse··, not(miri)))]
impl<T, D, E> core::fmt::Debug for State<T, D, E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("State")
    }
}
#[cfg(all(ffi_pulse··, not(miri)))]
impl<T, D, E> Erased for State<T, D, E> {}

#[cfg(all(ffi_pulse··, not(miri)))]
impl Pulse {
    fn connect_callback<T, D, E>(
        id: Option<&CStr>,
        spec: PcmSpec,
        config: PulseConfig<'_>,
        data: D,
        error: E,
    ) -> Result<PulseCallbackHandle, PulseError>
    where
        T: PcmSampleType + 'static,
        D: FnMut(&mut [T]) + Send + 'static,
        E: FnMut(PulseError) + Send + 'static,
    {
        // PA_ERR_UNKNOWN, for failures before there is a context to ask
        const UNKNOWN: c_int = 20;
        let Some(format) = spec.sample.to_pulse() else {
            return Err(PulseError::UnsupportedSample(spec.sample));
        };
        let sample_spec = _raw::pa_sample_spec {
            format,
            rate: spec.sample_rate,
            channels: spec.channels.channels(),
        };
        let map = spec.channels.to_pulse_map();
        let attr = config.latency_ms.map(|ms| latency_attr(spec, ms));
        let state = Box::into_raw(Box::new(State::<T, D, E> {
            mainloop: Ptr::null_mut(),
            context: Ptr::null_mut(),
            channels: usize::from(spec.channels.channels()),
            open: false,
            data,
            error,
            sample: PhantomData,
        }));
        // From here on, dropping the handle releases whatever has been created.
        let mut this = PulseCallbackHandle {
            spec,
            mainloop: Ptr::null_mut(),
            context: Ptr::null_mut(),
            stream: Ptr::null_mut(),
            state,
        };
        // SAFETY: each pointer is checked before use and released by `Drop`,
        // the strings are nul-terminated, and the state outlives the event loop.
        // Once it runs, everything is accessed while holding its lock.
        unsafe {
            this.mainloop = _raw::pa_threaded_mainloop_new();
            if this.mainloop.is_null() {
                return Err(PulseError::Code(UNKNOWN));
            }
            let api = _raw::pa_threaded_mainloop_get_api(this.mainloop);
            this.context = _raw::pa_context_new(api, config.app_name.as_ptr());
            if this.context.is_null() {
                return Err(PulseError::Code(UNKNOWN));
            }
            (*state).mainloop = this.mainloop;
            (*state).context = this.context;
            _raw::pa_context_set_state_callback(
                this.context,
                Some(on_context_state),
                this.mainloop.cast(),
            );
            if _raw::pa_context_connect(this.context, Ptr::null(), 0, Ptr::null()) < 0 {
                return Err(this.error());
            }
            _raw::pa_threaded_mainloop_lock(this.mainloop);
            let result = 'open: {
                if _raw::pa_threaded_mainloop_start(this.mainloop) < 0 {
                    break 'open Err(this.error());
                }
                loop {
                    match _raw::pa_context_get_state(this.context) {
                        _raw::PA_CONTEXT_READY => break,
                        _raw::PA_CONTEXT_FAILED | _raw::PA_CONTEXT_TERMINATED => {
                            break 'open Err(this.error());
                        }
                        _ => _raw::pa_threaded_mainloop_wait(this.mainloop),
                    }
                }
                this.stream = _raw::pa_stream_new(
                    this.context,
                    config.stream_name.as_ptr(),
                    &sample_spec,
                    &map,
                );
                if this.stream.is_null() {
                    break 'open Err(this.error());
                }
                _raw::pa_stream_set_state_callback(
                    this.stream,
                    Some(on_stream_state::<T, D, E>),
                    state.cast(),
                );
                _raw::pa_stream_set_write_callback(
                    this.stream,
                    Some(on_stream_write::<T, D, E>),
                    state.cast(),
                );
                // the same as the simple API, so the latency means the same
                let flags = _raw::PA_STREAM_INTERPOLATE_TIMING
                    | _raw::PA_STREAM_AUTO_TIMING_UPDATE
                    | _raw::PA_STREAM_ADJUST_LATENCY;
                if _raw::pa_stream_connect_playback(
                    this.stream,
                    id.map_or(Ptr::null(), CStr::as_ptr),
                    attr.as_ref().map_or(Ptr::null(), core::ptr::from_ref),
                    flags,
                    Ptr::null(),
                    Ptr::null_mut(),
                ) < 0
                {
                    break 'open Err(this.error());
                }
                loop {
                    match _raw::pa_stream_get_state(this.stream) {
                        _raw::PA_STREAM_READY => break,
                        _raw::PA_STREAM_FAILED | _raw::PA_STREAM_TERMINATED => {
                            break 'open Err(this.error());
                        }
                        _ => _raw::pa_threaded_mainloop_wait(this.mainloop),
                    }
                }
                (*state).open = true;
                Ok(())
            };
            _raw::pa_threaded_mainloop_unlock(this.mainloop);
            result.map(|()| this)
        }
    }
}

#[cfg(all(ffi_pulse··, not(miri)))]
impl PulseCallbackHandle {
    /// The last error of the context.
    fn error(&self) -> PulseError {
        // SAFETY: the context is alive.
        PulseError::Code(unsafe { _raw::pa_context_errno(self.context) })
    }
    fn native_latency(&mut self) -> Result<u64, PulseError> {
        let (mut micros, mut negative) = (0, 0);
        // SAFETY: the objects are alive, and locked while used.
        unsafe {
            _raw::pa_threaded_mainloop_lock(self.mainloop);
            let status = _raw::pa_stream_get_latency(self.stream, &mut micros, &mut negative);
            let result = if status < 0 { Err(self.error()) } else { Ok(micros) };
            _raw::pa_threaded_mainloop_unlock(self.mainloop);
            result
        }
    }
}

#[cfg(all(ffi_pulse··, not(miri)))]
impl Drop for PulseCallbackHandle {
    fn drop(&mut self) {
        // SAFETY: the objects are owned. The callbacks are removed and the thread
        // is stopped before releasing them, and the state they use.
        unsafe {
            if !self.mainloop.is_null() {
                _raw::pa_threaded_mainloop_lock(self.mainloop);
                if !self.stream.is_null() {
                    _raw::pa_stream_set_state_callback(self.stream, None, Ptr::null_mut());
                    _raw::pa_stream_set_write_callback(self.stream, None, Ptr::null_mut());
                }
                if !self.context.is_null() {
                    _raw::pa_context_set_state_callback(self.context, None, Ptr::null_mut());
                }
                _raw::pa_threaded_mainloop_unlock(self.mainloop);
                _raw::pa_threaded_mainloop_stop(self.mainloop);
                if !self.stream.is_null() {
                    _raw::pa_stream_disconnect(self.stream);
                    _raw::pa_stream_unref(self.stream);
                }
                if !self.context.is_null() {
                    _raw::pa_context_disconnect(self.context);
                    _raw::pa_context_unref(self.context);
                }
                _raw::pa_threaded_mainloop_free(self.mainloop);
            }
            drop(Box::from_raw(self.state));
        }
    }
}

/* native callbacks */

/// Wakes who is waiting for the connection.
#[cfg(all(ffi_pulse··, not(miri)))]
unsafe extern "C" fn on_context_state(_: *mut _raw::pa_context, mainloop: *mut c_void) {
    // SAFETY: `mainloop` is the one running this callback.
    unsafe { _raw::pa_threaded_mainloop_signal(mainloop.cast(), 0) }
}

/// Wakes who is waiting for the stream, or tells that it has stopped working.
#[cfg(all(ffi_pulse··, not(miri)))]
unsafe extern "C" fn on_stream_state<T, D, E: FnMut(PulseError)>(
    stream: *mut _raw::pa_stream,
    userdata: *mut c_void,
) {
    // SAFETY: `userdata` is the state of this stream, not otherwise borrowed now.
    let state = unsafe { &mut *userdata.cast::<State<T, D, E>>() };
    // SAFETY: the stream and its context are the ones running this callback.
    unsafe {
        if state.open && _raw::pa_stream_get_state(stream) == _raw::PA_STREAM_FAILED {
            (state.error)(PulseError::Code(_raw::pa_context_errno(state.context)));
        }
        _raw::pa_threaded_mainloop_signal(state.mainloop, 0);
    }
}

/// Asks the data callback for the bytes that the server wants, and writes them.
#[cfg(all(ffi_pulse··, not(miri)))]
unsafe extern "C" fn on_stream_write<T, D, E>(
    stream: *mut _raw::pa_stream,
    bytes: usize,
    userdata: *mut c_void,
) where
    T: PcmSampleType,
    D: FnMut(&mut [T]),
    E: FnMut(PulseError),
{
    // SAFETY: `userdata` is the state of this stream, not otherwise borrowed now.
    let state = unsafe { &mut *userdata.cast::<State<T, D, E>>() };
    let channels = state.channels;
    let mut samples = [T::SILENCE; CALLBACK_SAMPLES];
    let mut frames = bytes / (channels * size_of::<T>());
    while frames > 0 {
        let count = frames.min(CALLBACK_SAMPLES / channels);
        let chunk = &mut samples[..count * channels];
        chunk.fill(T::SILENCE);
        (state.data)(chunk);
        // SAFETY: the stream is the one running this callback, and the library
        // copies the bytes, since no function to free them is given.
        let status = unsafe {
            _raw::pa_stream_write(
                stream,
                chunk.as_ptr().cast(),
                core::mem::size_of_val(chunk),
                None,
                0,
                _raw::PA_SEEK_RELATIVE,
            )
        };
        if status < 0 {
            // SAFETY: the context is alive while its stream is.
            let code = unsafe { _raw::pa_context_errno(state.context) };
            return (state.error)(PulseError::Code(code));
        }
        frames -= count;
    }
}
