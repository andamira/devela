//
//! Run-length encoding of bytes.
//

use crate::is;

#[doc = crate::_tags!(codec)]
/// Consecutive runs as (nonzero length, byte), split at 255.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", struct ByteRuns),
    #[cfg(target_pointer_width = "32")]
    test_size_of(ByteRuns = 8|64; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(ByteRuns = 16|128; niche Option),
}]
/// Iteration is allocation-free. The caller chooses how to store each run.
#[derive(Clone, Debug)]
pub struct ByteRuns<'a>(&'a [u8]);

impl<'a> ByteRuns<'a> {
    /// Start at the first byte.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }

    /// Advances to the next run, including during constant evaluation.
    pub const fn next(&mut self) -> Option<(u8, u8)> {
        is! { self.0.is_empty(), return None }
        let byte = self.0[0];
        let mut len = 1_u8;
        while len < u8::MAX && (len as usize) < self.0.len() && self.0[len as usize] == byte {
            len += 1;
        }
        self.0 = self.0.split_at(len as usize).1;
        Some((len, byte))
    }
}
impl Iterator for ByteRuns<'_> {
    type Item = (u8, u8);
    fn next(&mut self) -> Option<Self::Item> {
        Self::next(self)
    }
}

#[test]
fn runs_at_compile_time() {
    const RUNS: [Option<(u8, u8)>; 3] = {
        let mut runs = ByteRuns::new(&[8; 256]);
        [runs.next(), runs.next(), runs.next()]
    };
    assert_eq!(RUNS, [Some((255, 8)), Some((1, 8)), None]);
}

#[test]
fn split_long_runs() {
    assert!(ByteRuns::new(b"").next().is_none());
    assert!(ByteRuns::new(&[8; 256]).eq([(255, 8), (1, 8)]));
    assert!(ByteRuns::new(b"abba").eq([(1, b'a'), (2, b'b'), (1, b'a')]));
}
