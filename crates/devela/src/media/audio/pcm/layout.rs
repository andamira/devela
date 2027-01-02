//
//! Defines [`PcmLayout`].
//

use crate::{_impl_init, impl_trait};

#[doc = crate::_tags!(audio layout)]
/// Sample arrangement of a PCM buffer.
#[doc = crate::_doc_meta!{
    location("media/audio", enum PcmLayout),
    test_size_of2(PcmLayout = 1 align 1),
}]
/// A PCM layout describes how channel samples are placed in memory.
///
/// It is independent from [`PcmSpec`]: the same sample type, channel layout,
/// and sample rate can be represented as either interleaved or planar data.
///
/// [`PcmSpec`]: crate::PcmSpec
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PcmLayout {
    #[doc = crate::_tags!(init)]
    /// Channel samples are mixed by frame: `LRLRLR…`.
    #[default]
    Interleaved,

    /// Channel samples are stored in separate planes: `[LLLL…], [RRRR…]`.
    Planar,
}

_impl_init![Self::Interleaved => PcmLayout];

impl PcmLayout {
    /// Returns a compact stable code for this layout.
    #[must_use]
    pub const fn as_code(self) -> &'static str {
        match self {
            Self::Interleaved => "interleaved",
            Self::Planar => "planar",
        }
    }
    /// Returns a human-readable name for this layout.
    #[must_use]
    pub const fn as_name(self) -> &'static str {
        match self {
            Self::Interleaved => "Interleaved",
            Self::Planar => "Planar",
        }
    }
    /// Returns whether this layout stores all channel samples in one mixed slice.
    #[must_use]
    pub const fn is_interleaved(self) -> bool {
        matches!(self, Self::Interleaved)
    }
    /// Returns whether this layout stores each channel in its own sample plane.
    #[must_use]
    pub const fn is_planar(self) -> bool {
        matches!(self, Self::Planar)
    }
}

impl_trait![fmt::Display for PcmLayout |self, f| f.write_str(self.as_code())];
