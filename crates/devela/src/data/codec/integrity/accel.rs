//
//! Runtime accelerated checksum routines, using CPU specific instructions.
//!
//! Each routine consumes as many bytes as it can, updating the given state,
//! and returns the rest to be processed by the portable code. When the CPU
//! or the enabled features don't allow it, that's all of the bytes.
//!
//! The CPU is checked at runtime with the `std` feature,
//! and at compile time otherwise.
//

/// Updates the two sums of an Adler-32 state.
#[cfg(feature = "adler")]
pub(super) fn adler32<'a>(a: &mut u16, b: &mut u16, bytes: &'a [u8]) -> &'a [u8] {
    #[cfg(all(
        feature = "unsafe_hint",
        not(feature = "safe_data"),
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    if bytes.len() >= 32 && x86::has_avx2() {
        // SAFETY: the CPU supports the instructions
        return unsafe { x86::adler32_avx2(a, b, bytes) };
    }
    let _ = (a, b); // unused without a kernel
    bytes
}

/// Updates the reflected register of a CRC-32/ISO-HDLC state.
#[cfg(feature = "crc")]
pub(super) fn crc32<'a>(register: &mut u32, bytes: &'a [u8]) -> &'a [u8] {
    #[cfg(all(
        feature = "unsafe_hint",
        not(feature = "safe_data"),
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    if bytes.len() >= 64 && x86::has_pclmulqdq() {
        // SAFETY: the CPU supports the instructions
        return unsafe { x86::crc32_clmul(register, bytes) };
    }
    #[cfg(all(feature = "unsafe_hint", not(feature = "safe_data"), target_arch = "aarch64"))]
    if bytes.len() >= 8 && aarch64::has_crc() {
        // SAFETY: the CPU supports the instructions
        return unsafe { aarch64::crc32(register, bytes) };
    }
    let _ = register; // unused without a kernel
    bytes
}

#[cfg(all(
    feature = "unsafe_hint",
    not(feature = "safe_data"),
    any(target_arch = "x86", target_arch = "x86_64")
))]
mod x86 {
    #[cfg(target_arch = "x86")]
    use core::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::*;

    #[cfg(feature = "adler")]
    pub(super) fn has_avx2() -> bool {
        cfg_select! {
            feature = "std" => { ::std::arch::is_x86_feature_detected!("avx2") }
            _ => { cfg!(target_feature = "avx2") }
        }
    }
    #[cfg(feature = "crc")]
    pub(super) fn has_pclmulqdq() -> bool {
        cfg_select! {
            feature = "std" => {
                ::std::arch::is_x86_feature_detected!("pclmulqdq")
                    && ::std::arch::is_x86_feature_detected!("sse4.1")
            }
            _ => { cfg!(all(target_feature = "pclmulqdq", target_feature = "sse4.1")) }
        }
    }

    /// Adler-32 over chunks of 32 bytes.
    #[cfg(feature = "adler")]
    #[target_feature(enable = "avx2")]
    pub(super) fn adler32_avx2<'a>(a: &mut u16, b: &mut u16, mut bytes: &'a [u8]) -> &'a [u8] {
        const MOD: u64 = 65521;
        // the most bytes whose sums can't overflow a 32-bit lane, in whole chunks
        const BLOCK: usize = 5536;

        #[target_feature(enable = "avx2")]
        fn sum(vector: __m256i) -> u64 {
            let mut lanes = [0_u32; 8];
            // SAFETY: `lanes` is valid for writes of 32 bytes, at any alignment
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), vector) };
            lanes.iter().map(|&lane| u64::from(lane)).sum()
        }

        // each byte of a chunk counts in `b` as many times as bytes are left, itself included
        #[rustfmt::skip]
        let weights = _mm256_setr_epi8(
            32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17,
            16, 15, 14, 13, 12, 11, 10,  9,  8,  7,  6,  5,  4,  3,  2,  1,
        );
        let (zero, ones) = (_mm256_setzero_si256(), _mm256_set1_epi16(1));
        let (mut sum_a, mut sum_b) = (u64::from(*a), u64::from(*b));

        while bytes.len() >= 32 {
            let len = bytes.len().min(BLOCK) / 32 * 32;
            let (block, rest) = bytes.split_at(len);
            let (mut va, mut vb, mut previous) = (zero, zero, zero);
            let (chunks, _) = block.as_chunks::<32>();
            for chunk in chunks {
                // SAFETY: `chunk` is valid for reads of 32 bytes, at any alignment
                let x = unsafe { _mm256_loadu_si256(chunk.as_ptr().cast()) };
                previous = _mm256_add_epi32(previous, va);
                va = _mm256_add_epi32(va, _mm256_sad_epu8(x, zero));
                let weighted = _mm256_madd_epi16(_mm256_maddubs_epi16(x, weights), ones);
                vb = _mm256_add_epi32(vb, weighted);
            }
            // the sum of `a` before each chunk counts 32 times
            vb = _mm256_add_epi32(vb, _mm256_slli_epi32(previous, 5));
            sum_b = (sum_b + len as u64 * sum_a + sum(vb)) % MOD;
            sum_a = (sum_a + sum(va)) % MOD;
            bytes = rest;
        }
        (*a, *b) = (sum_a as u16, sum_b as u16);
        bytes
    }

    /// CRC-32 by folding with carry-less multiplication, over chunks of 16 bytes,
    /// when there are at least 64.
    ///
    /// Follows Intel's "Fast CRC Computation for Generic Polynomials Using
    /// PCLMULQDQ Instruction", with the bit-reflected constants for 0x04C11DB7.
    #[cfg(feature = "crc")]
    #[target_feature(enable = "pclmulqdq,sse4.1")]
    pub(super) fn crc32_clmul<'a>(register: &mut u32, bytes: &'a [u8]) -> &'a [u8] {
        #[target_feature(enable = "pclmulqdq,sse4.1")]
        fn load(chunk: &[u8; 16]) -> __m128i {
            // SAFETY: `chunk` is valid for reads of 16 bytes, at any alignment
            unsafe { _mm_loadu_si128(chunk.as_ptr().cast()) }
        }
        #[target_feature(enable = "pclmulqdq,sse4.1")]
        fn fold(value: __m128i, keys: __m128i, next: __m128i) -> __m128i {
            let low = _mm_clmulepi64_si128(value, keys, 0x00);
            let high = _mm_clmulepi64_si128(value, keys, 0x11);
            _mm_xor_si128(_mm_xor_si128(low, high), next)
        }

        let (chunks, rest) = bytes.as_chunks::<16>();
        let Some((first, mut chunks)) = chunks.split_first_chunk::<4>() else {
            return bytes;
        };

        // fold 4 chunks at a time, each over a distance of 64 bytes
        let k1k2 = _mm_set_epi64x(0x1_C6E4_1596, 0x1_5444_2BD4);
        let mut x = [load(&first[0]), load(&first[1]), load(&first[2]), load(&first[3])];
        x[0] = _mm_xor_si128(x[0], _mm_cvtsi32_si128(*register as i32));
        while let Some((next, tail)) = chunks.split_first_chunk::<4>() {
            x[0] = fold(x[0], k1k2, load(&next[0]));
            x[1] = fold(x[1], k1k2, load(&next[1]));
            x[2] = fold(x[2], k1k2, load(&next[2]));
            x[3] = fold(x[3], k1k2, load(&next[3]));
            chunks = tail;
        }
        // join them, and fold the remaining chunks over 16 bytes
        let k3k4 = _mm_set_epi64x(0x0_CCAA_009E, 0x1_7519_97D0);
        let mut v = fold(x[0], k3k4, x[1]);
        v = fold(v, k3k4, x[2]);
        v = fold(v, k3k4, x[3]);
        for chunk in chunks {
            v = fold(v, k3k4, load(chunk));
        }

        // reduce 128 bits to 64
        let mask = _mm_setr_epi32(-1, 0, -1, 0);
        let k5 = _mm_set_epi64x(0, 0x1_63CD_6124);
        let t = _mm_clmulepi64_si128(v, k3k4, 0x10);
        v = _mm_xor_si128(_mm_srli_si128(v, 8), t);
        let t = _mm_srli_si128(v, 4);
        v = _mm_xor_si128(_mm_clmulepi64_si128(_mm_and_si128(v, mask), k5, 0x00), t);
        // and to 32 bits, by Barrett reduction
        let poly_mu = _mm_set_epi64x(0x1_F701_1641, 0x1_DB71_0641);
        let t = _mm_clmulepi64_si128(_mm_and_si128(v, mask), poly_mu, 0x10);
        let t = _mm_clmulepi64_si128(_mm_and_si128(t, mask), poly_mu, 0x00);
        *register = _mm_extract_epi32(_mm_xor_si128(v, t), 1) as u32;
        rest
    }
}

#[cfg(all(
    feature = "crc",
    feature = "unsafe_hint",
    not(feature = "safe_data"),
    target_arch = "aarch64"
))]
mod aarch64 {
    use core::arch::aarch64::__crc32d;

    pub(super) fn has_crc() -> bool {
        cfg_select! {
            feature = "std" => { ::std::arch::is_aarch64_feature_detected!("crc") }
            _ => { cfg!(target_feature = "crc") }
        }
    }

    /// CRC-32 with the dedicated instructions, over chunks of 8 bytes.
    #[target_feature(enable = "crc")]
    pub(super) fn crc32<'a>(register: &mut u32, bytes: &'a [u8]) -> &'a [u8] {
        let (chunks, rest) = bytes.as_chunks::<8>();
        for chunk in chunks {
            *register = __crc32d(*register, u64::from_le_bytes(*chunk));
        }
        rest
    }
}
