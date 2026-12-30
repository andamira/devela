//
//! Defines [`GifFrames`].
//

use super::_decode::{self, Screen};
use crate::ImageError::{InsufficientBuffer, InvalidImageSize};
use crate::{Extent2, GifDisposal, GifFrame, ImageResult, is, unwrap, whilst};

#[doc = crate::_tags!(image codec)]
/// The frames of a GIF, composed one after the other on a canvas.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", struct GifFrames),
    #[cfg(target_pointer_width = "32")]
    test_size_of(GifFrames<'_> = 56|448; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(GifFrames<'_> = 96|768; niche Option),
}]
/// It's made by [`Gif::frames`][crate::Gif::frames].
///
/// The canvas has the size of the screen, in RGBA with 8-bit samples, followed
/// by the space needed to restore areas, and it must be the same in every call,
/// keeping its contents.
#[derive(Clone, Copy, Debug)]
pub struct GifFrames<'a> {
    screen: Screen<'a>,
    /// The blocks left to read.
    blocks: &'a [u8],
    /// The last frame drawn.
    last: Option<GifFrame>,
    count: usize,
    buffer_len: usize,
    loop_count: Option<u16>,
}

impl<'a> GifFrames<'a> {
    /// Reads all the blocks, without decompressing them.
    pub(super) const fn new(bytes: &'a [u8]) -> ImageResult<Self> {
        let screen = unwrap![ok? _decode::screen(bytes)];
        let loop_count = unwrap![ok? _decode::loop_count(screen.blocks)];
        let (mut blocks, mut count, mut restores) = (screen.blocks, 0, false);
        while let Some(image) = unwrap![ok? _decode::next_image(&screen, blocks)] {
            count += 1;
            is! { matches!(image.frame.disposal, GifDisposal::Previous), restores = true }
            blocks = image.rest;
        }
        is! { count == 0, return Err(crate::ImageError::Gif(crate::GifError::MissingImage)) }
        let len = unwrap![ok? canvas_len(screen.width, screen.height)];
        let Some(buffer_len) = len.checked_mul(is![restores, 2, 1]) else {
            return Err(InvalidImageSize(None));
        };
        Ok(Self {
            screen,
            blocks: screen.blocks,
            last: None,
            count,
            buffer_len,
            loop_count,
        })
    }

    /// Returns the size of the screen, and of the canvas.
    pub const fn extent(&self) -> Extent2<usize> {
        Extent2::new([self.screen.width as usize, self.screen.height as usize])
    }

    /// Returns the number of frames.
    #[must_use]
    #[expect(clippy::len_without_is_empty, reason = "there's always one at least")]
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Returns the length of the canvas needed by [`decode_next`][Self::decode_next].
    #[must_use]
    pub const fn buffer_len(&self) -> usize {
        self.buffer_len
    }

    /// Returns how many times the animation is repeated, where 0 means forever,
    /// or `None` if it plays once.
    #[must_use]
    pub const fn loop_count(&self) -> Option<u16> {
        self.loop_count
    }

    /// Goes back to the first frame.
    pub const fn rewind(&mut self) {
        (self.blocks, self.last) = (self.screen.blocks, None);
    }

    /// Draws the next frame on the canvas, returning `None` after the last one.
    ///
    /// The image to show is at the start of the canvas, for the time the frame says.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if the canvas is shorter than
    /// [`buffer_len`][Self::buffer_len], or if the frame is invalid.
    pub const fn decode_next(&mut self, canvas: &mut [u8]) -> ImageResult<Option<GifFrame>> {
        let (needed, available) = (self.buffer_len, canvas.len());
        is! { available < needed, return Err(InsufficientBuffer { needed, available }) }
        let Some(image) = unwrap![ok? _decode::next_image(&self.screen, self.blocks)] else {
            return Ok(None);
        };
        let screen = (self.screen.width as usize, self.screen.height as usize);
        let len = screen.0 * screen.1 * 4;
        match self.last {
            None => {
                whilst! { i in 0..len; { canvas[i] = 0; }}
            }
            Some(last) => {
                let (pixels, saved) = canvas.split_at_mut(len);
                match last.disposal {
                    GifDisposal::Keep => {}
                    GifDisposal::Background => {
                        let [x, y, w, h] = clip(last, screen);
                        whilst! { row in y, ..y + h; {
                            let start = (row * screen.0 + x) * 4;
                            whilst! { i in start, ..start + w * 4; { pixels[i] = 0; }}
                        }}
                    }
                    GifDisposal::Previous => copy_area(saved, pixels, clip(last, screen), screen.0),
                }
            }
        }
        if let GifDisposal::Previous = image.frame.disposal {
            let (pixels, saved) = canvas.split_at_mut(len);
            copy_area(pixels, saved, clip(image.frame, screen), screen.0);
        }
        unwrap![ok? _decode::draw(&image, screen, canvas)];
        (self.blocks, self.last) = (image.rest, Some(image.frame));
        Ok(Some(image.frame))
    }
}

/// Returns the length of the screen in RGBA.
pub(super) const fn canvas_len(width: u16, height: u16) -> ImageResult<usize> {
    let len = width as u64 * height as u64 * 4;
    is! { len > isize::MAX as u64, Err(InvalidImageSize(None)), Ok(len as usize) }
}

/// Returns the x, y, width and height of the part of a frame inside the screen.
const fn clip(frame: GifFrame, (width, height): (usize, usize)) -> [usize; 4] {
    let (x, y) = (frame.left as usize, frame.top as usize);
    let (x, y) = (is![x < width, x, width], is![y < height, y, height]);
    let (w, h) = (frame.width as usize, frame.height as usize);
    [x, y, is![w < width - x, w, width - x], is![h < height - y, h, height - y]]
}

/// Copies an area between two images of the same `width`.
const fn copy_area(from: &[u8], to: &mut [u8], [x, y, w, h]: [usize; 4], width: usize) {
    whilst! { row in y, ..y + h; {
        let start = (row * width + x) * 4;
        whilst! { i in start, ..start + w * 4; { to[i] = from[i]; }}
    }}
}
