//
//! Defines [`impl_trait!`].
//

#[doc = crate::_tags!(code construction)]
/// A helper macro to concisely implement a few common utility traits.
#[doc = crate::_doc_meta!{
    location("code/util/synth", macro impl_trait),
}]
/// ## Traits supported
/// - FromStr
/// - Hash
/// - PartialEq (where other == &Self)
/// - fmt:: Debug, Display…
/// - fmt::Display+Error (common combination)
///
/// ## Features:
/// - Allows multiple types in a single invocation, separated by semicolon
/// - Supports types with or without lifetimes and generics.
/// - Comma between lifetimes and generics is optional but recommended for clarity.
/// - Requires the same formatting trait (`fmt::<trait>`) to be implemented for all generics.
///
/// ## Examples
/// ```
/// use devela::impl_trait;
///
/// struct S0(usize);
/// struct S1<T> { v: T }
/// struct S2<'a, T> { v: &'a T }
/// struct S3<T: Copy, const N: usize>{ v: [T; N] }
///
/// impl_trait![Hash for S0 |self, state| self.0.hash(state)];
///
/// // Note: assumes other == &Self
/// impl_trait![PartialEq for S0 |self, other| self.0 == other.0];
///
/// impl_trait![fmt::Binary for S1[T][T] where T |self, f| self.v.fmt(f)];
/// impl_trait!{fmt::Debug for
///     S1[T][T] where T;
///     S2['a, T]['a, T] where T;
///     S3[T: Copy, const N: usize][T, N] where T |self, f| {
///     write!(f, "S? {{ v: {:?} }}", self.v)
/// }}
/// ```
#[macro_export]
#[cfg_attr(cargo_primary_package, doc(hidden))]
macro_rules! impl_trait· {
    (FromStr<$err:ty> for
    $( $(#[$impl_meta:meta])* $type:ident
       $([$($decl:tt)+][$($args:tt)+ ])? $(where $($bounded:ident),+ )?
    );+
    | $s:ident | $expr:expr) => {
        $(
            $(#[$impl_meta])*
            impl< $($($decl)*)? > $crate::FromStr for $type $(<$($args)*>)?
            $(where $($bounded: $crate::FromStr,)+ )? {
                type Err = $err;
                fn from_str($s: &str) -> $crate::Result<Self, Self::Err> { $expr }
            }
        )+
    };
    (Hash for
     $( $(#[$impl_meta:meta])* $type:ident
        $([$($decl:tt)+][$($args:tt)+ ])? $(where $($bounded:ident),+ )?
     );+
     | $self:ident, $state:ident | $expr:expr) => {
        $(
            $(#[$impl_meta])*
            impl< $($($decl)*)? > $crate::Hash for $type $(<$($args)*>)?
            $(where $($bounded: $crate::Hash,)+ )? {
                fn hash<__H: $crate::Hasher>(&$self, $state: &mut __H) { $expr }
            }
        )+
    };
    (PartialEq for
     $( $(#[$impl_meta:meta])* $type:ident
         $([$($decl:tt)+][$($args:tt)+ ])? $(where $($bounded:ident),+ )?
     );+
     | $self:ident, $other:ident | $expr:expr) => {
        $(
            $(#[$impl_meta])*
            impl< $($($decl)*)? > $crate::PartialEq for $type $(<$($args)*>)?
            $(where $($bounded: $crate::PartialEq,)+ )? {
                fn eq(&$self, $other: &Self) -> bool { $expr }
            }
        )+
    };
    (fmt::Display+Error for
        $( $(#[$impl_meta:meta])* $type:ident
           $([$($decl:tt)+][$($args:tt)+ ])? $(where $($bounded:ident),+ )? );+
        | $self:ident, $f:ident | $expr:expr) => {
        $(
            $(#[$impl_meta])*
            impl< $($($decl)*)? > $crate::Display for $type $(<$($args)*>)?
            $(where $($bounded: $crate::Display,)+ )? {
                fn fmt(&$self, $f: &mut $crate::Formatter<'_>) -> $crate::FmtResult { $expr }
            }
            impl< $($($decl)*)? > $crate::Error for $type $(<$($args)*>)? {}
        )+
    };
    (fmt::$trait:ident for
     $( $(#[$impl_meta:meta])* $type:ident
        $([$($decl:tt)+][$($args:tt)+ ])? $(where $($bounded:ident),+ )?
     );+
     | $self:ident, $f:ident | $expr:expr) => {
        $(
            $(#[$impl_meta])*
            impl< $($($decl)*)? > ::core::fmt::$trait for $type $(<$($args)*>)?
            $(where $($bounded: $crate::$trait,)+ )? {
                fn fmt(&$self, $f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { $expr }
            }
        )+
    };
}
#[doc(inline)]
pub use impl_trait· as impl_trait;
