//! Application callbacks for a native Android activity.

use crate::{AndroidTouch, AndroidWindow};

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

    /// Paints the current window on creation, resize, redraw, resume or handled input.
    fn draw(&mut self, window: &mut AndroidWindow<'_>);

    /// Returns true to consume the sample and request a redraw after the batch.
    /// Pause and resource loss also deliver a cancellation.
    fn touch(&mut self, _sample: AndroidTouch) -> bool {
        false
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
