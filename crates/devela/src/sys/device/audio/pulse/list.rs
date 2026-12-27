//
//! Device listing for [`Pulse`].
//
// TOC
// - impl Pulse
// - struct Listing and its callback
// - struct Connection
// - struct Operation

#[cfg(all(ffi_pulse··, not(miri)))]
use super::_raw;
use crate::{AudioDevice, Pulse, PulseError};
#[cfg(feature = "alloc")]
use crate::{AudioDeviceCow, Cow, ToString, Vec};
#[cfg(all(ffi_pulse··, not(miri)))]
use crate::{AudioDeviceDir, CStr, Ptr, c_char, c_int, c_void};

impl Pulse {
    /// Returns the sinks and sources of the server as owned device descriptions.
    ///
    /// This is the allocating counterpart to [`for_each_pcm_device`](Self::for_each_pcm_device).
    ///
    /// # Errors
    /// The same as [`for_each_pcm_device`](Self::for_each_pcm_device).
    #[cfg(feature = "alloc")]
    pub fn pcm_devices() -> Result<Vec<AudioDeviceCow<'static>>, PulseError> {
        let mut out = Vec::new();
        Self::for_each_pcm_device(|dev| {
            out.push(AudioDeviceCow {
                id: Cow::Owned(dev.id.to_string()),
                name: dev.name.map(|s| Cow::Owned(s.to_string())),
                desc: dev.desc.map(|s| Cow::Owned(s.to_string())),
                dir: dev.dir,
            });
            Ok(())
        })?;
        Ok(out)
    }

    /// Calls `f` for each sink, and then for each source, of the server.
    ///
    /// The `id` of each [`AudioDevice`] can be passed to [`open_pcm`](Self::open_pcm),
    /// with [`AudioStreamDir::Playback`] for sinks and [`AudioStreamDir::Capture`]
    /// for sources. The sources include the monitors of the sinks,
    /// which capture what is being played.
    ///
    /// The human-readable description is in `desc`, and `name` is `None`.
    /// Devices whose identifier is not valid UTF-8 are skipped.
    ///
    /// A panic in `f` aborts the process, since it would unwind through the library.
    ///
    /// [`AudioStreamDir::Playback`]: crate::AudioStreamDir::Playback
    /// [`AudioStreamDir::Capture`]: crate::AudioStreamDir::Capture
    ///
    /// # Errors
    /// Returns [`PulseError`] if the server can not be reached,
    /// if the native library is not available, or if the callback returns an error.
    pub fn for_each_pcm_device(
        mut f: impl FnMut(AudioDevice<'_>) -> Result<(), PulseError>,
    ) -> Result<(), PulseError> {
        Self::list(&mut f)
    }

    #[cfg(any(miri, not(ffi_pulse··)))]
    fn list(_: &mut DeviceFn<'_>) -> Result<(), PulseError> {
        Err(PulseError::Unavailable)
    }

    #[cfg(all(ffi_pulse··, not(miri)))]
    fn list(f: &mut DeviceFn<'_>) -> Result<(), PulseError> {
        // declared before the connection, so it outlives any callback
        let mut listing = Listing { f, dir: AudioDeviceDir::Playback, result: Ok(()) };
        let connection = Connection::new()?;
        let queries = [
            (_raw::pa_context_get_sink_info_list as Query, AudioDeviceDir::Playback),
            (_raw::pa_context_get_source_info_list as Query, AudioDeviceDir::Capture),
        ];
        for (query, dir) in queries {
            listing.dir = dir;
            // SAFETY: the context is ready, and `listing` is valid until
            // the operation ends, which is awaited below.
            let raw =
                unsafe { query(connection.context, on_device, Ptr::from_mut(&mut listing).cast()) };
            if raw.is_null() {
                return Err(connection.error());
            }
            let operation = Operation(raw);
            // SAFETY: the operation is alive until dropped.
            while unsafe { _raw::pa_operation_get_state(operation.0) } == _raw::PA_OPERATION_RUNNING
            {
                connection.iterate()?;
            }
            listing.result?;
        }
        Ok(())
    }
}

type DeviceFn<'f> = dyn FnMut(AudioDevice<'_>) -> Result<(), PulseError> + 'f;

#[cfg(all(ffi_pulse··, not(miri)))]
type Query = unsafe extern "C" fn(
    *mut _raw::pa_context,
    _raw::pa_device_info_cb_t,
    *mut c_void,
) -> *mut _raw::pa_operation;

/// The state shared with the callback.
#[cfg(all(ffi_pulse··, not(miri)))]
struct Listing<'a, 'f> {
    f: &'a mut DeviceFn<'f>,
    dir: AudioDeviceDir,
    result: Result<(), PulseError>,
}

/// Called once per device, and once more at the end of the list.
#[cfg(all(ffi_pulse··, not(miri)))]
unsafe extern "C" fn on_device(
    context: *mut _raw::pa_context,
    info: *const _raw::pa_device_info,
    eol: c_int,
    userdata: *mut c_void,
) {
    // SAFETY: `userdata` is the `Listing` given to the query, not otherwise borrowed now.
    let listing = unsafe { &mut *userdata.cast::<Listing>() };
    if listing.result.is_err() {
        return;
    }
    if eol < 0 {
        // SAFETY: the context is the one running this callback.
        listing.result = Err(PulseError::Code(unsafe { _raw::pa_context_errno(context) }));
    }
    if eol != 0 || info.is_null() {
        return;
    }
    // SAFETY: the info and its strings are valid during the callback.
    let (id, desc) = unsafe { (utf8((*info).name), utf8((*info).description)) };
    if let Some(id) = id {
        let device = AudioDevice { id, name: None, desc, dir: listing.dir };
        listing.result = (listing.f)(device);
    }
}

/// # Safety
/// `ptr` must be null or a nul-terminated string valid for `'a`.
#[cfg(all(ffi_pulse··, not(miri)))]
unsafe fn utf8<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        None
    } else {
        // SAFETY: upheld by the caller.
        unsafe { CStr::from_ptr(ptr) }.to_str().ok()
    }
}

/// A context connected to the server, with its own event loop.
#[cfg(all(ffi_pulse··, not(miri)))]
struct Connection {
    mainloop: *mut _raw::pa_mainloop,
    context: *mut _raw::pa_context,
}
#[cfg(all(ffi_pulse··, not(miri)))]
impl Connection {
    /// Connects to the server and waits until the context is ready.
    fn new() -> Result<Self, PulseError> {
        // PA_ERR_UNKNOWN, for failures before there is a context to ask
        const UNKNOWN: c_int = 20;
        // SAFETY: each pointer is checked before use, and released by `Drop`.
        unsafe {
            let mainloop = _raw::pa_mainloop_new();
            if mainloop.is_null() {
                return Err(PulseError::Code(UNKNOWN));
            }
            let mut this = Self { mainloop, context: Ptr::null_mut() };
            let api = _raw::pa_mainloop_get_api(mainloop);
            this.context = _raw::pa_context_new(api, c"devela".as_ptr());
            if this.context.is_null() {
                return Err(PulseError::Code(UNKNOWN));
            }
            if _raw::pa_context_connect(this.context, Ptr::null(), 0, Ptr::null()) < 0 {
                return Err(this.error());
            }
            loop {
                match _raw::pa_context_get_state(this.context) {
                    _raw::PA_CONTEXT_READY => return Ok(this),
                    _raw::PA_CONTEXT_FAILED | _raw::PA_CONTEXT_TERMINATED => {
                        return Err(this.error());
                    }
                    _ => this.iterate()?,
                }
            }
        }
    }
    /// The last error of the context.
    fn error(&self) -> PulseError {
        // SAFETY: the context is alive.
        PulseError::Code(unsafe { _raw::pa_context_errno(self.context) })
    }
    /// Waits for events and dispatches them.
    fn iterate(&self) -> Result<(), PulseError> {
        // SAFETY: the mainloop is alive.
        let status = unsafe { _raw::pa_mainloop_iterate(self.mainloop, 1, Ptr::null_mut()) };
        if status < 0 { Err(self.error()) } else { Ok(()) }
    }
}
#[cfg(all(ffi_pulse··, not(miri)))]
impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: both are owned, and the context is released before its event loop.
        unsafe {
            if !self.context.is_null() {
                _raw::pa_context_disconnect(self.context);
                _raw::pa_context_unref(self.context);
            }
            _raw::pa_mainloop_free(self.mainloop);
        }
    }
}

/// An owned reference to a pending request.
#[cfg(all(ffi_pulse··, not(miri)))]
struct Operation(*mut _raw::pa_operation);
#[cfg(all(ffi_pulse··, not(miri)))]
impl Drop for Operation {
    fn drop(&mut self) {
        // SAFETY: the reference is owned.
        unsafe { _raw::pa_operation_unref(self.0) }
    }
}
