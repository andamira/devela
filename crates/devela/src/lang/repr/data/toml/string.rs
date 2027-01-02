//
//! Defines [`TomlStr`], [`TomlStrKind`].
//

use crate::{Slice, Str, is, whilst};

#[doc = crate::_tags!(lang parser)]
/// A TOML string as written, with its kind.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlStr),
    test_size_of2(TomlStr = {
        64: 24 align 8, 32: 12 align 4, 16a1: 5 align 1, 16a2: 6 align 2,
    }; niche Option),
}]
/// [`as_written`][Self::as_written] gives the text of the document,
/// and the other methods give its value, with the escapes decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TomlStr<'a> {
    written: &'a str,
    kind: TomlStrKind,
}

impl<'a> TomlStr<'a> {
    /// Wraps the contents of a string that has already been validated.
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

    /// Returns the value, if it's the same as what's written.
    ///
    /// Returns `None` if it has escapes, which need [`decode`][Self::decode].
    #[must_use]
    pub const fn as_str(&self) -> Option<&'a str> {
        let bytes = self.written.as_bytes();
        if self.has_escapes() {
            whilst! { i in 0..bytes.len(); {
                is! { bytes[i] == b'\\', return None }
            }}
        }
        Some(self.written)
    }

    /// Returns the value, borrowed from the document if it has no escapes,
    /// and otherwise written into `buf`.
    ///
    /// Returns `None` if `buf` is too small. A buffer as long as
    /// [`as_written`][Self::as_written] is always enough.
    ///
    /// # Example
    /// ```
    /// # use devela::{TomlError, TomlEvent, TomlEvents, TomlScalar};
    /// let mut events = TomlEvents::new(r#"rom = "C:\\roms\\48.rom""#);
    /// events.next_event()?; // the key
    /// let Some(TomlEvent::Value(TomlScalar::String(rom))) = events.next_event()? else { panic!() };
    ///
    /// let mut buf = [0; 64];
    /// assert_eq!(rom.decode(&mut buf), Some(r"C:\roms\48.rom"));
    /// # Ok::<(), TomlError>(())
    /// ```
    #[must_use]
    pub const fn decode<'b>(&self, buf: &'b mut [u8]) -> Option<&'b str>
    where
        'a: 'b,
    {
        if let Some(text) = self.as_str() {
            return Some(text);
        }
        let bytes = self.written.as_bytes();
        let (mut i, mut len) = (0, 0);
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                let Some((ch, next)) = unescape(bytes, i) else { return None };
                let mut utf8 = [0; 4];
                let encoded = ch.encode_utf8(&mut utf8).as_bytes();
                is! { encoded.len() > buf.len() - len, return None }
                whilst! { j in 0..encoded.len(); {
                    buf[len] = encoded[j];
                    len += 1;
                }}
                i = next;
            } else {
                is! { len == buf.len(), return None }
                buf[len] = bytes[i];
                len += 1;
                i += 1;
            }
        }
        let buf: &'b [u8] = buf;
        match Str::from_utf8(Slice::range_to(buf, len)) {
            Ok(text) => Some(text),
            Err(_) => None,
        }
    }

    /// Whether the value equals `text`, without needing a buffer.
    #[must_use]
    pub const fn decoded_eq(&self, text: &str) -> bool {
        let (bytes, other) = (self.written.as_bytes(), text.as_bytes());
        let escapes = self.has_escapes();
        let (mut i, mut len) = (0, 0);
        while i < bytes.len() {
            if escapes && bytes[i] == b'\\' {
                let Some((ch, next)) = unescape(bytes, i) else { return false };
                let mut utf8 = [0; 4];
                let encoded = ch.encode_utf8(&mut utf8).as_bytes();
                is! { encoded.len() > other.len() - len, return false }
                whilst! { j in 0..encoded.len(); {
                    is! { other[len] != encoded[j], return false }
                    len += 1;
                }}
                i = next;
            } else {
                is! { len == other.len() || other[len] != bytes[i], return false }
                len += 1;
                i += 1;
            }
        }
        len == other.len()
    }

    const fn has_escapes(&self) -> bool {
        matches!(self.kind, TomlStrKind::Basic | TomlStrKind::MultiBasic)
    }
}

/// Decodes the escape whose `\` is at `bytes[at]`.
///
/// Returns the character and the index after the escape, or `None` if it isn't valid.
pub(super) const fn unescape(bytes: &[u8], at: usize) -> Option<(char, usize)> {
    is! { at + 1 >= bytes.len(), return None }
    let mut next = at + 2;
    let digits = match bytes[at + 1] {
        b'b' => return Some(('\u{8}', next)),
        b't' => return Some(('\t', next)),
        b'n' => return Some(('\n', next)),
        b'f' => return Some(('\u{c}', next)),
        b'r' => return Some(('\r', next)),
        b'e' => return Some(('\u{1b}', next)),
        b'"' => return Some(('"', next)),
        b'\\' => return Some(('\\', next)),
        b'x' => 2,
        b'u' => 4,
        b'U' => 8,
        _ => return None,
    };
    is! { digits > bytes.len() - next, return None }
    let mut code = 0u32;
    whilst! { _i in 0..digits; {
        let digit = match bytes[next] {
            b @ b'0'..=b'9' => b - b'0',
            b @ b'a'..=b'f' => b - b'a' + 10,
            b @ b'A'..=b'F' => b - b'A' + 10,
            _ => return None,
        };
        code = (code << 4) | digit as u32;
        next += 1;
    }}
    // surrogates and values past the last code point aren't characters
    match char::from_u32(code) {
        Some(ch) => Some((ch, next)),
        None => None,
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
