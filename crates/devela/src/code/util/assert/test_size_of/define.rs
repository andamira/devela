//
//! Defines [`test_size_of!`].
//
use crate::{is, whilst};

#[doc = crate::_tags!(assert mem)]
/// Checks the size and alignment of a type, per platform.
#[doc = crate::_doc_meta!{
    location("code/util/assert", macro test_size_of),
}]
/// The size is [`size_of::<T>()`][core::mem::size_of]: the bytes a value occupies directly,
/// without what it points to, like the contents of a `Box`, `Vec`, or `String`.
///
/// The platforms devela checks are listed in its reference page, `_doc::reference::sizes`.
///
/// # Syntax
/// ```text
/// const Type = EXPECTED                     // checked at compile time
/// assert Type = EXPECTED                    // checked at run time
///
/// EXPECTED: BYTES [align A]                 // the same on every platform
///         | { KEY: BYTES [align A], ... }   // per platform
/// ```
/// Either can end in `; niche Option` or `; niche !Option`,
/// saying whether `Option<Type>` has the same size as `Type`.
///
/// | Key    | Platforms                  | Such as         |
/// |--------|----------------------------|-----------------|
/// | `64`   | 64-bit                     | x86_64, aarch64 |
/// | `32`   | 32-bit                     | wasm32, armv7   |
/// | `32a4` | 32-bit, `u64` aligned to 4 | i686 Linux      |
/// | `16`   | 16-bit                     |                 |
/// | `16a1` | 16-bit, `u64` aligned to 1 | AVR             |
/// | `16a2` | 16-bit, `u64` aligned to 2 | MSP430          |
/// | `_`    | the rest                   |                 |
///
/// The most precise key wins: `32a4`, then `32`, then `_`.
/// Only what is written gets checked: not a platform without a key,
/// nor an alignment left out.
///
/// # Examples
/// ```
/// use devela::test_size_of;
///
/// test_size_of!(const u8 = 1 align 1);
/// test_size_of!(const [u16; 3] = 6);
/// test_size_of!(const usize = { 64: 8 align 8, 32: 4 align 4, 16: 2 });
/// test_size_of!(const &u8 = { 64: 8, 32: 4, 16: 2 }; niche Option);
/// test_size_of!(const u64 = {
///     _: 8 align 8, 32a4: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
/// });
/// ```
#[macro_export]
#[cfg_attr(cargo_primary_package, doc(hidden))]
macro_rules! test_size_of· {
    // per platform
    (const $ty:ty = { $($key:tt : $bytes:literal $(align $align:literal)?),+ $(,)? }
        $(; niche $($niche:tt)+)?) => {
        const _: () = {
            const EXPECTED: (usize, usize) =
                $crate::__test_size_of![%expected $ty; $($key: $bytes $(align $align)?),+];
            const _: [(); EXPECTED.0] = [(); ::core::mem::size_of::<$ty>()];
            const _: [(); EXPECTED.1] = [(); ::core::mem::align_of::<$ty>()];
        };
        $( $crate::__test_size_of![%const_niche $ty, $($niche)+]; )?
    };
    (assert $ty:ty = { $($key:tt : $bytes:literal $(align $align:literal)?),+ $(,)? }
        $(; niche $($niche:tt)+)?) => {{
        let (bytes, align) =
            $crate::__test_size_of![%expected $ty; $($key: $bytes $(align $align)?),+];
        ::core::assert_eq!(::core::mem::size_of::<$ty>(), bytes,
            "size_of::<{}>()", ::core::any::type_name::<$ty>());
        ::core::assert_eq!(::core::mem::align_of::<$ty>(), align,
            "align_of::<{}>()", ::core::any::type_name::<$ty>());
        $( $crate::__test_size_of![%assert_niche $ty, $($niche)+]; )?
    }};
    // the same on every platform
    (const $ty:ty = $bytes:literal $(align $align:literal)? $(; niche $($niche:tt)+)?) => {
        $crate::test_size_of![const $ty = { _: $bytes $(align $align)? } $(; niche $($niche)+)?];
    };
    (assert $ty:ty = $bytes:literal $(align $align:literal)? $(; niche $($niche:tt)+)?) => {
        $crate::test_size_of![assert $ty = { _: $bytes $(align $align)? } $(; niche $($niche)+)?]
    };
}
#[doc(inline)]
pub use test_size_of· as test_size_of;

#[doc(hidden)]
#[macro_export]
macro_rules! __test_size_of· {
    (%expected $ty:ty; $($key:tt : $bytes:literal $(align $align:literal)?),+) => {
        $crate::__test_size_of_select(
            &[$((
                $crate::__test_size_of![%key $key],
                $bytes,
                $crate::__test_size_of![%align $($align)?],
            )),+],
            (::core::mem::size_of::<$ty>(), ::core::mem::align_of::<$ty>()),
        )
    };
    // (pointer bits, `u64` alignment), where 0 means any.
    (%key _)    => { (0, 0) };
    (%key 64)   => { (64, 0) };
    (%key 32)   => { (32, 0) };
    (%key 32a4) => { (32, 4) };
    (%key 16)   => { (16, 0) };
    (%key 16a1) => { (16, 1) };
    (%key 16a2) => { (16, 2) };
    (%key $other:tt) => {
        ::core::compile_error!(::core::concat!(
            "unknown platform key `", ::core::stringify!($other), "`"))
    };
    // 0 means unchecked.
    (%align) => { 0 };
    (%align $align:literal) => { $align };

    // whether `Option<T>` has the same size as `T`
    (%const_niche $ty:ty, Option) => {
        const _: [(); ::core::mem::size_of::<$ty>()] =
            [(); ::core::mem::size_of::<::core::option::Option<$ty>>()];
    };
    (%const_niche $ty:ty, !Option) => {
        const _: () = ::core::assert!(
            ::core::mem::size_of::<::core::option::Option<$ty>>() != ::core::mem::size_of::<$ty>(),
            ::core::concat!("Option<", ::core::stringify!($ty), "> has the same size")
        );
    };
    (%assert_niche $ty:ty, Option) => {
        ::core::assert_eq!(::core::mem::size_of::<::core::option::Option<$ty>>(),
            ::core::mem::size_of::<$ty>(),
            "size_of::<Option<{}>>()", ::core::any::type_name::<$ty>())
    };
    (%assert_niche $ty:ty, !Option) => {
        ::core::assert_ne!(::core::mem::size_of::<::core::option::Option<$ty>>(),
            ::core::mem::size_of::<$ty>(),
            "size_of::<Option<{}>>()", ::core::any::type_name::<$ty>())
    };
}
#[doc(hidden)]
pub use __test_size_of· as __test_size_of;

/// Returns the `(size, align)` expected on this platform, for [`test_size_of!`].
///
/// Each entry is `((pointer bits, u64 alignment), size, align)`.
/// Whatever the entries don't say is taken from `actual`.
///
/// # Panics
/// If two entries have the same key.
#[doc(hidden)]
#[must_use]
pub const fn __test_size_of_select(
    entries: &[((u32, usize), usize, usize)],
    actual: (usize, usize),
) -> (usize, usize) {
    let u64_align = align_of::<u64>();
    let (mut best, mut expected) = (0, actual);
    whilst! { i in 0..entries.len(); {
        let ((bits, key_align), size, align) = entries[i];
        // `_` < width < width and `u64` alignment; 0 doesn't apply here
        let rank = if bits == 0 {
            1
        } else if bits != usize::BITS {
            0
        } else if key_align == 0 {
            2
        } else if key_align == u64_align {
            3
        } else {
            0
        };
        is! { rank != 0 && rank == best, panic!("test_size_of!: repeated platform key") }
        if rank > best {
            best = rank;
            expected = (size, if align == 0 { actual.1 } else { align });
        }
    }}
    expected
}
