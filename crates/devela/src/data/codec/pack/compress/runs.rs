//
//! Run-length encoding of bytes.
//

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
}

impl Iterator for ByteRuns<'_> {
    type Item = (u8, u8);

    fn next(&mut self) -> Option<Self::Item> {
        let &byte = self.0.first()?;
        let mut len = 1_u8;
        while len < u8::MAX && self.0.get(len as usize) == Some(&byte) {
            len += 1;
        }
        self.0 = &self.0[len as usize..];
        Some((len, byte))
    }
}

#[test]
fn split_long_runs() {
    assert!(ByteRuns::new(b"").next().is_none());
    assert!(ByteRuns::new(&[8; 256]).eq([(255, 8), (1, 8)]));
    assert!(ByteRuns::new(b"abba").eq([(1, b'a'), (2, b'b'), (1, b'a')]));
}
