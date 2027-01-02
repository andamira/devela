//
//! Defines [`HitRegion`].
//
// Boundary: layout defines the geometry vocabulary;
// routing only associates a layout region with a resolved interaction identity.
//

use crate::{LayoutReceipt, UiId, UiRect};

#[doc = crate::_tags!(ui)]
/// Frame-local region that can receive routed interaction.
#[doc = crate::_doc_meta! {
    location("ui/route", struct HitRegion),
    test_size_of2(HitRegion = {
        64: 24 align 8, 32: 24 align 8, 32a4: 24 align 4, 16a1: 24 align 1, 16a2: 24 align 2,
    }; niche Option),
}]
/// Connects a resolved UI identity with the layout region used for hit testing
/// and interaction routing.
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HitRegion {
    /// Resolved UI identity.
    id: UiId,

    /// Interactive layout region.
    rect: UiRect,
}

impl HitRegion {
    /// Constructs a hit region from an identity and layout region.
    pub const fn new(id: UiId, rect: UiRect) -> Self {
        Self { id, rect }
    }
    /// Returns the UI identity.
    pub const fn id(self) -> UiId {
        self.id
    }
    /// Returns the interactive layout region.
    pub const fn rect(self) -> UiRect {
        self.rect
    }
    /// Makes the region assigned by layout interactive, keeping its identity.
    pub const fn from_receipt(receipt: LayoutReceipt) -> Self {
        Self::new(receipt.id(), receipt.rect())
    }
}
impl From<LayoutReceipt> for HitRegion {
    fn from(receipt: LayoutReceipt) -> Self {
        Self::from_receipt(receipt)
    }
}
