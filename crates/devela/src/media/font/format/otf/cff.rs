//
//! Decoding the tables inside `CFF `, the Compact Font Format.
//
// <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf>

use super::define::{slice_at, u16_at};
use crate::{FontGlyphId, OtfError, OtfTag, is, whilst};

/* operators of the dictionaries, the two-byte ones after `12` */

const CHARSTRINGS: u16 = 17;
const PRIVATE: u16 = 18;
const SUBRS: u16 = 19;
const CHARSTRING_TYPE: u16 = 0x0C06;
const ROS: u16 = 0x0C1E;
const FD_ARRAY: u16 = 0x0C24;
const FD_SELECT: u16 = 0x0C25;

const BAD: OtfError = OtfError::BadTable(OtfTag::CFF);

/// An INDEX: an array of byte strings.
#[derive(Clone, Copy, Debug)]
pub(super) struct Index<'a> {
    /// The offsets of the strings, and after them the strings.
    bytes: &'a [u8],
    count: u16,
    offset_size: u8,
}

impl<'a> Index<'a> {
    pub(super) const EMPTY: Self = Self { bytes: &[], count: 0, offset_size: 1 };

    /// Reads the index at the start of `bytes`, returning also what follows it.
    const fn read(bytes: &'a [u8]) -> Option<(Self, &'a [u8])> {
        let Some(count) = u16_at(bytes, 0) else { return None };
        // an empty one is just its count
        if count == 0 {
            let (_, rest) = bytes.split_at(2);
            return Some((Self::EMPTY, rest));
        }
        is! { bytes.len() < 3, return None }
        let offset_size = bytes[2];
        is! { offset_size < 1 || offset_size > 4, return None }
        let (_, body) = bytes.split_at(3);
        let offsets = (count as u64 + 1) * offset_size as u64;
        is! { offsets > body.len() as u64, return None }
        let mut index = Self { bytes: body, count, offset_size };
        // offsets count from the byte before the strings
        let end = offsets + index.offset(count) as u64;
        is! { end == offsets || end - 1 > body.len() as u64, return None }
        let (bytes, rest) = body.split_at((end - 1) as usize);
        index.bytes = bytes;
        Some((index, rest))
    }

    /// Reads the index that starts `offset` bytes into `table`.
    const fn at(table: &'a [u8], offset: i32) -> Option<Self> {
        let Some(bytes) = from(table, offset) else { return None };
        match Self::read(bytes) {
            Some((index, _)) => Some(index),
            None => None,
        }
    }

    pub(super) const fn count(&self) -> u16 {
        self.count
    }

    /// Returns the string at `i`.
    pub(super) const fn get(&self, i: u16) -> Option<&'a [u8]> {
        is! { i >= self.count, return None }
        let (start, end) = (self.offset(i), self.offset(i + 1));
        is! { start == 0 || start > end, return None }
        let strings = (self.count as u64 + 1) * self.offset_size as u64;
        let at = strings + start as u64 - 1;
        is! { at > u32::MAX as u64, return None }
        slice_at(self.bytes, at as u32, end - start)
    }

    /// Returns the offset at `i`, which is at most `count`.
    const fn offset(&self, i: u16) -> u32 {
        let size = self.offset_size as usize;
        let mut value = 0;
        whilst! { k in 0..size; {
            value = (value << 8) | self.bytes[i as usize * size + k] as u32;
        }}
        value
    }
}

/// Returns what starts `offset` bytes into `table`.
const fn from(table: &[u8], offset: i32) -> Option<&[u8]> {
    is! { offset < 0 || offset as u64 > table.len() as u64, return None }
    let (_, rest) = table.split_at(offset as usize);
    Some(rest)
}

/// Looks for `operator` in a dictionary, returning the last two of its operands.
///
/// The outer `Option` is `None` if the dictionary is damaged.
/// Real numbers, which we have no use for, count as `0`.
const fn lookup(mut dict: &[u8], operator: u16) -> Option<Option<[i32; 2]>> {
    let mut operands = [0, 0];
    while let Some((&first, mut rest)) = dict.split_first() {
        let value = match first {
            0..=21 => {
                let mut found = first as u16;
                if first == 12 {
                    let Some((&second, after)) = rest.split_first() else { return None };
                    (found, rest) = (0x0C00 | second as u16, after);
                }
                is! { found == operator, return Some(Some(operands)) }
                (operands, dict) = ([0, 0], rest);
                continue;
            }
            28 => {
                let [a, b, ref after @ ..] = *rest else { return None };
                rest = after;
                i16::from_be_bytes([a, b]) as i32
            }
            29 => {
                let [a, b, c, d, ref after @ ..] = *rest else { return None };
                rest = after;
                i32::from_be_bytes([a, b, c, d])
            }
            30 => {
                // digits in nibbles, until one of them is `0xF`
                loop {
                    let Some((&byte, after)) = rest.split_first() else { return None };
                    rest = after;
                    is! { byte >> 4 == 0xF || byte & 0xF == 0xF, break }
                }
                0
            }
            32..=246 => first as i32 - 139,
            247..=254 => {
                let Some((&second, after)) = rest.split_first() else { return None };
                rest = after;
                match first {
                    247..=250 => (first as i32 - 247) * 256 + second as i32 + 108,
                    _ => -(first as i32 - 251) * 256 - second as i32 - 108,
                }
            }
            _ => return None,
        };
        (operands, dict) = ([operands[1], value], rest);
    }
    Some(None)
}

/// Returns the local subroutines that a font dictionary points to.
const fn local_subrs<'a>(table: &'a [u8], dict: &[u8]) -> Option<Index<'a>> {
    let Some(private) = lookup(dict, PRIVATE) else { return None };
    let Some([size, offset]) = private else { return Some(Index::EMPTY) };
    let Some(bytes) = from(table, offset) else { return None };
    is! { size < 0 || size as u64 > bytes.len() as u64, return None }
    let (private, _) = bytes.split_at(size as usize);
    let Some(subrs) = lookup(private, SUBRS) else { return None };
    // the offset counts from the private dictionary
    match subrs {
        Some([_, relative]) => Index::at(bytes, relative),
        None => Some(Index::EMPTY),
    }
}

/// Which local subroutines each glyph uses.
#[derive(Clone, Copy, Debug)]
enum Fonts<'a> {
    /// All the same ones.
    One(Index<'a>),
    /// In a CID-keyed font, those of the font dictionary chosen for the glyph.
    Cid { array: Index<'a>, select: &'a [u8] },
}

/// The parts of a `CFF ` table that draw the glyphs.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cff<'a> {
    table: &'a [u8],
    charstrings: Index<'a>,
    pub(super) global_subrs: Index<'a>,
    fonts: Fonts<'a>,
}

impl<'a> Cff<'a> {
    /// Reads the first font of `table`, which must have `glyphs` of them.
    pub(super) const fn parse(table: &'a [u8], glyphs: u16) -> Result<Self, OtfError> {
        is! { table.len() < 4, return Err(BAD) }
        is! { table[0] != 1, return Err(OtfError::Unsupported) }
        let Some(bytes) = from(table, table[2] as i32) else { return Err(BAD) };
        // names, top dictionaries, strings, global subroutines
        let Some((_, bytes)) = Index::read(bytes) else { return Err(BAD) };
        let Some((tops, bytes)) = Index::read(bytes) else { return Err(BAD) };
        let Some((_, bytes)) = Index::read(bytes) else { return Err(BAD) };
        let Some((global_subrs, _)) = Index::read(bytes) else { return Err(BAD) };
        let Some(top) = tops.get(0) else { return Err(BAD) };

        match lookup(top, CHARSTRING_TYPE) {
            Some(None | Some([_, 2])) => {}
            Some(_) => return Err(OtfError::Unsupported),
            None => return Err(BAD),
        }
        let Some(Some([_, offset])) = lookup(top, CHARSTRINGS) else { return Err(BAD) };
        let Some(charstrings) = Index::at(table, offset) else { return Err(BAD) };
        is! { charstrings.count < glyphs, return Err(BAD) }

        let fonts = match lookup(top, ROS) {
            Some(Some(_)) => {
                let Some(Some([_, array])) = lookup(top, FD_ARRAY) else { return Err(BAD) };
                let Some(Some([_, select])) = lookup(top, FD_SELECT) else { return Err(BAD) };
                let (Some(array), Some(select)) = (Index::at(table, array), from(table, select))
                else {
                    return Err(BAD);
                };
                Fonts::Cid { array, select }
            }
            Some(None) => match local_subrs(table, top) {
                Some(subrs) => Fonts::One(subrs),
                None => return Err(BAD),
            },
            None => return Err(BAD),
        };
        Ok(Self { table, charstrings, global_subrs, fonts })
    }

    /// Returns the program that draws a glyph.
    pub(super) const fn charstring(&self, glyph: FontGlyphId) -> Option<&'a [u8]> {
        self.charstrings.get(glyph.get())
    }

    /// Returns the local subroutines of a glyph.
    pub(super) const fn subrs(&self, glyph: FontGlyphId) -> Option<Index<'a>> {
        match self.fonts {
            Fonts::One(subrs) => Some(subrs),
            Fonts::Cid { array, select } => {
                let Some(font) = select_font(select, glyph.get()) else { return None };
                let Some(dict) = array.get(font as u16) else { return None };
                local_subrs(self.table, dict)
            }
        }
    }
}

/// Returns the font dictionary that an `FDSelect` table gives to `glyph`.
const fn select_font(select: &[u8], glyph: u16) -> Option<u8> {
    let Some((&format, rest)) = select.split_first() else { return None };
    match format {
        // one for each glyph
        0 => is![(glyph as usize) < rest.len(), Some(rest[glyph as usize]), None],
        // ranges of glyphs: the first of each, its font, and where the last ends
        3 => {
            let Some(ranges) = u16_at(rest, 0) else { return None };
            whilst! { i in 0..ranges as usize; {
                let at = 2 + i * 3;
                let (Some(first), Some(next)) = (u16_at(rest, at), u16_at(rest, at + 3)) else {
                    return None;
                };
                is! { first <= glyph && glyph < next, return Some(rest[at + 2]) }
            }}
            None
        }
        _ => None,
    }
}
