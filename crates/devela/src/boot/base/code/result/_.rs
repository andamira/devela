//
//! Root-independent code vocabulary defined by devela.
//

mod mismatch;
mod opt_res;

mod unwrap;
#[cfg(test)]
mod _test_unwrap;

crate::boot::meta::mods_out! {
    _mods {
        pub use super::{
            mismatch::Mismatch,
            opt_res::OptRes,
            unwrap::unwrap,
        };
    }
}
