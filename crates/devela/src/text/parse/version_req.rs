//
//! Defines [`VersionReq`], [`VersionComparator`], [`VersionComparators`] and [`VersionOp`].
//
// These items are public through `code::source`, beside the other version types.
// They're defined here because they depend on the scanner.
//
// Parsing only records what's written. Each way of interpreting it is a separate method.
//

use crate::{IteratorFused, TextCursor, TextIndex, TextScanner, Version, VersionFull};
use crate::{VersionParseError, VersionParseErrorKind, VersionSpelled, is, unwrap, whilst};
use ::core::{
    cmp::Ordering,
    fmt::{Display, Formatter, Result as FmtResult},
};

#[doc = crate::_tags!(code)]
/// The operator written in a [`VersionComparator`].
#[doc = crate::_doc_meta!{
    location("code/source", enum VersionOp),
    test_size_of(VersionOp = 1|8; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VersionOp {
    /// `^`: at least this, with the same first number which isn't zero.
    Caret,
    /// `~`: at least this, with the same first two numbers, or the first if it's alone.
    Tilde,
    /// `=`
    Exact,
    /// `<`
    Less,
    /// `<=`
    LessEq,
    /// `>`
    Greater,
    /// `>=`
    GreaterEq,
}

#[doc = crate::_tags!(code)]
/// One condition of a [`VersionReq`], as written.
#[doc = crate::_doc_meta!{
    location("code/source", struct VersionComparator),
    #[cfg(target_pointer_width = "32")]
    test_size_of(VersionComparator = 40|320; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(VersionComparator = 72|576; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VersionComparator<'a> {
    /// The operator, or `None` if there's none.
    pub op: Option<VersionOp>,
    /// The version it compares with.
    pub version: VersionSpelled<'a>,
}

#[doc = crate::_tags!(code)]
/// A version requirement, such as `>=1.100, <2`.
#[doc = crate::_doc_meta!{
    location("code/source", struct VersionReq),
    #[cfg(target_pointer_width = "32")]
    test_size_of(VersionReq = 8|64; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(VersionReq = 16|128; niche Option),
}]
/// It's one or more comparators separated by commas, all of which must hold.
/// Each one is an optional [`VersionOp`] and a [`VersionSpelled`].
/// Wildcards such as `1.*` aren't supported.
///
/// It borrows the text and allocates nothing.
///
/// # Matching
/// A comparison only looks at the numbers written in the requirement,
/// so `=1.88.0` holds for `1.88.0.1`, and `>1.88.0` doesn't.
///
/// What a suffix means, and what a version without an operator asks for,
/// depends on the method:
///
/// | method                                           | no operator | suffix       |
/// |--------------------------------------------------|-------------|--------------|
/// | [`matches_cargo`][Self::matches_cargo]           | `^`         | pre-release  |
/// | [`matches_minimum`][Self::matches_minimum]       | `>=`        | ignored      |
/// | [`matches_revisions`][Self::matches_revisions]   | `=`         | revision     |
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VersionReq<'a> {
    text: &'a str,
}
impl Display for VersionReq<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.text)
    }
}

#[doc = crate::_tags!(code iterator)]
/// The comparators of a [`VersionReq`].
#[doc = crate::_doc_meta!{
    location("code/source", struct VersionComparators),
    #[cfg(target_pointer_width = "32")]
    test_size_of(VersionComparators = 12|96; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(VersionComparators = 24|192; niche Option),
}]
#[derive(Clone, Debug)]
pub struct VersionComparators<'a> {
    text: &'a str,
    at: usize,
}
impl<'a> VersionComparators<'a> {
    /// Returns the next comparator.
    ///
    /// # Examples
    /// ```
    /// use devela::{VersionComparators, VersionOp, VersionReq};
    ///
    /// const SECOND: Option<VersionOp> = {
    ///     let Ok(req) = VersionReq::parse(">=1.100, <2") else { panic!() };
    ///     let mut comparators = req.comparators();
    ///     let _first = comparators.next();
    ///     let Some(second) = comparators.next() else { panic!() };
    ///     second.op
    /// };
    /// assert_eq!(SECOND, Some(VersionOp::Less));
    /// ```
    pub const fn next(&mut self) -> Option<VersionComparator<'a>> {
        is! { self.at >= self.text.len(), return None }
        // the text was validated by `VersionReq::parse`
        let Ok((comparator, next)) = comparator_at(self.text, self.at) else {
            return None;
        };
        self.at = next;
        Some(comparator)
    }
}
impl<'a> Iterator for VersionComparators<'a> {
    type Item = VersionComparator<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        Self::next(self)
    }
}
impl IteratorFused for VersionComparators<'_> {}
/// Writes the operator, if any, and the version, without spaces between them.
impl Display for VersionComparator<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if let Some(op) = self.op {
            f.write_str(op.as_str())?;
        }
        f.write_str(self.version.as_str())
    }
}

impl VersionOp {
    /// The text that writes this operator.
    ///
    /// # Examples
    /// ```
    /// use devela::VersionOp;
    ///
    /// assert_eq!(VersionOp::GreaterEq.as_str(), ">=");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Caret => "^",
            Self::Tilde => "~",
            Self::Exact => "=",
            Self::Less => "<",
            Self::LessEq => "<=",
            Self::Greater => ">",
            Self::GreaterEq => ">=",
        }
    }

    /// The operator written by exactly `symbol`.
    ///
    /// # Examples
    /// ```
    /// use devela::VersionOp;
    ///
    /// assert_eq!(VersionOp::from_symbol("<="), Some(VersionOp::LessEq));
    /// assert_eq!(VersionOp::from_symbol("=="), None);
    /// ```
    #[must_use]
    pub const fn from_symbol(symbol: &str) -> Option<Self> {
        match symbol.as_bytes() {
            b"^" => Some(Self::Caret),
            b"~" => Some(Self::Tilde),
            b"=" => Some(Self::Exact),
            b"<" => Some(Self::Less),
            b"<=" => Some(Self::LessEq),
            b">" => Some(Self::Greater),
            b">=" => Some(Self::GreaterEq),
            _ => None,
        }
    }
}
impl Display for VersionOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.as_str())
    }
}

/// How a method reads a requirement.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Cargo,
    Minimum,
    Revisions,
}

impl<'a> VersionReq<'a> {
    /// Parses a requirement, without interpreting it.
    ///
    /// # Errors
    /// Returns the reason and the position of the first problem.
    ///
    /// # Examples
    /// ```
    /// use devela::{VersionOp, VersionReq};
    ///
    /// let req = VersionReq::parse(">=1.100, <2").unwrap();
    /// let ops = req.comparators().map(|c| c.op);
    /// assert!(ops.eq([Some(VersionOp::GreaterEq), Some(VersionOp::Less)]));
    /// ```
    pub const fn parse(text: &'a str) -> Result<Self, VersionParseError> {
        let mut at = 0;
        loop {
            let (_, next) = unwrap![ok? comparator_at(text, at)];
            // `next` is past the end, unless a comma was found
            is! { next > text.len(), break }
            at = next;
        }
        Ok(Self { text })
    }

    /// The text it was parsed from.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.text
    }
    /// The comparators, as written.
    #[must_use]
    pub const fn comparators(self) -> VersionComparators<'a> {
        VersionComparators { text: self.text, at: 0 }
    }

    /// Matches as Cargo does with dependencies.
    ///
    /// - A version without an operator means `^`.
    /// - A suffix is a pre-release, which comes before its release.
    /// - A pre-release only matches if some comparator names one
    ///   with the same three numbers.
    ///
    /// # Examples
    /// ```
    /// use devela::{VersionReq, VersionSpelled};
    ///
    /// let req = VersionReq::parse("1.101").unwrap();
    /// let v = |text| VersionSpelled::parse(text).unwrap();
    ///
    /// assert!(req.matches_cargo(v("1.102.0")));
    /// assert!(!req.matches_cargo(v("1.102.0-nightly")));
    /// ```
    #[must_use]
    pub const fn matches_cargo(self, found: VersionSpelled) -> bool {
        self.matches(found, Reading::Cargo)
    }

    /// Matches as a minimum, as with Cargo's `rust-version`.
    ///
    /// - A version without an operator means `>=`.
    /// - Suffixes are ignored.
    ///
    /// # Examples
    /// ```
    /// use devela::{VersionReq, VersionSpelled};
    ///
    /// let req = VersionReq::parse("1.101").unwrap();
    /// let found = VersionSpelled::parse("2.0.0-nightly").unwrap();
    /// assert!(req.matches_minimum(found));
    /// ```
    #[must_use]
    pub const fn matches_minimum(self, found: VersionSpelled) -> bool {
        self.matches(found, Reading::Minimum)
    }

    /// Matches reading suffixes as revisions, which come after their numbers.
    ///
    /// - A version without an operator means `=`.
    /// - A suffix is only compared if the requirement writes one.
    ///
    /// # Examples
    /// ```
    /// use devela::{VersionReq, VersionSpelled};
    ///
    /// let req = VersionReq::parse(">=1.100.1-mos.2").unwrap();
    /// let v = |text| VersionSpelled::parse(text).unwrap();
    ///
    /// assert!(req.matches_revisions(v("v1.100.1-mos.10")));
    /// assert!(!req.matches_revisions(v("1.100.1")));
    /// ```
    #[must_use]
    pub const fn matches_revisions(self, found: VersionSpelled) -> bool {
        self.matches(found, Reading::Revisions)
    }

    const fn matches(self, found: VersionSpelled, reading: Reading) -> bool {
        // whether a pre-release has been named, which only matters to Cargo
        let mut admitted = !matches!(reading, Reading::Cargo) || found.suffix().is_none();
        let mut comparators = self.comparators();
        while let Some(comparator) = comparators.next() {
            is! { !holds(comparator, found, reading), return false }
            let bound = comparator.version;
            admitted |= bound.suffix().is_some()
                && bound.components() >= 3
                && same_numbers(found, bound, 3);
        }
        admitted
    }
}

/// Parses the comparator starting at `at`, and returns where the next one starts,
/// which is past the end of `text` if there's no comma.
const fn comparator_at(
    text: &str,
    at: usize,
) -> Result<(VersionComparator<'_>, usize), VersionParseError> {
    let bytes = text.as_bytes();
    let mut i = skip_spaces(bytes, at);
    // the operator is the run of operator bytes, which `from_symbol` must know
    let op_start = i;
    while i < bytes.len() && matches!(bytes[i], b'^' | b'~' | b'=' | b'<' | b'>') {
        i += 1;
    }
    let mut op = None;
    if i > op_start {
        let range = crate::TextRange::from_prim(op_start as u32, i as u32);
        let symbol = unwrap![some TextScanner::new(text).slice_str(range)];
        op = VersionOp::from_symbol(symbol);
        is! { op.is_none(), return Err(error_at(op_start, VersionParseErrorKind::ExpectedNumber)) }
    }
    i = skip_spaces(bytes, i);
    let start = i;
    while i < bytes.len() && !matches!(bytes[i], b' ' | b'\t' | b',') {
        i += 1;
    }
    // both ends are next to ASCII bytes or to the ends of the text
    let range = crate::TextRange::from_prim(start as u32, i as u32);
    let word = unwrap![some TextScanner::new(text).slice_str(range)];
    let version = match VersionSpelled::parse(word) {
        Ok(version) => version,
        Err(e) => return Err(error_at(start + e.at.index.0 as usize, e.kind)),
    };
    i = skip_spaces(bytes, i);
    let next = if i >= bytes.len() {
        bytes.len() + 1
    } else if bytes[i] == b',' {
        // a comparator must follow
        i + 1
    } else {
        return Err(error_at(i, VersionParseErrorKind::TrailingInput));
    };
    Ok((VersionComparator { op, version }, next))
}
const fn skip_spaces(bytes: &[u8], mut at: usize) -> usize {
    while at < bytes.len() && matches!(bytes[at], b' ' | b'\t') {
        at += 1;
    }
    at
}
const fn error_at(at: usize, kind: VersionParseErrorKind) -> VersionParseError {
    VersionParseError { at: TextCursor::new(TextIndex(at as u32)), kind }
}

const fn numbers(v: VersionSpelled) -> [u16; 4] {
    let Version { major, minor, patch } = v.version();
    [major, minor, patch, v.revision()]
}
/// Whether the first `count` numbers are equal.
const fn same_numbers(a: VersionSpelled, b: VersionSpelled, count: usize) -> bool {
    let (a, b) = (numbers(a), numbers(b));
    whilst! { i in 0..count; { is! { a[i] != b[i], return false } }}
    true
}

/// Compares `found` with the version written in a requirement.
const fn compare(found: VersionSpelled, bound: VersionSpelled, reading: Reading) -> Ordering {
    let (a, b) = (numbers(found), numbers(bound));
    let written = bound.components() as usize;
    whilst! { i in 0..written; {
        is! { a[i] < b[i], return Ordering::Less }
        is! { a[i] > b[i], return Ordering::Greater }
    }}
    let pre = VersionFull::from_version(Version::ZERO);
    match (reading, found.suffix(), bound.suffix()) {
        (Reading::Minimum, ..) | (_, None, None) => Ordering::Equal,
        // for Cargo a full version without suffix names the release
        (Reading::Cargo, Some(_), None) if written >= 3 => Ordering::Less,
        (_, Some(_), None) => Ordering::Equal,
        (Reading::Cargo, None, Some(_)) => Ordering::Greater,
        (_, None, Some(_)) => Ordering::Less,
        (_, Some(x), Some(y)) => pre.with_pre(x).cmp_precedence(pre.with_pre(y)),
    }
}

const fn holds(comparator: VersionComparator, found: VersionSpelled, reading: Reading) -> bool {
    let bound = comparator.version;
    let op = match (comparator.op, reading) {
        (Some(op), _) => op,
        (None, Reading::Cargo) => VersionOp::Caret,
        (None, Reading::Minimum) => VersionOp::GreaterEq,
        (None, Reading::Revisions) => VersionOp::Exact,
    };
    let order = compare(found, bound, reading);
    let at_least = !matches!(order, Ordering::Less);
    let written = bound.components() as usize;
    match op {
        VersionOp::Exact => matches!(order, Ordering::Equal),
        VersionOp::Less => !at_least,
        VersionOp::LessEq => !matches!(order, Ordering::Greater),
        VersionOp::Greater => matches!(order, Ordering::Greater),
        VersionOp::GreaterEq => at_least,
        VersionOp::Caret => {
            // up to the first number which isn't zero, or all that are written
            let mut count = 1;
            while count < written && numbers(bound)[count - 1] == 0 {
                count += 1;
            }
            at_least && same_numbers(found, bound, count)
        }
        VersionOp::Tilde => at_least && same_numbers(found, bound, is![written < 2, 1, 2]),
    }
}

#[cfg(test)]
mod _test {
    use crate::{VersionParseErrorKind as K, VersionReq, VersionSpelled};

    fn v(text: &'static str) -> VersionSpelled<'static> {
        VersionSpelled::parse(text).unwrap()
    }
    type Matches = fn(VersionReq<'static>, VersionSpelled<'static>) -> bool;
    type Case = (&'static str, &'static [&'static str], &'static [&'static str]);
    fn check(matches: Matches, cases: &[Case]) {
        for &(req, yes, no) in cases {
            let parsed = VersionReq::parse(req).unwrap();
            for &found in yes {
                assert!(matches(parsed, v(found)), "{req:?} should match {found}");
            }
            for &found in no {
                assert!(!matches(parsed, v(found)), "{req:?} shouldn't match {found}");
            }
        }
    }
    #[test]
    fn cargo() {
        check(
            VersionReq::matches_cargo,
            &[
                ("1.101", &["1.101.0", "1.200.3"], &["1.100.9", "2.0.0", "1.102.0-dev"]),
                ("^0.3.1", &["0.3.1", "0.3.9"], &["0.3.0", "0.4.0"]),
                ("^0.0.3", &["0.0.3"], &["0.0.4", "0.1.0"]),
                ("^0.0", &["0.0.9"], &["0.1.0"]),
                ("^0", &["0.9.0"], &["1.0.0"]),
                ("~1.101.2", &["1.101.2", "1.101.9"], &["1.101.1", "1.102.0"]),
                ("~1", &["1.9.0"], &["2.0.0"]),
                ("=1.101", &["1.101.7"], &["1.102.0"]),
                (">1.101", &["1.102.0"], &["1.101.9"]),
                ("<=1.101", &["1.101.9"], &["1.102.0"]),
                (">=1.100, <2", &["1.100.0", "1.999.0"], &["1.99.0", "2.0.0"]),
                ("=1.88.0", &["1.88.0.1"], &["1.88.1"]),
                (">1.88.0", &["1.88.1"], &["1.88.0.1"]),
                (
                    "^1.2.3-alpha.2",
                    &["1.2.3-alpha.10", "1.2.3", "1.5.0"],
                    &["1.2.3-alpha.1", "1.2.4-alpha.3"],
                ),
                (">=1.2.3-alpha, <1.2.3", &["1.2.3-beta"], &["1.2.3"]),
                (">=1.2.3, >=1.2.3-a", &["1.2.3"], &["1.2.3-b"]),
            ],
        );
    }
    #[test]
    fn minimum() {
        check(
            VersionReq::matches_minimum,
            &[
                ("1.101", &["1.101.0-nightly", "2.0.0"], &["1.100.9"]),
                ("=1.101.0", &["1.101.0-dev"], &["1.101.1"]),
                ("14.2.0_20241119", &["14.2.0_20240906", "15.2.0"], &["13.2.0"]),
            ],
        );
    }
    #[test]
    fn revisions() {
        check(
            VersionReq::matches_revisions,
            &[
                ("1.100.1", &["1.100.1", "1.100.1-mos.1"], &["1.100.2"]),
                (">1.100.1", &["1.100.2"], &["1.100.1-mos.1"]),
                (">=1.100.1-mos.2", &["1.100.1-mos.10", "1.100.2"], &["1.100.1-mos.1", "1.100.1"]),
                ("<1.100.1-mos.2", &["1.100.1", "1.100.1-mos.1"], &["1.100.1-mos.2"]),
            ],
        );
    }
    #[test]
    fn operators() {
        use crate::VersionOp as Op;
        for op in
            [Op::Caret, Op::Tilde, Op::Exact, Op::Less, Op::LessEq, Op::Greater, Op::GreaterEq]
        {
            assert_eq!(Op::from_symbol(op.as_str()), Some(op));
        }
        for symbol in ["", "==", "=>", " <", "≥"] {
            assert_eq!(Op::from_symbol(symbol), None, "{symbol:?}");
        }
    }
    #[test]
    #[cfg(feature = "std")]
    fn comparators_read_back() {
        let req = VersionReq::parse(" >= v1.0 ,<2,~1.2.3-a+b, 3 ").unwrap();
        let written: std::vec::Vec<_> = req.comparators().map(|c| std::format!("{c}")).collect();
        assert_eq!(written, [">=v1.0", "<2", "~1.2.3-a+b", "3"]);
    }
    #[test]
    fn syntax() {
        for text in ["1", " >= v1.0 ,<2 ", "~1.2,^1,=1.2.3+b"] {
            assert!(VersionReq::parse(text).is_ok(), "{text:?}");
        }
        for (text, kind, at) in [
            ("", K::ExpectedNumber, 0),
            (">=", K::ExpectedNumber, 2),
            ("1,", K::ExpectedNumber, 2),
            (",1", K::ExpectedNumber, 0),
            ("1 2", K::TrailingInput, 2),
            ("==1", K::ExpectedNumber, 0),
            ("=>1", K::ExpectedNumber, 0),
            ("1.*", K::ExpectedNumber, 2),
            (">= 1.2x", K::TrailingInput, 6),
        ] {
            let error = VersionReq::parse(text).unwrap_err();
            assert_eq!((error.kind, error.at.index.0), (kind, at), "{text:?}");
        }
    }
    #[test]
    fn in_const() {
        const OK: bool = match (VersionReq::parse(">=1.100"), VersionSpelled::parse("1.101")) {
            (Ok(req), Ok(found)) => req.matches_cargo(found),
            _ => false,
        };
        assert!(OK);
    }
}
