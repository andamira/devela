//
//! Defines [`TomlStr`], [`TomlStrKind`].
//

#[cfg(feature = "alloc")]
use crate::{Cow, String, vec_ as vec};
use crate::{Slice, Str, is, whilst};

#[doc = crate::_tags!(lang parser)]
/// A TOML string as written, with its kind.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlStr),
    test_size_of(TomlStr = {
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
    /// Returns the text between the quotes, as written.
    ///
    /// In a multiline string it includes the newline right after the opening quotes.
    #[must_use]
    pub const fn as_written(&self) -> &'a str {
        self.written
    }
    /// Returns how the string is quoted.
    #[must_use]
    pub const fn kind(&self) -> TomlStrKind {
        self.kind
    }

    /// Returns the value, if it can be borrowed from the document.
    ///
    /// Returns `None` if it has escapes, which need [`decode`][Self::decode].
    ///
    /// A newline right after the opening quotes of a multiline string isn't part of it.
    /// Other newlines are as written, `\n` or `\r\n`.
    #[must_use]
    pub const fn as_str(&self) -> Option<&'a str> {
        let bytes = self.written.as_bytes();
        if self.has_escapes() {
            whilst! { i in 0..bytes.len(); {
                is! { bytes[i] == b'\\', return None }
            }}
        }
        let (_, text) = bytes.split_at(self.start());
        match Str::from_utf8(text) {
            Ok(text) => Some(text),
            Err(_) => unreachable!(),
        }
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
        let (mut i, mut len) = (self.start(), 0);
        while i < self.written.len() {
            let Some((piece, size, next)) = self.piece(i) else { return None };
            is! { size > buf.len() - len, return None }
            whilst! { j in 0..size; {
                buf[len] = piece[j];
                len += 1;
            }}
            i = next;
        }
        let buf: &'b [u8] = buf;
        match Str::from_utf8(Slice::range_to(buf, len)) {
            Ok(text) => Some(text),
            Err(_) => None,
        }
    }

    /// Returns the value, borrowed from the document if it can be.
    #[must_use]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    pub fn to_cow(&self) -> Cow<'a, str> {
        if let Some(text) = self.as_str() {
            return Cow::Borrowed(text);
        }
        let mut buf = vec![0; self.written.len()];
        let len = self.decode(&mut buf).map_or(0, str::len);
        buf.truncate(len);
        Cow::Owned(String::from_utf8(buf).expect("decoded text is UTF-8"))
    }

    /// Whether the value equals `text`, without needing a buffer.
    #[must_use]
    pub const fn decoded_eq(&self, text: &str) -> bool {
        let other = text.as_bytes();
        let (mut i, mut len) = (self.start(), 0);
        while i < self.written.len() {
            let Some((piece, size, next)) = self.piece(i) else { return false };
            is! { size > other.len() - len, return false }
            whilst! { j in 0..size; {
                is! { other[len] != piece[j], return false }
                len += 1;
            }}
            i = next;
        }
        len == other.len()
    }

    /// Whether both strings have the same value.
    pub(super) const fn same_value(&self, other: &TomlStr) -> bool {
        let (mut i, mut j) = (self.start(), other.start());
        // the current piece of each one, how long it is, and how much was compared
        let (mut a, mut a_len, mut a_at) = ([0; 4], 0, 0);
        let (mut b, mut b_len, mut b_at) = ([0; 4], 0, 0);
        loop {
            while a_at == a_len && i < self.written.len() {
                let Some((piece, size, next)) = self.piece(i) else { return false };
                (a, a_len, a_at, i) = (piece, size, 0, next);
            }
            while b_at == b_len && j < other.written.len() {
                let Some((piece, size, next)) = other.piece(j) else { return false };
                (b, b_len, b_at, j) = (piece, size, 0, next);
            }
            match (a_at < a_len, b_at < b_len) {
                (true, true) if a[a_at] == b[b_at] => (a_at, b_at) = (a_at + 1, b_at + 1),
                (false, false) => return true,
                _ => return false,
            }
        }
    }

    /// Where the value starts: after the first newline of a multiline string.
    const fn start(&self) -> usize {
        match (self.kind, self.written.as_bytes()) {
            (TomlStrKind::MultiBasic | TomlStrKind::MultiLiteral, [b'\n', ..]) => 1,
            (TomlStrKind::MultiBasic | TomlStrKind::MultiLiteral, [b'\r', b'\n', ..]) => 2,
            _ => 0,
        }
    }

    /// The bytes of the value at `i`, how many they are, and where the next ones are.
    const fn piece(&self, i: usize) -> Option<([u8; 4], usize, usize)> {
        let bytes = self.written.as_bytes();
        let mut piece = [0; 4];
        if !self.has_escapes() || bytes[i] != b'\\' {
            piece[0] = bytes[i];
            return Some((piece, 1, i + 1));
        }
        if matches!(self.kind, TomlStrKind::MultiBasic)
            && let Some(next) = line_continuation(bytes, i)
        {
            return Some((piece, 0, next));
        }
        let Some((ch, next)) = unescape(bytes, i) else { return None };
        let size = ch.encode_utf8(&mut piece).len();
        Some((piece, size, next))
    }

    const fn has_escapes(&self) -> bool {
        matches!(self.kind, TomlStrKind::Basic | TomlStrKind::MultiBasic)
    }
}

/// Whether the `\` at `bytes[at]` ends its line, in a multiline string.
///
/// Returns the index after all the spaces and newlines that it trims.
pub(super) const fn line_continuation(bytes: &[u8], at: usize) -> Option<usize> {
    let mut i = at + 1;
    let mut newline = false;
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' => i += 1,
            b'\n' => (i, newline) = (i + 1, true),
            b'\r' if i + 1 < bytes.len() && bytes[i + 1] == b'\n' => (i, newline) = (i + 2, true),
            _ => break,
        }
    }
    is![newline, Some(i), None]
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
    test_size_of(TomlStrKind = 1 align 1; niche Option),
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
