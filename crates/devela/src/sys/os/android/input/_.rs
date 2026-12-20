//
//! Native Android input queues and touchscreen events.
//

crate::mods_in! {
    #[crate::macro_apply(crate::_android)]
    mod _raw;
    mod queue;
    mod touch;
}
crate::mods_out! {
    _mods {
        pub use super::{queue::AndroidInputQueue, touch::AndroidTouch};
    }
}
