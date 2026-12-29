//
//! Encoding of stored and fixed Huffman blocks.
//

use super::_tables::*;
use crate::{Deflate, is, slice, unwrap, whilst, write_at};

/// Writes bits into a slice, starting by the least significant bit of each byte.
struct BitWriter<'o> {
    output: &'o mut [u8],
    len: usize,
    bits: u32,
    count: u32,
}

impl BitWriter<'_> {
    /// Appends the `count` low bits of `value`, up to 16.
    const fn put(&mut self, value: u16, count: u8) -> Option<()> {
        self.bits |= (value as u32) << self.count;
        self.count += count as u32;
        while self.count >= 8 {
            is! { self.len == self.output.len(), return None }
            self.output[self.len] = self.bits as u8;
            self.len += 1;
            self.bits >>= 8;
            self.count -= 8;
        }
        Some(())
    }

    /// Appends a Huffman code, which is packed starting by its most significant bit.
    const fn put_code(&mut self, code: u16, len: u8) -> Option<()> {
        self.put(code.reverse_bits() >> (16 - len), len)
    }

    /// Appends a literal or length symbol with its fixed code (§3.2.6).
    const fn put_symbol(&mut self, symbol: u16) -> Option<()> {
        match symbol {
            0..=143 => self.put_code(0x30 + symbol, 8),
            144..=255 => self.put_code(0x190 + (symbol - 144), 9),
            256..=279 => self.put_code(symbol - 256, 7),
            _ => self.put_code(0xC0 + (symbol - 280), 8),
        }
    }

    /// Appends a repetition of `length` bytes found `distance` bytes behind.
    const fn put_match(&mut self, length: u16, distance: u16) -> Option<()> {
        let mut i = LENGTH_BASE.len() - 1;
        while LENGTH_BASE[i] > length {
            i -= 1;
        }
        unwrap![some? self.put_symbol(END + 1 + i as u16)];
        unwrap![some? self.put(length - LENGTH_BASE[i], LENGTH_EXTRA[i])];

        let mut d = DISTANCE_BASE.len() - 1;
        while DISTANCE_BASE[d] > distance {
            d -= 1;
        }
        unwrap![some? self.put_code(d as u16, 5)];
        self.put(distance - DISTANCE_BASE[d], DISTANCE_EXTRA[d])
    }

    /// Pads the last byte and returns the length written.
    const fn finish(mut self) -> Option<usize> {
        if self.count > 0 {
            unwrap![some? self.put(0, (8 - self.count) as u8)];
        }
        Some(self.len)
    }
}

/// Returns the longest repetition at `at`, as (length, distance).
const fn longest_match(input: &[u8], at: usize, distances: &[u16]) -> (u16, u16) {
    let rest = input.len() - at;
    let max = is![rest < MAX_MATCH, rest, MAX_MATCH];
    let (mut best_len, mut best_distance) = (0, 0);
    whilst! { i in 0..distances.len(); {
        let distance = distances[i];
        let back = distance as usize;
        if back != 0 && back <= at && distance <= Deflate::MAX_DISTANCE {
            // A repetition may overlap the bytes it produces.
            let mut len = 0;
            while len < max && input[at - back + len] == input[at + len] {
                len += 1;
            }
            if len > best_len {
                (best_len, best_distance) = (len, distance);
                is! { len == max, break }
            }
        }
    }}
    (best_len as u16, best_distance)
}

/// Encodes `input` as one final block with fixed codes, if it fits in `output`.
pub(super) const fn fixed_block(
    input: &[u8],
    output: &mut [u8],
    distances: &[u16],
) -> Option<usize> {
    let mut writer = BitWriter { output, len: 0, bits: 0, count: 0 };
    // BFINAL = 1, BTYPE = 01
    unwrap![some? writer.put(0b011, 3)];
    let mut at = 0;
    while at < input.len() {
        let (length, distance) = longest_match(input, at, distances);
        if length as usize >= MIN_MATCH {
            unwrap![some? writer.put_match(length, distance)];
            at += length as usize;
        } else {
            unwrap![some? writer.put_symbol(input[at] as u16)];
            at += 1;
        }
    }
    unwrap![some? writer.put_symbol(END)];
    writer.finish()
}

/// Encodes `input` as stored blocks, returning the length written.
///
/// `output` must hold at least [`Deflate::max_encoded_len`] bytes.
pub(super) const fn stored_blocks(input: &[u8], output: &mut [u8]) -> usize {
    let (mut rest, mut len) = (input, 0);
    loop {
        let size = is![rest.len() < u16::MAX as usize, rest.len(), u16::MAX as usize];
        let (block, tail) = rest.split_at(size);
        // BFINAL, BTYPE = 00, and padding up to the byte boundary.
        let [s0, s1] = (size as u16).to_le_bytes();
        let [n0, n1] = (!(size as u16)).to_le_bytes();
        write_at![output, len, tail.is_empty() as u8, s0, s1, n0, n1];
        len += 5;
        slice![mut output, len, ..len + size].copy_from_slice(block);
        len += size;
        is! { tail.is_empty(), return len }
        rest = tail;
    }
}
