//
//! Reading of the chunks, and reconstruction of the pixels.
//

use super::super::rgba::Pixels;
use crate::ImageError::{InsufficientBuffer, InvalidImageSize, InvalidMagicNumber, InvalidPixel};
use crate::{Crc, ImageError, ImageResult, PngError as E, RasterFormat, Zlib, is, slice};
use crate::{unwrap, whilst};

/// The first bytes of every image.
pub(super) const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

/// The starting column and row, and the column and row steps, of each Adam7 pass.
const ADAM7: [[usize; 4]; 7] = [
    [0, 0, 8, 8],
    [4, 0, 8, 8],
    [0, 4, 4, 8],
    [2, 0, 4, 4],
    [0, 2, 2, 4],
    [1, 0, 2, 2],
    [0, 1, 1, 2],
];

/// Returns an error of the format.
macro_rules! fail {
    ($error:ident) => {
        return Err(ImageError::Png(E::$error))
    };
}

/* header */

/// The contents of the `IHDR` chunk.
#[derive(Clone, Copy)]
pub(super) struct Header {
    pub width: u32,
    pub height: u32,
    /// Bits of each sample, or of each palette index.
    pub depth: u8,
    /// Gray, RGB, indexed, gray with alpha, or RGBA: 0, 2, 3, 4 or 6.
    pub color: u8,
    pub interlaced: bool,
}

impl Header {
    /// Returns the samples of each pixel.
    pub const fn channels(self) -> u8 {
        match self.color {
            2 => 3,
            4 => 2,
            6 => 4,
            _ => 1,
        }
    }

    /// Returns the format of the decoded pixels.
    pub const fn format(self) -> RasterFormat {
        match (self.color, self.depth == 16) {
            (0, false) => RasterFormat::GRAY8,
            (0, true) => RasterFormat::GRAY16,
            (2, false) => RasterFormat::RGB8,
            (2, true) => RasterFormat::RGB16,
            (3, _) => RasterFormat::INDEXED8,
            (4, false) => RasterFormat::GRAYA8,
            (4, true) => RasterFormat::GRAYA16,
            (_, false) => RasterFormat::RGBA8,
            (_, true) => RasterFormat::RGBA16,
        }
    }

    /// Returns the stored bytes of a row of `width` pixels, without its filter type.
    pub const fn row_len(self, width: usize) -> u64 {
        (width as u64 * (self.channels() * self.depth) as u64).div_ceil(8)
    }

    /// Returns the bytes of each decoded pixel.
    const fn pixel_len(self) -> usize {
        self.channels() as usize * is![self.depth == 16, 2, 1]
    }

    /// Returns the width and height of an Adam7 pass.
    const fn pass_size(self, [x0, y0, dx, dy]: [usize; 4]) -> (usize, usize) {
        let (width, height) = (self.width as usize, self.height as usize);
        let columns = is![width > x0, (width - x0).div_ceil(dx), 0];
        let rows = is![height > y0, (height - y0).div_ceil(dy), 0];
        is! { columns == 0 || rows == 0, (0, 0), (columns, rows) }
    }

    /// Returns the length of the decoded pixels.
    pub const fn decoded_len(self) -> ImageResult<usize> {
        let pixels = self.width as u64 * self.height as u64;
        let len = pixels.checked_mul(self.pixel_len() as u64);
        to_len(len)
    }

    /// Returns the length of the decompressed data: the rows with their filter types.
    const fn filtered_len(self) -> ImageResult<usize> {
        if !self.interlaced {
            let row = self.row_len(self.width as usize) + 1;
            return to_len(row.checked_mul(self.height as u64));
        }
        let mut total: u64 = 0;
        whilst! { i in 0..ADAM7.len(); {
            let (width, height) = self.pass_size(ADAM7[i]);
            // at most `height` times a row of less than 2^35 bytes
            let pass = (self.row_len(width) + 1).checked_mul(height as u64);
            total = match pass {
                Some(pass) => total.saturating_add(pass),
                None => u64::MAX,
            };
        }}
        to_len(Some(total))
    }

    /// Returns the length of the buffer needed for decoding.
    pub const fn buffer_len(self) -> ImageResult<usize> {
        let decoded = unwrap![ok? self.decoded_len()];
        let filtered = unwrap![ok? self.filtered_len()];
        if self.interlaced {
            // the passes are kept apart from the pixels they're scattered into
            Ok(unwrap![some_ok_or? decoded.checked_add(filtered), InvalidImageSize(None)])
        } else {
            // the pixels are reconstructed in place
            Ok(is![decoded > filtered, decoded, filtered])
        }
    }
}

/// Converts a length, if it's addressable.
const fn to_len(len: Option<u64>) -> ImageResult<usize> {
    match len {
        Some(len) if len <= isize::MAX as u64 => Ok(len as usize),
        _ => Err(InvalidImageSize(None)),
    }
}

/* chunks */

struct Chunk<'a> {
    name: [u8; 4],
    data: &'a [u8],
    /// The name and data, which the checksum covers.
    checked: &'a [u8],
    checksum: u32,
    /// What follows the chunk.
    rest: &'a [u8],
}

impl<'a> Chunk<'a> {
    /// Reads the chunk at the start of `bytes`, without verifying it.
    const fn read(bytes: &'a [u8]) -> ImageResult<Self> {
        is! { bytes.len() < 12, fail!(UnexpectedEnd) }
        let len = be_u32(bytes, 0) as usize;
        is! { len > bytes.len() - 12, fail!(UnexpectedEnd) }
        Ok(Self {
            name: [bytes[4], bytes[5], bytes[6], bytes[7]],
            data: slice![bytes, 8, ..8 + len],
            checked: slice![bytes, 4, ..8 + len],
            checksum: be_u32(bytes, 8 + len),
            rest: slice![bytes, 12 + len, ..],
        })
    }

    const fn verify(&self) -> ImageResult<()> {
        is! { Crc::<u32>::checksum_bytes(self.checked) != self.checksum, fail!(ChecksumMismatch) }
        Ok(())
    }
}

const fn be_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Reads the signature and the header, returning also what follows them.
pub(super) const fn header(bytes: &[u8]) -> ImageResult<(Header, &[u8])> {
    is! { bytes.len() < 8, return Err(InvalidMagicNumber) }
    whilst! { i in 0..8; { is! { bytes[i] != SIGNATURE[i], return Err(InvalidMagicNumber) } }}
    let chunk = unwrap![ok? Chunk::read(slice![bytes, 8, ..])];
    let data = chunk.data;
    is! { !matches!(&chunk.name, b"IHDR") || data.len() != 13, fail!(InvalidHeader) }
    unwrap![ok? chunk.verify()];
    let header = Header {
        width: be_u32(data, 0),
        height: be_u32(data, 4),
        depth: data[8],
        color: data[9],
        interlaced: data[12] == 1,
    };
    let valid_depth = match header.color {
        0 => matches!(header.depth, 1 | 2 | 4 | 8 | 16),
        3 => matches!(header.depth, 1 | 2 | 4 | 8),
        2 | 4 | 6 => matches!(header.depth, 8 | 16),
        _ => false,
    };
    // the only compression and filter methods are 0, and the interlace methods 0 and 1
    if !valid_depth || data[10] != 0 || data[11] != 0 || data[12] > 1 {
        fail!(InvalidHeader);
    }
    let max = i32::MAX as u32;
    if header.width == 0 || header.height == 0 || header.width > max || header.height > max {
        fail!(InvalidHeader);
    }
    Ok((header, chunk.rest))
}

/// The chunks of an image that matter for decoding it.
pub(super) struct Parsed<'a> {
    pub header: Header,
    /// The colors of the palette, empty without one.
    pub palette: &'a [[u8; 3]],
    /// The contents of the `tRNS` chunk, empty without one.
    pub transparency: &'a [u8],
    /// The data of the first `IDAT` chunk.
    data: &'a [u8],
    /// What follows the first `IDAT` chunk.
    after: &'a [u8],
}

/// Reads and checks the chunks of an image, up to its end,
/// or only up to its data if `before_data`.
pub(super) const fn parse(bytes: &[u8], before_data: bool) -> ImageResult<Parsed<'_>> {
    let (header, mut rest) = unwrap![ok? header(bytes)];
    let mut palette: &[[u8; 3]] = &[];
    let mut transparency: &[u8] = &[];
    let (mut data, mut after): (&[u8], &[u8]) = (&[], &[]);
    let (mut has_data, mut data_ended) = (false, false);
    loop {
        let chunk = unwrap![ok? Chunk::read(rest)];
        rest = chunk.rest;
        let is_data = matches!(&chunk.name, b"IDAT");
        is! { has_data && !is_data, data_ended = true }
        match &chunk.name {
            b"IDAT" => {
                is! { data_ended, fail!(InvalidChunk) }
                if !has_data {
                    is! { header.color == 3 && palette.is_empty(), fail!(InvalidPalette) }
                    (has_data, data, after) = (true, chunk.data, chunk.rest);
                    is! { before_data, break }
                }
                unwrap![ok? chunk.verify()];
            }
            b"PLTE" => {
                if has_data || !palette.is_empty() || !transparency.is_empty() {
                    fail!(InvalidChunk);
                }
                // gray images have no palette
                is! { header.color == 0 || header.color == 4, fail!(InvalidChunk) }
                let (colors, left) = chunk.data.as_chunks::<3>();
                let max = is![header.color == 3, 1_usize << header.depth, 256];
                if !left.is_empty() || colors.is_empty() || colors.len() > max {
                    fail!(InvalidPalette);
                }
                unwrap![ok? chunk.verify()];
                palette = colors;
            }
            b"tRNS" => {
                is! { has_data || !transparency.is_empty(), fail!(InvalidChunk) }
                let len = chunk.data.len();
                let valid = match header.color {
                    0 => len == 2,
                    2 => len == 6,
                    3 => len != 0 && len <= palette.len(),
                    _ => false,
                };
                is! { !valid, fail!(InvalidPalette) }
                unwrap![ok? chunk.verify()];
                transparency = chunk.data;
            }
            b"IEND" => {
                is! { !has_data || !chunk.data.is_empty(), fail!(InvalidChunk) }
                unwrap![ok? chunk.verify()];
                break;
            }
            // other chunks can be ignored, unless they're critical: with an uppercase initial
            name => {
                is! { name[0] & 0x20 == 0, fail!(InvalidChunk) }
            }
        }
    }
    Ok(Parsed { header, palette, transparency, data, after })
}

/* pixels */

/// Returns the one of `left`, `up` and `corner` closest to `left + up - corner`.
const fn paeth(left: u8, up: u8, corner: u8) -> u8 {
    let guess = left as i16 + up as i16 - corner as i16;
    let by_left = (guess - left as i16).unsigned_abs();
    let by_up = (guess - up as i16).unsigned_abs();
    let by_corner = (guess - corner as i16).unsigned_abs();
    if by_left <= by_up && by_left <= by_corner {
        left
    } else if by_up <= by_corner {
        up
    } else {
        corner
    }
}

/// Reverses the filters of `height` rows of `len` bytes, each preceded by its
/// filter type, and moves them together to the start of `data`.
///
/// `step` is the distance in bytes to the corresponding byte of the previous pixel.
const fn unfilter(data: &mut [u8], len: usize, height: usize, step: usize) -> ImageResult<()> {
    whilst! { y in 0..height; {
        let start = y * (len + 1);
        let filter = data[start];
        // the row moves back over the filter types before it
        let (done, rest) = data.split_at_mut(y * len);
        let gap = start + 1 - y * len;
        whilst! { x in 0..len; { rest[x] = rest[x + gap]; }}
        let row = slice![mut rest, ..len];
        let up: &[u8] = is![y == 0, &[], slice![done, (y - 1) * len, ..]];
        match filter {
            0 => {}
            // left
            1 => {
                whilst! { x in step, ..len; { row[x] = row[x].wrapping_add(row[x - step]); }}
            }
            // up
            2 => {
                whilst! { x in 0..up.len(); { row[x] = row[x].wrapping_add(up[x]); }}
            }
            // average of left and up
            3 => {
                whilst! { x in 0..len; {
                    let left = is![x >= step, row[x - step] as u16, 0];
                    let above = is![y > 0, up[x] as u16, 0];
                    row[x] = row[x].wrapping_add(((left + above) / 2) as u8);
                }}
            }
            // Paeth
            4 => {
                whilst! { x in 0..len; {
                    let left = is![x >= step, row[x - step], 0];
                    let above = is![y > 0, up[x], 0];
                    let corner = is![y > 0 && x >= step, up[x - step], 0];
                    row[x] = row[x].wrapping_add(paeth(left, above, corner));
                }}
            }
            _ => fail!(InvalidFilter),
        }
    }}
    Ok(())
}

/// Returns the sample `x` of a row packed with `depth` bits for each one.
const fn packed_sample(row: &[u8], x: usize, depth: u8) -> u8 {
    let depth = depth as usize;
    let shift = 8 - depth - (x % (8 / depth)) * depth;
    (row[x / (8 / depth)] >> shift) & ((1 << depth) - 1)
}

/// Returns what multiplies a gray sample of few bits to fill its byte.
const fn gray_scale(header: Header) -> u8 {
    is![header.color == 0 && header.depth < 8, 255 / ((1 << header.depth) - 1), 1]
}

/// Converts 16-bit samples from big-endian to the native order.
const fn to_native(samples: &mut [u8]) {
    whilst! { i in 0..samples.len() / 2; {
        let native = u16::from_be_bytes([samples[2 * i], samples[2 * i + 1]]).to_ne_bytes();
        (samples[2 * i], samples[2 * i + 1]) = (native[0], native[1]);
    }}
}

/// Decodes the image into the start of `out`, and returns its header.
pub(super) const fn decode<'a>(bytes: &'a [u8], out: &mut [u8]) -> ImageResult<Parsed<'a>> {
    let image = unwrap![ok? parse(bytes, false)];
    let header = image.header;
    let needed = unwrap![ok? header.buffer_len()];
    is! { out.len() < needed, return Err(InsufficientBuffer { needed, available: out.len() }) }
    let decoded = unwrap![ok? header.decoded_len()];
    let filtered = unwrap![ok? header.filtered_len()];

    // decompress the rows, after the pixels if they're going to be scattered
    let start = is![header.interlaced, decoded, 0];
    let region = slice![mut out, start, ..start + filtered];
    match Zlib::decode_chunks(image.data, image.after, *b"IDAT", region) {
        Ok(len) if len == filtered => {}
        Ok(_) | Err(crate::ZlibError::Deflate(crate::DeflateError::NotEnoughSpace)) => {
            fail!(InvalidDataLength)
        }
        Err(error) => return Err(ImageError::Png(E::Zlib(error))),
    }

    let (width, height) = (header.width as usize, header.height as usize);
    let bits = (header.channels() * header.depth) as usize;
    let step = is![bits < 8, 1, bits / 8];
    let scale = gray_scale(header);

    if header.interlaced {
        let (pixels, mut rows) = slice![mut out, ..needed].split_at_mut(decoded);
        let size = header.pixel_len();
        whilst! { pass in 0..ADAM7.len(); {
            let (columns, lines) = header.pass_size(ADAM7[pass]);
            if columns != 0 {
                let len = header.row_len(columns) as usize;
                let (this, next) = rows.split_at_mut(lines * (len + 1));
                rows = next;
                unwrap![ok? unfilter(this, len, lines, step)];
                let [x0, y0, dx, dy] = ADAM7[pass];
                whilst! { line in 0..lines; {
                    let row = slice![this, line * len, ..(line + 1) * len];
                    whilst! { column in 0..columns; {
                        let at = ((y0 + line * dy) * width + x0 + column * dx) * size;
                        if header.depth < 8 {
                            pixels[at] = packed_sample(row, column, header.depth) * scale;
                        } else {
                            whilst! { i in 0..size; { pixels[at + i] = row[column * size + i]; }}
                        }
                    }}
                }}
            }
        }}
    } else {
        let len = header.row_len(width) as usize;
        unwrap![ok? unfilter(slice![mut out, ..filtered], len, height, step)];
        if header.depth < 8 {
            // expand from the end, where each sample moves forwards or stays
            let mut y = height;
            while y > 0 {
                y -= 1;
                let mut x = width;
                while x > 0 {
                    x -= 1;
                    let row = slice![out, y * len, ..(y + 1) * len];
                    let sample = packed_sample(row, x, header.depth);
                    out[y * width + x] = sample * scale;
                }
            }
        }
    }
    if header.depth == 16 {
        to_native(slice![mut out, ..decoded]);
    }
    if header.color == 3 {
        whilst! { i in 0..decoded; {
            is! { out[i] as usize >= image.palette.len(), return Err(InvalidPixel) }
        }}
    }
    Ok(image)
}

impl<'a> Parsed<'a> {
    /// Returns how the decoded pixels are stored, and which are transparent.
    pub const fn pixels(&self) -> Pixels<'a> {
        let (depth, key) = (self.header.depth, self.transparency);
        // only the bits of the depth count
        let mask = is![depth >= 16, u16::MAX, (1 << depth) - 1];
        let mut keys = [0; 3];
        whilst! { i in 0..key.len() / 2; {
            // the color type of indexed images has one byte for each color instead
            is! { i < 3, keys[i] = u16::from_be_bytes([key[2 * i], key[2 * i + 1]]) & mask }
        }}
        let has_key = !key.is_empty();
        let [r, g, b] = keys;
        match (self.header.color, depth == 16) {
            // samples of less than 8 bits were scaled to fill their byte
            (0, false) => Pixels::Gray {
                max: 255,
                key: is![has_key, Some(r as u8 * gray_scale(self.header)), None],
            },
            (0, true) => Pixels::Gray16 { key: is![has_key, Some(r), None] },
            (2, false) => Pixels::Rgb {
                max: 255,
                key: is![has_key, Some([r as u8, g as u8, b as u8]), None],
            },
            (2, true) => Pixels::Rgb16 { key: is![has_key, Some(keys), None] },
            (3, _) => Pixels::Indexed { colors: self.palette, alphas: key },
            (4, false) => Pixels::GrayAlpha,
            (4, true) => Pixels::GrayAlpha16,
            (_, false) => Pixels::Rgba,
            (_, true) => Pixels::Rgba16,
        }
    }
}
