//
//! Defines [`GifDisposal`], [`GifFrame`].
//

#[doc = crate::_tags!(image)]
/// What happens to the area of a frame before drawing the next one.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", enum GifDisposal),
    test_size_of2(GifDisposal = 1 align 1),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GifDisposal {
    /// The frame is left, to be drawn over.
    #[default]
    Keep,
    /// The area is cleared to transparent.
    Background,
    /// The area returns to what it was before the frame.
    Previous,
}

#[doc = crate::_tags!(image)]
/// The placement and timing of a GIF frame.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", struct GifFrame),
    test_size_of2(GifFrame = 14 align 2),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GifFrame {
    /// The column of the screen where the frame starts.
    pub left: u16,
    /// The row of the screen where the frame starts.
    pub top: u16,
    /// The width of the frame.
    pub width: u16,
    /// The height of the frame.
    pub height: u16,
    /// How long it's shown, in hundredths of a second.
    pub delay: u16,
    /// What happens to it before the next frame.
    pub disposal: GifDisposal,
    /// The palette index of the pixels that leave what is below.
    pub transparent: Option<u8>,
}

impl GifFrame {
    /// Returns an opaque frame of the given size at the top left corner,
    /// without delay.
    #[must_use]
    pub const fn new(width: u16, height: u16) -> Self {
        Self {
            left: 0,
            top: 0,
            width,
            height,
            delay: 0,
            disposal: GifDisposal::Keep,
            transparent: None,
        }
    }
}
