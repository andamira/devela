//
//! Reading of the header and of the chunks.
//

use crate::ImageError::{InsufficientBuffer, InvalidImageSize, InvalidMagicNumber};
use crate::{ImageError, ImageResult, QoiError as E, RasterFormat, is, unwrap};

/// The first bytes of every image.
pub(super) const SIGNATURE: [u8; 4] = *b"qoif";
/// The signature, width, height, channels and color space.
pub(super) const HEADER_LEN: usize = 14;
/// The last bytes of every image.
pub(super) const END: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 1];

/* the chunk tags */

pub(super) const OP_INDEX: u8 = 0x00;
pub(super) const OP_DIFF: u8 = 0x40;
pub(super) const OP_LUMA: u8 = 0x80;
pub(super) const OP_RUN: u8 = 0xC0;
pub(super) const OP_RGB: u8 = 0xFE;
pub(super) const OP_RGBA: u8 = 0xFF;
/// The longest run, since the two longer ones would be `OP_RGB` and `OP_RGBA`.
pub(super) const MAX_RUN: u8 = 62;

/// The previous pixel of the first one.
pub(super) const START: [u8; 4] = [0, 0, 0, 255];

/// Returns where a color is remembered.
pub(super) const fn hash([r, g, b, a]: [u8; 4]) -> usize {
    (r as usize * 3 + g as usize * 5 + b as usize * 7 + a as usize * 11) % 64
}

/// Returns an error of the format.
macro_rules! fail {
    ($error:ident) => {
        return Err(ImageError::Qoi(E::$error))
    };
}
/// Takes the next `$n` bytes of `$bytes` at `$pos`.
macro_rules! take {
    ($bytes:ident, $pos:ident, $n:literal) => {{
        let Some(&taken) = $bytes.split_at($pos).1.first_chunk::<$n>() else {
            fail!(UnexpectedEnd)
        };
        $pos += $n;
        taken
    }};
}

/* header */

/// The contents of the header.
#[derive(Clone, Copy)]
pub(super) struct Header {
    pub width: u32,
    pub height: u32,
    /// The samples of each pixel: 3 or 4.
    pub channels: u8,
    /// Whether the colors are linear, instead of sRGB.
    pub linear: bool,
}

impl Header {
    /// Returns the format of the decoded pixels.
    pub const fn format(self) -> RasterFormat {
        match (self.channels, self.linear) {
            (3, false) => RasterFormat::RGB8,
            (3, true) => RasterFormat::RGB_LIN8,
            (_, false) => RasterFormat::RGBA8,
            (_, true) => RasterFormat::RGBA_LIN8,
        }
    }

    /// Returns the length of the decoded pixels.
    pub const fn decoded_len(self) -> ImageResult<usize> {
        let pixels = self.width as u64 * self.height as u64;
        match pixels.checked_mul(self.channels as u64) {
            Some(len) if len <= isize::MAX as u64 => Ok(len as usize),
            _ => Err(InvalidImageSize(None)),
        }
    }
}

/// Reads and checks the header.
pub(super) const fn header(bytes: &[u8]) -> ImageResult<Header> {
    let Some(&[s0, s1, s2, s3, w0, w1, w2, w3, h0, h1, h2, h3, channels, space]) =
        bytes.first_chunk::<HEADER_LEN>()
    else {
        // a shorter image has a wrong signature, or ends too soon
        let mut i = 0;
        while i < bytes.len() && i < SIGNATURE.len() {
            is! { bytes[i] != SIGNATURE[i], return Err(InvalidMagicNumber) }
            i += 1;
        }
        fail!(UnexpectedEnd)
    };
    is! {
        u32::from_ne_bytes([s0, s1, s2, s3]) != u32::from_ne_bytes(SIGNATURE),
        return Err(InvalidMagicNumber)
    }
    let width = u32::from_be_bytes([w0, w1, w2, w3]);
    let height = u32::from_be_bytes([h0, h1, h2, h3]);
    is! { width == 0 || height == 0 || !matches!(channels, 3 | 4) || space > 1, fail!(InvalidHeader) }
    Ok(Header { width, height, channels, linear: space == 1 })
}

/* pixels */

/// Decodes the image into the start of `out`.
pub(super) const fn decode(bytes: &[u8], out: &mut [u8]) -> ImageResult<Header> {
    let header = unwrap![ok? header(bytes)];
    let needed = unwrap![ok? header.decoded_len()];
    is! { out.len() < needed, return Err(InsufficientBuffer { needed, available: out.len() }) }
    let out = out.split_at_mut(needed).0;
    // compiled apart for each number of channels, which is faster
    let result = match header.channels {
        3 => decode_chunks::<3>(bytes, out),
        _ => decode_chunks::<4>(bytes, out),
    };
    match result {
        Ok(()) => Ok(header),
        Err(error) => Err(error),
    }
}

/// Fills `out` with pixels of `N` channels, and checks the end marker.
const fn decode_chunks<const N: usize>(bytes: &[u8], out: &mut [u8]) -> ImageResult<()> {
    let mut seen = [[0; 4]; 64];
    let mut color = START;
    let (mut pos, mut at) = (HEADER_LEN, 0);
    while at < out.len() {
        let [tag] = take!(bytes, pos, 1);
        let mut run = 1;
        match tag {
            OP_RGB => {
                let [r, g, b] = take!(bytes, pos, 3);
                color = [r, g, b, color[3]];
            }
            OP_RGBA => color = take!(bytes, pos, 4),
            _ => match tag & 0xC0 {
                OP_INDEX => color = seen[tag as usize],
                OP_DIFF => {
                    // each difference is stored in 2 bits, with a bias of 2
                    color[0] = color[0].wrapping_add((tag >> 4 & 3).wrapping_sub(2));
                    color[1] = color[1].wrapping_add((tag >> 2 & 3).wrapping_sub(2));
                    color[2] = color[2].wrapping_add((tag & 3).wrapping_sub(2));
                }
                OP_LUMA => {
                    // green in 6 bits, then red and blue relative to it
                    let [relative] = take!(bytes, pos, 1);
                    let green = (tag & 0x3F).wrapping_sub(32);
                    let base = green.wrapping_sub(8);
                    color[0] = color[0].wrapping_add(base.wrapping_add(relative >> 4));
                    color[1] = color[1].wrapping_add(green);
                    color[2] = color[2].wrapping_add(base.wrapping_add(relative & 0x0F));
                }
                _ => run = (tag & 0x3F) as usize + 1,
            },
        }
        seen[hash(color)] = color;

        let end = at + run * N;
        is! { end > out.len(), fail!(InvalidDataLength) }
        while at < end {
            if let Some(pixel) = out.split_at_mut(at).1.first_chunk_mut::<N>() {
                pixel.copy_from_slice(color.split_at(N).0);
            }
            at += N;
        }
    }
    match bytes.split_at(pos).1.first_chunk::<8>() {
        Some(&end) if u64::from_ne_bytes(end) == u64::from_ne_bytes(END) => Ok(()),
        Some(_) => fail!(InvalidEndMarker),
        None => fail!(UnexpectedEnd),
    }
}
