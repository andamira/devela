//
//! Runtime dispatched CPU kernels, and the memory moves they need.
//

#[cfg(feature = "unsafe_hint")]
mod kernel; // arch_kernel!
// Soft-float x86 targets reject SSE, and lack `sse2`.
// WAIT: [never enable unsupportable features](https://github.com/rust-lang/rust/issues/160301)
#[cfg(all(
    feature = "unsafe_hint",
    target_feature = "sse2",
    any(target_arch = "x86", target_arch = "x86_64")
))]
mod memory; // arch_load_*, arch_store_*

crate::boot::meta::mods_out! { // _mods, _hidden
    _mods {
        #[cfg(feature = "unsafe_hint")]
        pub use super::kernel::arch_kernel;
        #[cfg(all(
            feature = "unsafe_hint",
            target_feature = "sse2",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        pub use super::memory::{arch_load_128, arch_load_256, arch_store_128, arch_store_256};

        // used by the expansion of `arch_kernel!`
        #[doc(hidden)]
        #[cfg(all(feature = "unsafe_hint", feature = "std"))]
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        pub use ::std::arch::is_x86_feature_detected as __detect_x86;
        #[doc(hidden)]
        #[cfg(all(feature = "unsafe_hint", feature = "std", target_arch = "aarch64"))]
        pub use ::std::arch::is_aarch64_feature_detected as __detect_aarch64;
    }
    _hidden {
        #[doc(hidden)]
        #[cfg(feature = "unsafe_hint")]
        pub use super::kernel::__arch_kernel;
    }
}
