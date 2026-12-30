crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod alias; // macro_apply_alias!, derive_alias!
}
crate::mods_out! { // _mods, _reexports, _hidden
    _mods {
        pub use super::{
            alias::{macro_apply_alias, macro_derive_alias},
        };
    }
    _reexports {
        /// Applies a declarative macro to the decorated item.
        #[doc = crate::_doc_meta!{
            location(proc "code/util/synth", attr macro_apply),
            vendor("macro_rules_attribute"),
        }]
        /// Expands `#[macro_apply(m)] item` as `m! { item }`.
        ///
        /// The macro receives ownership of the item and must re-emit it if it should remain.
        ///
        /// # Examples
        /// ```
        #[doc = include_str!("./macro_apply_examples.rs")]
        /// ```
        #[allow(rustdoc::invalid_html_tags)] #[doc = "<!--"] // comment-out original docs
        pub use devela_macros::macro_apply;

        /// Runs classic derives and declarative derives from one list.
        #[doc = crate::_doc_meta!{
            location(proc "code/util/synth", attr macro_derive),
            vendor("macro_rules_attribute"),
        }]
        /// Entries ending in `!` are called as declarative macros.
        /// Other entries are forwarded to Rust's built-in `derive`.
        ///
        /// The optional helper attribute `#[macro_derive_args(...)]`
        /// may be used to pass item-local arguments to declarative derives.
        ///
        /// # Examples
        /// ```
        #[doc = include_str!("./macro_derive_examples.rs")]
        /// ```
        #[allow(rustdoc::invalid_html_tags)] #[doc = "<!--"] // comment-out original docs
        pub use devela_macros::macro_derive;

        /// Runs declarative derive-like macros over the decorated item.
        #[doc = crate::_doc_meta!{
            location(proc "code/util/synth", attr macro_derive_with),
            vendor("macro_rules_attribute"),
        }]
        /// Each macro receives a copy of the item and may emit impls or side-items.
        /// The original item is preserved.
        ///
        /// The optional helper attribute `#[macro_derive_args(...)]`
        /// may be used to pass item-local arguments to those declarative derives.
        ///
        /// # Examples
        /// ```
        #[doc = include_str!("./macro_derive_with_examples.rs")]
        /// ```
        #[allow(rustdoc::invalid_html_tags)] #[doc = "<!--"] // comment-out original docs
        pub use devela_macros::macro_derive_with;
    }
    _hidden {
        pub use super::{
            alias::{__macro_apply_alias, __macro_derive_alias},
            alias::{__macro_drop_item, __macro_nested_derive},
        };
    }
}
