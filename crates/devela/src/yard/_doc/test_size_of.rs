//
//! Defines [`_doc_test_size_of!`].
//
#[doc = crate::_tags!(internal assert mem)]
/// Emits the rustdoc metadata for a type's checked size and alignment.
#[doc = crate::_doc_meta!{
    location("yard", macro _doc_test_size_of),
}]
/// Shows the expected sizes, and checks them in a hidden doctest
/// with [`test_size_of!`][crate::test_size_of], whose syntax it takes after:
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
/// Hovering a line names the platforms it applies to, and the icon links to
/// their reference page.
///
/// # Examples
/// ```ignore
/// #[doc = crate::_doc_test_size_of!(I2cAddr7 = 1 align 1; niche !Option)]
/// #[doc = crate::_doc_test_size_of!(Key = { _: 8, 16a1: 5, 16a2: 6 }; niche Option)]
/// ```
#[cfg_attr(cargo_primary_package, doc(hidden))]
#[cfg_attr(not(feature = "__docs_internal"), doc(hidden))]
#[cfg_attr(nightly_doc, doc(cfg(feature = "__docs_internal")))]
#[macro_export]
macro_rules! _doc_test_size_of· {
    ($(#[$meta:meta])* abs $ty:ty = $($expected:tt)+) => {
        $crate::_doc_test_size_of!(%parse [$(#[$meta])*]
            stringify!($ty), stringify!($ty); $($expected)+)
    };
    ($(#[$meta:meta])* $ty:ty = $($expected:tt)+) => {
        $crate::_doc_test_size_of!(%parse [$(#[$meta])*]
            concat!(env!("CARGO_PKG_NAME"), "::", stringify!($ty)), stringify!($ty);
            $($expected)+)
    };
    // per platform
    (%parse [$(#[$meta:meta])*] $path:expr, $shown:expr;
        { $($key:tt : $bytes:tt $(align $align:tt)?),+ $(,)? } $(; niche $($niche:tt)+)?
    ) => {
        $crate::_doc_test_size_of!(%emit [$(#[$meta])*] [$($($niche)+)?] $path,
            concat!("`size_of::<", $shown, ">()`"),
            // below the niche badge
            concat!(
                "<br><sup class='_doc_meta _doc_test_size_of'>",
                $crate::_doc_test_size_of!(%sizes $($key: $bytes $(align $align)?),+),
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
        $crate::_doc_test_size_of!(%emit [$(#[$meta])*] [$($($niche)+)?] $path,
            concat!("`size_of::<", $shown, ">()` = ",
                $crate::_doc_test_size_of!(%sizes $bytes $(align $align)?)),
            "",
            concat!(stringify!($bytes) $(, " align ", stringify!($align))?)
        )
    };
    (%emit [$(#[$meta:meta])*] [$($niche:tt)*] $path:expr, $head:expr, $below:expr,
        $tested:expr) => {
        concat!(
            "\n\n",
            "<sup class='_doc_meta _doc_test_size_of' title='checked by hidden doctest'>",
            // an absolute URL, as other crates can't link to devela's `_doc` module
            "<a href=\"", $crate::doclink·![custom devela "_doc/reference/sizes" @mod],
            "\" title='about these sizes'>📦</a> ", $head,
            $crate::_doc_test_size_of!(%meta $(#[$meta])*),
            "</sup>",
            $crate::_doc_test_size_of!(%niche_doc [$($niche)*]),
            $below,
            "\n\n",
            "<div hidden class='devela-hide-next'></div>\n\n",
            "```rust\n",
            $( "# ", stringify!(#[$meta]), "\n", )*
            "# devela::test_size_of!(assert ", $path, " = ", $tested,
            $crate::_doc_test_size_of!(%niche_test [$($niche)*]),
            ");\n",
            "```\n",
        )
    };
    // Niche-size documentation badge.
    (%niche_doc []) => { "" };
    (%niche_doc [Option]) => {
        concat!("\n", "<sup class='_doc_meta _doc_niche' ",
            "title='checked by hidden doctest: Option<T> has the same stack size as T'>",
            "⚗️`Option<T>` &#x1F7F0; `T`", "</sup>" // = emoji
        )
    };
    (%niche_doc [! Option]) => {
        concat!("\n", "<sup class='_doc_meta _doc_niche' ",
            "title='checked by hidden doctest: Option<T> does not have the same stack size as T'>",
            "⚗️`Option<T>` &#x2757;&#x1F7F0; `T`", "</sup>" // != emoji
        )
    };
    // Niche-size doctest suffix.
    (%niche_test []) => { "" };
    (%niche_test [Option]) => { "; niche Option" };
    (%niche_test [! Option]) => { "; niche !Option" };
    // Attribute printer helpers.
    (%meta) => { "" };
    (%meta $(#[$meta:meta])+) => {
        concat!("  &#35;&#xfe0f;&#x20e3; ", $(stringify!(#[$meta]), " ",)+) // [#] emoji
    };
    // Remove `bits` to hide the bit counts.
    (%sizes $($sizes:tt)+) => { $crate::__size_badge!(bits; $($sizes)+) };
}
#[doc(inline)]
pub use _doc_test_size_of· as _doc_test_size_of;
