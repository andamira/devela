//
//! Defines [`Zlib`].
//

use crate::{
    Adler32, Deflate, DeflateError, NotEnoughSpace, ZlibError, is, slice, unwrap, write_at,
};

#[doc = crate::_tags!(codec)]
/// A zlib codec: a [`Deflate`] stream with a header and an [`Adler32`] checksum.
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
/// See [`Deflate`] for how data gets compressed and decompressed.
///
/// # Example
/// ```
/// use devela::Zlib;
///
/// let mut out = [0; Zlib::max_encoded_len(10)];
/// let len = Zlib::RUNS.encode_to_slice(b"aaaaaaaaaa", &mut out)?;
/// assert_eq![out[..len], [0x78, 0x01, 0x4B, 0x84, 0x03, 0x00, 0x14, 0xE1, 0x03, 0xCB]];
///
/// let mut data = [0; 10];
/// assert_eq![Zlib::decode_from_slice(&out[..len], &mut data), Ok(10)];
/// assert_eq![&data, b"aaaaaaaaaa"];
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
        let len = unwrap![ok? self.encode_body(input, output)];
        Ok(Self::write_frame(output, len, Adler32::checksum_bytes(input)))
    }

    /// Like [`encode_to_slice`][Self::encode_to_slice],
    /// but computes the checksum faster at runtime.
    ///
    /// See [`Adler32::write_bytes_accel`].
    ///
    /// # Errors
    /// The same as [`encode_to_slice`][Self::encode_to_slice].
    pub fn encode_to_slice_accel(
        self,
        input: &[u8],
        output: &mut [u8],
    ) -> Result<usize, NotEnoughSpace> {
        let len = self.encode_body(input, output)?;
        Ok(Self::write_frame(output, len, Adler32::checksum_bytes_accel(input)))
    }

    /// Writes the DEFLATE stream in its place, and returns its length.
    const fn encode_body(self, input: &[u8], output: &mut [u8]) -> Result<usize, NotEnoughSpace> {
        // the header, and the room left for the checksum
        let end = output.len().saturating_sub(4);
        let body: &mut [u8] = if end < 2 { &mut [] } else { slice![mut output, 2, ..end] };
        match self.0.encode_to_slice(input, body) {
            Ok(len) => Ok(len),
            Err(NotEnoughSpace(Some(needed))) => {
                Err(NotEnoughSpace(Some(needed.saturating_add(Self::OVERHEAD))))
            }
            Err(error) => Err(error),
        }
    }

    /// Writes the header and the checksum around the `len` bytes of the DEFLATE stream,
    /// and returns the total length.
    const fn write_frame(output: &mut [u8], len: usize, checksum: u32) -> usize {
        write_at![output, 0, Self::CMF, Self::FLG];
        let [a, b, c, d] = checksum.to_be_bytes();
        write_at![output, 2 + len, a, b, c, d];
        len + Self::OVERHEAD
    }

    /// Decodes a whole stream into `output`, returning the number of bytes written.
    ///
    /// # Errors
    /// Returns a [`ZlibError`] if the stream is invalid or incomplete,
    /// has bytes after its end, or its data doesn't fit in `output`
    /// or doesn't match the checksum. The contents of `output` are then unspecified.
    pub const fn decode_from_slice(input: &[u8], output: &mut [u8]) -> Result<usize, ZlibError> {
        let (read, written) = unwrap![ok? Self::decode_prefix(input, output)];
        is! { read != input.len(), return Err(ZlibError::Deflate(DeflateError::TrailingData)) }
        Ok(written)
    }

    /// Like [`decode_from_slice`][Self::decode_from_slice],
    /// but computes the checksum faster at runtime.
    ///
    /// # Errors
    /// The same as [`decode_from_slice`][Self::decode_from_slice].
    pub fn decode_from_slice_accel(input: &[u8], output: &mut [u8]) -> Result<usize, ZlibError> {
        let (read, written) = Self::decode_prefix_accel(input, output)?;
        is! { read != input.len(), return Err(ZlibError::Deflate(DeflateError::TrailingData)) }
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
    ) -> Result<(usize, usize), ZlibError> {
        let (read, written, checksum) = unwrap![ok? Self::decode_body(input, output)];
        if checksum != Adler32::checksum_bytes(slice![output, ..written]) {
            return Err(ZlibError::ChecksumMismatch);
        }
        Ok((read, written))
    }

    /// Like [`decode_prefix`][Self::decode_prefix],
    /// but computes the checksum faster at runtime.
    ///
    /// # Errors
    /// The same as [`decode_prefix`][Self::decode_prefix].
    pub fn decode_prefix_accel(
        input: &[u8],
        output: &mut [u8],
    ) -> Result<(usize, usize), ZlibError> {
        let (read, written, checksum) = Self::decode_body(input, output)?;
        if checksum != Adler32::checksum_bytes_accel(&output[..written]) {
            return Err(ZlibError::ChecksumMismatch);
        }
        Ok((read, written))
    }

    /// Decodes everything but the verification of the checksum,
    /// returning also the expected one.
    const fn decode_body(
        input: &[u8],
        output: &mut [u8],
    ) -> Result<(usize, usize, u32), ZlibError> {
        const END: ZlibError = ZlibError::Deflate(DeflateError::UnexpectedEnd);
        is! { input.len() < 2, return Err(END) }
        let (cmf, flg) = (input[0], input[1]);
        unwrap![ok? Self::check_header(cmf, flg)];
        let body = slice![input, 2, ..];
        let (read, written) = match Deflate::decode_prefix(body, output) {
            Ok(lengths) => lengths,
            Err(error) => return Err(ZlibError::Deflate(error)),
        };
        is! { body.len() - read < 4, return Err(END) }
        let checksum =
            u32::from_be_bytes([body[read], body[read + 1], body[read + 2], body[read + 3]]);
        Ok((read + Self::OVERHEAD, written, checksum))
    }

    /// Checks the two bytes at the start of a stream.
    const fn check_header(cmf: u8, flg: u8) -> Result<(), ZlibError> {
        // method 8, a window of up to 32 KiB, and the check bits
        if cmf & 0x0F != 8 || cmf >> 4 > 7 || u16::from_be_bytes([cmf, flg]) % 31 != 0 {
            return Err(ZlibError::InvalidHeader);
        }
        is! { flg & 0x20 != 0, return Err(ZlibError::PresetDictionary) }
        Ok(())
    }

    /// Decodes a whole stream split across consecutive chunks of PNG with the
    /// same `tag`, returning the number of bytes written.
    ///
    /// `data` is that of the first chunk, and `rest` what follows the chunk.
    #[cfg(feature = "png")]
    pub(crate) const fn decode_chunks(
        data: &[u8],
        rest: &[u8],
        tag: [u8; 4],
        output: &mut [u8],
    ) -> Result<usize, ZlibError> {
        use super::super::deflate::{BitReader, inflate_blocks};
        macro_rules! byte {
            ($reader:ident) => {
                match $reader.take(8) {
                    Ok(byte) => byte as u8,
                    Err(error) => return Err(ZlibError::Deflate(error)),
                }
            };
        }
        let mut reader = BitReader::chunked(data, rest, tag);
        let (cmf, flg) = (byte!(reader), byte!(reader));
        unwrap![ok? Self::check_header(cmf, flg)];
        let written = match inflate_blocks(&mut reader, output) {
            Ok(written) => written,
            Err(error) => return Err(ZlibError::Deflate(error)),
        };
        reader.align();
        let checksum =
            u32::from_be_bytes([byte!(reader), byte!(reader), byte!(reader), byte!(reader)]);
        if checksum != Adler32::checksum_bytes(slice![output, ..written]) {
            return Err(ZlibError::ChecksumMismatch);
        }
        is! { !reader.is_at_end(), return Err(ZlibError::Deflate(DeflateError::TrailingData)) }
        Ok(written)
    }
}
