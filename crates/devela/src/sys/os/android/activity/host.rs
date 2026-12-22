//
//! NativeActivity ownership and main-thread dispatch.
//

use super::{
    _raw::*,
    define::{AndroidActivity, AndroidActivityContext},
};
use crate::{Android, AndroidInputQueue, AndroidLog, AndroidTouch, AndroidWindow, Box, DiagLevel};
use crate::{PhantomData, Ptr, Slice, c_int, c_void};

impl Android {
    /// Installs a software activity from the APK's `ANativeActivity_onCreate` entry.
    ///
    /// # Safety
    /// Forward the three original NDK arguments exactly once. Reserve the activity's
    /// instance slot, callback table, window and input queue for this host. All
    /// callbacks must run serially on the main thread, without reentering the looper.
    pub unsafe fn create_activity<A: AndroidActivity>(
        activity: *mut c_void,
        saved: *mut c_void,
        len: usize,
    ) {
        let a = activity.cast::<Activity>();
        let bytes = if saved.is_null() || len == 0 {
            &[]
        } else {
            // SAFETY: Android provides this readable span for the duration of onCreate.
            unsafe { Slice::from_raw_parts(saved.cast::<u8>(), len) }
        };
        let host = Host {
            activity,
            queue: None,
            window: Ptr::null_mut(),
            resumed: false,
            app: A::create_with_context(
                bytes,
                &AndroidActivityContext { activity, lifetime: PhantomData },
            ),
        };
        // SAFETY: Android owns both writable structures. The box lives until destroy.
        unsafe {
            (*a).instance = Box::into_raw(Box::new(host)).cast();
            let cb = &mut *(*a).callbacks;
            cb.start = Some(Host::<A>::start);
            cb.resume = Some(Host::<A>::resume);
            cb.save = Some(Host::<A>::save);
            cb.pause = Some(Host::<A>::pause);
            cb.stop = Some(Host::<A>::stop);
            cb.destroy = Some(Host::<A>::destroy);
            cb.created = Some(Host::<A>::created);
            cb.resized = Some(Host::<A>::draw);
            cb.redraw = Some(Host::<A>::draw);
            cb.destroyed = Some(Host::<A>::destroyed);
            cb.input_created = Some(Host::<A>::attach);
            cb.input_destroyed = Some(Host::<A>::detach);
        }
    }
}

struct Host<A> {
    activity: *mut c_void,
    queue: Option<AndroidInputQueue>,
    window: *mut c_void,
    resumed: bool,
    app: A,
}

// SAFETY: create_activity installs callbacks of one monomorphization on a single
// non-reentrant looper. Each callback borrows the instance only until it returns.
impl<A: AndroidActivity> Host<A> {
    unsafe fn get<'a>(a: *mut Activity) -> &'a mut Self {
        unsafe { &mut *(*a).instance.cast::<Self>() }
    }

    unsafe extern "C" fn start(a: *mut Activity) {
        unsafe { Self::get(a) }.app.start();
    }

    unsafe extern "C" fn resume(a: *mut Activity) {
        let host = unsafe { Self::get(a) };
        host.resumed = true;
        host.app.resume();
        host.paint();
    }

    unsafe extern "C" fn pause(a: *mut Activity) {
        let host = unsafe { Self::get(a) };
        host.resumed = false;
        host.app.touch(AndroidTouch::Cancel);
        host.app.pause();
    }

    unsafe extern "C" fn stop(a: *mut Activity) {
        unsafe { Self::get(a) }.app.stop();
    }

    unsafe extern "C" fn save(a: *mut Activity, size: *mut usize) -> *mut c_void {
        let bytes = unsafe { Self::get(a) }.app.save();
        // SAFETY: the NDK supplies the output slot and frees the malloc copy.
        unsafe {
            *size = 0;
            if bytes.is_empty() {
                return Ptr::null_mut();
            }
            let p = malloc(bytes.len());
            if !p.is_null() {
                p.cast::<u8>().copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
                *size = bytes.len();
            }
            p
        }
    }

    unsafe extern "C" fn destroy(a: *mut Activity) {
        // SAFETY: reclaim exactly once. Detach before dropping the callback data.
        unsafe {
            let ptr = (*a).instance.cast::<Self>();
            (*a).instance = Ptr::null_mut();
            (*ptr).queue = None;
            drop(Box::from_raw(ptr));
        }
    }

    unsafe extern "C" fn created(a: *mut Activity, w: *mut c_void) {
        let host = unsafe { Self::get(a) };
        host.window = w;
        // SAFETY: this callback begins the live window interval.
        if let Some(mut window) = unsafe { AndroidWindow::from_raw(w) } {
            if window.request_rgba8888().is_err() {
                AndroidLog::new(c"devela").write(DiagLevel::Warn, c"window format request failed");
            }
            host.app.draw(&mut window);
        }
    }

    unsafe extern "C" fn draw(a: *mut Activity, w: *mut c_void) {
        let host = unsafe { Self::get(a) };
        if host.window == w {
            host.paint();
        }
    }

    fn paint(&mut self) {
        // SAFETY: destruction clears the pointer before any subsequent dispatch.
        if let Some(mut window) = unsafe { AndroidWindow::from_raw(self.window) } {
            self.app.draw(&mut window);
        }
    }

    unsafe extern "C" fn destroyed(a: *mut Activity, _: *mut c_void) {
        let host = unsafe { Self::get(a) };
        host.window = Ptr::null_mut();
        host.app.touch(AndroidTouch::Cancel);
    }

    unsafe extern "C" fn attach(a: *mut Activity, q: *mut c_void) {
        // SAFETY: q stays live through detach. The box keeps the data address stable.
        let data = unsafe { (*a).instance };
        let host = unsafe { Self::get(a) };
        host.queue = None;
        host.queue = unsafe { AndroidInputQueue::attach(q, Self::drain, data) };
        if host.queue.is_none() {
            AndroidLog::new(c"devela").write(DiagLevel::Error, c"input queue attachment failed");
        }
    }

    unsafe extern "C" fn detach(a: *mut Activity, _: *mut c_void) {
        let host = unsafe { Self::get(a) };
        host.queue = None;
        if host.app.touch(AndroidTouch::Cancel) && host.resumed {
            host.paint();
        }
    }

    unsafe extern "C" fn drain(_: c_int, _: c_int, data: *mut c_void) -> c_int {
        // SAFETY: the registration cannot outlive this instance.
        let host = unsafe { &mut *data.cast::<Self>() };
        let Some(queue) = host.queue.as_mut() else { return 0 };
        let mut redraw = false;
        queue.drain_touch(|sample| {
            let context = AndroidActivityContext { activity: host.activity, lifetime: PhantomData };
            let handled = host.resumed
                && !host.window.is_null()
                && host.app.touch_with_context(sample, &context);
            redraw |= handled;
            handled
        });
        if redraw {
            host.paint();
        }
        1
    }
}
