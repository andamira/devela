//
//! Ring buffers.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;
    #[cfg(any(test, feature = "_docs_examples"))]
    mod _example; // BufferRingStaticExample

    // In sync with:
    // - sys/os/term/backend/linux/buf.rs
    // - ui/event/queue.rs
    #[cfg(any(feature = "buffer", feature = "event"))]
    mod canonical; // BufferRingU8
    mod define; // buffer_ring!
    mod_ impls; // hidden macros for buffer variants
}
crate::mods_out! { // _mods, _hidden
    _mods {
        pub use super::{
            define::buffer_ring,
        };
        #[cfg(any(feature = "buffer", feature = "event"))]
        pub use super::canonical::BufferRingU8;
        #[cfg(any(test, feature = "_docs_examples"))]
        pub use super::_example::*;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::{
            define::__buffer_ring,
            impls::_hidden::*,
        };
    }
}
