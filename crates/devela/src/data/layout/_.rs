//
#![doc = crate::_DOC_DATA_LAYOUT!()] // public
#![doc = crate::_doc!(modules: crate::data; layout: array, buffer, dst, linked, table)]
#![doc = crate::_doc!(flat:"data")]
#![doc = crate::_doc!(extends: array, collections, vec)]
//!
//! Layout describes how values occupy and relate to positions within storage.
//!
//! It covers physical placement, logical coordinate mappings,
//! capacity and occupancy, and structural order,
//! where those properties arise from the arrangement itself.
//!
//! Layout does not provide durable identity ([`data::id`][crate::data::id])
//! nor determine the lifecycle of the values being arranged
//! ([`data::store`][crate::data::store]).
//

crate::mods_in! {
    pub mod_ array; // Contiguous homogeneous storage with dimensional projections
    pub mod_ buffer; // Capacity-managed storage with explicit occupancy state
        mod  collection; // DataCollection
    #[cfg_attr(nightly_doc, doc(cfg(feature = "unsafe_layout")))]
    #[cfg_attr(not(feature = "__force_miri_dst"), cfg(not(miri)))]
    #[cfg(all(not(any(feature = "safe_data", feature = "safe_mem")), feature = "unsafe_layout"))]
    pub mod_ dst; // Dynamically-sized types stored without need of heap allocation
    // pub mod_ erased; // TODO
    pub mod_ linked; // Homogeneous, sequentially accessed structures
        #[cfg(feature = "sort")]
        mod_ ord; // Sort
        mod_ queue; // Homogeneous data structures that process elements in FIFO order
        mod_ stack; // Homogeneous data structures that process elements in LIFO order
    #[cfg(feature = "table")]
    pub mod_ table; // Tabular structure over rows, columns, and cells
}
crate::mods_out! { // _mods, _pub_mods, _crate_internals
    _mods {
        pub use super::{
            collection::DataCollection,
            queue::_all::*,
            stack::_all::*,
        };
        #[cfg(feature = "sort")]
        pub use super::ord::_all::Sort;
    }
    _pub_mods {
        pub use super::{
            array::_all::*,
            buffer::_all::*,
            // erased::_all::*,
            linked::_all::*,
        };
        #[cfg(feature = "table")]
        pub use super::table::_all::*;
        #[cfg_attr(not(feature = "__force_miri_dst"), cfg(not(miri)))]
        #[cfg(all(
            not(any(feature = "safe_data", feature = "safe_mem")),
            feature = "unsafe_layout"
        ))]
        pub use super::dst::_all::*;
    }
    _crate_internals {
        #[cfg_attr(not(feature = "__force_miri_dst"), cfg(not(miri)))]
        #[cfg(all(
            not(any(feature = "safe_data", feature = "safe_mem")),
            feature = "unsafe_layout"
        ))]
        pub(crate) use super::dst::_crate_internals::*;
    }
    _hidden {
        pub use super::{
            buffer::_hidden::*,
        };
    }
}
