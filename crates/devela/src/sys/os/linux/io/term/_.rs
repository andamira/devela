//
//! Terminal I/O control ABI definitions.
//!
//! Provides Linux terminal control structures and constants used to
//! configure line discipline, input/output modes, and control behavior
//! for terminal-backed file descriptors.
//

crate::mods_in! {
    mod_ _raw; // (LINUX_TERMIOS_<I|O|C|L>FLAG, LINUX_TERMIOS_CC)

    mod termios; // LinuxTermios, LinuxTermiosCharSize
    mod flags; // LinuxTermios<Input|Output|Control|Local>Flags
    mod cc; // LinuxTermiosCc

    #[crate::macro_apply(crate::_linux_syscall)]
    mod pty; // LinuxPty
}
crate::mods_out! { // _mods, _crate_internals
    _mods {
        pub use super::{
            termios::*,
            flags::*,
            cc::*,
        };
        #[crate::macro_apply(crate::_linux_syscall)]
        pub use super::pty::LinuxPty;
    }
    _crate_internals {
        pub(crate) use super::_raw::_crate_internals::*;
    }
}
