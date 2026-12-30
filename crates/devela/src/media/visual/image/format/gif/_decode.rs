//
//! Reading of the blocks, and decompression of the frames.
//

use crate::ImageError::{self, InvalidMagicNumber, InvalidPixel};
use crate::{GifDisposal, GifError as E, GifFrame, ImageResult, is, slice, unwrap, whilst};

/// Returns an error of the format.
macro_rules! fail {
    ($error:ident) => {
        return Err(ImageError::Gif(E::$error))
    };
}

const fn le_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// Splits the first `len` bytes.
const fn split(bytes: &[u8], len: usize) -> ImageResult<(&[u8], &[u8])> {
    is! { bytes.len() < len, fail!(UnexpectedEnd) }
    Ok(bytes.split_at(len))
}

/// Returns what follows a sequence of data sub-blocks.
const fn skip_sub_blocks(mut bytes: &[u8]) -> ImageResult<&[u8]> {
    loop {
        let (len, rest) = unwrap![ok? split(bytes, 1)];
        is! { len[0] == 0, return Ok(rest) }
        bytes = unwrap![ok? split(rest, len[0] as usize)].1;
    }
}

/// Reads a color table of `2 ^ (bits + 1)` colors, if the flags declare one.
const fn color_table(flags: u8, bytes: &[u8]) -> ImageResult<(&[[u8; 3]], &[u8])> {
    is! { flags & 0x80 == 0, return Ok((&[], bytes)) }
    let (table, rest) = unwrap![ok? split(bytes, 3 << ((flags & 7) + 1))];
    Ok((table.as_chunks::<3>().0, rest))
}

/// What comes before the blocks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Screen<'a> {
    pub width: u16,
    pub height: u16,
    /// The global color table, empty without one.
    pub palette: &'a [[u8; 3]],
    pub blocks: &'a [u8],
}

pub(super) const fn screen(bytes: &[u8]) -> ImageResult<Screen<'_>> {
    is! { bytes.len() < 6, return Err(InvalidMagicNumber) }
    let signature = matches!(slice![bytes, ..6], b"GIF87a" | b"GIF89a");
    is! { !signature, return Err(InvalidMagicNumber) }
    let (header, rest) = unwrap![ok? split(bytes, 13)];
    let (width, height) = (le_u16(header, 6), le_u16(header, 8));
    is! { width == 0 || height == 0, fail!(InvalidHeader) }
    let (palette, blocks) = unwrap![ok? color_table(header[10], rest)];
    Ok(Screen { width, height, palette, blocks })
}

/// A frame and its compressed data.
pub(super) struct Image<'a> {
    pub frame: GifFrame,
    /// The local color table, or else the global one.
    pub palette: &'a [[u8; 3]],
    pub interlaced: bool,
    /// The minimum code size, followed by the sub-blocks.
    pub data: &'a [u8],
    /// The blocks after this image.
    pub rest: &'a [u8],
}

/// Reads up to the next image, returning `None` at the end.
pub(super) const fn next_image<'a>(
    screen: &Screen<'a>,
    mut blocks: &'a [u8],
) -> ImageResult<Option<Image<'a>>> {
    let mut frame = GifFrame::new(0, 0);
    loop {
        let (introducer, rest) = unwrap![ok? split(blocks, 1)];
        match introducer[0] {
            // trailer
            0x3B => return Ok(None),
            // extension
            0x21 => {
                let (label, rest) = unwrap![ok? split(rest, 1)];
                // the graphic control applies to the next image
                if label[0] == 0xF9 {
                    let (control, _) = unwrap![ok? split(rest, 5)];
                    is! { control[0] != 4, fail!(InvalidBlock) }
                    frame.disposal = match (control[1] >> 2) & 7 {
                        2 => GifDisposal::Background,
                        3 => GifDisposal::Previous,
                        _ => GifDisposal::Keep,
                    };
                    frame.delay = le_u16(control, 2);
                    frame.transparent = is![control[1] & 1 != 0, Some(control[4]), None];
                }
                blocks = unwrap![ok? skip_sub_blocks(rest)];
            }
            // image
            0x2C => {
                let (descriptor, rest) = unwrap![ok? split(rest, 9)];
                frame.left = le_u16(descriptor, 0);
                frame.top = le_u16(descriptor, 2);
                frame.width = le_u16(descriptor, 4);
                frame.height = le_u16(descriptor, 6);
                let flags = descriptor[8];
                let (local, data) = unwrap![ok? color_table(flags, rest)];
                let palette = is![local.is_empty(), screen.palette, local];
                is! { palette.is_empty(), fail!(MissingPalette) }
                let (_, sub_blocks) = unwrap![ok? split(data, 1)];
                let rest = unwrap![ok? skip_sub_blocks(sub_blocks)];
                let interlaced = flags & 0x40 != 0;
                return Ok(Some(Image { frame, palette, interlaced, data, rest }));
            }
            _ => fail!(InvalidBlock),
        }
    }
}

/// Returns the number of repetitions declared before the first image.
pub(super) const fn loop_count(mut blocks: &[u8]) -> ImageResult<Option<u16>> {
    loop {
        let (introducer, rest) = unwrap![ok? split(blocks, 1)];
        is! { introducer[0] != 0x21, return Ok(None) }
        let (label, rest) = unwrap![ok? split(rest, 1)];
        if label[0] == 0xFF && rest.len() >= 16 {
            let looping = matches!(slice![rest, ..12], b"\x0BNETSCAPE2.0" | b"\x0BANIMEXTS1.0");
            if looping && rest[12] == 3 && rest[13] == 1 {
                return Ok(Some(le_u16(rest, 14)));
            }
        }
        blocks = unwrap![ok? skip_sub_blocks(rest)];
    }
}

/* decompression */

/// Reads codes from data sub-blocks, starting by the least significant bit.
struct Codes<'a> {
    /// What's left of the current sub-block.
    block: &'a [u8],
    /// The following sub-blocks.
    rest: &'a [u8],
    bits: u32,
    count: u32,
}

impl Codes<'_> {
    const fn next(&mut self, width: u32) -> ImageResult<u16> {
        while self.count < width {
            while self.block.is_empty() {
                let (len, rest) = unwrap![ok? split(self.rest, 1)];
                is! { len[0] == 0, fail!(InvalidDataLength) }
                (self.block, self.rest) = unwrap![ok? split(rest, len[0] as usize)];
            }
            self.bits |= (self.block[0] as u32) << self.count;
            self.block = slice![self.block, 1, ..];
            self.count += 8;
        }
        let code = self.bits & ((1 << width) - 1);
        self.bits >>= width;
        self.count -= width;
        Ok(code as u16)
    }
}

/// The starting row and the row step of each interlacing pass.
const PASSES: [(usize, usize); 4] = [(0, 8), (4, 8), (2, 4), (1, 2)];

/// Draws the pixels of a frame, in the order they're stored.
struct Painter<'a> {
    frame: GifFrame,
    palette: &'a [[u8; 3]],
    /// The size of the screen.
    screen: (usize, usize),
    /// The next pixel of the frame.
    x: usize,
    y: usize,
    /// The current interlacing pass, or 4 if it isn't interlaced.
    pass: usize,
}

impl Painter<'_> {
    const fn put(&mut self, canvas: &mut [u8], index: u8) -> ImageResult<()> {
        is! { index as usize >= self.palette.len(), return Err(InvalidPixel) }
        let (width, height) = (self.frame.width as usize, self.frame.height as usize);
        let (x, y) = (self.frame.left as usize + self.x, self.frame.top as usize + self.y);
        let transparent = match self.frame.transparent {
            Some(transparent) => transparent == index,
            None => false,
        };
        // the parts outside the screen are dropped
        if !transparent && x < self.screen.0 && y < self.screen.1 {
            let at = (y * self.screen.0 + x) * 4;
            let [r, g, b] = self.palette[index as usize];
            (canvas[at], canvas[at + 1], canvas[at + 2], canvas[at + 3]) = (r, g, b, 255);
        }
        self.x += 1;
        if self.x == width {
            self.x = 0;
            if self.pass == 4 {
                self.y += 1;
            } else {
                self.y += PASSES[self.pass].1;
                while self.y >= height && self.pass < 3 {
                    self.pass += 1;
                    self.y = PASSES[self.pass].0;
                }
            }
        }
        Ok(())
    }
}

/// The most codes of 12 bits.
const CODES: usize = 4096;

/// Decompresses a frame and draws it over the canvas.
pub(super) const fn draw(
    image: &Image,
    screen: (usize, usize),
    canvas: &mut [u8],
) -> ImageResult<()> {
    let min = image.data[0] as u32;
    is! { min < 2 || min > 8, fail!(InvalidCode) }
    let mut codes = Codes {
        block: &[],
        rest: slice![image.data, 1, ..],
        bits: 0,
        count: 0,
    };
    let mut painter = Painter {
        frame: image.frame,
        palette: image.palette,
        screen,
        x: 0,
        y: 0,
        pass: is![image.interlaced, 0, 4],
    };
    let mut left = image.frame.width as usize * image.frame.height as usize;

    // Each entry is a string: the code of all but its last byte in the low 12 bits,
    // then its length in 12 bits, and that last byte in the high 8.
    let mut table = [0_u32; CODES];
    let mut string = [0; CODES];
    let (clear, end) = (1_u16 << min, (1_u16 << min) + 1);
    whilst! { i in 0..clear as usize; { table[i] = (1 << 12) | ((i as u32) << 24); }}

    let (mut width, mut next) = (min + 1, clear as usize + 2);
    let (mut previous, mut first): (Option<u16>, u8) = (None, 0);
    while left > 0 {
        let code = unwrap![ok? codes.next(width)];
        if code == clear {
            (width, next, previous) = (min + 1, clear as usize + 2, None);
            continue;
        }
        is! { code == end, fail!(InvalidDataLength) }
        let code_at = code as usize;
        let valid = match previous {
            None => code < clear,
            Some(_) => code_at <= next && code_at < CODES,
        };
        is! { !valid, fail!(InvalidCode) }
        // a new string: the previous one and the first byte of this one
        let mut added = false;
        if let Some(previous) = previous {
            if code_at == next {
                // which is this one, starting as the previous
                let len = ((table[previous as usize] >> 12) & 0xFFF) + 1;
                table[next] = previous as u32 | (len << 12) | ((first as u32) << 24);
                added = true;
            }
        }
        // write the string from its end
        let len = ((table[code_at] >> 12) & 0xFFF) as usize;
        let (mut at, mut entry) = (len, code_at);
        while at > 0 {
            at -= 1;
            string[at] = (table[entry] >> 24) as u8;
            entry = (table[entry] & 0xFFF) as usize;
        }
        first = string[0];
        if let Some(previous) = previous {
            if next < CODES {
                if !added {
                    let len = ((table[previous as usize] >> 12) & 0xFFF) + 1;
                    table[next] = previous as u32 | (len << 12) | ((first as u32) << 24);
                }
                next += 1;
                is! { next == 1 << width && width < 12, width += 1 }
            }
        }
        previous = Some(code);

        let count = is![len < left, len, left];
        whilst! { i in 0..count; { unwrap![ok? painter.put(canvas, string[i])]; }}
        left -= count;
    }
    Ok(())
}
