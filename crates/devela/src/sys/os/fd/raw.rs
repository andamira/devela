//
#![doc = crate::_DOC_SYS_OS_FD!()] // public
#![doc = crate::_doc!(modules: crate::sys::os; fd)]
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(extends: os)]
//

use crate::c_int;

#[doc = crate::_tags!(fs id)]
/// Raw file descriptors.
#[doc = crate::_doc_meta!{
    location("sys/os/fd", type FdRaw),
    test_size_of2(FdRaw = {
        64: 4 align 4, 32: 4 align 4, 16a1: 2 align 1, 16a2: 2 align 2,
    }; niche !Option),
}]
pub type FdRaw = c_int;

crate::mods_out! { // _mods
    _mods {
        #[doc(inline)]
        pub use super::FdRaw;
    }
}
