//
//! Defines [`Zlib`].
//

use crate::{Adler32, Deflate, NotEnoughSpace, slice, write_at};

#[doc = crate::_tags!(codec)]
/// A zlib encoder: a [`Deflate`] stream with a header and an [`Adler32`] checksum.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", struct Zlib),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Zlib = 8|64; niche !Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Zlib = 16|128; niche !Option),
}]
/// This is the form used inside PNG images, PDF streams
/// and the Kitty graphics protocol, among others.
///
/// See [`Deflate`] for how data gets compressed.
///
/// # Example
/// ```
/// use devela::Zlib;
///
/// let mut out = [0; Zlib::max_encoded_len(10)];
/// let len = Zlib::RUNS.encode_to_slice(b"aaaaaaaaaa", &mut out)?;
/// assert_eq![out[..len], [0x78, 0x01, 0x4B, 0x84, 0x03, 0x00, 0x14, 0xE1, 0x03, 0xCB]];
/// # Ok::<(), devela::NotEnoughSpace>(())
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Zlib<'a>(Deflate<'a>);

impl Zlib<'static> {
    /// Copies the data in stored blocks, without compressing it.
    pub const STORED: Self = Self(Deflate::STORED);

    /// Only compresses runs of a repeated byte.
    pub const RUNS: Self = Self(Deflate::RUNS);
}

impl<'a> Zlib<'a> {
    /// Compression method 8 (DEFLATE) with a 32 KiB window.
    const CMF: u8 = 0x78;
    /// No preset dictionary, fastest level, and the header check bits.
    const FLG: u8 = 0x01;

    /// Bytes added around the DEFLATE stream.
    pub const OVERHEAD: usize = 6;

    /// Compresses repetitions found at any of the `distances`, in bytes.
    ///
    /// See [`Deflate::new`].
    pub const fn new(distances: &'a [u16]) -> Self {
        Self(Deflate::new(distances))
    }

    /// Returns the underlying DEFLATE encoder.
    pub const fn deflate(self) -> Deflate<'a> {
        self.0
    }

    /// Returns the longest possible encoding of `input_len` bytes.
    #[must_use]
    pub const fn max_encoded_len(input_len: usize) -> usize {
        Deflate::max_encoded_len(input_len).saturating_add(Self::OVERHEAD)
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
        // the header, and the room left for the checksum
        let end = output.len().saturating_sub(4);
        let body: &mut [u8] = if end < 2 { &mut [] } else { slice![mut output, 2, ..end] };
        let len = match self.0.encode_to_slice(input, body) {
            Ok(len) => len,
            Err(NotEnoughSpace(Some(needed))) => {
                return Err(NotEnoughSpace(Some(needed.saturating_add(Self::OVERHEAD))));
            }
            Err(error) => return Err(error),
        };
        write_at![output, 0, Self::CMF, Self::FLG];
        let [a, b, c, d] = Adler32::checksum_bytes(input).to_be_bytes();
        write_at![output, 2 + len, a, b, c, d];
        Ok(len + Self::OVERHEAD)
    }
}
