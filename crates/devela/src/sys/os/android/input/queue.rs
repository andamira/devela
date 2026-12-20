//
//! A queue attached to the calling thread's looper.
//

#[crate::macro_apply(crate::_android)]
use super::{
    _raw::*,
    touch::{AndroidTouch, dispatch},
};
#[crate::macro_apply(crate::_android)]
use core::{ffi::c_int, ptr::null_mut};
use core::{ffi::c_void, ptr::NonNull};

#[doc = crate::_tags!(android event guard)]
/// An exclusive input queue registration. Dropping it detaches the queue.
#[doc = crate::_doc_meta!{
    location("sys/os/android", struct AndroidInputQueue),
    #[cfg(target_pointer_width = "32")]
    test_size_of(AndroidInputQueue = 4|32; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(AndroidInputQueue = 8|64; niche Option),
}]
#[derive(Debug)]
pub struct AndroidInputQueue {
    #[allow(dead_code, reason = "only read by Android input calls")]
    queue: NonNull<c_void>,
}

#[crate::macro_apply(crate::_android)]
impl AndroidInputQueue {
    /// Attaches to the current thread. Returns None for a null queue or absent looper.
    ///
    /// # Safety
    /// The caller must own exclusive use of a live AInputQueue on this thread.
    /// Keep the queue, callback and its data valid until detached. Prevent reentrant
    /// dispatch and drop the registration before returning from queue destruction.
    /// If the registration is leaked these obligations still apply.
    pub unsafe fn attach(
        queue: *mut c_void,
        callback: unsafe extern "C" fn(c_int, c_int, *mut c_void) -> c_int,
        data: *mut c_void,
    ) -> Option<Self> {
        let queue = NonNull::new(queue)?;
        // SAFETY: the looper belongs to this thread and the caller owns the registration.
        let looper = NonNull::new(unsafe { ALooper_forThread() })?;
        unsafe { AInputQueue_attachLooper(queue.as_ptr(), looper.as_ptr(), -1, callback, data) };
        Some(Self { queue })
    }

    /// Drains pending events, forwarding current touch samples in queue order.
    ///
    /// Return true to consume a sample. Any consumed sample claims its native event.
    /// Other input is returned unhandled to Android. Historical samples are skipped.
    pub fn drain_touch(&mut self, mut handle: impl FnMut(AndroidTouch) -> bool) {
        let q = self.queue.as_ptr();
        let mut event = null_mut();
        // SAFETY: exclusive registration. Predispatched events belong to Android.
        // Every other event stays live until Pending drops, including on unwind.
        unsafe {
            while AInputQueue_getEvent(q, &mut event) >= 0 {
                if AInputQueue_preDispatchEvent(q, event) != 0 {
                    continue;
                }
                let mut pending = Pending { q, event, handled: false };
                pending.handled = dispatch(event, &mut handle);
            }
        }
    }
}

#[crate::macro_apply(crate::_android)]
impl Drop for AndroidInputQueue {
    fn drop(&mut self) {
        // SAFETY: the registration cannot move to another thread.
        unsafe { AInputQueue_detachLooper(self.queue.as_ptr()) };
    }
}

#[crate::macro_apply(crate::_android)]
struct Pending {
    q: *mut c_void,
    event: *mut c_void,
    handled: bool,
}
#[crate::macro_apply(crate::_android)]
impl Drop for Pending {
    fn drop(&mut self) {
        // SAFETY: the guard exclusively holds one non-predispatched event.
        unsafe { AInputQueue_finishEvent(self.q, self.event, self.handled.into()) };
    }
}
