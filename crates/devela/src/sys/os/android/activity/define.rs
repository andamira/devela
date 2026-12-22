//
//! Application callbacks for a native Android activity.
//

#[crate::macro_apply(crate::_android)]
use crate::CStr;
use crate::{AndroidTouch, AndroidWindow, PhantomData, c_void};

#[doc = crate::_tags!(android runtime)]
/// Borrowed access to the Android activity during a host callback.
#[doc = crate::_doc_meta!{
    location("sys/os/android", trait AndroidActivityContext),
    #[cfg(target_pointer_width = "32")]
    test_size_of(AndroidActivityContext = 4|32; niche !Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(AndroidActivityContext = 8|64; niche !Option),
}]
/// The context and references obtained from it cannot outlive the callback.
pub struct AndroidActivityContext<'a> {
    #[allow(dead_code)]
    pub(super) activity: *mut c_void,
    pub(super) lifetime: PhantomData<&'a mut ()>,
}

#[crate::macro_apply(crate::_android)]
impl AndroidActivityContext<'_> {
    /// Returns the app's internal data directory as platform-native bytes.
    ///
    /// Copy the path if it is needed after this callback.
    pub fn internal_data_path(&self) -> Option<&CStr> {
        let path = unsafe { (*self.activity.cast::<super::_raw::Activity>()).internal };
        if path.is_null() { None } else { Some(unsafe { CStr::from_ptr(path.cast()) }) }
    }

    /// Returns the device's Android API level.
    pub fn api_level(&self) -> i32 {
        unsafe { (*self.activity.cast::<super::_raw::Activity>()).sdk }
    }

    /// Asks Android to finish this activity.
    pub fn finish(&self) {
        unsafe { super::_raw::ANativeActivity_finish(self.activity.cast()) }
    }
}

#[doc = crate::_tags!(android runtime)]
/// A software-rendered NativeActivity driven by Android's main looper.
#[doc = crate::_doc_meta!{
    location("sys/os/android", trait AndroidActivity),
}]
/// Each activity owns one instance until destruction. A window or input queue
/// can disappear and return during that lifetime. Keep callbacks short and
/// avoid panics, which abort the process at the native callback boundary.
pub trait AndroidActivity: Sized + 'static {
    /// Constructs the instance from a previous snapshot, or an empty slice.
    fn create(saved: &[u8]) -> Self;

    /// Constructs with access to the activity context.
    ///
    /// Override this when the application needs host information at creation.
    fn create_with_context(saved: &[u8], _context: &AndroidActivityContext<'_>) -> Self {
        Self::create(saved)
    }

    /// Paints the current window on creation, resize, redraw, resume or handled input.
    fn draw(&mut self, window: &mut AndroidWindow<'_>);

    /// Returns true to consume the sample and request a redraw after the batch.
    /// Pause and resource loss also deliver a cancellation.
    fn touch(&mut self, _sample: AndroidTouch) -> bool {
        false
    }

    /// Handles touch with access to the activity context.
    fn touch_with_context(
        &mut self,
        sample: AndroidTouch,
        _context: &AndroidActivityContext<'_>,
    ) -> bool {
        self.touch(sample)
    }

    /// Returns a small recreation snapshot without live handles or pointers.
    /// Android receives its own copy.
    /// An empty slice means there is no state to save.
    fn save(&mut self) -> &[u8] {
        &[]
    }

    /// The activity is becoming visible.
    fn start(&mut self) {}
    /// The activity is returning to the foreground.
    fn resume(&mut self) {}
    /// The activity is leaving the foreground.
    fn pause(&mut self) {}
    /// The activity is no longer visible.
    fn stop(&mut self) {}
}
