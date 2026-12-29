//
//! Defines [`Gzip`].
//

use crate::{Crc, Deflate, DeflateError, GzipError, NotEnoughSpace, is, slice, unwrap, write_at};

#[doc = crate::_tags!(codec)]
/// A gzip codec: a [`Deflate`] stream with a header and a [`Crc<u32>`][Crc] checksum.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", struct Gzip),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Gzip = 8|64; niche !Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Gzip = 16|128; niche !Option),
}]
/// This is the form of `.gz` files and of the `gzip` content encoding.
///
/// See [`Deflate`] for how data gets compressed and decompressed.
/// The checksum covers all the uncompressed data, so the `crc_tables`
/// feature makes a noticeable difference here.
///
/// The encoder writes a minimal header, without name or modification time,
/// so that equal inputs give equal outputs.
///
/// # Example
/// ```
/// use devela::Gzip;
///
/// let mut out = [0; Gzip::max_encoded_len(10)];
/// let len = Gzip::RUNS.encode_to_slice(b"aaaaaaaaaa", &mut out)?;
/// assert_eq![len, Gzip::OVERHEAD + 4];
///
/// let mut data = [0; 10];
/// assert_eq![Gzip::decode_from_slice(&out[..len], &mut data), Ok(10)];
/// assert_eq![&data, b"aaaaaaaaaa"];
/// # Ok::<(), devela::NotEnoughSpace>(())
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Gzip<'a>(Deflate<'a>);

impl Gzip<'static> {
    /// Copies the data in stored blocks, without compressing it.
    pub const STORED: Self = Self(Deflate::STORED);

    /// Only compresses runs of a repeated byte.
    pub const RUNS: Self = Self(Deflate::RUNS);
}

/* header flags */
const FHCRC: u8 = 0x02;
const FEXTRA: u8 = 0x04;
const FNAME: u8 = 0x08;
const FCOMMENT: u8 = 0x10;
const RESERVED: u8 = 0xE0;

/// The first two bytes of every member.
const MAGIC: [u8; 2] = [0x1F, 0x8B];
/// Compression method 8 (DEFLATE).
const METHOD: u8 = 8;
/// An unknown operating system.
const OS_UNKNOWN: u8 = 255;
/// The error for a stream cut short outside the compressed data.
const UNEXPECTED_END: GzipError = GzipError::Deflate(DeflateError::UnexpectedEnd);

impl<'a> Gzip<'a> {
    /// Bytes added around the DEFLATE stream by the encoder.
    pub const OVERHEAD: usize = 18;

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

    /// Encodes `input` into `output` as a single member,
    /// returning the number of bytes written.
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
        Ok(Self::write_frame(output, len, input.len(), Crc::<u32>::checksum_bytes(input)))
    }

    /// Like [`encode_to_slice`][Self::encode_to_slice],
    /// but computes the checksum faster at runtime.
    ///
    /// See [`Crc::write_bytes_accel`].
    ///
    /// # Errors
    /// The same as [`encode_to_slice`][Self::encode_to_slice].
    pub fn encode_to_slice_accel(
        self,
        input: &[u8],
        output: &mut [u8],
    ) -> Result<usize, NotEnoughSpace> {
        let len = self.encode_body(input, output)?;
        Ok(Self::write_frame(output, len, input.len(), Crc::<u32>::checksum_bytes_accel(input)))
    }

    /// Writes the DEFLATE stream in its place, and returns its length.
    const fn encode_body(self, input: &[u8], output: &mut [u8]) -> Result<usize, NotEnoughSpace> {
        // the header, and the room left for the trailer
        let end = output.len().saturating_sub(8);
        let body: &mut [u8] = if end < 10 { &mut [] } else { slice![mut output, 10, ..end] };
        match self.0.encode_to_slice(input, body) {
            Ok(len) => Ok(len),
            Err(NotEnoughSpace(Some(needed))) => {
                Err(NotEnoughSpace(Some(needed.saturating_add(Self::OVERHEAD))))
            }
            Err(error) => Err(error),
        }
    }

    /// Writes the header and the trailer around the `len` bytes of the DEFLATE stream,
    /// and returns the total length.
    const fn write_frame(output: &mut [u8], len: usize, input_len: usize, checksum: u32) -> usize {
        // no flags, no modification time, and no hint about the compression level
        let [id1, id2] = MAGIC;
        write_at![output, 0, id1, id2, METHOD, 0, 0, 0, 0, 0, 0, OS_UNKNOWN];
        let [a, b, c, d] = checksum.to_le_bytes();
        // the length modulo 2^32
        let [e, f, g, h] = (input_len as u32).to_le_bytes();
        write_at![output, 10 + len, a, b, c, d, e, f, g, h];
        len + Self::OVERHEAD
    }

    /// Decodes a whole stream into `output`, returning the number of bytes written.
    ///
    /// A stream can have several members one after another, as when
    /// `.gz` files are concatenated. Their data is written one after another.
    ///
    /// # Errors
    /// Returns a [`GzipError`] if the stream is invalid or incomplete,
    /// has bytes after its last member, or its data doesn't fit in `output`
    /// or doesn't match the checksums. The contents of `output` are then unspecified.
    pub const fn decode_from_slice(input: &[u8], output: &mut [u8]) -> Result<usize, GzipError> {
        let (mut read, mut written) = (0, 0);
        loop {
            let member = slice![input, read, ..];
            let room = slice![mut output, written, ..];
            let (r, w) = unwrap![ok? Self::decode_prefix(member, room)];
            (read, written) = (read + r, written + w);
            is! { read == input.len(), return Ok(written) }
            unwrap![ok? Self::check_next_member(slice![input, read, ..])];
        }
    }

    /// Like [`decode_from_slice`][Self::decode_from_slice],
    /// but computes the checksums faster at runtime.
    ///
    /// # Errors
    /// The same as [`decode_from_slice`][Self::decode_from_slice].
    pub fn decode_from_slice_accel(input: &[u8], output: &mut [u8]) -> Result<usize, GzipError> {
        let (mut read, mut written) = (0, 0);
        loop {
            let (r, w) = Self::decode_prefix_accel(&input[read..], &mut output[written..])?;
            (read, written) = (read + r, written + w);
            is! { read == input.len(), return Ok(written) }
            Self::check_next_member(&input[read..])?;
        }
    }

    /// Decodes the member at the start of `input` into `output`,
    /// returning the number of bytes read and written.
    ///
    /// # Errors
    /// Like [`decode_from_slice`][Self::decode_from_slice],
    /// except that bytes after the end of the member are left alone.
    pub const fn decode_prefix(
        input: &[u8],
        output: &mut [u8],
    ) -> Result<(usize, usize), GzipError> {
        let (read, written, trailer) = unwrap![ok? Self::decode_body(input, output)];
        let checksum = Crc::<u32>::checksum_bytes(slice![output, ..written]);
        unwrap![ok? Self::verify(trailer, checksum, written)];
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
    ) -> Result<(usize, usize), GzipError> {
        let (read, written, trailer) = Self::decode_body(input, output)?;
        let checksum = Crc::<u32>::checksum_bytes_accel(&output[..written]);
        Self::verify(trailer, checksum, written)?;
        Ok((read, written))
    }

    /// Decodes a member without verifying it, returning also
    /// the expected checksum and length from its trailer.
    const fn decode_body(
        input: &[u8],
        output: &mut [u8],
    ) -> Result<(usize, usize, (u32, u32)), GzipError> {
        let start = unwrap![ok? Self::header_len(input)];
        let body = slice![input, start, ..];
        let (read, written) = match Deflate::decode_prefix(body, output) {
            Ok(lengths) => lengths,
            Err(error) => return Err(GzipError::Deflate(error)),
        };
        is! { body.len() - read < 8, return Err(UNEXPECTED_END) }
        let checksum =
            u32::from_le_bytes([body[read], body[read + 1], body[read + 2], body[read + 3]]);
        let length =
            u32::from_le_bytes([body[read + 4], body[read + 5], body[read + 6], body[read + 7]]);
        Ok((start + read + 8, written, (checksum, length)))
    }

    /// Compares the trailer of a member with the decoded data.
    const fn verify(trailer: (u32, u32), checksum: u32, written: usize) -> Result<(), GzipError> {
        is! { trailer.0 != checksum, return Err(GzipError::ChecksumMismatch) }
        is! { trailer.1 != written as u32, return Err(GzipError::LengthMismatch) }
        Ok(())
    }

    /// Checks that what follows a member looks like another one.
    const fn check_next_member(rest: &[u8]) -> Result<(), GzipError> {
        if rest.len() < 2 || rest[0] != MAGIC[0] || rest[1] != MAGIC[1] {
            return Err(GzipError::Deflate(DeflateError::TrailingData));
        }
        Ok(())
    }

    /// Checks the header at the start of `input`, and returns its length.
    const fn header_len(input: &[u8]) -> Result<usize, GzipError> {
        is! { input.len() < 10, return Err(UNEXPECTED_END) }
        let flags = input[3];
        if input[0] != MAGIC[0]
            || input[1] != MAGIC[1]
            || input[2] != METHOD
            || flags & RESERVED != 0
        {
            return Err(GzipError::InvalidHeader);
        }
        let mut at = 10;
        // an extra field, preceded by its length
        if flags & FEXTRA != 0 {
            is! { input.len() - at < 2, return Err(UNEXPECTED_END) }
            let len = u16::from_le_bytes([input[at], input[at + 1]]) as usize;
            at += 2;
            is! { input.len() - at < len, return Err(UNEXPECTED_END) }
            at += len;
        }
        // the file name and the comment, both ending in zero
        if flags & FNAME != 0 {
            at = unwrap![ok? Self::string_end(input, at)];
        }
        if flags & FCOMMENT != 0 {
            at = unwrap![ok? Self::string_end(input, at)];
        }
        if flags & FHCRC != 0 {
            is! { input.len() - at < 2, return Err(UNEXPECTED_END) }
            let expected = u16::from_le_bytes([input[at], input[at + 1]]);
            if expected != Crc::<u32>::checksum_bytes(slice![input, ..at]) as u16 {
                return Err(GzipError::HeaderChecksumMismatch);
            }
            at += 2;
        }
        Ok(at)
    }

    /// Returns where the zero-terminated string starting at `at` ends.
    const fn string_end(input: &[u8], mut at: usize) -> Result<usize, GzipError> {
        while at < input.len() {
            at += 1;
            is! { input[at - 1] == 0, return Ok(at) }
        }
        Err(UNEXPECTED_END)
    }
}
