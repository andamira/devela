//
//! Writing of the chunks, and filtering of the pixels.
//

use super::_decode::{Header, SIGNATURE};
use crate::ImageError::{InsufficientBuffer, InvalidImageSize, InvalidPixel};
use crate::{Crc, ImageResult, Zlib, is, slice, unwrap, whilst};

/// The bytes of a chunk besides its data.
const FRAMING: usize = 12;

/// Returns the header of an image to encode.
pub(super) const fn new_header(
    width: usize,
    height: usize,
    color: u8,
    depth: u8,
) -> ImageResult<Header> {
    let max = i32::MAX as usize;
    if width == 0 || height == 0 || width > max || height > max {
        return Err(InvalidImageSize(Some((width, height))));
    }
    Ok(Header {
        width: width as u32,
        height: height as u32,
        depth,
        color,
        interlaced: false,
    })
}

/// Returns the length of the rows with their filter types.
pub(super) const fn work_len(header: Header) -> ImageResult<usize> {
    let row = header.row_len(header.width as usize) + 1;
    match row.checked_mul(header.height as u64) {
        Some(len) if len <= isize::MAX as u64 => Ok(len as usize),
        _ => Err(InvalidImageSize(None)),
    }
}

/// Returns the longest possible image, with a palette of `colors` and `alphas`.
pub(super) const fn max_len(header: Header, colors: usize, alphas: usize) -> ImageResult<usize> {
    let data = Zlib::max_encoded_len(unwrap![ok? work_len(header)]);
    Ok(data.saturating_add(overhead(colors, alphas)))
}

/// Returns the length of everything but the compressed data.
const fn overhead(colors: usize, alphas: usize) -> usize {
    let palette = is![colors == 0, 0, FRAMING + colors * 3];
    let transparency = is![alphas == 0, 0, FRAMING + alphas];
    // the signature, the header, the data and the end
    SIGNATURE.len() + (FRAMING + 13) + palette + transparency + FRAMING + FRAMING
}

/// Writes a chunk at `at`, and returns where it ends.
const fn chunk(out: &mut [u8], at: usize, name: [u8; 4], data: &[u8]) -> usize {
    slice![mut out, at + 8, ..at + 8 + data.len()].copy_from_slice(data);
    close_chunk(out, at, name, data.len())
}

/// Writes around the `len` bytes of data already in a chunk, and returns where it ends.
const fn close_chunk(out: &mut [u8], at: usize, name: [u8; 4], len: usize) -> usize {
    slice![mut out, at, ..at + 4].copy_from_slice(&(len as u32).to_be_bytes());
    slice![mut out, at + 4, ..at + 8].copy_from_slice(&name);
    let checksum = Crc::<u32>::checksum_bytes(slice![out, at + 4, ..at + 8 + len]);
    slice![mut out, at + 8 + len, ..at + FRAMING + len].copy_from_slice(&checksum.to_be_bytes());
    at + FRAMING + len
}

/// Encodes `pixels` with one byte for each sample or palette index.
pub(super) const fn encode(
    header: Header,
    pixels: &[u8],
    palette: &[[u8; 3]],
    alphas: &[u8],
    work: &mut [u8],
    out: &mut [u8],
) -> ImageResult<usize> {
    let (width, height) = (header.width as usize, header.height as usize);
    let channels = header.channels() as usize;
    let samples = match (width as u64 * height as u64).checked_mul(channels as u64) {
        Some(samples) if samples <= isize::MAX as u64 => samples as usize,
        _ => return Err(InvalidImageSize(None)),
    };
    is! { pixels.len() != samples, return Err(InvalidImageSize(Some((width, height)))) }
    let needed = unwrap![ok? work_len(header)];
    is! { work.len() < needed, return Err(InsufficientBuffer { needed, available: work.len() }) }
    let rows = slice![mut work, ..needed];
    unwrap![ok? fill_rows(header, pixels, palette.len(), rows)];

    let fixed = overhead(palette.len(), alphas.len());
    let too_short = InsufficientBuffer {
        needed: unwrap![ok? max_len(header, palette.len(), alphas.len())],
        available: out.len(),
    };
    is! { out.len() < fixed, return Err(too_short) }

    slice![mut out, ..8].copy_from_slice(&SIGNATURE);
    let mut ihdr = [0; 13];
    slice![mut &mut ihdr, ..4].copy_from_slice(&header.width.to_be_bytes());
    slice![mut &mut ihdr, 4, ..8].copy_from_slice(&header.height.to_be_bytes());
    (ihdr[8], ihdr[9]) = (header.depth, header.color);
    let mut at = chunk(out, 8, *b"IHDR", &ihdr);
    if !palette.is_empty() {
        at = chunk(out, at, *b"PLTE", palette.as_flattened());
    }
    if !alphas.is_empty() {
        at = chunk(out, at, *b"tRNS", alphas);
    }

    // a repetition is looked for at the previous pixel, and at the pixel above
    let bits = (header.channels() * header.depth) as usize;
    let row = header.row_len(width) as usize + 1;
    let distances =
        [is![bits < 8, 1, bits / 8] as u16, is![row <= u16::MAX as usize, row as u16, 0]];
    // the room left after the data for its checksum and the end chunk
    let end = out.len() - 4 - FRAMING;
    let room = slice![mut out, at + 8, ..end];
    let len = match Zlib::new(&distances).encode_to_slice(rows, room) {
        Ok(len) if len <= i32::MAX as usize => len,
        Ok(_) => return Err(InvalidImageSize(Some((width, height)))),
        Err(_) => return Err(too_short),
    };
    at = close_chunk(out, at, *b"IDAT", len);
    Ok(chunk(out, at, *b"IEND", &[]))
}

/// Writes the rows, each one after its filter type.
const fn fill_rows(
    header: Header,
    pixels: &[u8],
    colors: usize,
    rows: &mut [u8],
) -> ImageResult<()> {
    let width = header.width as usize;
    let len = header.row_len(width) as usize;
    let line = width * header.channels() as usize;
    whilst! { y in 0..header.height as usize; {
        let source = slice![pixels, y * line, ..(y + 1) * line];
        let row = slice![mut rows, y * (len + 1), ..(y + 1) * (len + 1)];
        row[0] = 0; // no filter
        if header.color == 3 {
            whilst! { x in 0..width; {
                is! { source[x] as usize >= colors, return Err(InvalidPixel) }
            }}
        }
        if header.depth == 8 {
            slice![mut row, 1, ..].copy_from_slice(source);
        } else {
            // several indices in each byte, the leftmost in the highest bits
            let (depth, in_byte) = (header.depth as usize, 8 / header.depth as usize);
            whilst! { i in 1..len + 1; { row[i] = 0; }}
            whilst! { x in 0..width; {
                row[1 + x / in_byte] |= source[x] << (8 - depth - (x % in_byte) * depth);
            }}
        }
    }}
    Ok(())
}
