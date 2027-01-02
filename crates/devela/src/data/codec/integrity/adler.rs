//
//! Defines [`Adler32`].
//

use crate::{ConstInit, Hasher, lane, whilst};

lane! {
    #[derive(Clone, Copy)]
    struct Lane4 lanes(4); unsigned(u32);
}

#[doc = crate::_tags!(hash)]
/// Adler-32 checksum.
#[doc = crate::_doc_meta!{
    location("data/codec", struct Adler32),
    test_size_of2(Adler32 = {
        64: 4 align 2, 32: 4 align 2, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche !Option),
}]
/// A lightweight checksum consisting of two 16-bit accumulators (`a` and `b`)
/// updated modulo 65521, the largest prime below 2^16.
/// The final checksum packs `b` in the high 16 bits and `a` in the low 16 bits.
///
/// Adler-32 is **byte-order sensitive**: the checksum reflects the exact
/// sequence of input bytes. When used together with Rust's `Hash` trait,
/// results may differ between little-endian and big-endian targets unless
/// the input is serialized in a fixed byte order.
///
/// This type supports incremental updates via [`write_bytes`][Self::write_bytes],
/// making it suitable for checksumming streaming data.
///
/// For details, see <https://en.wikipedia.org/wiki/Adler-32>.
#[must_use]
#[derive(Debug, Copy, Clone)]
pub struct Adler32 {
    /// Running sum of bytes.
    a: u16,
    /// Running sum of all previous a values.
    b: u16,
}

#[rustfmt::skip]
impl ConstInit for Adler32 { const INIT: Self = Self::new(); }
#[rustfmt::skip]
impl Default for Adler32 { fn default() -> Self { Self::new() } }
#[rustfmt::skip]
impl Hasher for Adler32 {
    fn finish(&self) -> u64 { u64::from(self.checksum()) }
    fn write(&mut self, bytes: &[u8]) { self.write_bytes(bytes); }
}

/// Compile-time friendly API.
#[rustfmt::skip]
impl Adler32 {
    /* constructors */

    /// Creates a new Adler-32 state with the initial value `1`.
    ///
    /// This corresponds to the standard Adler-32 initial state `(a=1, b=0)`.
    pub const fn new() -> Self { Self { a: 1, b: 0 } }

    /// Builds a checksum state from a previously computed Adler-32 value.
    pub const fn from_checksum(sum: u32) -> Self {
        Adler32 { a: sum as u16, b: (sum >> 16) as u16 }
    }

    /* operations */

    /// Returns the current Adler-32 checksum as a packed `u32`.
    #[must_use]
    pub const fn checksum(&self) -> u32 {
        ((self.b as u32) << 16) | self.a as u32
    }
    /// Computes the Adler-32 checksum of a byte slice.
    ///
    /// This is a convenience wrapper that does not require
    /// constructing an [`Adler32`] value explicitly.
    #[must_use]
    pub const fn checksum_bytes(bytes: &[u8]) -> u32 {
        let mut new = Adler32::new();
        new.write_bytes(bytes);
        new.checksum()
    }
    /// Updates the checksum with the given bytes.
    ///
    /// This method may be called multiple times to checksum data streams.
    pub const fn write_bytes(&mut self, bytes: &[u8]) {
        self.update_chunked(bytes);
    }

    /* accelerated */

    /// Like [`checksum_bytes`][Self::checksum_bytes], but faster at runtime.
    #[must_use]
    pub fn checksum_bytes_accel(bytes: &[u8]) -> u32 {
        let mut new = Adler32::new();
        new.write_bytes_accel(bytes);
        new.checksum()
    }
    /// Like [`write_bytes`][Self::write_bytes], but faster at runtime.
    ///
    /// Uses AVX2 when the `unsafe_hint` feature is enabled and the CPU supports it.
    pub fn write_bytes_accel(&mut self, bytes: &[u8]) {
        let bytes = super::accel::adler32(&mut self.a, &mut self.b, bytes);
        self.write_bytes(bytes);
    }
    /// Internal Adler-32 update routine.
    ///
    /// Implements the standard Adler-32 update step:
    /// ```text
    /// a = (a + data[i]) mod 65521
    /// b = (b + a)        mod 65521
    /// ```
    /// using chunked reduction to avoid accumulator overflow.
    const fn update_chunked(&mut self, bytes: &[u8]) {
        const MOD: u32 = 65521;
        const INNER_CHUNK: usize = 4;
        // a fixed number of groups that the compiler can vectorize at any input length
        const WIDE_CHUNK: usize = 64 * INNER_CHUNK;
        // the most groups whose sums can't overflow a lane
        const OUTER_CHUNK: usize = 5552 * INNER_CHUNK;

        let (mut a, mut b) = (self.a as u32, self.b as u32);
        let mut rest = bytes;
        while rest.len() >= INNER_CHUNK {
            let whole = rest.len() - rest.len() % INNER_CHUNK;
            let len = if whole < OUTER_CHUNK { whole } else { OUTER_CHUNK };
            let (block, next) = rest.split_at(len);
            rest = next;

            // vectorized accumulation over 4-byte groups
            let mut a_vec = Lane4::<u32>([0; INNER_CHUNK]);
            let mut b_vec = a_vec;
            macro_rules! add_groups {
                ($bytes:expr) => {{
                    let (groups, _) = $bytes.as_chunks::<INNER_CHUNK>();
                    whilst! { i in 0..groups.len(); {
                        a_vec.add_assign_plain(Lane4::<u32>::from_byte_values(&groups[i]));
                        b_vec.add_assign_plain(a_vec);
                    }}
                }};
            }
            let (wide, narrow) = block.as_chunks::<WIDE_CHUNK>();
            whilst! { w in 0..wide.len(); { add_groups!(&wide[w]); }}
            add_groups!(narrow);
            // combine vector lanes into scalar a and b
            b += len as u32 * a;
            a_vec.rem_scalar_assign_plain(MOD);
            b_vec.rem_scalar_assign_plain(MOD);
            b_vec.mul_scalar_assign_plain(INNER_CHUNK as u32);
            b_vec.0[1] += MOD - a_vec.0[1];
            b_vec.0[2] += (MOD - a_vec.0[2]) * 2;
            b_vec.0[3] += (MOD - a_vec.0[3]) * 3;
            whilst! { i in 0..INNER_CHUNK; {
                a += a_vec.0[i];
                b += b_vec.0[i];
            }}
            a %= MOD;
            b %= MOD;
        }
        // final scalar remainder (bytes < 4)
        whilst! { i in 0..rest.len(); {
            a += rest[i] as u32;
            b += a;
        }}
        // reduce to 16-bit result
        self.a = (a % MOD) as u16;
        self.b = (b % MOD) as u16;
    }
}

#[cfg(test)]
#[rustfmt::skip]
mod _test {
    use crate::{Adler32, Hash};

    #[test]
    fn checksum_bytes() {
        assert_eq![0x00000001, Adler32::checksum_bytes(b"")];
        assert_eq![0x00620062, Adler32::checksum_bytes(b"a")];
        assert_eq![0x024D0127, Adler32::checksum_bytes(b"abc")];
        assert_eq![0x29750586, Adler32::checksum_bytes(b"message digest")];
        assert_eq![0x64A607E0, Adler32::checksum_bytes(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ")];
        assert_eq![0x11E60398, Adler32::checksum_bytes(b"Wikipedia")];
    }
    #[test]
    fn write_bytes() {
        let full = Adler32::checksum_bytes(b"HelloWorld");
        let mut st = Adler32::new();
        st.write_bytes(b"Hello");
        st.write_bytes(b"World");
        assert_eq!(full, st.checksum());
    }
    #[test]
    fn many_small_updates() {
        let input = b"abcdefghij1234567890";
        let mut a = Adler32::new();
        a.write_bytes(input);
        let full = a.checksum();
        let mut b = Adler32::new();
        for byte in input {
            b.write_bytes(&[*byte]);
        }
        assert_eq!(full, b.checksum());
    }
    #[test]
    fn matches_the_definition() {
        fn defined(sum: u32, bytes: &[u8]) -> u32 {
            let (mut a, mut b) = (u64::from(sum & 0xFFFF), u64::from(sum >> 16));
            for &byte in bytes {
                a = (a + u64::from(byte)) % 65521;
                b = (b + a) % 65521;
            }
            ((b % 65521) << 16 | (a % 65521)) as u32
        }
        // the largest sums, over lengths around the chunks and blocks
        // (under miri only short ones, since the outer chunks are only arithmetic)
        const MIRI_LENS: [usize; 8] = [0, 1, 3, 4, 5, 8, 33, 599];
        let data = [0xFF; if cfg!(miri) { 600 } else { 50_000 }];
        let lens = (0..600).chain([22_207, 22_208, 22_209, 22_464, 44_417, 50_000]);
        for len in lens.filter(|len| !cfg!(miri) || MIRI_LENS.contains(len)) {
            for sum in [1, 0xFFFF_FFFF] {
                let mut adler = Adler32::from_checksum(sum);
                adler.write_bytes(&data[..len]);
                assert_eq![adler.checksum(), defined(sum, &data[..len])];
            }
        }
    }
    #[test]
    fn accel_matches_const() {
        // under miri, only around the chunks of 32 bytes, and just past a block of 5536
        const MIRI_LENS: [usize; 8] = [0, 1, 31, 32, 33, 63, 95, 5569];
        // short lengths from every alignment, and long ones over several blocks
        let data: [u8; if cfg!(miri) { 5600 } else { 20_000 }] =
            core::array::from_fn(|i| (i * 151 + i / 251) as u8);
        for start in (0..32).step_by(if cfg!(miri) { 31 } else { 1 }) {
            let lens = (0..200).chain([5535, 5536, 5537, 5569, 11_072, 19_000]);
            for len in lens.filter(|len| !cfg!(miri) || MIRI_LENS.contains(len)) {
                let slice = &data[start..start + len];
                assert_eq![Adler32::checksum_bytes_accel(slice), Adler32::checksum_bytes(slice)];
            }
        }
        // the largest sums, from the largest states,
        // natively past two of the portable code's outer chunks of 22208 bytes
        let ones = [0xFF; if cfg!(miri) { 5569 } else { 50_000 }];
        for sum in [0xFFF0_FFF0, 0xFFFF_FFFF] {
            let (mut plain, mut accel) =
                (Adler32::from_checksum(sum), Adler32::from_checksum(sum));
            plain.write_bytes(&ones);
            accel.write_bytes_accel(&ones);
            assert_eq![accel.checksum(), plain.checksum()];
        }
    }
    #[test]
    fn hash_struct() {
        #[derive(Hash)]
        struct Packet { id: u16, flag: bool, value: u32, }
        let pkt = Packet { id: 0x1234, flag: true, value: 0xCAFEBABE };
        let mut ad = Adler32::new();
        pkt.hash(&mut ad);
        if cfg!(target_endian = "little") { assert_eq!(ad.checksum(), 0x09D00388); }
        if cfg!(target_endian = "big") { assert_eq!(ad.checksum(), 0x0A160388); }
    }
}
