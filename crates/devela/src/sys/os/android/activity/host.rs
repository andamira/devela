//
//! NativeActivity ownership and main-thread dispatch.
//

use super::{
    _raw::*,
    define::{AndroidActivity, AndroidActivityContext},
    timer::{INPUT, Timer},
};
use crate::{Android, AndroidInputQueue, AndroidLog, AndroidTouch, AndroidWindow, Box, DiagLevel};
use crate::{PhantomData, Ptr, Slice, UnsafeCell, Vec, c_int, c_void};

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
        let host = Box::new(Host {
            activity,
            id: 0,
            timer: None,
            timer_failed: false,
            queue: None,
            window: Ptr::null_mut(),
            resumed: false,
            app: A::create_with_context(
                bytes,
                &AndroidActivityContext { activity, lifetime: PhantomData },
            ),
        });
        // SAFETY: creation and all registry operations run on the main looper.
        let ptr = Box::into_raw(host);
        unsafe { (*ptr).id = register(ptr.cast()) };
        // SAFETY: Android owns both writable structures. The box lives until destroy.
        unsafe {
            (*a).instance = ptr.cast();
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
    id: usize,
    timer: Option<Timer>,
    timer_failed: bool,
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
        host.schedule();
    }

    unsafe extern "C" fn pause(a: *mut Activity) {
        let host = unsafe { Self::get(a) };
        host.resumed = false;
        host.cancel_touch();
        host.app.pause();
        host.schedule();
    }

    unsafe extern "C" fn stop(a: *mut Activity) {
        let host = unsafe { Self::get(a) };
        host.resumed = false;
        host.app.stop();
        host.schedule();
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
            unregister((*ptr).id);
            (*ptr).timer = None;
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
        host.schedule();
    }

    unsafe extern "C" fn draw(a: *mut Activity, w: *mut c_void) {
        let host = unsafe { Self::get(a) };
        if host.window == w {
            host.paint();
            host.schedule();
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
        host.cancel_touch();
        host.schedule();
    }

    unsafe extern "C" fn attach(a: *mut Activity, q: *mut c_void) {
        // SAFETY: q stays live through detach. The callback receives the host ID.
        let host = unsafe { Self::get(a) };
        host.queue = None;
        host.queue = unsafe { AndroidInputQueue::attach(q, Self::drain, host.id as *mut c_void) };
        if host.queue.is_none() {
            AndroidLog::new(c"devela").write(DiagLevel::Error, c"input queue attachment failed");
        }
    }

    unsafe extern "C" fn detach(a: *mut Activity, _: *mut c_void) {
        let host = unsafe { Self::get(a) };
        host.queue = None;
        if host.cancel_touch() && host.resumed {
            host.paint();
        }
        host.schedule();
    }

    unsafe extern "C" fn drain(_: c_int, _: c_int, data: *mut c_void) -> c_int {
        // A queued response may arrive after the host has been destroyed.
        let Some(host) = (unsafe { Self::lookup(data) }) else { return 1 };
        let Some(queue) = host.queue.as_mut() else { return 1 };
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
        host.schedule();
        1
    }

    fn cancel_touch(&mut self) -> bool {
        let context = AndroidActivityContext { activity: self.activity, lifetime: PhantomData };
        self.app.touch_with_context(AndroidTouch::Cancel, &context)
    }

    fn schedule(&mut self) {
        if self.timer_failed {
            return;
        }
        let delay =
            if self.resumed && !self.window.is_null() { self.app.next_wake() } else { None };
        if delay.is_some() && self.timer.is_none() {
            self.timer = unsafe { Timer::attach(Self::timer_event, self.id as *mut c_void) };
            if self.timer.is_none() {
                self.timer_failure();
                return;
            }
        }
        if let Some(timer) = &self.timer
            && !timer.schedule(delay)
        {
            self.timer_failure();
        }
    }

    fn timer_failure(&mut self) {
        self.timer = None;
        self.timer_failed = true;
        AndroidLog::new(c"devela").write(DiagLevel::Error, c"activity wake timer failed");
    }

    unsafe fn lookup<'a>(data: *mut c_void) -> Option<&'a mut Self> {
        // SAFETY: IDs are never reused; only the main looper accesses the registry.
        let ptr = unsafe { lookup(data as usize) }?;
        Some(unsafe { &mut *ptr.cast::<Self>() })
    }

    unsafe extern "C" fn timer_event(fd: c_int, events: c_int, data: *mut c_void) -> c_int {
        let Some(host) = (unsafe { Self::lookup(data) }) else { return 1 };
        if events & !INPUT != 0 {
            host.timer_failure();
            return 1;
        }
        if host.timer.as_ref().is_some_and(|timer| timer.expired(fd))
            && host.resumed
            && !host.window.is_null()
        {
            let context = AndroidActivityContext { activity: host.activity, lifetime: PhantomData };
            if host.app.wake(&context) {
                host.paint();
            }
            host.schedule();
        }
        1
    }
}

// ALooper can already have collected a response when another callback destroys
// an activity. Never pass a freed Host address as callback data. Monotonic IDs
// identify live hosts, including when several activities share the main looper.
struct Registry {
    next: usize,
    hosts: Vec<(usize, *mut c_void)>,
}
struct MainRegistry(UnsafeCell<Registry>);
// SAFETY: create_activity requires all accesses on the one Android main thread,
// with no reentrant dispatch. No registry borrow survives an application callback.
unsafe impl Sync for MainRegistry {}
static LIVE: MainRegistry = MainRegistry(UnsafeCell::new(Registry { next: 1, hosts: Vec::new() }));

unsafe fn register(ptr: *mut c_void) -> usize {
    let registry = unsafe { &mut *LIVE.0.get() };
    let id = registry.next;
    registry.next = id.checked_add(1).expect("activity ID exhausted");
    registry.hosts.push((id, ptr));
    id
}
unsafe fn unregister(id: usize) {
    let registry = unsafe { &mut *LIVE.0.get() };
    registry.hosts.retain(|entry| entry.0 != id);
}
unsafe fn lookup(id: usize) -> Option<*mut c_void> {
    let registry = unsafe { &*LIVE.0.get() };
    registry.hosts.iter().find(|entry| entry.0 == id).map(|entry| entry.1)
}
