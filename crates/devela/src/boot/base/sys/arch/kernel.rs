//
//! Defines the [`arch_kernel!`] macro.
//

#[doc = crate::_tags!(code platform)]
/// Defines a function that runs only when the CPU has the features it names.
#[doc = crate::_doc_meta!{
    location("sys/arch", macro arch_kernel),
}]
/// The function returns `Some` with the result of its body, or `None`,
/// without running it, when a feature is missing or on another architecture.
/// On x86 that includes targets built without SSE2, such as soft-float ones.
///
/// Adding `else { .. }` after the body gives it a fallback to run in those cases,
/// and then the function returns the value itself, with no `Option`.
/// The fallback is ordinary code, without the features or the intrinsics.
///
/// Name the features once, with `#[x86(..)]` (also for x86-64) or `#[aarch64(..)]`.
/// The CPU is checked at runtime with the `std` feature of `devela`,
/// and at compile time otherwise.
///
/// The body can use the items of the matching `core::arch` module,
/// and on x86 [`arch_load_128`][crate::arch_load_128] and its siblings,
/// without imports or `unsafe`. Using an instruction
/// outside the named features is a compile error.
/// The [cheat sheet](#x86-cheat-sheet) lists what there is to call on x86.
///
/// Any further functions are private helpers of the first, with the same features.
/// Only lifetime parameters are supported, and the first function must return a value.
///
/// Requires the `unsafe_hint` feature.
///
/// # Examples
/// ```
/// # #[cfg(any(target_arch = "x86", target_arch = "x86_64"))] {
/// use devela::arch_kernel;
///
/// arch_kernel! {
///     #[x86("sse2")]
///     fn sum_bytes(bytes: &[u8; 16]) -> u64 {
///         let sums = _mm_sad_epu8(arch_load_128(bytes), _mm_setzero_si128());
///         low(sums) + low(_mm_srli_si128(sums, 8))
///     }
///     fn low(sums: __m128i) -> u64 {
///         _mm_cvtsi128_si32(sums) as u64
///     }
/// }
/// if let Some(sum) = sum_bytes(&[2; 16]) {
///     assert_eq![sum, 32];
/// }
/// # }
/// ```
///
/// With a fallback, it works on every architecture:
/// ```
/// use devela::arch_kernel;
///
/// arch_kernel! {
///     #[x86("avx2")]
///     fn count_lines(bytes: &[u8]) -> usize {
///         // the same code as below, which the compiler can now vectorize with AVX2
///         bytes.iter().filter(|&&byte| byte == b'\n').count()
///     } else {
///         bytes.iter().filter(|&&byte| byte == b'\n').count()
///     }
/// }
/// assert_eq![count_lines(b"one\ntwo\n"), 2];
/// ```
///
#[doc = include_str!("cheatsheet_x86.md")]
#[macro_export]
#[cfg_attr(cargo_primary_package, doc(hidden))]
macro_rules! arch_kernel· {
    (
        $(#[doc = $doc:literal])*
        #[x86 $features:tt]
        $($rest:tt)*
    ) => {
        $crate::__arch_kernel!(%entry x86 $features $(#[doc = $doc])* ; $($rest)*);
    };
    (
        $(#[doc = $doc:literal])*
        #[aarch64 $features:tt]
        $($rest:tt)*
    ) => {
        $crate::__arch_kernel!(%entry aarch64 $features $(#[doc = $doc])* ; $($rest)*);
    };
}
#[doc(inline)]
pub use arch_kernel· as arch_kernel;

// Internal arms of `arch_kernel!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __arch_kernel· {
    // with a fallback: returns the value itself
    (%entry $arch:ident $features:tt $(#[doc = $doc:literal])* ;
        $vis:vis fn $name:ident $(<$($lt:lifetime),+>)? ($($p:ident: $t:ty),* $(,)?) -> $ret:ty
        $body:block else $fallback:block
        $($helpers:tt)*
    ) => {
        $(#[doc = $doc])*
        $vis fn $name $(<$($lt),+>)? ($($p: $t),*) -> $ret {
            $crate::__arch_kernel!(%try $arch $features [::core::convert::identity]
                [$(<$($lt),+>)?] ($($p: $t),*) -> $ret $body $($helpers)*);
            let _ = ($(&$p,)*); // the fallback may not use them all
            $fallback
        }
    };
    // without it: returns an option
    (%entry $arch:ident $features:tt $(#[doc = $doc:literal])* ;
        $vis:vis fn $name:ident $(<$($lt:lifetime),+>)? ($($p:ident: $t:ty),* $(,)?) -> $ret:ty
        $body:block
        $($helpers:tt)*
    ) => {
        $(#[doc = $doc])*
        $vis fn $name $(<$($lt),+>)? ($($p: $t),*) -> Option<$ret> {
            $crate::__arch_kernel!(%try $arch $features [Some]
                [$(<$($lt),+>)?] ($($p: $t),*) -> $ret $body $($helpers)*);
            let _ = ($(&$p,)*); // unused on other architectures
            None
        }
    };
    //% returns early with the wrapped result of the kernel, when the CPU can run it
    (%try $arch:ident $features:tt [$($wrap:tt)+]
        [$($generics:tt)*] ($($p:ident: $t:ty),*) -> $ret:ty $body:block
        $(fn $h:ident ($($hp:ident: $ht:ty),* $(,)?) $(-> $hret:ty)? $hbody:block)*
    ) => {
        $crate::__arch_kernel! {
            %on $arch {
                $crate::__arch_kernel!(%fn $features
                    fn __kernel $($generics)* ($($p: $t),*) -> $ret $body);
                $($crate::__arch_kernel!(%fn $features
                    fn $h ($($hp: $ht),*) $(-> $hret)? $hbody);)*

                if $crate::__arch_kernel!(%has $arch $features) {
                    // SAFETY: the CPU has every feature the kernel enables
                    return $($wrap)+(unsafe { __kernel($($p),*) });
                }
            }
        }
    };
    //% the target architecture, and its intrinsics
    (%on x86 $block:block) => {
        // soft-float x86 targets reject SSE, and lack `sse2`
        // WAIT: [never enable unsupportable features](https://github.com/rust-lang/rust/issues/160301)
        #[cfg(all(target_feature = "sse2", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            #[cfg(target_arch = "x86")]
            #[allow(unused_imports)]
            use ::core::arch::x86::*;
            #[cfg(target_arch = "x86_64")]
            #[allow(unused_imports)]
            use ::core::arch::x86_64::*;
            #[allow(unused_imports)]
            use $crate::{arch_load_128, arch_load_256, arch_store_128, arch_store_256};
            $block
        }
    };
    (%on aarch64 $block:block) => {
        #[cfg(target_arch = "aarch64")]
        {
            #[allow(unused_imports)]
            use ::core::arch::aarch64::*;
            $block
        }
    };
    //% one function compiled with the features
    (%fn ($($f:tt),+) $($function:tt)*) => {
        $(#[target_feature(enable = $f)])+
        $($function)*
    };
    //% whether the CPU has all the features
    (%has x86 ($($f:tt),+)) => { true $(&& $crate::__arch_has_x86!($f))+ };
    (%has aarch64 ($($f:tt),+)) => { true $(&& $crate::__arch_has_aarch64!($f))+ };
}
#[doc(hidden)]
pub use __arch_kernel· as __arch_kernel;

// Whether to check at runtime depends on the features of `devela`, not of the caller.
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "std")]
macro_rules! __arch_has_x86 {
    ($f:tt) => {
        $crate::boot::base::sys::__detect_x86!($f)
    };
}
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "std")]
macro_rules! __arch_has_aarch64 {
    ($f:tt) => {
        $crate::boot::base::sys::__detect_aarch64!($f)
    };
}
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "std"))]
macro_rules! __arch_has_x86 {
    ($f:tt) => {
        cfg!(target_feature = $f)
    };
}
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "std"))]
macro_rules! __arch_has_aarch64 {
    ($f:tt) => {
        cfg!(target_feature = $f)
    };
}
