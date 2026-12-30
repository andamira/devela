//
//! Defines [`const_warn!`].
//

#[doc = crate::_tags!(code debug)]
/// Emits a compile-time warning with a provided message.
#[doc = crate::_doc_meta!{
    location("code/util/debug", macro const_warn),
}]
/// # Example
/// ```
/// use devela::const_warn;
///
/// fn main() {
///     const_warn!("hello warning!");
///     const_warn!(if size_of::<u8>() == 1, "byte alert!!");
/// }
/// ```
/// That may look as follows:
/// ```text
/// warning: use of deprecated associated constant `main::_::__::<true>::WARNING`: hello warning!
///  --> src/main.rs:3:5
///   |
/// 3 |     const_warn!("hello warning!");
///   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
///   |
///   = note: `#[warn(deprecated)]` on by default
///   = note: this warning originates in the macro `$crate::const_warn` which comes from the expansion of the macro `const_warn` (in Nightly builds, run with -Z macro-backtrace for more info)
///
/// warning: use of deprecated associated constant `main::_::__::<true>::WARNING`: byte alert!!
///  --> src/main.rs:4:5
///   |
/// 4 |     const_warn!(if size_of::<u8>() == 1, "byte alert!!");
///   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
///   ...
/// ```
// IMPROVE: use a proc-macro leveraging nightly feature proc_macro_diagnostics
#[macro_export]
#[cfg_attr(cargo_primary_package, doc(hidden))]
macro_rules! const_warn· {
    ($msg:literal $(,)?) => {
        $crate::const_warn!(if true, $msg);
    };
    (if $cond:expr, $msg:literal $(,)?) => {
        $crate::__const_warn!(%if $cond, WARNING, $msg);
    };
}
#[doc(inline)]
pub use const_warn· as const_warn;

// Private arms of `const_warn!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __const_warn· {
    (%if $cond:expr, $name:ident, $msg:literal $(,)?) => {
        #[allow(dead_code)]
        const _: () = {
            struct __<const B: bool>;
            impl __<false> {
                const $name: () = ();
            }
            impl __<true> {
                #[deprecated(note = $msg)]
                const $name: () = ();
            }
            let _ = __::<{ $cond }>::$name;
        };
    };
}
#[doc(hidden)]
pub use __const_warn· as __const_warn;
