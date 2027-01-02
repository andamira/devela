//
//! Defines [`MemHedgeError`].
//

#[doc = crate::_tags!(mem concurrency error)]
/// Errors produced by hedged control-state operations.
#[doc = crate::_doc_meta!{
    location("sys/mem/cell", enum MemHedgeError),
    test_size_of2(MemHedgeError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemHedgeError {
    #[doc = crate::_tags!(init)]
    /// The control object is not idle and cannot be armed again yet.
    #[default]
    Busy,
    /// No armed request is currently available to claim.
    NotArmed,
    /// The requested logical index lies outside the readable logical length.
    OutOfBounds,
    /// The requested replica index is not in `0..N`.
    InvalidReplica,
}
