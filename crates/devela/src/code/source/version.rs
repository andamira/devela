//
//! Defines [`Version`] and [`VersionFull`].
//

use crate::{ConstInit, impl_trait, is, whilst};
use ::core::{
    cmp::Ordering,
    fmt::{Display, Formatter, Result as FmtResult},
};

#[doc = crate::_tags!(code)]
/// A compact three-part semantic version core.
#[doc = crate::_doc_meta!{
    location("code/source", struct Version),
    test_size_of2(Version = {
        64: 6 align 2, 32: 6 align 2, 16a1: 6 align 1, 16a2: 6 align 2,
    }; niche !Option),
}]
/// Stores the numeric `major.minor.patch` part of a semantic version.
///
/// This type intentionally does not store pre-release or build metadata.
/// It is suitable for compact API versions, backend versions, format versions,
/// and crate-like version identifiers where the numeric components are enough.
///
/// For versions below `1.0.0`, compatibility policy is project-defined:
/// `minor` may still mark breaking changes.
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// The incompatible change component.
    pub major: u16,
    /// The compatible feature component.
    pub minor: u16,
    /// The compatible fix component.
    pub patch: u16,
}

impl ConstInit for Version {
    const INIT: Self = Self::ZERO;
}
impl_trait! { fmt::Display for Version |self, f| {
    write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
}}

impl Version {
    /// The zero version: `0.0.0`.º
    pub const ZERO: Self = Self::new(0, 0, 0);

    /// The first stable version: `1.0.0`.
    pub const ONE: Self = Self::new(1, 0, 0);

    /// Returns a new version from its three numeric components.
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self { major, minor, patch }
    }

    /// Returns a version from an array of components.
    pub const fn from_array(version: [u16; 3]) -> Self {
        let [major, minor, patch] = version;
        Self::new(major, minor, patch)
    }
    /// Returns the version components as `[major, minor, patch]`.
    #[must_use]
    pub const fn to_array(self) -> [u16; 3] {
        [self.major, self.minor, self.patch]
    }

    /// Returns `true` if all components are zero.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.major == 0 && self.minor == 0 && self.patch == 0
    }

    /// Returns a copy with a different major component.
    pub const fn with_major(self, major: u16) -> Self {
        Self { major, ..self }
    }
    /// Returns a copy with a different minor component.
    pub const fn with_minor(self, minor: u16) -> Self {
        Self { minor, ..self }
    }
    /// Returns a copy with a different patch component.
    pub const fn with_patch(self, patch: u16) -> Self {
        Self { patch, ..self }
    }

    /// Returns the next major version, resetting minor and patch to zero.
    pub const fn next_major(self) -> Self {
        Self::new(self.major.saturating_add(1), 0, 0)
    }
    /// Returns the next minor version, resetting patch to zero.
    pub const fn next_minor(self) -> Self {
        Self::new(self.major, self.minor.saturating_add(1), 0)
    }
    /// Returns the next patch version.
    pub const fn next_patch(self) -> Self {
        Self::new(self.major, self.minor, self.patch.saturating_add(1))
    }
}

#[doc = crate::_tags!(code)]
/// A semantic version with optional borrowed metadata.
#[doc = crate::_doc_meta!{
    location("code/source", struct VersionFull),
    test_size_of2(VersionFull = {
        64: 40 align 8, 32: 24 align 4, 16a1: 14 align 1, 16a2: 14 align 2,
    }; niche !Option),
}]
/// Extends [`Version`] with optional pre-release and build metadata.
///
/// Formats as:
/// - `major.minor.patch`
/// - `major.minor.patch-pre`
/// - `major.minor.patch+build`
/// - `major.minor.patch-pre+build`
///
/// The derived order and equality are structural: they compare the fields as they are,
/// and are meant for keys and sorting. To know which version comes first use
/// [`cmp_precedence`][Self::cmp_precedence].
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VersionFull<'a> {
    /// The numeric version core.
    pub version: Version,
    /// Optional pre-release metadata, written after `-`.
    pub pre: Option<&'a str>,
    /// Optional build metadata, written after `+`.
    pub build: Option<&'a str>,
}
impl<'a> ConstInit for VersionFull<'a> {
    const INIT: Self = Self::ZERO;
}
impl Display for VersionFull<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        Display::fmt(&self.version, f)?;
        is! { let Some(pre) = self.pre, write!(f, "-{pre}")?; }
        is! { let Some(build) = self.build, write!(f, "+{build}")?; }
        Ok(())
    }
}

// Constructors and setters
impl<'a> VersionFull<'a> {
    /// The zero version: `0.0.0`.
    pub const ZERO: Self = Self::from_version(Version::ZERO);

    /// Returns a new version from its three numeric components.
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self::from_version(Version::new(major, minor, patch))
    }
    /// Returns a full version with no metadata.
    pub const fn from_version(version: Version) -> Self {
        Self { version, pre: None, build: None }
    }
    /// Returns a full version from all components.
    pub const fn with(version: Version, pre: Option<&'a str>, build: Option<&'a str>) -> Self {
        Self { version, pre, build }
    }
    /// Returns the numeric version core.
    pub const fn version(self) -> Version {
        self.version
    }
    /// Returns a copy with pre-release metadata.
    pub const fn with_pre(mut self, pre: &'a str) -> Self {
        self.pre = Some(pre);
        self
    }
    /// Returns a copy without pre-release metadata.
    pub const fn without_pre(mut self) -> Self {
        self.pre = None;
        self
    }
    /// Returns a copy with build metadata.
    pub const fn with_build(mut self, build: &'a str) -> Self {
        self.build = Some(build);
        self
    }
    /// Returns a copy without build metadata.
    pub const fn without_build(mut self) -> Self {
        self.build = None;
        self
    }
    /// Returns `true` if no metadata is present.
    #[must_use]
    pub const fn is_core(self) -> bool {
        self.pre.is_none() && self.build.is_none()
    }
}

// Precedence
impl VersionFull<'_> {
    /// Compares the precedence of two versions, as defined by
    /// [Semantic Versioning](https://semver.org/#spec-item-11).
    ///
    /// - The numeric components are compared first.
    /// - A pre-release has lower precedence than its release.
    /// - Pre-releases are compared by their dot-separated identifiers:
    ///   numeric ones by value, and lower than the rest, which are compared in ASCII order.
    ///   If all are equal, fewer identifiers have lower precedence.
    /// - Build metadata is ignored.
    ///
    /// So `Equal` doesn't imply `==`. The metadata is not validated.
    ///
    /// # Examples
    /// ```
    /// use core::cmp::Ordering;
    /// use devela::VersionFull;
    ///
    /// let release = VersionFull::new(1, 0, 0);
    /// let alpha = release.with_pre("alpha");
    /// assert_eq!(alpha.cmp_precedence(release), Ordering::Less);
    /// assert_eq!(release.with_build("a").cmp_precedence(release), Ordering::Equal);
    /// ```
    #[must_use]
    pub const fn cmp_precedence(self, other: VersionFull) -> Ordering {
        let (a, b) = (self.version.to_array(), other.version.to_array());
        whilst! { i in 0..3; {
            is! { a[i] < b[i], return Ordering::Less }
            is! { a[i] > b[i], return Ordering::Greater }
        }}
        match (self.pre, other.pre) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(a), Some(b)) => cmp_pre(a.as_bytes(), b.as_bytes()),
        }
    }
}

/// Compares two pre-releases, identifier by identifier.
const fn cmp_pre(mut a: &[u8], mut b: &[u8]) -> Ordering {
    loop {
        let (ident_a, rest_a) = split_ident(a);
        let (ident_b, rest_b) = split_ident(b);
        let order = cmp_ident(ident_a, ident_b);
        is! { !matches!(order, Ordering::Equal), return order }
        match (rest_a, rest_b) {
            (Some(next_a), Some(next_b)) => (a, b) = (next_a, next_b),
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}
/// Splits at the first dot, returning the identifier and what follows the dot.
const fn split_ident(pre: &[u8]) -> (&[u8], Option<&[u8]>) {
    whilst! { i in 0..pre.len(); {
        if pre[i] == b'.' {
            let (ident, rest) = pre.split_at(i);
            return (ident, Some(rest.split_at(1).1));
        }
    }}
    (pre, None)
}
const fn cmp_ident(a: &[u8], b: &[u8]) -> Ordering {
    match (is_numeric(a), is_numeric(b)) {
        (true, true) => {
            // Without leading zeros the longer number is the greater, so it can't overflow.
            let (a, b) = (trim_zeros(a), trim_zeros(b));
            if a.len() < b.len() {
                Ordering::Less
            } else if a.len() > b.len() {
                Ordering::Greater
            } else {
                cmp_ascii(a, b)
            }
        }
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => cmp_ascii(a, b),
    }
}
const fn is_numeric(ident: &[u8]) -> bool {
    whilst! { i in 0..ident.len(); { is! { !ident[i].is_ascii_digit(), return false } }}
    !ident.is_empty()
}
const fn trim_zeros(mut number: &[u8]) -> &[u8] {
    while let [b'0', rest @ ..] = number {
        number = rest;
    }
    number
}
/// Lexicographic order of bytes.
const fn cmp_ascii(a: &[u8], b: &[u8]) -> Ordering {
    let len = if a.len() < b.len() { a.len() } else { b.len() };
    whilst! { i in 0..len; {
        is! { a[i] < b[i], return Ordering::Less }
        is! { a[i] > b[i], return Ordering::Greater }
    }}
    if a.len() < b.len() {
        Ordering::Less
    } else if a.len() > b.len() {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

impl From<Version> for VersionFull<'_> {
    fn from(v: Version) -> Self {
        Self::from_version(v)
    }
}
impl From<VersionFull<'_>> for Version {
    fn from(v: VersionFull) -> Self {
        v.version()
    }
}

#[cfg(test)]
mod _test {
    use super::{Ordering, VersionFull};

    const fn v(patch: u16, pre: &str) -> VersionFull<'_> {
        VersionFull::new(1, 0, patch).with_pre(pre)
    }
    /// Checks that each version precedes all the following ones, in both directions.
    fn assert_ascending(versions: &[VersionFull]) {
        for (i, &a) in versions.iter().enumerate() {
            for (j, &b) in versions.iter().enumerate() {
                assert_eq!(a.cmp_precedence(b), i.cmp(&j), "{a} <=> {b}");
            }
        }
    }

    #[test]
    fn precedence_of_the_specification() {
        assert_ascending(&[
            v(0, "alpha"),
            v(0, "alpha.1"),
            v(0, "alpha.beta"),
            v(0, "beta"),
            v(0, "beta.2"),
            v(0, "beta.11"),
            v(0, "rc.1"),
            VersionFull::new(1, 0, 0),
            VersionFull::new(1, 0, 1),
            VersionFull::new(1, 1, 0),
            VersionFull::new(2, 0, 0),
        ]);
    }
    #[test]
    fn precedence_of_channels_and_revisions() {
        assert_ascending(&[v(0, "dev"), v(0, "nightly"), v(0, "wip"), v(0, "wip.1")]);
        assert_ascending(&[v(1, "mos.1"), v(1, "mos.2"), VersionFull::new(1, 0, 1)]);
    }
    #[test]
    fn numbers_of_any_length() {
        assert_ascending(&[
            v(0, "2"),
            v(0, "10"),
            v(0, "18446744073709551616"),
            v(0, "18446744073709551617"),
            v(0, "-1"),
        ]);
    }
    #[test]
    fn build_metadata_is_ignored() {
        const A: VersionFull = v(0, "rc").with_build("a");
        const ORDER: Ordering = A.cmp_precedence(v(0, "rc").with_build("b"));
        assert_eq!(ORDER, Ordering::Equal);
        assert_ne!(A, v(0, "rc").with_build("b"));
    }
}
