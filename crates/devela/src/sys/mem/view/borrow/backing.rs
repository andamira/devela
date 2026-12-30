//
//! Defines the [`Backing`] enum.
//

#[cfg(feature = "alloc")]
use devela::RangeFull;

#[cfg(target_pointer_width = "16")]
crate::test_size_of!(const Backing<'_> = 4|32; niche Option);

#[doc = crate::_tags!(maybe lifetime)]
/// Controls how memory is provided for a value.
#[doc = crate::_doc_meta!{
    location("sys/mem/view", enum Backing),
    #[cfg(target_pointer_width = "16")]
    test_size_of(Backing<'_> = 4|32; niche Option),
    #[cfg(all(feature = "alloc", target_pointer_width = "32"))]
    test_size_of(Backing<'_> = 8|64; niche !Option),
    #[cfg(all(not(feature = "alloc"), target_pointer_width = "32"))]
    test_size_of(Backing<'_> = 8|64; niche Option),
    #[cfg(all(feature = "alloc", target_pointer_width = "64"))]
    test_size_of(Backing<'_> = 16|128; niche !Option),
    #[cfg(all(not(feature = "alloc"), target_pointer_width = "64"))]
    test_size_of(Backing<'_> = 16|128; niche Option),
}]
/// Complements [`MaybeOwned`][super::MaybeOwned] by specifying whether to:
/// - Use an existing mutable buffer (`Buf`)
/// - Allocate new memory (`Alloc`)
///
/// Enables APIs to flexibly accept either caller-provided buffers or fall back to
/// allocations (when `alloc` is enabled)
///
/// # Examples
/// ```ignore
/// use devela::{Backing, MaybeOwned};
///
/// fn process(mode: Backing<'_>) -> MaybeOwned<'_, str> {
///     match mode {
///         Backing::Buf(buffer) => MaybeOwned::borrowed(/*...*/),
///         Backing::Alloc => MaybeOwned::owned(/*...*/),
///     }
/// }
/// ```
/// ## Features
/// The `Alloc` variant disappears when `alloc` is disabled.
#[derive(Debug, PartialEq)]
pub enum Backing<'a> {
    /// Reuse an existing exclusive buffer.
    Buf(&'a mut [u8]),

    /// Allocate new memory via the global allocator.
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    Alloc,
}

impl Backing<'_> {
    /// Returns `true` if this mode uses existing memory.
    pub const fn is_buf(&self) -> bool {
        matches!(self, Self::Buf(_))
    }

    /// Returns `true` if this mode requires allocation.
    pub const fn is_alloc(&self) -> bool {
        #[cfg(not(feature = "alloc"))]
        return false;
        #[cfg(feature = "alloc")]
        matches!(self, Self::Alloc)
    }
}

// The following conversions can be used when accepting Into<Backing>.
// The problem is the buffer would get moved if not re-referenced.

impl<'a> From<&'a mut [u8]> for Backing<'a> {
    /// Convert an exclusive slice into borrowing mode.
    fn from(buf: &'a mut [u8]) -> Self {
        Self::Buf(buf)
    }
}
impl<'a, const LEN: usize> From<&'a mut [u8; LEN]> for Backing<'a> {
    /// Convert an exclusive reference to an array into borrowing mode.
    fn from(buf: &'a mut [u8; LEN]) -> Self {
        Self::Buf(buf)
    }
}
#[cfg(feature = "alloc")]
#[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
impl<'a> From<RangeFull> for Backing<'a> {
    /// Convert `..` into allocation mode.
    ///
    /// The range syntax visually suggests "fill everything":
    /// ```ignore
    /// #[cfg(feature = "alloc")]
    /// let s = load_string(..); // Indicates allocation
    /// ```
    fn from(_: RangeFull) -> Self {
        Self::Alloc
    }
}
