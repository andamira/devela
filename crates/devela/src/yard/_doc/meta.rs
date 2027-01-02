//
//! Defines [`_doc_meta!`].
//

#[cfg(not(doc))]
#[macro_export]
macro_rules! _doc_meta_empty· {
    ($($tokens:tt)*) => {
        ""
    };
}

// Keep the full implementation available to sibling crates. Cargo builds
// devela with rustc even when the consuming crate is built by rustdoc.
#[doc = crate::_tags!(internal)]
/// Composes a small rustdoc metadata section for an item.
#[doc = crate::_doc_meta!{
    location("yard", macro _doc_meta),
}]
/// This macro centralizes the ad-hoc metadata band used near the top of item
/// documentation. It wraps supported metadata fragments between horizontal
/// rules and dispatches each section to the corresponding helper.
///
/// # Sections
/// - `location(...)`: emits a module or exact-item location through [`_doc_location!`].
/// - `test_size_of(...)`: emits checked type-size metadata through [`_doc_test_size_of!`].
/// - `test_size_of2(...)`: its next form, through [`_doc_test_size_of2!`].
/// - `origin(...)`: emits re-export origin metadata for Rust or dependency items.
/// - `vendor(...)`: emits provenance for work adapted from an external source.
///
/// # Examples
/// ```ignore
/// #[doc = crate::_doc_meta! { location("media/audio", struct PcmSpec), test_size_of(PcmSpec = 8) }]
/// #[doc = crate::_doc_meta! { location(proc "code/util", macro cif) }]
/// #[doc = crate::_doc_meta! { location(re-exported "code/any"), origin(rust core::any) }]
/// #[doc = crate::_doc_meta! { location(re-exported "code"), origin(crate "hashbrown") }]
/// ```
///
/// [`_doc_location!`]: crate::_doc_location
/// [`_doc_test_size_of!`]: crate::_doc_test_size_of
/// [`_doc_test_size_of2!`]: crate::_doc_test_size_of2
#[cfg_attr(cargo_primary_package, doc(hidden))]
#[cfg_attr(not(feature = "__docs_internal"), doc(hidden))]
#[cfg_attr(nightly_doc, doc(cfg(feature = "__docs_internal")))]
#[macro_export]
macro_rules! _doc_meta· {
    /* internal dispatcher: end */
    (%items) => { "" };
    (%items ,) => { "" };
    /* public section: location */
    (%items location($($args:tt)*) $(, $($rest:tt)*)?) => {
        concat!(
            $crate::_doc_location!(%from_meta $($args)*),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };
    /* public section: vendor */
    (%items vendor($crate_id:literal) $(, $($rest:tt)*)?) => {
        concat!(
            $crate::_doc_vendor!(%from_meta $crate_id),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };
    /* public section: test_size_of */
    (%items $(#[$meta:meta])* test_size_of($($args:tt)*) $(, $($rest:tt)*)?) => {
        concat!(
            $crate::_doc_test_size_of!($(#[$meta])* $($args)*),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };
    /* public section: test_size_of2 */
    (%items $(#[$meta:meta])* test_size_of2($($args:tt)*) $(, $($rest:tt)*)?) => {
        concat!(
            $crate::_doc_test_size_of2!($(#[$meta])* $($args)*),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };
    /* exact renamed Rust item */
    (%items origin(
        rust $root:ident $(:: $path:ident)*
        ; item($kind:ident $local:ident)
        ; renamed($old:ident as $new:ident)
    ) $(, $($rest:tt)*)?) => {
        concat!(" ",
            $crate::_doc_meta·!(%emit_origin_rust_item_as $root $(:: $path)*; $kind $old as $new),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };
    /* exact non-renamed Rust item */
    (%items origin(
        rust $root:ident $(:: $path:ident)*
        ; item($kind:ident $item:ident)
    ) $(, $($rest:tt)*)?) => {
        concat!(" ",
            $crate::_doc_meta·!(%emit_origin_rust_item $root $(:: $path)*; $kind $item),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };
    /* public section: origin from Rust core/alloc/std */
    (%items origin(rust $root:ident $(:: $path:ident)* $(;
        renamed($($old:ident as $new:ident),* $(,)?))?) $(, $($rest:tt)*)?) => {
        concat!(" ",
            $crate::_doc_meta·!(%emit_origin_rust $root $(:: $path)* ; $($($old as $new),*)?),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };
    /* public section: origin from external crate */
    (%items origin(crate $dep:literal
        $(; renamed($($old:ident as $new:ident),* $(,)?))?) $(, $($rest:tt)*)?) => {
        concat!(" ",
            $crate::_doc_meta·!(%emit_origin_crate $dep; $($($old as $new),*)?),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };

    /* optional: display name differs from docs.rs crate slug */
    (%items origin(crate $shown:literal => $docs:literal
        $(; renamed($($old:ident as $new:ident),* $(,)?))?) $(, $($rest:tt)*)?) => {
        concat!(" ",
            $crate::_doc_meta·!(%emit_origin_crate_as $shown => $docs; $($($old as $new),*)?),
            $crate::_doc_meta·!(%items $($($rest)*)?)
        )
    };

    /* internal emitters */
    (%emit_origin_rust_module_link $root:ident $(:: $path:ident)*) => {
        concat!(
            "<a title='location in `",
            ::core::stringify!($root), "`' href=\"https://doc.rust-lang.org/",
            ::core::stringify!($root), "/", $(::core::stringify!($path), "/",)* "\">",
            ::core::stringify!($root), $("::", ::core::stringify!($path),)* "</a>"
        )
    };
    (%emit_origin_rust_item_link
        $root:ident $(:: $path:ident)*;
        $kind:ident $item:ident
    ) => {
        concat!(
            "<a title='location of `", ::core::stringify!($item), "` in `",
            ::core::stringify!($root), "`' href=\"https://doc.rust-lang.org/",
            ::core::stringify!($root), "/", $(::core::stringify!($path), "/",)*
            $crate::doclink·![%item_file $kind $item], "\">",
            $crate::_doc_location!(%item_label $kind $item), "</a>"
        )
    };
    (%emit_origin_rust_item
        $root:ident $(:: $path:ident)*;
        $kind:ident $item:ident
    ) => {
        concat!(
            "<sup class='_doc_meta _doc_origin'>re-exported from ",
            $crate::_doc_meta·!(%emit_origin_rust_module_link $root $(:: $path)*), "::",
            $crate::_doc_meta·!(%emit_origin_rust_item_link $root $(:: $path)*; $kind $item),
            "</sup>"
        )
    };
    (%emit_origin_rust_item_as
        $root:ident $(:: $path:ident)*;
        $kind:ident $old:ident as $new:ident
    ) => {
        concat!(
            "<sup class='_doc_meta _doc_origin'>re-exported from ",
            $crate::_doc_meta·!(%emit_origin_rust_module_link $root $(:: $path)*), "::",
            $crate::_doc_meta·!(%emit_origin_rust_item_link $root $(:: $path)*; $kind $old),
            " as `", $crate::_doc_location!(%item_label $kind $new), "`</sup>"
        )
    };
    (%emit_origin_rust $root:ident $(:: $path:ident)* ; $($renamed:tt)*) => {
        concat!(
            "<sup class='_doc_meta _doc_origin'>re-exported from <a title='location in `",
            ::core::stringify!($root), "`' href=\"https://doc.rust-lang.org/",
            ::core::stringify!($root), "/", $( ::core::stringify!($path), "/", )* "\">",
            ::core::stringify!($root), $("::", ::core::stringify!($path),)* "</a>",
            $crate::_doc_meta·!(%emit_renamed $($renamed)*), "</sup>"
        )
    };
    (%emit_origin_crate $dep:literal; $($renamed:tt)*) => {
        concat!(
            "<sup class='_doc_meta _doc_origin'>re-exported from the <a title='docs for `", $dep,
            "`' href=\"https://docs.rs/", $dep, "\">", $dep, "</a> crate",
            $crate::_doc_meta·!(%emit_renamed $($renamed)*), ".</sup>"
        )
    };

    (%emit_origin_crate_as $shown:literal => $docs:literal; $($renamed:tt)*) => {
        concat!(
            "<sup class='_doc_meta _doc_origin'>re-exported from the <a title='docs for `", $shown,
            "`' href=\"https://docs.rs/", $docs, "\">", $shown, "</a> crate",
            $crate::_doc_meta·!(%emit_renamed $($renamed)*), ".</sup>"
        )
    };
    (%emit_renamed) => { "" };
    (%emit_renamed $($old:ident as $new:ident),+ $(,)?) => {
        concat!( " ", $( "`::", stringify!($old), "` as `", stringify!($new), "` " ),+)
    };

    /* diagnostics */
    (%items $bad:ident($($args:tt)*) $(, $($rest:tt)*)?) => {
        compile_error!(concat!("unknown _doc_meta! section: `", stringify!($bad), "`"))
    };
    (%items $($bad:tt)+) => {
        compile_error!(concat!("could not parse _doc_meta! input near: `",
            stringify!($($bad)+), "`"))
    };

    /* public entrypoints last */
    () => { "" };
    ($($rest:tt)+) => {
        concat!(
            "\n\n",
            $crate::_doc_meta·!(%items $($rest)+),
            "\n\n", "\n\n",
        )
    };
}
#[cfg(not(doc))]
pub use _doc_meta_empty· as _doc_meta;
#[doc(inline)]
#[cfg(doc)]
pub use _doc_meta· as _doc_meta;
