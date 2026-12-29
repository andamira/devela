//
#![doc = crate::_DOC_SYS_ARCH!()] // public
#![doc = crate::_doc!(modules: crate::sys; arch)]
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(extends: arch)]
//!
//! CPU, ISA, instruction-level reality.
//!
//! # Links
//! - <https://github.com/rust-lang/stdarch>
//! - <https://doc.rust-lang.org/reference/inline-assembly.html>
//
// NOTE In order to show in the docs all possible feature-gated functionality,
// they have to be compiled with `RUSTDOCFLAGS="-Ctarget-cpu=native"`.
// See:
// - /Cargo.toml::[package.metadata.docs.rs]
// - /.cargo/config.toml
// - /tools/check.rs
//

crate::mods_in! {
    mod _helper; // _ARCH!

    mod_ namespace; // Arch

    #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
    mod_ wasm; // Wasm, w_v128
}
crate::mods_out! { // _mods, _reexports, _crate_internals
    _mods {
        pub use super::{
            namespace::_all::Arch,
        };

        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        pub use super::wasm::_all::*;
    }
    _reexports {
        #[cfg(feature = "unsafe_hint")]
        pub use crate::boot::base::sys::arch_kernel;
        #[doc(inline)]
        #[cfg(all(
            feature = "unsafe_hint",
            target_feature = "sse2",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        pub use crate::boot::base::sys::{
            arch_load_128, arch_load_256, arch_store_128, arch_store_256,
        };

        pub use crate::boot::rust::sys::arch::*;
    }
    _crate_internals {
        pub(crate) use super::_helper::*;
    }
}
