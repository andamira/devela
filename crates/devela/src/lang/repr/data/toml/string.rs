//
//! Defines [`TomlKey`], [`TomlStr`], [`TomlStrKind`].
//

#[doc = crate::_tags!(lang parser)]
/// A TOML key as written, like `a`, `"a b"` or `a . 'b'.c`.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlKey),
    test_size_of2(TomlKey = { 64: 16 align 8, 32: 8 align 4 }; niche Option),
}]
/// It includes the quotes, dots and inner spaces,
/// without the surrounding spaces or brackets.
///
/// Equality compares what's written: `a` and `"a"` are the same key
/// in TOML, but aren't equal here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TomlKey<'a> {
    written: &'a str,
}

impl<'a> TomlKey<'a> {
    /// Wraps a key that has already been validated.
    #[allow(dead_code, reason = "used by the reader")]
    pub(super) const fn new(written: &'a str) -> Self {
        Self { written }
    }
    /// Returns the key as written.
    #[must_use]
    pub const fn as_written(&self) -> &'a str {
        self.written
    }
}

#[doc = crate::_tags!(lang parser)]
/// A TOML string as written, with its kind.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlStr),
    test_size_of2(TomlStr = { 64: 24 align 8, 32: 12 align 4 }; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TomlStr<'a> {
    written: &'a str,
    kind: TomlStrKind,
}

impl<'a> TomlStr<'a> {
    /// Wraps the contents of a string that has already been validated.
    #[allow(dead_code, reason = "used by the reader")]
    pub(super) const fn new(written: &'a str, kind: TomlStrKind) -> Self {
        Self { written, kind }
    }
    /// Returns the text between the quotes, with its escapes not decoded.
    #[must_use]
    pub const fn as_written(&self) -> &'a str {
        self.written
    }
    /// Returns how the string is quoted.
    #[must_use]
    pub const fn kind(&self) -> TomlStrKind {
        self.kind
    }
}

#[doc = crate::_tags!(lang parser)]
/// How a [`TomlStr`] is quoted, named as in the TOML specification.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", enum TomlStrKind),
    test_size_of2(TomlStrKind = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TomlStrKind {
    /// `"…"`, with escapes.
    Basic,
    /// `'…'`, without escapes.
    Literal,
    /// `"""…"""`, with escapes, over several lines.
    MultiBasic,
    /// `'''…'''`, without escapes, over several lines.
    MultiLiteral,
}
