//
//! Linux-specific extensions to [`std::process`].
//

crate::mods_in! {
    #[crate::macro_apply(crate::_linux_syscall)]
    mod entry; // linux_entry!
    #[cfg(all(feature = "process", not(feature = "safe_sys")))]
    mod args; // LinuxArgs
    #[cfg(feature = "process")]
    #[crate::macro_apply(crate::_linux_syscall)]
    mod process; // LinuxProcess
    #[cfg(feature = "process")]
    mod status; // LinuxProcessStatus
    mod_ signal; // LinuxSigaction, LinuxSiginfo, LinuxSigset, (LINUX_[SIGACTION|SIGNAL])
}
crate::mods_out! { // _mods, _crate_internals
    _mods {
        #[crate::macro_apply(crate::_linux_syscall)]
        pub use super::entry::linux_entry;
        #[cfg(feature = "process")]
        #[crate::macro_apply(crate::_linux_syscall)]
        pub use super::process::LinuxProcess;
        #[cfg(all(feature = "process", not(feature = "safe_sys")))]
        pub use super::args::LinuxArgs;
        #[cfg(feature = "process")]
        pub use super::status::LinuxProcessStatus;
        pub use super::signal::_all::*;
    }
    _crate_internals {
        pub(crate) use super::signal::_crate_internals::*;
    }
}
