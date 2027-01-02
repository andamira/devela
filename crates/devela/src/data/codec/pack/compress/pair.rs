//
//! Byte-pair substitution with independently readable blocks.
//

#[cfg(all(feature = "alloc", not(target_pointer_width = "16")))]
use crate::Vec;
use crate::is;

#[doc = crate::_tags!(codec)]
/// A shared dictionary for small byte streams with a reserved upper alphabet.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", struct BytePair),
    test_size_of2(BytePair = 0 align 1),
}]
/// Bytes below `first` are literals. Code `first + i` expands to pair `i`,
/// whose two symbols must be literals or earlier codes. The dictionary and
/// block boundaries are external, so one block can be read in isolation.
#[derive(Clone, Copy, Debug)]
pub struct BytePair;

impl BytePair {
    /// Expand a block, returning the number of bytes written. Fails if a
    /// referenced pair is missing, cyclic or forward, or either buffer is too
    /// small. On failure the output may contain a partially decoded prefix.
    ///
    /// Each deferred right symbol needs one byte of scratch space.
    pub const fn expand(
        first: u8,
        pairs: &[[u8; 2]],
        block: &[u8],
        pending: &mut [u8],
        out: &mut [u8],
    ) -> Option<usize> {
        let (mut read, mut written, mut depth) = (0, 0, 0);
        while read < block.len() || depth != 0 {
            is! { written == out.len(), return None }
            let Some(byte) = Self::literal(first, pairs, block, pending, &mut read, &mut depth)
            else {
                return None;
            };
            out[written] = byte;
            written += 1;
        }
        Some(written)
    }

    /// Take a deferred right branch before reading the next code.
    const fn literal(
        first: u8,
        pairs: &[[u8; 2]],
        block: &[u8],
        pending: &mut [u8],
        read: &mut usize,
        depth: &mut usize,
    ) -> Option<u8> {
        let mut symbol = if *depth == 0 {
            *read += 1;
            block[*read - 1]
        } else {
            *depth -= 1;
            pending[*depth]
        };
        while symbol >= first {
            let i = (symbol - first) as usize;
            is! { i >= pairs.len() || *depth == pending.len(), return None }
            let [left, right] = pairs[i];
            is! { left >= symbol || right >= symbol, return None }
            pending[*depth] = right;
            *depth += 1;
            symbol = left;
        }
        Some(symbol)
    }

    /// Stream a block without an output buffer. The sink can stop expansion
    /// by returning `None`. Bound the output when accepting untrusted input.
    pub fn visit(
        first: u8,
        pairs: &[[u8; 2]],
        block: &[u8],
        pending: &mut [u8],
        mut emit: impl FnMut(u8) -> Option<()>,
    ) -> Option<usize> {
        let (mut read, mut written, mut depth) = (0, 0_usize, 0);
        while read < block.len() || depth != 0 {
            let byte = Self::literal(first, pairs, block, pending, &mut read, &mut depth)?;
            written = written.checked_add(1)?;
            emit(byte)?;
        }
        Some(written)
    }

    /// Replace the most frequent non-overlapping pair throughout the blocks,
    /// breaking ties by first occurrence. Stop when no pair saves space after
    /// its two dictionary bytes. Returns `None` without changes if any input
    /// byte is reserved. The host encoder uses a table of 65536 counters.
    #[cfg(all(feature = "alloc", not(target_pointer_width = "16")))]
    pub fn pack(first: u8, blocks: &mut [Vec<u8>]) -> Option<Vec<[u8; 2]>> {
        is! { blocks.iter().flatten().any(|&b| b >= first), return None }
        let mut pairs = Vec::new();
        let mut counts = Vec::new();
        counts.resize(1_usize << 16, 0_usize);
        for code in first..=u8::MAX {
            counts.fill(0);
            for block in blocks.iter() {
                let mut skip = false;
                for w in block.windows(2) {
                    if !skip || w[0] != w[1] {
                        counts[usize::from(u16::from_be_bytes([w[0], w[1]]))] += 1;
                    }
                    // Only identical symbols can overlap another identical pair.
                    skip = !skip && w[0] == w[1];
                }
            }
            let (mut best, mut pair) = (2, [0; 2]);
            for w in blocks.iter().flat_map(|b| b.windows(2)) {
                let count = counts[usize::from(u16::from_be_bytes([w[0], w[1]]))];
                if count > best {
                    best = count;
                    pair = [w[0], w[1]];
                }
            }
            is! { best == 2, break }
            pairs.push(pair);
            for block in blocks.iter_mut() {
                let (mut read, mut write) = (0, 0);
                while read < block.len() {
                    if block[read..].starts_with(&pair) {
                        block[write] = code;
                        read += 2;
                    } else {
                        block[write] = block[read];
                        read += 1;
                    }
                    write += 1;
                }
                block.truncate(write);
            }
        }
        Some(pairs)
    }
}

#[test]
fn bounded_expansion() {
    let dict = [*b"ab", [128, 128]];
    let mut out = [0; 4];
    assert_eq!(BytePair::expand(128, &dict, &[129], &mut [0; 2], &mut out), Some(4));
    assert_eq!(&out, b"abab");
    assert_eq!(BytePair::expand(128, &dict, &[129], &mut [0; 1], &mut out), None);
    assert_eq!(BytePair::expand(128, &dict, &[130], &mut [0; 2], &mut out), None);
    assert_eq!(BytePair::expand(128, &[[1, 128]], &[128], &mut [0; 2], &mut out), None);
    assert_eq!(BytePair::expand(128, &dict, &[129], &mut [0; 2], &mut out[..3]), None);
}

#[test]
#[cfg(all(feature = "alloc", not(target_pointer_width = "16")))]
fn shared_dictionary() {
    let mut blocks = [b"aaaaaa".to_vec(), b"abababab".to_vec()];
    let original = blocks.clone();
    let pairs = BytePair::pack(128, &mut blocks).unwrap();
    for (block, plain) in blocks.iter().zip(original) {
        let mut out = [0; 8];
        let n = BytePair::expand(128, &pairs, block, &mut [0; 8], &mut out).unwrap();
        assert_eq!(&out[..n], plain.as_slice());
    }
    assert!(BytePair::pack(128, &mut [[128].to_vec()]).is_none());
}

#[test]
fn expand_at_compile_time() {
    const TEXT: [u8; 4] = {
        let mut out = [0; 4];
        let len = BytePair::expand(128, &[*b"ab", [128, 128]], &[129], &mut [0; 2], &mut out);
        assert!(matches!(len, Some(4)));
        out
    };
    assert_eq!(&TEXT, b"abab");
}
