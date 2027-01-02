//
//! Defines [`TomlWriter`], [`TomlBuf`], [`TomlValue`].
//

use super::reader::MAX_DEPTH;
use super::word::classify;
use crate::{IoWrite, TextRange, TomlWriteError, is, whilst};

type Error = TomlWriteError;

#[doc = crate::_tags!(lang)]
/// The byte slice that a [`TomlWriter`] writes into.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlBuf),
}]
/// See [`TomlWriter::from_slice`].
#[derive(Debug)]
pub struct TomlBuf<'a> {
    out: &'a mut [u8],
    len: usize,
}

#[doc = crate::_tags!(lang)]
/// A value to be written by a [`TomlWriter`].
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", enum TomlValue),
}]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TomlValue<'a> {
    /// A boolean.
    Bool(bool),
    /// An integer.
    Integer(i64),
    /// A string, which gets quoted and escaped.
    String(&'a str),
    /// A number, a boolean or a date-time that's already formatted.
    Formatted(&'a str),
    /// An array of values.
    Array(&'a [TomlValue<'a>]),
}

#[doc = crate::_tags!(lang)]
/// Writes TOML, without allocating.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlWriter),
    test_size_of(TomlWriter<devela::TomlBuf<'static>> = {
        64: 40 align 8, 32: 28 align 4, 16a1: 19 align 1, 16a2: 20 align 2,
    }; niche Option),
}]
/// It writes into any [`IoWrite`] with [`new`][Self::new], or into a byte slice
/// with [`from_slice`][Self::from_slice], which also works at compile time.
/// Both have the same methods, except that [`float`][Self::float] needs the former.
///
/// Keys are quoted and strings escaped as needed.
///
/// The methods can be chained. The first error is kept, nothing is written after it,
/// and [`finish`][Self::finish] returns it. A call that would break the syntax,
/// like a value without a key, is an error and writes nothing.
///
/// To change a value of an existing document keeping everything else,
/// use [`replace`][Self::replace].
///
/// Repeated keys and tables aren't detected.
/// Use [`TomlEvents::validate`][crate::TomlEvents::validate] on the result for that.
///
/// # Example
/// ```
/// # use devela::TomlWriter;
/// let mut out = [0; 128];
/// let mut toml = TomlWriter::from_slice(&mut out);
/// toml.comment("saved by the menu");
/// toml.key("turbo-tape").bool(true);
/// toml.table(&["terminal"]);
/// toml.key("style").string("octant");
/// toml.key("size").array().integer(80).integer(24).end();
///
/// assert_eq!(toml.finish(), Ok("\
/// ## saved by the menu
/// turbo-tape = true
///
/// [terminal]
/// style = \"octant\"
/// size = [80, 24]
/// "));
/// ```
/// At compile time:
/// ```
/// # use devela::{TomlWriter, unwrap};
/// const DEFAULTS: ([u8; 16], usize) = {
///     let mut out = [0; 16];
///     let mut toml = TomlWriter::from_slice(&mut out);
///     toml.key("scale").integer(3);
///     let len = unwrap![ok toml.finish()].len();
///     (out, len)
/// };
/// assert_eq!(&DEFAULTS.0[..DEFAULTS.1], b"scale = 3\n");
/// ```
#[derive(Debug)]
pub struct TomlWriter<S> {
    sink: S,
    /// The first error.
    error: Option<Error>,
    /// How many arrays and inline tables are open.
    depth: u8,
    /// A bit per open level, set for inline tables.
    tables: [u8; MAX_DEPTH as usize / 8],
    /// Whether the innermost array or inline table is still empty.
    empty: bool,
    /// Whether a key is waiting for its value.
    keyed: bool,
    /// Whether the last line written has a key, so a header needs a blank line before it.
    after_pair: bool,
}

/// Defines the methods of both kinds of sink, as `const` for the slices.
macro_rules! writer_methods {
    ($($const:tt)?) => {
        /// Writes the key of the next value.
        pub $($const)? fn key(&mut self, key: &str) -> &mut Self {
            self.dotted_key(&[key])
        }

        /// Writes a dotted key, as `a.b`, from its parts.
        pub $($const)? fn dotted_key(&mut self, parts: &[&str]) -> &mut Self {
            let in_table = self.depth == 0 || self.in_table();
            is! { self.keyed || !in_table || parts.is_empty(), return self.fail(Error::Misplaced) }
            if self.depth > 0 {
                let separator: &[u8] = is![self.empty, b" ", b", "];
                self.push(separator);
            }
            self.path(parts);
            self.push(b" = ");
            (self.keyed, self.empty) = (true, false);
            self
        }

        /// Writes a boolean value.
        pub $($const)? fn bool(&mut self, value: bool) -> &mut Self {
            let word: &[u8] = is![value, b"true", b"false"];
            is! { self.start_value(), { self.push(word); self.end_value(); } }
            self
        }

        /// Writes an integer value.
        pub $($const)? fn integer(&mut self, value: i64) -> &mut Self {
            is! { self.start_value(), { self.digits(value); self.end_value(); } }
            self
        }

        /// Writes a string value.
        pub $($const)? fn string(&mut self, value: &str) -> &mut Self {
            is! { self.start_value(), { self.quoted(value); self.end_value(); } }
            self
        }

        /// Writes a value that's already formatted: a number, a boolean or a date-time.
        ///
        /// It fails with [`TomlWriteError::InvalidValue`] if it's anything else.
        pub $($const)? fn value(&mut self, value: &str) -> &mut Self {
            is! { classify(value).is_err(), return self.fail(Error::InvalidValue) }
            is! { self.start_value(), { self.push(value.as_bytes()); self.end_value(); } }
            self
        }

        /// Writes a value of any kind.
        pub $($const)? fn put(&mut self, value: TomlValue) -> &mut Self {
            is! { self.start_value(), {
                let level = self.depth;
                self.item(value, level);
                self.end_value();
            }}
            self
        }

        /// Opens an array. Close it with [`end`][Self::end].
        pub $($const)? fn array(&mut self) -> &mut Self {
            self.open(false)
        }

        /// Opens an inline table. Close it with [`end`][Self::end].
        pub $($const)? fn inline_table(&mut self) -> &mut Self {
            self.open(true)
        }

        /// Closes the innermost array or inline table.
        pub $($const)? fn end(&mut self) -> &mut Self {
            is! { self.depth == 0 || self.keyed, return self.fail(Error::Misplaced) }
            let bracket: &[u8] = match (self.in_table(), self.empty) {
                (false, _) => b"]",
                (true, true) => b"}",
                (true, false) => b" }",
            };
            self.push(bracket);
            self.depth -= 1;
            self.empty = false;
            self.end_value();
            self
        }

        /// Writes a `[table]` header, from the parts of its name.
        pub $($const)? fn table(&mut self, path: &[&str]) -> &mut Self {
            self.header(path, b"[", b"]\n")
        }

        /// Writes an `[[array of tables]]` header, from the parts of its name.
        pub $($const)? fn array_table(&mut self, path: &[&str]) -> &mut Self {
            self.header(path, b"[[", b"]]\n")
        }

        /// Writes a comment, on as many lines as `text` has.
        pub $($const)? fn comment(&mut self, text: &str) -> &mut Self {
            is! { self.depth > 0 || self.keyed, return self.fail(Error::Misplaced) }
            let bytes = text.as_bytes();
            whilst! { i in 0..bytes.len(); {
                let control = bytes[i].is_ascii_control() && !matches!(bytes[i], b'\t' | b'\n');
                is! { control, return self.fail(Error::ControlChar) }
            }}
            let (mut start, mut i) = (0, 0);
            while i <= bytes.len() {
                if i == bytes.len() || bytes[i] == b'\n' {
                    let line = bytes.split_at(i).0.split_at(start).1;
                    let mark: &[u8] = is![line.is_empty(), b"#", b"# "];
                    self.push(mark);
                    self.push(line);
                    self.push(b"\n");
                    start = i + 1;
                }
                i += 1;
            }
            self.after_pair = false;
            self
        }

        /// Writes a blank line.
        ///
        /// One is already added between a key and the header that follows it.
        pub $($const)? fn blank(&mut self) -> &mut Self {
            is! { self.depth > 0 || self.keyed, return self.fail(Error::Misplaced) }
            self.push(b"\n");
            self.after_pair = false;
            self
        }

        /// Returns the first error, if there's been one.
        pub const fn error(&self) -> Option<TomlWriteError> {
            self.error
        }

        /* private */

        $($const)? fn fail(&mut self, error: Error) -> &mut Self {
            is! { self.error.is_none(), self.error = Some(error) }
            self
        }

        /// Whether the innermost level is an inline table.
        const fn in_table(&self) -> bool {
            is! { self.depth == 0, return false }
            let level = (self.depth - 1) as usize;
            self.tables[level / 8] & (1 << (level % 8)) != 0
        }

        /// Writes what goes before a value, and returns whether it can be written.
        $($const)? fn start_value(&mut self) -> bool {
            if self.keyed {
                self.keyed = false;
            } else if self.depth > 0 && !self.in_table() {
                is! { !self.empty, self.push(b", ") }
                self.empty = false;
            } else {
                self.fail(Error::Misplaced);
            }
            self.error.is_none()
        }

        /// Ends the line after a value that isn't inside anything.
        $($const)? fn end_value(&mut self) {
            if self.depth == 0 {
                self.push(b"\n");
                self.after_pair = true;
            }
        }

        $($const)? fn open(&mut self, table: bool) -> &mut Self {
            is! { self.depth == MAX_DEPTH, return self.fail(Error::TooDeep) }
            is! { !self.start_value(), return self }
            let (byte, bit) = (self.depth as usize / 8, 1 << (self.depth % 8));
            if table {
                self.tables[byte] |= bit;
                self.push(b"{");
            } else {
                self.tables[byte] &= !bit;
                self.push(b"[");
            }
            self.depth += 1;
            self.empty = true;
            self
        }

        $($const)? fn header(&mut self, path: &[&str], open: &[u8], close: &[u8]) -> &mut Self {
            let misplaced = self.depth > 0 || self.keyed || path.is_empty();
            is! { misplaced, return self.fail(Error::Misplaced) }
            is! { self.after_pair, self.push(b"\n") }
            self.push(open);
            self.path(path);
            self.push(close);
            self.after_pair = false;
            self
        }

        /// Writes a value, which is inside `level` arrays and inline tables.
        $($const)? fn item(&mut self, value: TomlValue, level: u8) {
            match value {
                TomlValue::Bool(value) => self.push(is![value, b"true", b"false"]),
                TomlValue::Integer(value) => self.digits(value),
                TomlValue::String(value) => self.quoted(value),
                TomlValue::Formatted(value) => {
                    if classify(value).is_err() {
                        self.fail(Error::InvalidValue);
                    } else {
                        self.push(value.as_bytes());
                    }
                }
                TomlValue::Array(values) => {
                    if level >= MAX_DEPTH {
                        self.fail(Error::TooDeep);
                        return;
                    }
                    self.push(b"[");
                    whilst! { i in 0..values.len(); {
                        is! { i > 0, self.push(b", ") }
                        self.item(values[i], level + 1);
                    }}
                    self.push(b"]");
                }
            }
        }

        /// Writes `text` with the bytes in `range` replaced by `value`.
        $($const)? fn splice(&mut self, text: &str, range: TextRange, value: TomlValue) {
            let (start, end) = (range.start.as_usize(), range.end.as_usize());
            let misplaced = self.depth > 0 || self.keyed || start > end
                || !text.is_char_boundary(start) || !text.is_char_boundary(end);
            if misplaced {
                self.fail(Error::Misplaced);
                return;
            }
            let bytes = text.as_bytes();
            self.push(bytes.split_at(start).0);
            self.item(value, 0);
            self.push(bytes.split_at(end).1);
        }

        $($const)? fn digits(&mut self, value: i64) {
            let mut digits = [0; 20];
            let (mut at, mut rest) = (digits.len(), value.unsigned_abs());
            loop {
                at -= 1;
                digits[at] = b'0' + (rest % 10) as u8;
                rest /= 10;
                is! { rest == 0, break }
            }
            if value < 0 {
                at -= 1;
                digits[at] = b'-';
            }
            self.push(digits.split_at(at).1);
        }

        /// Writes the parts of a key, quoting the ones that can't be bare.
        $($const)? fn path(&mut self, parts: &[&str]) {
            whilst! { i in 0..parts.len(); {
                is! { i > 0, self.push(b".") }
                let part = parts[i].as_bytes();
                let mut bare = !part.is_empty();
                whilst! { j in 0..part.len(); {
                    bare &= part[j].is_ascii_alphanumeric() || matches!(part[j], b'-' | b'_');
                }}
                if bare {
                    self.push(part);
                } else {
                    self.quoted(parts[i]);
                }
            }}
        }

        /// Writes a basic string, using only the escapes that TOML 1.0 also has.
        $($const)? fn quoted(&mut self, text: &str) {
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            let bytes = text.as_bytes();
            self.push(b"\"");
            // `start` is where the run of bytes that need no escape begins
            let (mut start, mut i) = (0, 0);
            while i < bytes.len() {
                let byte = bytes[i];
                if byte == b'"' || byte == b'\\' || byte.is_ascii_control() {
                    self.push(bytes.split_at(i).0.split_at(start).1);
                    match byte {
                        b'"' => self.push(b"\\\""),
                        b'\\' => self.push(b"\\\\"),
                        0x08 => self.push(b"\\b"),
                        b'\t' => self.push(b"\\t"),
                        b'\n' => self.push(b"\\n"),
                        0x0C => self.push(b"\\f"),
                        b'\r' => self.push(b"\\r"),
                        _ => {
                            let (high, low) = (HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]);
                            self.push(&[b'\\', b'u', b'0', b'0', high, low]);
                        }
                    }
                    start = i + 1;
                }
                i += 1;
            }
            self.push(bytes.split_at(start).1);
            self.push(b"\"");
        }
    };
}

impl<'a> TomlWriter<TomlBuf<'a>> {
    /// Returns a writer into `out`.
    ///
    /// It fails with [`TomlWriteError::Full`] if the document doesn't fit.
    pub const fn from_slice(out: &'a mut [u8]) -> Self {
        Self::with_sink(TomlBuf { out, len: 0 })
    }

    /// Returns the document, or the first error.
    pub const fn finish(self) -> Result<&'a str, TomlWriteError> {
        is! { let Some(error) = self.error, return Err(error) }
        is! { self.depth > 0 || self.keyed, return Err(Error::Unfinished) }
        let TomlBuf { out, len } = self.sink;
        let out: &'a [u8] = out;
        match ::core::str::from_utf8(out.split_at(len).0) {
            Ok(text) => Ok(text),
            Err(_) => unreachable!(), // only whole strings and ASCII are written
        }
    }

    /// Writes `text` with the value at `range` replaced, and finishes.
    ///
    /// Everything else is copied untouched, comments and layout included.
    /// The range of a value is given by [`TomlEvents::find`][crate::TomlEvents::find].
    /// It fails with [`TomlWriteError::Misplaced`] if the range isn't within `text`,
    /// but it doesn't check that it covers a value.
    ///
    /// # Example
    /// ```
    /// # use devela::{TomlEvents, TomlValue, TomlWriter};
    /// let text = "[terminal]\nstyle = 'half' # or octant\n";
    /// let range = TomlEvents::find(text, &["terminal", "style"]).unwrap().unwrap();
    /// let mut out = [0; 64];
    /// let toml = TomlWriter::from_slice(&mut out);
    /// let new = toml.replace(text, range, TomlValue::String("octant"));
    /// assert_eq!(new, Ok("[terminal]\nstyle = \"octant\" # or octant\n"));
    /// ```
    pub const fn replace(
        mut self,
        text: &str,
        range: TextRange,
        value: TomlValue,
    ) -> Result<&'a str, TomlWriteError> {
        self.splice(text, range, value);
        self.finish()
    }

    writer_methods!(const);

    const fn push(&mut self, bytes: &[u8]) {
        is! { self.error.is_some(), return }
        let TomlBuf { out, len } = &mut self.sink;
        if bytes.len() > out.len() - *len {
            self.error = Some(Error::Full);
            return;
        }
        whilst! { i in 0..bytes.len(); { out[*len + i] = bytes[i]; }}
        *len += bytes.len();
    }
}

impl<W: IoWrite> TomlWriter<W> {
    /// Returns a writer into `sink`.
    ///
    /// It writes in many small pieces, so buffer it if each write is costly.
    pub fn new(sink: W) -> Self {
        Self::with_sink(sink)
    }

    /// Returns the sink, or the first error. It doesn't flush it.
    pub fn finish(self) -> Result<W, TomlWriteError> {
        is! { let Some(error) = self.error, return Err(error) }
        is! { self.depth > 0 || self.keyed, return Err(Error::Unfinished) }
        Ok(self.sink)
    }

    /// Writes `text` with the value at `range` replaced, and finishes.
    ///
    /// Everything else is copied untouched, comments and layout included.
    /// The range of a value is given by [`TomlEvents::find`][crate::TomlEvents::find].
    /// It fails with [`TomlWriteError::Misplaced`] if the range isn't within `text`,
    /// but it doesn't check that it covers a value.
    pub fn replace(
        mut self,
        text: &str,
        range: TextRange,
        value: TomlValue,
    ) -> Result<W, TomlWriteError> {
        self.splice(text, range, value);
        self.finish()
    }

    /// Writes a float value.
    pub fn float(&mut self, value: f64) -> &mut Self {
        if self.start_value() {
            let result = if value.is_nan() {
                self.sink.write_all(b"nan")
            } else {
                // `Debug` keeps the `.0` or the exponent that makes it a float
                self.sink.write_fmt(format_args!("{value:?}"))
            };
            is! { let Err(error) = result, { self.fail(Error::Io(error.kind())); }}
            self.end_value();
        }
        self
    }

    writer_methods!();

    fn push(&mut self, bytes: &[u8]) {
        is! { self.error.is_some(), return }
        is! { let Err(error) = self.sink.write_all(bytes), self.error = Some(Error::Io(error.kind())) }
    }
}

impl<S> TomlWriter<S> {
    const fn with_sink(sink: S) -> Self {
        Self {
            sink,
            error: None,
            depth: 0,
            tables: [0; MAX_DEPTH as usize / 8],
            empty: false,
            keyed: false,
            after_pair: false,
        }
    }
}
