//
//! Defines [`_doc_test_size_of2!`].
//
// NOTE: a temporary name, like `test_size_of2!`.

#[doc = crate::_tags!(internal assert mem)]
/// Emits the rustdoc metadata for a type's checked size and alignment.
#[doc = crate::_doc_meta!{
    location("yard", macro _doc_test_size_of2),
}]
/// Shows the expected sizes, and checks them in a hidden doctest
/// with [`test_size_of2!`][crate::test_size_of2], whose syntax it takes after:
/// `[attributes] [abs] Type = EXPECTED [; niche [!]Option]`.
///
/// `Type` is searched in `devela`, unless preceded by `abs`.
///
/// Platforms with the same size share a line:
/// ```text
/// 📦 size_of::<TimeDelta>()   ⚗️Option<T> ❗🟰 T
///     16 bytes / 128 bits   64-bit (align 8) · 32-bit (align 8)
///     12 bytes /  96 bits   32-bit (align 4) · 16-bit (align 1 or 2)
/// ```
/// An alignment of 1 isn't shown for a single byte, but it's still checked.
///
/// # Examples
/// ```ignore
/// #[doc = crate::_doc_test_size_of2!(I2cAddr7 = 1 align 1; niche !Option)]
/// #[doc = crate::_doc_test_size_of2!(Key = { _: 8, 16a1: 5, 16a2: 6 }; niche Option)]
/// ```
#[cfg_attr(cargo_primary_package, doc(hidden))]
#[cfg_attr(not(feature = "__docs_internal"), doc(hidden))]
#[cfg_attr(nightly_doc, doc(cfg(feature = "__docs_internal")))]
#[macro_export]
macro_rules! _doc_test_size_of2· {
    ($(#[$meta:meta])* abs $ty:ty = $($expected:tt)+) => {
        $crate::_doc_test_size_of2!(%parse [$(#[$meta])*]
            stringify!($ty), stringify!($ty); $($expected)+)
    };
    ($(#[$meta:meta])* $ty:ty = $($expected:tt)+) => {
        $crate::_doc_test_size_of2!(%parse [$(#[$meta])*]
            concat!(env!("CARGO_PKG_NAME"), "::", stringify!($ty)), stringify!($ty);
            $($expected)+)
    };
    // per platform
    (%parse [$(#[$meta:meta])*] $path:expr, $shown:expr;
        { $($key:tt : $bytes:tt $(align $align:tt)?),+ $(,)? } $(; niche $($niche:tt)+)?
    ) => {
        $crate::_doc_test_size_of2!(%emit [$(#[$meta])*] [$($($niche)+)?] $path,
            concat!("`size_of::<", $shown, ">()`"),
            // below the niche badge
            concat!(
                "<br><sup class='_doc_meta _doc_test_size_of'>",
                $crate::_doc_test_size_of2!(%sizes $($key: $bytes $(align $align)?),+),
                "</sup>"
            ),
            concat!("{ ", $(
                stringify!($key), ": ", stringify!($bytes), $(" align ", stringify!($align),)? ", ",
            )+ "}")
        )
    };
    // the same on every platform
    (%parse [$(#[$meta:meta])*] $path:expr, $shown:expr;
        $bytes:tt $(align $align:tt)? $(; niche $($niche:tt)+)?
    ) => {
        $crate::_doc_test_size_of2!(%emit [$(#[$meta])*] [$($($niche)+)?] $path,
            concat!("`size_of::<", $shown, ">()` = ",
                $crate::_doc_test_size_of2!(%sizes $bytes $(align $align)?)),
            "",
            concat!(stringify!($bytes) $(, " align ", stringify!($align))?)
        )
    };
    (%emit [$(#[$meta:meta])*] [$($niche:tt)*] $path:expr, $head:expr, $below:expr,
        $tested:expr) => {
        concat!(
            "\n\n",
            "<sup class='_doc_meta _doc_test_size_of' title='checked by hidden doctest'>",
            "📦 ", $head,
            $crate::_doc_test_size_of!(%meta $(#[$meta])*),
            "</sup>",
            $crate::_doc_test_size_of!(%niche_doc [$($niche)*]),
            $below,
            "\n\n",
            "<div hidden class='devela-hide-next'></div>\n\n",
            "```rust\n",
            $( "# ", stringify!(#[$meta]), "\n", )*
            "# devela::test_size_of2!(assert ", $path, " = ", $tested,
            $crate::_doc_test_size_of!(%niche_test [$($niche)*]),
            ");\n",
            "```\n",
        )
    };
    // Remove `bits` to hide the bit counts.
    (%sizes $($sizes:tt)+) => { $crate::__size_badge!(bits; $($sizes)+) };
}
#[doc(inline)]
pub use _doc_test_size_of2· as _doc_test_size_of2;
