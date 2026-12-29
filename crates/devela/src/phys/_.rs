//
#![doc = crate::_DOC_PHYS!()] // public
#![doc = crate::_DOC_PHYS_MODULES!()]
#![doc = crate::_doc!(flat:"phys")]
#![doc = crate::_doc!(extends: time)]
//
// safety
#![cfg_attr(feature = "safe_phys", forbid(unsafe_code))]
// docs
crate::CONST! { pub(crate) _DOC_PHYS_MODULES =
    crate::_doc!(modules: crate; phys: time, unit, wave);
    // astro, bio, chem, elec, geo, heat, mech, optic, subs
}

crate::mods_in! {
    // pub mod_ astro; // Astronomy-related abstractions
    // pub mod_ bio; // Biology-related abstractions
    // pub mod_ chem; // Chemistry-related abstractions
    // pub mod_ elec; // Electrical state, fields, transport, and energetic coupling
    // pub mod_ geo; // Geophysics-related abstractions
    // pub mod_ heat; // Thermodynamics and heat transfer
    // pub mod_ mech; // Mechanical state, response, interaction, and transmission
    // pub mod_ optic; // Optics and light transport in piecewise media
    // pub mod_ subs; // Physical substrates, bodies, phases, and material response properties
    pub mod_ time; // Time and calendar types and operations
    #[cfg(feature = "unit")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "unit")))]
    pub mod_ unit; // Physical units of measure and unit prefixes
    #[cfg(feature = "wave")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "wave")))]
    pub mod_ wave; // Wave primitives, wavelets
}
crate::mods_out! { // _pub_mods, _reexports, _crate_internals
    _pub_mods {
        pub use super::{
            // astro::_all::*,
            // bio::_all::*,
            // chem::_all::*,
            // elec::_all::*,
            // geo::_all::*,
            // heat::_all::*,
            // mech::_all::*,
            // optic::_all::*,
            // subs::_all::*,
            time::_all::*,
        };
        #[cfg(feature = "unit")]
        pub use super::unit::_all::*;
        #[cfg(feature = "wave")]
        pub use super::wave::_all::*;
    }
    _reexports {
        #[doc(inline)] #[cfg(feature = "time")]
        pub use super::time::{TimeDelta, TimeSource};
        #[doc(inline)] #[cfg(feature = "unit")]
        pub use super::unit::PrefixSi;
    }
    _crate_internals {
        pub(crate) use super::_DOC_PHYS_MODULES;
    }
}
