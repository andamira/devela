// Only macro definitions; no primitive type implementations are emitted here.
crate::mods_in! {
    mod custom;
    mod int;
    mod float;
}
crate::mods_out! { // _hidden
    _hidden {
        #[doc(hidden)]
        pub use super::{
            custom::__fmt_num_impl_custom,
            int::__fmt_num_impl_int,
            float::__fmt_num_impl_float,
        };
    }
}
