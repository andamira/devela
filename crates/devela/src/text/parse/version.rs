//
//! Parsing of [`Version`] and [`VersionFull`], and defines [`VersionSpelled`].
//
// These items are public through `code::source`, beside the other version types.
// They're defined here because they depend on the scanner.
//

use crate::{AsciiSet, TextCursor, TextIndex, TextRange, TextScanner};
use crate::{Version, VersionFull, is, unwrap, whilst};
use ::core::{
    cmp::Ordering,
    fmt::{Display, Formatter, Result as FmtResult},
};

/// The bytes of a pre-release or build identifier.
const IDENTIFIER: AsciiSet = unwrap![some AsciiSet::ALNUM.with_byte(b'-')];

#[doc = crate::_tags!(text parser error)]
/// Why a version couldn't be parsed.
#[doc = crate::_doc_meta!{
    location("code/source", enum VersionParseErrorKind),
    test_size_of2(VersionParseErrorKind = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VersionParseErrorKind {
    /// A numeric component doesn't start with a digit.
    ExpectedNumber,
    /// The dot between numeric components is missing.
    ExpectedDot,
    /// A number has a leading zero.
    LeadingZero,
    /// A numeric component is greater than [`u16::MAX`].
    Overflow,
    /// A pre-release or build identifier is empty.
    EmptyIdentifier,
    /// The version is followed by something else.
    TrailingInput,
}

#[doc = crate::_tags!(text parser error)]
/// A version parsing failure paired with its cursor location.
#[doc = crate::_doc_meta!{
    location("code/source", struct VersionParseError),
    test_size_of2(VersionParseError = {
        64: 8 align 4, 32: 8 align 4, 16a1: 5 align 1, 16a2: 6 align 2,
    }; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VersionParseError {
    /// Cursor at which the failure was detected.
    pub at: TextCursor,
    /// Failure category.
    pub kind: VersionParseErrorKind,
}
crate::impl_trait![fmt::Display+Error for VersionParseError |self, f| {
    use VersionParseErrorKind as K;
    let reason = match self.kind {
        K::ExpectedNumber => "expected a number",
        K::ExpectedDot => "expected a dot",
        K::LeadingZero => "leading zero",
        K::Overflow => "number too large",
        K::EmptyIdentifier => "empty identifier",
        K::TrailingInput => "unexpected additional input",
    };
    write!(f, "invalid version at byte {}: {reason}", self.at.index.0)
}];

impl VersionParseError {
    const fn new(at: TextCursor, kind: VersionParseErrorKind) -> Self {
        Self { at, kind }
    }
}

impl Version {
    /// Parses exactly `MAJOR.MINOR.PATCH`.
    ///
    /// Nothing else is accepted: no spaces, `v` prefix, pre-release or build metadata.
    /// See [`VersionFull::parse`] for the metadata.
    ///
    /// # Errors
    /// Returns the reason and the position of the first problem.
    ///
    /// # Examples
    /// ```
    /// use devela::{Version, VersionParseErrorKind};
    ///
    /// assert_eq!(Version::parse("1.101.0"), Ok(Version::new(1, 101, 0)));
    ///
    /// let error = Version::parse("1.101").unwrap_err();
    /// assert_eq!(error.kind, VersionParseErrorKind::ExpectedDot);
    /// assert_eq!(error.at.index.0, 5);
    /// ```
    pub const fn parse(text: &str) -> Result<Self, VersionParseError> {
        let mut scanner = TextScanner::new(text);
        let version = unwrap![ok? parse_core(&mut scanner)];
        is! { !scanner.is_eof(), return Err(error(&scanner, VersionParseErrorKind::TrailingInput)) }
        Ok(version)
    }
}

impl<'a> VersionFull<'a> {
    /// Parses exactly `MAJOR.MINOR.PATCH[-PRE][+BUILD]`, as defined by
    /// [Semantic Versioning](https://semver.org/).
    ///
    /// The metadata is borrowed from `text`. Each numeric component must fit in a [`u16`].
    ///
    /// # Errors
    /// Returns the reason and the position of the first problem.
    ///
    /// # Examples
    /// ```
    /// use devela::VersionFull;
    ///
    /// let version = VersionFull::parse("1.100.1-mos.1+abc").unwrap();
    /// assert_eq!(version.pre, Some("mos.1"));
    /// assert_eq!(version.build, Some("abc"));
    /// ```
    pub const fn parse(text: &'a str) -> Result<Self, VersionParseError> {
        let mut scanner = TextScanner::new(text);
        let mut full = Self::from_version(unwrap![ok? parse_core(&mut scanner)]);
        if scanner.eat_byte(b'-') {
            full.pre = Some(unwrap![ok? parse_identifiers(&mut scanner, true)]);
        }
        if scanner.eat_byte(b'+') {
            full.build = Some(unwrap![ok? parse_identifiers(&mut scanner, false)]);
        }
        is! { !scanner.is_eof(), return Err(error(&scanner, VersionParseErrorKind::TrailingInput)) }
        Ok(full)
    }
}

#[doc = crate::_tags!(code)]
/// How to read the suffix of a [`VersionSpelled`] when comparing.
#[doc = crate::_doc_meta!{
    location("code/source", enum VersionSuffix),
    test_size_of2(VersionSuffix = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VersionSuffix {
    /// A pre-release, which comes *before* its numbers, as in Semantic Versioning.
    PreRelease,
    /// A revision, which comes *after* its numbers, as in `1.100.1-mos.1`.
    Revision,
}

#[doc = crate::_tags!(code)]
/// A version as a project writes it, following Semantic Versioning or not.
#[doc = crate::_doc_meta!{
    location("code/source", struct VersionSpelled),
    test_size_of2(VersionSpelled = {
        64: 64 align 8, 32: 36 align 4, 16a1: 21 align 1, 16a2: 22 align 2,
    }; niche Option),
}]
/// It's an optional `v`, one to four numbers, an optional suffix after `-` or `_`,
/// and optional build metadata after `+`.
///
/// It keeps the original text, and doesn't decide what the suffix means:
/// the caller chooses that when comparing, with [`cmp_as`][Self::cmp_as].
///
/// Equality is about the spelling: `1.101` and `1.101.0` are different values
/// which compare as [`Equal`][Ordering::Equal].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VersionSpelled<'a> {
    text: &'a str,
    version: Version,
    revision: u16,
    components: u8,
    suffix: Option<&'a str>,
    build: Option<&'a str>,
}
impl Display for VersionSpelled<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.text)
    }
}

impl<'a> VersionSpelled<'a> {
    /// Parses a whole version, keeping how it was written.
    ///
    /// Leading zeros are accepted. Missing numbers count as zero.
    ///
    /// # Errors
    /// Returns the reason and the position of the first problem.
    ///
    /// # Examples
    /// ```
    /// use devela::{Version, VersionSpelled};
    ///
    /// let esp = VersionSpelled::parse("1.88.0.0").unwrap();
    /// assert_eq!(esp.version(), Version::new(1, 88, 0));
    /// assert_eq!((esp.components(), esp.revision()), (4, 0));
    ///
    /// let mos = VersionSpelled::parse("v1.100.1-mos.1").unwrap();
    /// assert_eq!(mos.suffix(), Some("mos.1"));
    /// assert_eq!(mos.as_str(), "v1.100.1-mos.1");
    /// ```
    pub const fn parse(text: &'a str) -> Result<Self, VersionParseError> {
        let mut scanner = TextScanner::new(text);
        let _ = scanner.eat_byte(b'v');
        let mut parts = [0; 4];
        let mut components = 0;
        loop {
            parts[components] = unwrap![ok? parse_number(&mut scanner, true)];
            components += 1;
            is! { components == 4 || !scanner.eat_byte(b'.'), break }
        }
        let mut suffix = None;
        if scanner.eat_byte(b'-') || scanner.eat_byte(b'_') {
            suffix = Some(unwrap![ok? parse_identifiers(&mut scanner, false)]);
        }
        let mut build = None;
        if scanner.eat_byte(b'+') {
            build = Some(unwrap![ok? parse_identifiers(&mut scanner, false)]);
        }
        is! { !scanner.is_eof(), return Err(error(&scanner, VersionParseErrorKind::TrailingInput)) }
        Ok(Self {
            text,
            version: Version::new(parts[0], parts[1], parts[2]),
            revision: parts[3],
            components: components as u8,
            suffix,
            build,
        })
    }

    /// Finds the first version in `text`, and where it is.
    ///
    /// See [`find_from`][Self::find_from] for what counts as one.
    ///
    /// # Examples
    /// ```
    /// use devela::{Version, VersionSpelled};
    ///
    /// let output = "rustc 1.101.0-nightly (abc123 2027-01-01)";
    /// let (range, found) = VersionSpelled::find(output).unwrap();
    /// assert_eq!(found.as_str(), "1.101.0-nightly");
    /// assert_eq!(found.version(), Version::new(1, 101, 0));
    /// assert_eq!((range.start.0, range.end.0), (6, 21));
    /// ```
    #[must_use]
    pub const fn find(text: &'a str) -> Option<(TextRange, Self)> {
        Self::find_from(text, TextIndex(0))
    }

    /// Finds the next version in `text` starting at the byte `from`, and where it is.
    ///
    /// To find the following one, pass the end of the returned range.
    ///
    /// A version found this way:
    /// - has at least two numbers, and is accepted by [`parse`][Self::parse].
    /// - doesn't follow a letter, a digit or a dot, so there's none in `x86_64`.
    /// - has no letter right after its numbers, so there's none in `2.0GHz` or `3.12.0rc1`.
    ///
    /// It ends before a final dot, and its suffix ends before a `_`.
    ///
    /// Decimal numbers and IPv4 addresses are written like versions, and are found too.
    ///
    /// # Examples
    /// ```
    /// use devela::VersionSpelled;
    ///
    /// let output = "rustc 1.88.0-nightly (ddf4f6c 2025-06-26) (1.88.0.0)";
    /// let (range, _) = VersionSpelled::find(output).unwrap();
    /// let (_, next) = VersionSpelled::find_from(output, range.end).unwrap();
    /// assert_eq!(next.as_str(), "1.88.0.0");
    /// ```
    #[must_use]
    pub const fn find_from(text: &'a str, from: TextIndex) -> Option<(TextRange, Self)> {
        let bytes = text.as_bytes();
        let scanner = TextScanner::new(text);
        let mut start = from.as_usize();
        while start < bytes.len() {
            let glued =
                start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'.');
            if !glued && let Some(end) = version_end(bytes, start) {
                let range = TextRange::from_prim(start as u32, end as u32);
                if let Ok(version) = Self::parse(unwrap![some scanner.slice_str(range)])
                    && version.components >= 2
                {
                    return Some((range, version));
                }
            }
            start += 1;
        }
        None
    }

    /// The text it was parsed from.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.text
    }
    /// The first three numbers.
    pub const fn version(self) -> Version {
        self.version
    }
    /// The fourth number, or zero if there's none.
    #[must_use]
    pub const fn revision(self) -> u16 {
        self.revision
    }
    /// How many numbers were written, from 1 to 4.
    #[must_use]
    pub const fn components(self) -> u8 {
        self.components
    }
    /// What follows `-` or `_`.
    #[must_use]
    pub const fn suffix(self) -> Option<&'a str> {
        self.suffix
    }
    /// What follows `+`.
    #[must_use]
    pub const fn build(self) -> Option<&'a str> {
        self.build
    }

    /// Checks that it's written as Semantic Versioning requires.
    ///
    /// # Errors
    /// Returns the first way in which it doesn't comply.
    ///
    /// # Examples
    /// ```
    /// use devela::VersionSpelled;
    ///
    /// assert!(VersionSpelled::parse("0.32.0-wip").unwrap().semver().is_ok());
    /// assert!(VersionSpelled::parse("1.100.0.0").unwrap().semver().is_err());
    /// ```
    pub const fn semver(self) -> Result<VersionFull<'a>, VersionParseError> {
        VersionFull::parse(self.text)
    }

    /// Compares the four numbers, and then the suffixes, read as `meaning`.
    ///
    /// Suffixes compare by their dot-separated identifiers, as pre-releases do in
    /// Semantic Versioning, so `mos.2` is lower than `mos.10`.
    /// The `v` prefix, the separator of the suffix and the build metadata are ignored.
    ///
    /// # Examples
    /// ```
    /// use devela::{VersionSpelled, VersionSuffix};
    /// use core::cmp::Ordering;
    ///
    /// let base = VersionSpelled::parse("1.100.1").unwrap();
    /// let mos = VersionSpelled::parse("v1.100.1-mos.1").unwrap();
    ///
    /// assert_eq!(mos.cmp_as(base, VersionSuffix::Revision), Ordering::Greater);
    /// assert_eq!(mos.cmp_as(base, VersionSuffix::PreRelease), Ordering::Less);
    /// ```
    #[must_use]
    pub const fn cmp_as(self, other: VersionSpelled, meaning: VersionSuffix) -> Ordering {
        let core = VersionFull::from_version(self.version)
            .cmp_precedence(VersionFull::from_version(other.version));
        is! { !matches!(core, Ordering::Equal), return core }
        if self.revision != other.revision {
            return is! { self.revision < other.revision, Ordering::Less, Ordering::Greater };
        }
        let order = match (self.suffix, other.suffix) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Less,
            (Some(_), None) => Ordering::Greater,
            // with equal numbers, the precedence is that of the suffixes
            (Some(a), Some(b)) => {
                let full = VersionFull::from_version(self.version);
                return full.with_pre(a).cmp_precedence(full.with_pre(b));
            }
        };
        match meaning {
            VersionSuffix::Revision => order,
            VersionSuffix::PreRelease => order.reverse(),
        }
    }
}

const fn error(scanner: &TextScanner, kind: VersionParseErrorKind) -> VersionParseError {
    VersionParseError::new(scanner.mark(), kind)
}

const fn parse_core(scanner: &mut TextScanner) -> Result<Version, VersionParseError> {
    let mut parts = [0; 3];
    whilst! { i in 0..3; {
        if i > 0 && !scanner.eat_byte(b'.') {
            return Err(error(scanner, VersionParseErrorKind::ExpectedDot));
        }
        parts[i] = unwrap![ok? parse_number(scanner, false)];
    }}
    Ok(Version::from_array(parts))
}

const fn parse_number(scanner: &mut TextScanner, zeros: bool) -> Result<u16, VersionParseError> {
    let start = scanner.mark();
    let leading_zero =
        matches!((scanner.peek_byte(), scanner.peek_byte_at(1)), (Some(b'0'), Some(b'0'..=b'9')));
    let kind = match scanner.take_ascii_u64() {
        Ok(None) => VersionParseErrorKind::ExpectedNumber,
        Ok(Some(_)) if leading_zero && !zeros => VersionParseErrorKind::LeadingZero,
        Ok(Some(n)) if n <= u16::MAX as u64 => return Ok(n as u16),
        Ok(Some(_)) => VersionParseErrorKind::Overflow,
        // the only way for it to fail
        Err(_) => VersionParseErrorKind::Overflow,
    };
    Err(VersionParseError::new(start, kind))
}

/// Parses dot-separated identifiers, returning them as one slice.
///
/// Numeric identifiers of a pre-release can't have leading zeros.
const fn parse_identifiers<'a>(
    scanner: &mut TextScanner<'a>,
    is_pre: bool,
) -> Result<&'a str, VersionParseError> {
    let start = scanner.mark();
    loop {
        let at = scanner.mark();
        let Some(range) = scanner.take_ascii_set(IDENTIFIER) else {
            return Err(error(scanner, VersionParseErrorKind::EmptyIdentifier));
        };
        if is_pre && has_leading_zero(scanner.slice(range)) {
            return Err(VersionParseError::new(at, VersionParseErrorKind::LeadingZero));
        }
        is! { !scanner.eat_byte(b'.'), break }
    }
    let range = scanner.range_from(start);
    Ok(unwrap![some scanner.slice_str(range)])
}
/// Whether it's a number written with leading zeros.
const fn has_leading_zero(identifier: &[u8]) -> bool {
    is! { identifier.len() < 2 || identifier[0] != b'0', return false }
    whilst! { i in 1..identifier.len(); { is! { !identifier[i].is_ascii_digit(), return false } }}
    true
}

/// Returns where the version starting at `start` would end, if one could start there.
const fn version_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut end = start;
    is! { bytes[end] == b'v', end += 1 }
    is! { !is_digit_at(bytes, end), return None }
    loop {
        while is_digit_at(bytes, end) {
            end += 1;
        }
        is! { end < bytes.len() && bytes[end] == b'.' && is_digit_at(bytes, end + 1), end += 1, break }
    }
    is! { end < bytes.len() && bytes[end].is_ascii_alphabetic(), return None }
    if end < bytes.len() && matches!(bytes[end], b'-' | b'_') {
        end = identifiers_end(bytes, end);
    }
    if end < bytes.len() && bytes[end] == b'+' {
        end = identifiers_end(bytes, end);
    }
    Some(end)
}
/// Returns the end of the identifiers after the separator at `at`,
/// or `at` if there are none.
const fn identifiers_end(bytes: &[u8], at: usize) -> usize {
    let mut end = at;
    // each turn takes a separator and the identifier after it
    while is_identifier_at(bytes, end + 1) {
        end += 1;
        while is_identifier_at(bytes, end) {
            end += 1;
        }
        is! { !(end < bytes.len() && bytes[end] == b'.'), break }
    }
    end
}
const fn is_digit_at(bytes: &[u8], at: usize) -> bool {
    at < bytes.len() && bytes[at].is_ascii_digit()
}
const fn is_identifier_at(bytes: &[u8], at: usize) -> bool {
    at < bytes.len() && IDENTIFIER.contains_byte(bytes[at])
}

#[cfg(test)]
mod _test {
    use super::VersionParseErrorKind as K;
    use crate::{Version, VersionFull};

    #[test]
    #[cfg(feature = "std")]
    fn valid_versions_read_back_as_written() {
        for text in [
            "0.0.0",
            "1.101.0-dev",
            "1.101.0-nightly",
            "0.32.0-wip",
            "1.100.1-mos.1",
            "65535.65535.65535",
            "1.0.0-0.3.7",
            "1.0.0-0a.x-y-.--",
            "1.0.0+001",
            "1.0.0-rc.1+build.01",
        ] {
            let version = VersionFull::parse(text).unwrap();
            assert_eq!(std::format!("{version}"), text);
        }
    }
    #[test]
    fn errors_and_positions() {
        for (text, kind, at) in [
            ("", K::ExpectedNumber, 0),
            ("v1.100.1", K::ExpectedNumber, 0),
            (" 1.0.0", K::ExpectedNumber, 0),
            ("1..0", K::ExpectedNumber, 2),
            ("1.101", K::ExpectedDot, 5),
            ("01.0.0", K::LeadingZero, 0),
            ("1.00.0", K::LeadingZero, 2),
            ("1.65536.0", K::Overflow, 2),
            ("1.0.99999999999999999999", K::Overflow, 4),
            ("1.100.0.0", K::TrailingInput, 7),
            ("1.0.0 ", K::TrailingInput, 5),
            ("1.0.0-a_b", K::TrailingInput, 7),
            ("1.0.0+a+b", K::TrailingInput, 7),
            ("1.0.0-", K::EmptyIdentifier, 6),
            ("1.0.0-a..b", K::EmptyIdentifier, 8),
            ("1.0.0-a.", K::EmptyIdentifier, 8),
            ("1.0.0-+a", K::EmptyIdentifier, 6),
            ("1.0.0+", K::EmptyIdentifier, 6),
            ("1.0.0-rc.01", K::LeadingZero, 9),
        ] {
            let error = VersionFull::parse(text).unwrap_err();
            assert_eq!((error.kind, error.at.index.0), (kind, at), "{text:?}");
        }
    }
    #[test]
    fn versions_as_projects_write_them() {
        use crate::{VersionSpelled, VersionSuffix};
        for (text, numbers, components, suffix) in [
            ("1.101", [1, 101, 0, 0], 2, None),
            ("1.101.0-nightly", [1, 101, 0, 0], 3, Some("nightly")),
            ("1.100.0.0", [1, 100, 0, 0], 4, None),
            ("v1.100.1-mos.1", [1, 100, 1, 0], 3, Some("mos.1")),
            ("v0.12.0-esp32-20241016", [0, 12, 0, 0], 3, Some("esp32-20241016")),
            ("14.2.0_20241119", [14, 2, 0, 0], 3, Some("20241119")),
            ("v5.5-dev-1234-gabcdef", [5, 5, 0, 0], 2, Some("dev-1234-gabcdef")),
            ("2027.01.01", [2027, 1, 1, 0], 3, None),
        ] {
            let v = VersionSpelled::parse(text).unwrap();
            let Version { major, minor, patch } = v.version();
            assert_eq!([major, minor, patch, v.revision()], numbers, "{text}");
            assert_eq!((v.components(), v.suffix(), v.as_str()), (components, suffix, text));
        }
        for (text, kind, at) in [
            ("v", K::ExpectedNumber, 1),
            ("V1.0", K::ExpectedNumber, 0),
            ("esp-14.2.0", K::ExpectedNumber, 0),
            ("1.", K::ExpectedNumber, 2),
            ("1.2.3.4.5", K::TrailingInput, 7),
            ("1.0.20241016", K::Overflow, 4),
            ("1.0-", K::EmptyIdentifier, 4),
        ] {
            let error = VersionSpelled::parse(text).unwrap_err();
            assert_eq!((error.kind, error.at.index.0), (kind, at), "{text:?}");
        }
        let chain =
            ["1.100", "1.100.0.1", "1.100.1", "1.100.1-mos.2", "v1.100.1-mos.10", "1.100.2"]
                .map(|text| VersionSpelled::parse(text).unwrap());
        for pair in chain.windows(2) {
            assert!(pair[0].cmp_as(pair[1], VersionSuffix::Revision).is_lt(), "{pair:?}");
            assert!(pair[1].cmp_as(pair[0], VersionSuffix::Revision).is_gt(), "{pair:?}");
        }
    }
    #[test]
    #[cfg(feature = "std")]
    fn versions_inside_other_text() {
        use crate::{TextIndex, VersionSpelled};
        fn all(text: &str) -> std::vec::Vec<&str> {
            let (mut found, mut from) = (std::vec::Vec::new(), TextIndex(0));
            while let Some((range, version)) = VersionSpelled::find_from(text, from) {
                assert_eq!(&text[range.start.as_usize()..range.end.as_usize()], version.as_str());
                found.push(version.as_str());
                from = range.end;
            }
            found
        }
        for (text, expected) in [
            ("cargo 1.100.1 (abc123 2026-01-01)", &["1.100.1"][..]),
            ("gcc (crosstool-NG esp-14.2.0_20241119) 14.2.0", &["14.2.0_20241119", "14.2.0"]),
            ("clang version 19.1.2 (esp-19.1.2_20250225)", &["19.1.2", "19.1.2_20250225"]),
            ("Open On-Chip Debugger v0.12.0-esp32-20241016", &["v0.12.0-esp32-20241016"]),
            ("ESP-IDF v5.5-dev-1234-gabcdef-dirty", &["v5.5-dev-1234-gabcdef-dirty"]),
            ("git version 2.43.0.windows.1", &["2.43.0"]),
            ("Use 1.101. Or 1.2.3-rc.1.", &["1.101", "1.2.3-rc.1"]),
            ("libfoo-1.2+build.5, tool_3.4", &["1.2+build.5", "3.4"]),
            ("1.2.3- and 4.5+", &["1.2.3", "4.5"]),
            ("ping 127.0.0.1 took 0.5 ms", &["127.0.0.1", "0.5"]),
            ("x86_64 i686 2027-01-01 2.0GHz 3.12.0rc1 rev1.2 a.1.2", &[]),
            ("1.2.3.4.5 1.0.20241016 v 7 .", &[]),
            ("é 1.0 — 2.0é", &["1.0", "2.0"]),
            ("", &[]),
        ] {
            assert_eq!(all(text), expected, "{text:?}");
        }
        assert_eq!(VersionSpelled::find_from("1.0", TextIndex(9)), None);
        // starting in the middle of one doesn't find its tail
        assert_eq!(VersionSpelled::find_from("10.2.3", TextIndex(1)), None);
    }
    #[test]
    fn core_only_and_const() {
        const VERSION: Version = match Version::parse("1.100.0") {
            Ok(v) => v,
            Err(_) => panic!(),
        };
        assert_eq!(VERSION, Version::new(1, 100, 0));
        assert_eq!(Version::parse("1.0.0-dev").unwrap_err().kind, K::TrailingInput);
    }
}
