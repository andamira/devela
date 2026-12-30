//
#![doc = concat![crate::_ABBR_PCG!(), "s."]]
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod generator; // rand_pcg!
}
rand_pcg![pub Pcg32: (u32)];

crate::mods_out! { // _mods, _hidden
    _mods {
        pub use super::{
            Pcg32,
            generator::rand_pcg,
        };
    }
    _hidden {
        #[doc(hidden)]
        pub use super::generator::__rand_pcg;
    }
}
