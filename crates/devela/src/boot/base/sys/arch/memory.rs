//
//! Safe unaligned moves between arrays and vector registers.
//

#![allow(clippy::missing_safety_doc, reason = "these are safe functions, clippy!")]

#[cfg(target_arch = "x86")]
use ::core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use ::core::arch::x86_64::*;

#[doc = crate::_tags!(mem platform)]
/// Loads 16 bytes into a 128-bit register. The bytes can have any alignment.
#[doc = crate::_doc_meta!{ location("sys/arch", fn arch_load_128) }]
#[inline]
#[must_use]
#[target_feature(enable = "sse2")]
pub fn arch_load_128(bytes: &[u8; 16]) -> __m128i {
    // SAFETY: `bytes` is valid for reads of 16 bytes, at any alignment
    unsafe { _mm_loadu_si128(bytes.as_ptr().cast()) }
}
#[doc = crate::_tags!(mem platform)]
/// Loads 32 bytes into a 256-bit register. The bytes can have any alignment.
#[doc = crate::_doc_meta!{ location("sys/arch", fn arch_load_256) }]
#[inline]
#[must_use]
#[target_feature(enable = "avx")]
pub fn arch_load_256(bytes: &[u8; 32]) -> __m256i {
    // SAFETY: `bytes` is valid for reads of 32 bytes, at any alignment
    unsafe { _mm256_loadu_si256(bytes.as_ptr().cast()) }
}

#[doc = crate::_tags!(mem platform)]
/// Stores a 128-bit register into 16 bytes of any alignment.
#[doc = crate::_doc_meta!{ location("sys/arch", fn arch_store_128) }]
#[inline]
#[target_feature(enable = "sse2")]
pub fn arch_store_128(bytes: &mut [u8; 16], value: __m128i) {
    // SAFETY: `bytes` is valid for writes of 16 bytes, at any alignment
    unsafe { _mm_storeu_si128(bytes.as_mut_ptr().cast(), value) };
}
#[doc = crate::_tags!(mem platform)]
/// Stores a 256-bit register into 32 bytes of any alignment.
#[doc = crate::_doc_meta!{ location("sys/arch", fn arch_store_256) }]
#[inline]
#[target_feature(enable = "avx")]
pub fn arch_store_256(bytes: &mut [u8; 32], value: __m256i) {
    // SAFETY: `bytes` is valid for writes of 32 bytes, at any alignment
    unsafe { _mm256_storeu_si256(bytes.as_mut_ptr().cast(), value) };
}
