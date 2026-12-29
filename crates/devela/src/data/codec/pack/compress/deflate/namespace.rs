//
//! Defines [`Deflate`].
//

use super::{
    _decode::inflate,
    _encode::{fixed_block, stored_blocks},
};
use crate::{DeflateError, NotEnoughSpace, is, slice, unwrap};

#[doc = crate::_tags!(codec)]
/// A DEFLATE codec, whose encoder looks for repetitions at chosen distances.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", struct Deflate),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Deflate = 8|64; niche !Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Deflate = 16|128; niche !Option),
}]
/// It produces a raw stream, without header or checksum.
/// See [`Zlib`][crate::Zlib] for the wrapped form used by PNG and others.
///
/// Operations are allocation-free, use caller-provided output storage,
/// and are available in `const` contexts.
///
/// The values only configure the encoder: decoding doesn't depend on them,
/// and accepts any valid stream, whatever produced it.
///
/// # Compression
///
/// Instead of searching a window, the encoder only compares each position with
/// the bytes found at the given distances behind it. That needs no memory, costs
/// time in proportion to the number of distances, and suits data whose period is
/// known. For an image of packed pixels those distances are typically:
/// - one pixel, for flat areas.
/// - one row, for rows that repeat.
///
/// It's not meant to match the ratio of a general compressor.
/// Codes are the fixed Huffman ones, and the result is never longer than
/// [`max_encoded_len`][Self::max_encoded_len], because it falls back to
/// stored blocks when the fixed codes would expand the data.
///
/// # Decompression
///
/// The whole stream is decoded at once, and the output itself serves as the window.
/// A dynamic block takes around 2.3 KiB of stack for its codes and their lookup
/// tables, or 1.2 KiB on 16-bit targets, which decode without tables.
///
/// # Example
/// ```
/// use devela::Deflate;
///
/// // 64×64 RGB pixels of one color: repeats 3 bytes back, or one row back.
/// const ROW: u16 = 64 * 3;
/// let pixels = [7; ROW as usize * 64];
///
/// let mut out = [0; Deflate::max_encoded_len(ROW as usize * 64)];
/// let len = Deflate::new(&[3, ROW]).encode_to_slice(&pixels, &mut out)?;
/// assert![len < pixels.len() / 100];
/// # Ok::<(), devela::NotEnoughSpace>(())
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Deflate<'a> {
    /// `None` means stored blocks.
    distances: Option<&'a [u16]>,
}

impl Deflate<'static> {
    /// Copies the data in stored blocks, without compressing it.
    pub const STORED: Self = Self { distances: None };

    /// Only compresses runs of a repeated byte.
    pub const RUNS: Self = Deflate::new(&[1]);
}

impl<'a> Deflate<'a> {
    /// The farthest a repetition can be.
    pub const MAX_DISTANCE: u16 = 32_768;

    /// Compresses repetitions found at any of the `distances`, in bytes.
    ///
    /// The longest repetition wins, and the first listed one among equals,
    /// so it's better to list the nearest distances first.
    /// Zero and distances beyond [`MAX_DISTANCE`][Self::MAX_DISTANCE] are ignored.
    pub const fn new(distances: &'a [u16]) -> Self {
        Self { distances: Some(distances) }
    }

    /// Returns the distances searched, or `None` for [`STORED`][Deflate::STORED].
    #[must_use]
    pub const fn distances(self) -> Option<&'a [u16]> {
        self.distances
    }

    /// Returns the longest possible encoding of `input_len` bytes.
    ///
    /// This is the length of their stored form: 5 bytes more for each
    /// block of up to 65535 bytes, and there's always at least one block.
    #[must_use]
    pub const fn max_encoded_len(input_len: usize) -> usize {
        let blocks = is![input_len == 0, 1, input_len.div_ceil(u16::MAX as usize)];
        input_len.saturating_add(blocks.saturating_mul(5))
    }

    /// Encodes `input` into `output`, returning the number of bytes written.
    ///
    /// An `output` of [`max_encoded_len`][Self::max_encoded_len] bytes always suffices.
    ///
    /// # Errors
    /// Returns [`NotEnoughSpace`] if the encoding doesn't fit in `output`,
    /// whose contents are then unspecified. The required length is only
    /// reported for stored blocks, where it's known beforehand.
    pub const fn encode_to_slice(
        self,
        input: &[u8],
        output: &mut [u8],
    ) -> Result<usize, NotEnoughSpace> {
        let stored_len = Self::max_encoded_len(input.len());
        if let Some(distances) = self.distances {
            let room = is![output.len() < stored_len, output.len(), stored_len];
            if let Some(len) = fixed_block(input, slice![mut output, ..room], distances) {
                return Ok(len);
            }
        }
        if output.len() < stored_len {
            let needed = is![self.distances.is_none(), Some(stored_len), None];
            return Err(NotEnoughSpace(needed));
        }
        Ok(stored_blocks(input, output))
    }

    /// Decodes a whole stream into `output`, returning the number of bytes written.
    ///
    /// # Errors
    /// Returns a [`DeflateError`] if the stream is invalid or incomplete,
    /// has bytes after its end, or its data doesn't fit in `output`,
    /// whose contents are then unspecified.
    pub const fn decode_from_slice(input: &[u8], output: &mut [u8]) -> Result<usize, DeflateError> {
        let (read, written) = unwrap![ok? inflate(input, output)];
        is! { read != input.len(), return Err(DeflateError::TrailingData) }
        Ok(written)
    }

    /// Decodes the stream at the start of `input` into `output`,
    /// returning the number of bytes read and written.
    ///
    /// # Errors
    /// Like [`decode_from_slice`][Self::decode_from_slice],
    /// except that bytes after the end of the stream are left alone.
    pub const fn decode_prefix(
        input: &[u8],
        output: &mut [u8],
    ) -> Result<(usize, usize), DeflateError> {
        inflate(input, output)
    }
}
