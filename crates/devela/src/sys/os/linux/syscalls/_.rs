//
//! Linux syscalls.
//
// - https://doc.rust-lang.org/reference/inline-assembly.html
// - https://doc.rust-lang.org/nightly/rust-by-example/unsafe/asm.html
//
// Only `raw` depends on the calling convention of each architecture.

crate::mods_in! {
    mod_ consts; // LINUX_SYS
    mod_ raw; // Linux::syscall[0-6]
    mod shared_docs;
    mod wrappers; // Linux::sys_*
}
crate::mods_out! { // _mods
    _mods {
        pub use super::consts::*; // (no mods_out!)
    }
}
