//
//! Defines [`TomlKey`], [`TomlKeyPart`], [`TomlKeyParts`].
//

#[cfg(feature = "alloc")]
use crate::Cow;
use crate::{Iterator, Str, TomlStr, TomlStrKind, is};

#[doc = crate::_tags!(lang parser)]
/// A TOML key as written, like `a`, `"a b"` or `a . 'b'.c`.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlKey),
    test_size_of(TomlKey = {
        64: 16 align 8, 32: 8 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche Option),
}]
/// It includes the quotes, dots and inner spaces,
/// without the surrounding spaces or brackets.
///
/// Equality compares what's written: `a` and `"a"` are the same key
/// in TOML, but aren't equal here. [`decoded_eq`][Self::decoded_eq]
/// compares what they mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TomlKey<'a> {
    written: &'a str,
}

impl<'a> TomlKey<'a> {
    /// Wraps a key that has already been validated.
    pub(super) const fn new(written: &'a str) -> Self {
        Self { written }
    }
    /// Returns the key as written.
    #[must_use]
    pub const fn as_written(&self) -> &'a str {
        self.written
    }
    /// Returns the parts between the dots.
    pub const fn parts(&self) -> TomlKeyParts<'a> {
        TomlKeyParts { rest: self.written }
    }

    /// Whether the parts of the key equal those of `path`.
    ///
    /// # Example
    /// ```
    /// # use devela::{TomlError, TomlEvent, TomlEvents};
    /// let mut events = TomlEvents::new(r#"[goal . "spectrum"]"#);
    /// let Some(TomlEvent::Table(table)) = events.next_event()? else { panic!() };
    ///
    /// assert!(table.decoded_eq(&["goal", "spectrum"]));
    /// # Ok::<(), TomlError>(())
    /// ```
    #[must_use]
    pub const fn decoded_eq(&self, path: &[&str]) -> bool {
        let mut parts = self.parts();
        let mut n = 0;
        while let Some(part) = parts.next_part() {
            is! { n == path.len() || !part.decoded_eq(path[n]), return false }
            n += 1;
        }
        n == path.len()
    }
}

#[doc = crate::_tags!(lang parser)]
/// One part of a dotted [`TomlKey`].
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", enum TomlKeyPart),
    test_size_of(TomlKeyPart = {
        64: 24 align 8, 32: 12 align 4, 16a1: 5 align 1, 16a2: 6 align 2,
    }; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TomlKeyPart<'a> {
    /// An unquoted part, like `a`.
    Bare(&'a str),
    /// A quoted part, like `"a b"` or `'a b'`.
    Quoted(TomlStr<'a>),
}

impl<'a> TomlKeyPart<'a> {
    /// Returns the name, if it's the same as what's written.
    ///
    /// See [`TomlStr::as_str`].
    #[must_use]
    pub const fn as_str(&self) -> Option<&'a str> {
        match self {
            Self::Bare(name) => Some(name),
            Self::Quoted(string) => string.as_str(),
        }
    }
    /// Returns the name, decoding it into `buf` if needed.
    ///
    /// See [`TomlStr::decode`].
    #[must_use]
    pub const fn decode<'b>(&self, buf: &'b mut [u8]) -> Option<&'b str>
    where
        'a: 'b,
    {
        match self {
            Self::Bare(name) => Some(name),
            Self::Quoted(string) => string.decode(buf),
        }
    }
    /// Returns the name, borrowed from the document if it can be.
    ///
    /// See [`TomlStr::to_cow`].
    #[must_use]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    pub fn to_cow(&self) -> Cow<'a, str> {
        match self {
            Self::Bare(name) => Cow::Borrowed(name),
            Self::Quoted(string) => string.to_cow(),
        }
    }
    /// Whether the name equals `text`, without needing a buffer.
    #[must_use]
    pub const fn decoded_eq(&self, text: &str) -> bool {
        match self {
            Self::Bare(name) => Str::eq(name, text),
            Self::Quoted(string) => string.decoded_eq(text),
        }
    }
}

#[doc = crate::_tags!(lang parser iterator)]
/// The parts of a [`TomlKey`], from [`TomlKey::parts`].
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlKeyParts),
    test_size_of(TomlKeyParts = {
        64: 16 align 8, 32: 8 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche Option),
}]
#[derive(Clone, Debug)]
pub struct TomlKeyParts<'a> {
    /// What's left of a validated key.
    rest: &'a str,
}

impl<'a> TomlKeyParts<'a> {
    /// The bytes of the written key that haven't been read.
    pub(super) const fn remaining(&self) -> usize {
        self.rest.len()
    }

    /// Returns the next part. It's the `const` form of [`next`][Iterator::next].
    pub const fn next_part(&mut self) -> Option<TomlKeyPart<'a>> {
        let bytes = self.rest.as_bytes();
        let mut i = skip_separators(bytes, 0);
        is! { i == bytes.len(), return None }
        let quote = bytes[i];
        let quoted = quote == b'"' || quote == b'\'';
        is! { quoted, i += 1 }
        let start = i;
        while i < bytes.len() {
            let b = bytes[i];
            if quoted {
                is! { b == quote, break }
                // the byte after a `\` can be the quote
                is! { quote == b'"' && b == b'\\', i += 1 }
            } else {
                is! { matches!(b, b' ' | b'\t' | b'.'), break }
            }
            i += 1;
        }
        // both ends are next to ASCII bytes or the ends of the key
        let (head, tail) = self.rest.split_at(i);
        let (_, text) = head.split_at(start);
        self.rest = if quoted { tail.split_at(1).1 } else { tail };
        Some(match quote {
            b'"' => TomlKeyPart::Quoted(TomlStr::new(text, TomlStrKind::Basic)),
            b'\'' => TomlKeyPart::Quoted(TomlStr::new(text, TomlStrKind::Literal)),
            _ => TomlKeyPart::Bare(text),
        })
    }
}
impl<'a> Iterator for TomlKeyParts<'a> {
    type Item = TomlKeyPart<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_part()
    }
}

/// The index of the first byte from `i` that isn't a space, a tab or a dot.
const fn skip_separators(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'.') {
        i += 1;
    }
    i
}
