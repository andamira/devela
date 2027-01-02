//
//! Defines [`MemReplicaError`].
//

use crate::ConstInit;

#[doc = crate::_tags!(error mem)]
/// Errors produced by replicated layout construction and access.
#[doc = crate::_doc_meta!{
    location("sys/mem/view", enum MemReplicaError),
    test_size_of2(MemReplicaError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemReplicaError {
    /// The requested replica count `N` is zero.
    ZeroReplicas,
    /// The number of declared channels is zero.
    ZeroChannels,
    /// The element type has zero size and cannot participate in byte-spaced layout.
    ZeroSizedType,
    /// The channel offset is smaller than `size_of::<T>()`.
    OffsetTooSmall,
    /// The channel offset is not a multiple of `size_of::<T>()`.
    MisalignedOffset,
    /// The replica count `N` exceeds the available number of channels.
    TooManyReplicas,
    /// The provided storage cannot hold even one logical chunk of the layout.
    StorageTooSmall,
    /// No logical capacity remains for insertion.
    Full,
    /// The requested logical index lies outside the addressable logical capacity.
    OutOfBounds,
}
impl ConstInit for MemReplicaError {
    const INIT: Self = Self::ZeroReplicas;
}
