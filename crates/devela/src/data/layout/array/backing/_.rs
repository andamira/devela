//
//! Backing-storage implementations for [`Array`][crate::Array].
//!
//! Each implementation adapts construction, physical-storage access,
//! logical element access, and reborrowing to a particular backing type
//! while preserving the same layout invariant.
//

use crate::{ArrayLayout, MismatchedCapacity};

crate::mods_in! {
    mod fixed; // Array implementations over fixed native arrays
    mod slice; // Array implementations over shared and exclusive slices

    #[cfg(feature = "alloc")]
    mod boxed;
    #[cfg(feature = "alloc")]
    mod vec;
}

/// Validates that backing storage covers every position addressed by a layout.
pub(super) const fn validate_storage_len<const RANK: usize>(
    storage_len: usize,
    layout: ArrayLayout<RANK>,
) -> Result<(), MismatchedCapacity> {
    let required = layout.required_storage_len();
    if storage_len < required {
        Err(MismatchedCapacity::too_small(storage_len, required))
    } else {
        Ok(())
    }
}

/// Returns the element at `index`, or `None` if it's out of bounds.
const fn _get<T>(data: &[T], index: usize) -> Option<&T> {
    if index < data.len() { Some(&data[index]) } else { None }
}
/// Returns the exclusive element at `index`, or `None` if it's out of bounds.
const fn _get_mut<T>(data: &mut [T], index: usize) -> Option<&mut T> {
    if index < data.len() { Some(&mut data[index]) } else { None }
}
