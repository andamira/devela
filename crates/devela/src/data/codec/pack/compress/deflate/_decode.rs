//
//! Decoding of stored, fixed and dynamic blocks.
//

use super::_tables::*;
use crate::{DeflateError as E, is, slice, unwrap, whilst};

// Codes up to these lengths are decoded with a single lookup, the longer ones
// bit by bit. Each table takes 2 bytes for each value of its bits, so 16-bit
// targets go without them, to save their scarce RAM.
const LITERAL_BITS: usize = if cfg!(target_pointer_width = "16") { 0 } else { 9 };
const DISTANCE_BITS: usize = if cfg!(target_pointer_width = "16") { 0 } else { 6 };

/// The code for literals and lengths.
type Literals = Huffman<288, { 1 << LITERAL_BITS }>;
/// The code for distances.
type Distances = Huffman<32, { 1 << DISTANCE_BITS }>;
/// The code for the lengths of the other two, too little used to need a table.
type Meta = Huffman<19, 1>;

/// Reads bits from a slice, starting by the least significant bit of each byte.
///
/// The input can continue in chunks framed as those of PNG: the length of the data
/// in 4 big-endian bytes, a tag of 4 bytes, the data, and 4 bytes of checksum.
pub(in crate::data::codec::pack::compress) struct BitReader<'i> {
    /// The current run of contiguous bytes.
    input: &'i [u8],
    /// The next byte to load.
    pos: usize,
    /// The bytes loaded and not yet taken, the next bit being the least significant.
    bits: u32,
    count: u32,
    /// What follows, starting at the next chunk.
    rest: &'i [u8],
    /// The tag of the chunks the input continues in.
    tag: [u8; 4],
}

impl<'i> BitReader<'i> {
    /// Reads from a single slice.
    pub(super) const fn new(input: &'i [u8]) -> Self {
        Self {
            input,
            pos: 0,
            bits: 0,
            count: 0,
            rest: &[],
            tag: [0; 4],
        }
    }

    /// Reads from the data of a chunk, and then from those with the same `tag`
    /// that follow it at the start of `rest`.
    #[cfg(feature = "png")]
    pub(in crate::data::codec::pack::compress) const fn chunked(
        data: &'i [u8],
        rest: &'i [u8],
        tag: [u8; 4],
    ) -> Self {
        Self { input: data, pos: 0, bits: 0, count: 0, rest, tag }
    }

    /// Moves to the data of the next chunk, returning `false` if there is none.
    const fn next_chunk(&mut self) -> bool {
        let rest = self.rest;
        is! { rest.len() < 12, return false }
        let len = u32::from_be_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
        let [a, b, c, d] = self.tag;
        is! { rest[4] != a || rest[5] != b || rest[6] != c || rest[7] != d, return false }
        is! { len > rest.len() - 12, return false }
        self.input = slice![rest, 8, ..8 + len];
        self.rest = slice![rest, 12 + len, ..];
        self.pos = 0;
        true
    }

    /// Ensures there's at least one byte left to load in the current run.
    const fn fill(&mut self) -> Result<(), E> {
        while self.pos == self.input.len() {
            is! { !self.next_chunk(), return Err(E::UnexpectedEnd) }
        }
        Ok(())
    }

    /// Returns `true` if there are no more bytes to take, after aligning.
    #[cfg(feature = "png")]
    pub(in crate::data::codec::pack::compress) const fn is_at_end(&mut self) -> bool {
        self.count == 0 && self.fill().is_err()
    }

    /// Loads bytes ahead while they fit and there are more.
    const fn refill(&mut self) {
        while self.count <= 24 {
            while self.pos == self.input.len() {
                is! { !self.next_chunk(), return }
            }
            self.bits |= (self.input[self.pos] as u32) << self.count;
            self.pos += 1;
            self.count += 8;
        }
    }

    /// Drops the next `count` bits, which must be loaded.
    const fn consume(&mut self, count: u32) {
        self.bits >>= count;
        self.count -= count;
    }

    /// The number of bytes taken from the current run, even if only in part.
    const fn taken(&self) -> usize {
        self.pos - self.count as usize / 8
    }

    /// Takes the next `count` bits, up to 16.
    pub(in crate::data::codec::pack::compress) const fn take(
        &mut self,
        count: u8,
    ) -> Result<u16, E> {
        while self.count < count as u32 {
            is! { self.pos == self.input.len(), unwrap![ok? self.fill()] }
            self.bits |= (self.input[self.pos] as u32) << self.count;
            self.pos += 1;
            self.count += 8;
        }
        let value = self.bits & ((1 << count) - 1);
        self.consume(count as u32);
        Ok(value as u16)
    }

    /// Discards the bits left in the last byte read.
    pub(in crate::data::codec::pack::compress) const fn align(&mut self) {
        self.consume(self.count % 8);
    }
}

/// A canonical Huffman code for up to `N` symbols, with a lookup table of `T` entries.
struct Huffman<const N: usize, const T: usize> {
    /// Indexed by the next bits of the input. Each entry is the symbol of the code
    /// they start with, shifted by 4, and the length of that code. It's 0 if
    /// the code is longer than the bits of the index.
    table: [u16; T],
    /// Number of codes of each length. Index 0 counts the unused symbols.
    counts: [u16; 16],
    /// The used symbols, ordered by their codes.
    symbols: [u16; N],
}

impl<const N: usize, const T: usize> Huffman<N, T> {
    /// The number of bits that index the table, whose length is a power of two.
    const BITS: u32 = T.trailing_zeros();

    /// Builds the code from the length of each symbol's code, from 0 to 15.
    ///
    /// Returns `None` if the lengths ask for more codes than there are,
    /// or leave some unused. The latter is allowed if `may_be_sparse`
    /// and there's no code at all, or a single one of length 1.
    const fn new(lengths: &[u8], may_be_sparse: bool) -> Option<Self> {
        let mut counts = [0; 16];
        whilst! { i in 0..lengths.len(); { counts[lengths[i] as usize] += 1; }}

        let mut unused: i32 = 1;
        whilst! { len in 1..16; {
            unused = (unused << 1) - counts[len] as i32;
            is! { unused < 0, return None }
        }}
        let used = lengths.len() - counts[0] as usize;
        if unused > 0 && !(may_be_sparse && used <= 1 && used == counts[1] as usize) {
            return None;
        }

        // where the symbols of each length start
        let mut next = [0; 16];
        whilst! { len in 1..15; { next[len + 1] = next[len] + counts[len]; }}
        let mut symbols = [0; N];
        whilst! { symbol in 0..lengths.len(); {
            let len = lengths[symbol] as usize;
            if len != 0 {
                symbols[next[len] as usize] = symbol as u16;
                next[len] += 1;
            }
        }}

        // The codes of each length are consecutive, and are read from the most
        // significant bit, so each one fills all the entries ending with it reversed.
        let mut table = [0; T];
        let (mut code, mut index) = (0_u32, 0);
        whilst! { len in 1..=Self::BITS as usize; {
            whilst! { _n in 0..counts[len]; {
                let mut at = (code.reverse_bits() >> (32 - len)) as usize;
                let entry = symbols[index] << 4 | len as u16;
                while at < T {
                    table[at] = entry;
                    at += 1 << len;
                }
                code += 1;
                index += 1;
            }}
            code <<= 1;
        }}
        Some(Self { table, counts, symbols })
    }

    /// Reads one code and returns its symbol.
    const fn decode(&self, reader: &mut BitReader) -> Result<u16, E> {
        is! { reader.count < Self::BITS, reader.refill() }
        let entry = self.table[reader.bits as usize & (T - 1)];
        let len = (entry & 15) as u32;
        // near the end of the input there may be less bits than the index takes
        if len != 0 && len <= reader.count {
            reader.consume(len);
            return Ok(entry >> 4);
        }
        // the code read so far, and the first code and symbol index of its length
        let (mut code, mut first, mut index) = (0, 0, 0);
        whilst! { len in 1..16; {
            code |= unwrap![ok? reader.take(1)] as u32;
            let count = self.counts[len] as u32;
            if code < first + count {
                return Ok(self.symbols[(index + code - first) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }}
        Err(E::InvalidSymbol)
    }
}

/* fixed codes (§3.2.6) */

const FIXED_LITERALS: Literals = {
    let mut lengths = [8; 288];
    whilst! { i in 144..256; { lengths[i] = 9; }}
    whilst! { i in 256..280; { lengths[i] = 7; }}
    Huffman::new(&lengths, false).unwrap()
};
// all 32 codes of 5 bits, although the last two are reserved
const FIXED_DISTANCES: Distances = Huffman::new(&[5; 32], false).unwrap();

/* blocks */

/// Copies the contents of a stored block.
const fn stored(reader: &mut BitReader, output: &mut [u8], at: &mut usize) -> Result<(), E> {
    reader.align();
    let size = unwrap![ok? reader.take(16)];
    let check = unwrap![ok? reader.take(16)];
    is! { size != !check, return Err(E::InvalidStoredLength) }
    let mut size = size as usize;
    // without more chunks to come, the whole block must be there
    is! { reader.rest.is_empty() && size > reader.input.len() - reader.taken(),
    return Err(E::UnexpectedEnd) }
    is! { size > output.len() - *at, return Err(E::NotEnoughSpace) }
    // first the bytes already loaded
    while reader.count >= 8 && size > 0 {
        output[*at] = unwrap![ok? reader.take(8)] as u8;
        *at += 1;
        size -= 1;
    }
    while size > 0 {
        unwrap![ok? reader.fill()];
        let left = reader.input.len() - reader.pos;
        let count = is![size < left, size, left];
        let part = slice![reader.input, reader.pos, ..reader.pos + count];
        slice![mut output, *at, ..*at + count].copy_from_slice(part);
        reader.pos += count;
        *at += count;
        size -= count;
    }
    Ok(())
}

/// Writes at `at` the `length` bytes found `distance` bytes behind.
///
/// The two may overlap, repeating the bytes in between.
const fn repeat(output: &mut [u8], at: usize, distance: usize, length: usize) {
    let (start, end, mut at) = (at - distance, at + length, at);
    while at < end {
        // copy all that's already repeated, which doubles it for the next pass
        let count = is![at - start < end - at, at - start, end - at];
        let (done, rest) = output.split_at_mut(at);
        slice![mut rest, ..count].copy_from_slice(slice![done, start, ..start + count]);
        at += count;
    }
}

/// Decodes the symbols of a compressed block, up to the one that ends it.
const fn compressed(
    reader: &mut BitReader,
    output: &mut [u8],
    at: &mut usize,
    literals: &Literals,
    distances: &Distances,
) -> Result<(), E> {
    loop {
        let symbol = unwrap![ok? literals.decode(reader)];
        if symbol < END {
            is! { *at == output.len(), return Err(E::NotEnoughSpace) }
            output[*at] = symbol as u8;
            *at += 1;
        } else if symbol == END {
            return Ok(());
        } else {
            let l = (symbol - END - 1) as usize;
            is! { l >= LENGTH_BASE.len(), return Err(E::InvalidSymbol) }
            let length = LENGTH_BASE[l] + unwrap![ok? reader.take(LENGTH_EXTRA[l])];

            let d = unwrap![ok? distances.decode(reader)] as usize;
            is! { d >= DISTANCE_BASE.len(), return Err(E::InvalidSymbol) }
            let distance = DISTANCE_BASE[d] + unwrap![ok? reader.take(DISTANCE_EXTRA[d])];

            let (length, distance) = (length as usize, distance as usize);
            is! { distance > *at, return Err(E::InvalidDistance) }
            is! { length > output.len() - *at, return Err(E::NotEnoughSpace) }
            // byte by byte, since a repetition may overlap the bytes it produces
            repeat(output, *at, distance, length);
            *at += length;
        }
    }
}

/// Reads the codes of a dynamic block (§3.2.7), and decodes it.
const fn dynamic(reader: &mut BitReader, output: &mut [u8], at: &mut usize) -> Result<(), E> {
    /// The order in which the lengths of the code length code are stored.
    const ORDER: [u8; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

    let literal_count = unwrap![ok? reader.take(5)] as usize + 257;
    let distance_count = unwrap![ok? reader.take(5)] as usize + 1;
    let meta_count = unwrap![ok? reader.take(4)] as usize + 4;
    is! { literal_count > 286 || distance_count > 30, return Err(E::InvalidCodeLengths) }

    // the code used to compress the code lengths
    let mut meta_lengths = [0; 19];
    whilst! { i in 0..meta_count; {
        meta_lengths[ORDER[i] as usize] = unwrap![ok? reader.take(3)] as u8;
    }}
    let Some(meta) = Meta::new(&meta_lengths, false) else {
        return Err(E::InvalidCodeLengths);
    };

    // the lengths of both codes form a single sequence
    let total = literal_count + distance_count;
    let mut lengths = [0; 286 + 30];
    let mut i = 0;
    while i < total {
        let symbol = unwrap![ok? meta.decode(reader)];
        let (length, repeat) = match symbol {
            0..=15 => (symbol as u8, 1),
            16 => {
                is! { i == 0, return Err(E::InvalidCodeLengths) }
                (lengths[i - 1], 3 + unwrap![ok? reader.take(2)])
            }
            17 => (0, 3 + unwrap![ok? reader.take(3)]),
            _ => (0, 11 + unwrap![ok? reader.take(7)]),
        };
        is! { repeat as usize > total - i, return Err(E::InvalidCodeLengths) }
        whilst! { _n in 0..repeat; { lengths[i] = length; i += 1; }}
    }
    // the block must be able to end
    is! { lengths[END as usize] == 0, return Err(E::InvalidCodeLengths) }

    let literals = Literals::new(slice![&lengths, ..literal_count], true);
    let distances = Distances::new(slice![&lengths, literal_count, ..total], true);
    match (literals, distances) {
        (Some(literals), Some(distances)) => compressed(reader, output, at, &literals, &distances),
        _ => Err(E::InvalidCodeLengths),
    }
}

/// Decodes all the blocks of a stream, returning the number of bytes written.
pub(in crate::data::codec::pack::compress) const fn inflate_blocks(
    reader: &mut BitReader,
    output: &mut [u8],
) -> Result<usize, E> {
    let mut at = 0;
    loop {
        let is_final = unwrap![ok? reader.take(1)] == 1;
        unwrap![ok? match unwrap![ok? reader.take(2)] {
            0 => stored(reader, output, &mut at),
            1 => compressed(reader, output, &mut at, &FIXED_LITERALS, &FIXED_DISTANCES),
            2 => dynamic(reader, output, &mut at),
            _ => Err(E::InvalidBlockType),
        }];
        is! { is_final, return Ok(at) }
    }
}

/// Decodes the stream at the start of `input`, returning (bytes read, bytes written).
pub(super) const fn inflate(input: &[u8], output: &mut [u8]) -> Result<(usize, usize), E> {
    let mut reader = BitReader::new(input);
    let written = unwrap![ok? inflate_blocks(&mut reader, output)];
    Ok((reader.taken(), written))
}

#[cfg(test)]
mod _test {
    use super::*;

    /// Decodes with and without a table every input, for a code using all lengths.
    #[test]
    fn codes_longer_than_the_table() {
        let lengths: [u8; 16] = core::array::from_fn(|i| if i < 15 { i as u8 + 1 } else { 15 });
        let plain = Huffman::<16, 1>::new(&lengths, false).unwrap();
        let small = Huffman::<16, 16>::new(&lengths, false).unwrap();
        let large = Huffman::<16, 512>::new(&lengths, false).unwrap();
        let check = |bits: u16| {
            let input = bits.to_le_bytes();
            let mut readers =
                [BitReader::new(&input), BitReader::new(&input), BitReader::new(&input)];
            let symbol = plain.decode(&mut readers[0]);
            assert_eq![small.decode(&mut readers[1]), symbol];
            assert_eq![large.decode(&mut readers[2]), symbol];
            // the bits left
            let left = readers.map(|r| (r.taken() * 8 - (r.count % 8) as usize, r.count % 8));
            assert_eq![left[1], left[0]];
            assert_eq![left[2], left[0]];
        };
        if cfg!(miri) {
            // a code is some ones and a zero: try each length, with both fillings after it
            for ones in 0..=16 {
                let code = ((1_u32 << ones) - 1) as u16;
                check(code);
                check(code | (0xFFFF_u32 << (ones + 1)) as u16);
            }
        } else {
            (0..=u16::MAX).for_each(check);
        }
    }
}
