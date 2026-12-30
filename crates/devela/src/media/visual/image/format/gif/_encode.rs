//
//! Writing of the blocks, and compression of the frames.
//

use crate::ImageError::{InsufficientBuffer, InvalidImageSize};
use crate::{GifDisposal, GifFrame, ImageResult, is, unwrap, whilst};

/// Returns the bits of the palette indices, at least 1.
const fn palette_bits(colors: usize) -> u32 {
    let mut bits = 1;
    while (1 << bits) < colors {
        bits += 1;
    }
    bits
}

pub(super) const fn max_len(width: usize, height: usize, frames: usize) -> ImageResult<usize> {
    let max = u16::MAX as usize;
    let size = Some((width, height));
    is! { width == 0 || height == 0 || width > max || height > max,
    return Err(InvalidImageSize(size)) }
    let pixels = width as u64 * height as u64;
    // at worst a code of 12 bits for each pixel, and those that clear the table
    let codes = pixels + pixels / 3_000 + 3;
    let data = (codes * 3).div_ceil(2);
    // with the lengths of the sub-blocks, the control, descriptor and code size
    let frame = data + data.div_ceil(255) + 8 + 10 + 2;
    // header, palette, repetition and trailer
    let total = match frame.checked_mul(frames as u64) {
        Some(all) => all.checked_add(13 + 768 + 19 + 1),
        None => None,
    };
    match total {
        Some(total) if total <= isize::MAX as u64 => Ok(total as usize),
        _ => Err(InvalidImageSize(size)),
    }
}

/// Appends bytes at `at`.
pub(super) const fn put(out: &mut [u8], at: &mut usize, bytes: &[u8]) -> ImageResult<()> {
    let needed = *at + bytes.len();
    is! { needed > out.len(), return Err(InsufficientBuffer { needed, available: out.len() }) }
    whilst! { i in 0..bytes.len(); { out[*at + i] = bytes[i]; }}
    *at = needed;
    Ok(())
}

pub(super) const fn header(
    out: &mut [u8],
    at: &mut usize,
    width: u16,
    height: u16,
    palette: &[[u8; 3]],
    loop_count: Option<u16>,
) -> ImageResult<()> {
    let bits = palette_bits(palette.len());
    let [w0, w1] = width.to_le_bytes();
    let [h0, h1] = height.to_le_bytes();
    // a global color table, with colors of 8 bits
    let flags = 0xF0 | (bits - 1) as u8;
    unwrap![ok? put(out, at, b"GIF89a")];
    unwrap![ok? put(out, at, &[w0, w1, h0, h1, flags, 0, 0])];
    whilst! { i in 0..1 << bits; {
        let color = is![i < palette.len(), palette[i], [0; 3]];
        unwrap![ok? put(out, at, &color)];
    }}
    if let Some(count) = loop_count {
        let [c0, c1] = count.to_le_bytes();
        unwrap![ok? put(out, at, b"\x21\xFF\x0BNETSCAPE2.0")];
        unwrap![ok? put(out, at, &[3, 1, c0, c1, 0])];
    }
    Ok(())
}

/// Writes codes into data sub-blocks, starting by the least significant bit.
struct Codes<'a> {
    out: &'a mut [u8],
    at: usize,
    /// Where the length of the current sub-block goes.
    start: usize,
    bits: u32,
    count: u32,
}

impl Codes<'_> {
    const fn byte(&mut self, byte: u8) -> ImageResult<()> {
        if self.at - self.start == 256 {
            self.out[self.start] = 255;
            self.start = self.at;
            unwrap![ok? put(self.out, &mut self.at, &[0])];
        }
        put(self.out, &mut self.at, &[byte])
    }

    const fn push(&mut self, code: u16, width: u32) -> ImageResult<()> {
        self.bits |= (code as u32) << self.count;
        self.count += width;
        while self.count >= 8 {
            unwrap![ok? self.byte(self.bits as u8)];
            self.bits >>= 8;
            self.count -= 8;
        }
        Ok(())
    }
}

/// The entries of the table that finds the strings already seen.
const SLOTS: usize = 1 << 13;

/// Writes the control, the descriptor and the compressed indices of a frame.
pub(super) const fn frame(
    out: &mut [u8],
    at: &mut usize,
    frame: GifFrame,
    colors: usize,
    indices: &[u8],
) -> ImageResult<()> {
    let disposal = match frame.disposal {
        GifDisposal::Keep => 1,
        GifDisposal::Background => 2,
        GifDisposal::Previous => 3,
    };
    let (flag, transparent) = match frame.transparent {
        Some(index) => (1, index),
        None => (0, 0),
    };
    let [d0, d1] = frame.delay.to_le_bytes();
    unwrap![ok? put(out, at, &[0x21, 0xF9, 4, disposal << 2 | flag, d0, d1, transparent, 0])];
    let [x0, x1] = frame.left.to_le_bytes();
    let [y0, y1] = frame.top.to_le_bytes();
    let [w0, w1] = frame.width.to_le_bytes();
    let [h0, h1] = frame.height.to_le_bytes();
    unwrap![ok? put(out, at, &[0x2C, x0, x1, y0, y1, w0, w1, h0, h1, 0])];

    let bits = palette_bits(colors);
    let min = is![bits < 2, 2, bits];
    // the code size, and the place for the first length
    unwrap![ok? put(out, at, &[min as u8, 0])];
    let mut codes = Codes { start: *at - 1, at: *at, out, bits: 0, count: 0 };

    let (clear, end) = (1_u16 << min, (1_u16 << min) + 1);
    // each slot has a string, as its previous code and last byte, and its code
    let mut table = [0_u32; SLOTS];
    let (mut width, mut next) = (min + 1, clear + 2);
    unwrap![ok? codes.push(clear, width)];
    let mut current = indices[0] as u16;
    whilst! { i in 1..indices.len(); {
        let byte = indices[i];
        let key = (current as u32) << 8 | byte as u32;
        let mut slot = (key.wrapping_mul(0x9E37_79B1) >> 19) as usize;
        while table[slot] != 0 && table[slot] >> 12 != key {
            slot = (slot + 1) % SLOTS;
        }
        if table[slot] != 0 {
            current = (table[slot] & 0xFFF) as u16;
        } else {
            unwrap![ok? codes.push(current, width)];
            table[slot] = key << 12 | next as u32;
            next += 1;
            // the decoder is one string behind
            is! { next > 1 << width && width < 12, width += 1 }
            if next == 4096 {
                unwrap![ok? codes.push(clear, width)];
                table = [0; SLOTS];
                (width, next) = (min + 1, clear + 2);
            }
            current = byte as u16;
        }
    }}
    unwrap![ok? codes.push(current, width)];
    is! { next == 1 << width && width < 12, width += 1 }
    unwrap![ok? codes.push(end, width)];
    if codes.count > 0 {
        unwrap![ok? codes.byte(codes.bits as u8)];
    }
    codes.out[codes.start] = (codes.at - codes.start - 1) as u8;
    *at = codes.at;
    put(codes.out, at, &[0])
}
