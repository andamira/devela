//
//! Defines [`TomlEvents`].
//

use crate::{TextIndex, TextRange, TextScanner, is, whilst};
use crate::{TomlError, TomlErrorKind, TomlEvent, TomlKey, TomlScalar, TomlStr, TomlStrKind};

type Kind = TomlErrorKind;

/// The deepest that arrays can be nested.
const MAX_DEPTH: u8 = 64;

/// What the reader expects next.
#[derive(Clone, Copy, Debug)]
enum State {
    /// A new line: a header, a key, blank lines and comments, or the end.
    Line,
    /// The value of a key.
    Value,
    /// A value or the `]`, inside an array.
    Item,
    /// A `,` or the `]`, after a value inside an array.
    AfterItem,
    /// The end of the line, after a value or a header.
    LineEnd,
}

#[doc = crate::_tags!(lang parser)]
/// Reads a TOML document as a sequence of [`TomlEvent`]s.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlEvents),
    test_size_of2(TomlEvents = { 64: 48 align 8, 32: 32 align 4 }; niche Option),
}]
/// It borrows from the text, doesn't allocate, and doesn't recurse.
///
/// Every event returned is correct, but the document as a whole is only known
/// to be valid once [`next_event`][Self::next_event] returns `Ok(None)`.
/// After an error it keeps returning that same error.
///
/// # What's read so far
/// Comments, keys, table and array of tables headers, one-line strings,
/// booleans, decimal integers without `_`, and arrays up to 64 deep.
///
/// Inline tables, floats, other integer forms, multiline strings and date-times
/// give [`Unsupported`][TomlErrorKind::Unsupported]. A malformed one of those
/// may give it too, until they're read.
///
/// # What isn't checked
/// - Repeated keys and tables, which TOML forbids.
/// - Whether an integer fits in 64 bits.
///
/// # Example
/// ```
/// # use devela::{TomlError, TomlEvent, TomlEvents, TomlScalar};
/// let mut events = TomlEvents::new("[tui]\nmouse = true # or false");
///
/// let Some(TomlEvent::Table(table)) = events.next_event()? else { panic!() };
/// assert_eq!(table.as_written(), "tui");
/// let Some(TomlEvent::Key(key)) = events.next_event()? else { panic!() };
/// assert_eq!(key.as_written(), "mouse");
/// let value = events.next_event()?;
/// assert_eq!(value, Some(TomlEvent::Value(TomlScalar::Bool(true))));
/// assert_eq!(events.next_event()?, None);
/// # Ok::<(), TomlError>(())
/// ```
#[derive(Clone, Debug)]
pub struct TomlEvents<'a> {
    scanner: TextScanner<'a>,
    state: State,
    depth: u8,
    range: TextRange,
    error: Option<TomlError>,
}

impl<'a> TomlEvents<'a> {
    /// Creates a reader of `text`, skipping a leading byte order mark.
    ///
    /// A text longer than `u32::MAX` bytes gives [`TooLong`][TomlErrorKind::TooLong].
    pub const fn new(text: &'a str) -> Self {
        let mut scanner = TextScanner::new(text);
        let _ = scanner.eat_bytes(b"\xEF\xBB\xBF");
        let mut error = None;
        if text.len() > u32::MAX as usize {
            error = Some(TomlError::new(scanner.mark(), Kind::TooLong));
        }
        let range = TextRange::new(scanner.pos(), scanner.pos());
        Self {
            scanner,
            state: State::Line,
            depth: 0,
            range,
            error,
        }
    }

    /// Returns the next event, or `None` at the end of the document.
    ///
    /// # Errors
    /// Returns a [`TomlError`] if the text isn't valid TOML,
    /// or uses something that isn't [read yet][Self#whats-read-so-far].
    pub const fn next_event(&mut self) -> Result<Option<TomlEvent<'a>>, TomlError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let result = self.advance();
        if let Err(error) = result {
            self.error = Some(error);
        }
        result
    }

    /// Returns the bytes covered by the last event.
    ///
    /// A header includes its brackets, and a string its quotes.
    /// Use [`TextLineColumn::locate`][crate::TextLineColumn::locate]
    /// to turn its start into a line and column.
    pub const fn range(&self) -> TextRange {
        self.range
    }
}

/// Grammar.
impl<'a> TomlEvents<'a> {
    const fn advance(&mut self) -> Result<Option<TomlEvent<'a>>, TomlError> {
        loop {
            match self.state {
                State::Line => {
                    is! { let Err(e) = self.skip_blank(), return Err(e) }
                    return match self.scanner.peek_byte() {
                        None => Ok(None),
                        Some(b'[') => self.header(),
                        Some(_) => self.key_of_pair(),
                    };
                }
                State::Value => {
                    self.scanner.skip_ascii_hws();
                    return self.value();
                }
                State::Item => {
                    is! { let Err(e) = self.skip_blank(), return Err(e) }
                    return match self.scanner.peek_byte() {
                        Some(b']') => Ok(Some(self.close_array())),
                        _ => self.value(),
                    };
                }
                State::AfterItem => {
                    is! { let Err(e) = self.skip_blank(), return Err(e) }
                    if self.scanner.eat_byte(b',') {
                        self.state = State::Item;
                    } else if let Some(b']') = self.scanner.peek_byte() {
                        return Ok(Some(self.close_array()));
                    } else {
                        return Err(self.fail(Kind::ExpectedSeparator));
                    }
                }
                State::LineEnd => {
                    self.scanner.skip_ascii_hws();
                    is! { let Err(e) = self.skip_comment(), return Err(e) }
                    if !self.scanner.is_eof() && !self.eat_newline() {
                        return Err(self.fail(Kind::ExpectedNewline));
                    }
                    self.state = State::Line;
                }
            }
        }
    }

    /// Reads `[key]` or `[[key]]`, starting at the first `[`.
    const fn header(&mut self) -> Result<Option<TomlEvent<'a>>, TomlError> {
        let start = self.scanner.pos();
        self.scanner.skip_byte();
        let array = self.scanner.eat_byte(b'[');
        self.scanner.skip_ascii_hws();
        let key = match self.key() {
            Ok(key) => key,
            Err(e) => return Err(e),
        };
        self.scanner.skip_ascii_hws();
        let closed =
            if array { self.scanner.eat_bytes(b"]]") } else { self.scanner.eat_byte(b']') };
        is! { !closed, return Err(self.fail(Kind::ExpectedHeaderEnd)) }
        self.range = TextRange::new(start, self.scanner.pos());
        self.state = State::LineEnd;
        Ok(Some(if array { TomlEvent::ArrayTable(key) } else { TomlEvent::Table(key) }))
    }

    /// Reads a key and its `=`.
    const fn key_of_pair(&mut self) -> Result<Option<TomlEvent<'a>>, TomlError> {
        let start = self.scanner.pos();
        let key = match self.key() {
            Ok(key) => key,
            Err(e) => return Err(e),
        };
        self.range = self.range_of(start, key.as_written().len());
        self.scanner.skip_ascii_hws();
        is! { !self.scanner.eat_byte(b'='), return Err(self.fail(Kind::ExpectedEquals)) }
        self.state = State::Value;
        Ok(Some(TomlEvent::Key(key)))
    }

    /// Reads a key, which may be dotted, leaving any spaces after it.
    const fn key(&mut self) -> Result<TomlKey<'a>, TomlError> {
        let start = self.scanner.pos();
        loop {
            match self.scanner.peek_byte() {
                Some(b'"') => {
                    is! { let Err(e) = self.basic_string(), return Err(e) }
                }
                Some(b'\'') => {
                    is! { let Err(e) = self.literal_string(), return Err(e) }
                }
                Some(b) if is_bare_key(b) => {
                    while let Some(b) = self.scanner.peek_byte() {
                        is! { !is_bare_key(b), break }
                        self.scanner.skip_byte();
                    }
                }
                _ => return Err(self.fail(Kind::ExpectedKey)),
            }
            let end = self.scanner.mark();
            self.scanner.skip_ascii_hws();
            if !self.scanner.eat_byte(b'.') {
                let _ = self.scanner.restore(end);
                return Ok(TomlKey::new(self.text(TextRange::new(start, end.index))));
            }
            self.scanner.skip_ascii_hws();
        }
    }

    /// Reads a value, or the `[` that opens an array.
    const fn value(&mut self) -> Result<Option<TomlEvent<'a>>, TomlError> {
        let start = self.scanner.pos();
        let scalar = match self.scanner.peek_byte() {
            Some(b'[') => {
                is! { self.depth == MAX_DEPTH, return Err(self.fail(Kind::TooDeep)) }
                self.scanner.skip_byte();
                self.depth += 1;
                self.range = TextRange::new(start, self.scanner.pos());
                self.state = State::Item;
                return Ok(Some(TomlEvent::ArrayStart));
            }
            Some(b'{') => return Err(self.fail(Kind::Unsupported)),
            Some(b'"') => {
                is! { self.scanner.starts_with(b"\"\"\""),
                return Err(self.fail(Kind::Unsupported)) }
                match self.basic_string() {
                    Ok(s) => TomlScalar::String(TomlStr::new(s, TomlStrKind::Basic)),
                    Err(e) => return Err(e),
                }
            }
            Some(b'\'') => {
                is! { self.scanner.starts_with(b"'''"),
                return Err(self.fail(Kind::Unsupported)) }
                match self.literal_string() {
                    Ok(s) => TomlScalar::String(TomlStr::new(s, TomlStrKind::Literal)),
                    Err(e) => return Err(e),
                }
            }
            _ => match self.word() {
                Ok(scalar) => scalar,
                Err(e) => return Err(e),
            },
        };
        self.range = TextRange::new(start, self.scanner.pos());
        self.state = if self.depth == 0 { State::LineEnd } else { State::AfterItem };
        Ok(Some(TomlEvent::Value(scalar)))
    }

    /// Consumes the `]` of an array.
    const fn close_array(&mut self) -> TomlEvent<'a> {
        let start = self.scanner.pos();
        self.scanner.skip_byte();
        self.depth -= 1;
        self.range = TextRange::new(start, self.scanner.pos());
        self.state = if self.depth == 0 { State::LineEnd } else { State::AfterItem };
        TomlEvent::ArrayEnd
    }

    /// Reads an unquoted value: a boolean, a number or a date-time.
    const fn word(&mut self) -> Result<TomlScalar<'a>, TomlError> {
        let start = self.scanner.mark();
        while let Some(b) = self.scanner.peek_byte() {
            is! { matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b',' | b']' | b'}' | b'#'), break }
            self.scanner.skip_byte();
        }
        let text = self.text(self.scanner.range_from(start));
        let bytes = text.as_bytes();
        match bytes {
            b"true" => Ok(TomlScalar::Bool(true)),
            b"false" => Ok(TomlScalar::Bool(false)),
            _ => {
                let kind = match classify_number(bytes) {
                    Number::Integer => return Ok(TomlScalar::Integer(text)),
                    Number::Malformed => Kind::InvalidNumber,
                    Number::Other => Kind::Unsupported,
                    Number::No => Kind::ExpectedValue,
                };
                let _ = self.scanner.restore(start);
                Err(self.fail(kind))
            }
        }
    }
}

/// Strings.
impl<'a> TomlEvents<'a> {
    /// Reads a one-line `"…"` string and returns what's between the quotes.
    const fn basic_string(&mut self) -> Result<&'a str, TomlError> {
        self.scanner.skip_byte();
        let start = self.scanner.mark();
        loop {
            match self.scanner.peek_byte() {
                Some(b'"') => break,
                Some(b'\\') => {
                    is! { let Err(e) = self.escape(), return Err(e) }
                }
                Some(b) if !is_control(b) => {
                    self.scanner.skip_byte();
                }
                _ => return Err(self.fail_in_string()),
            }
        }
        let range = self.scanner.range_from(start);
        self.scanner.skip_byte();
        Ok(self.text(range))
    }

    /// Reads a one-line `'…'` string and returns what's between the quotes.
    const fn literal_string(&mut self) -> Result<&'a str, TomlError> {
        self.scanner.skip_byte();
        let start = self.scanner.mark();
        loop {
            match self.scanner.peek_byte() {
                Some(b'\'') => break,
                Some(b) if !is_control(b) => {
                    self.scanner.skip_byte();
                }
                _ => return Err(self.fail_in_string()),
            }
        }
        let range = self.scanner.range_from(start);
        self.scanner.skip_byte();
        Ok(self.text(range))
    }

    /// Validates an escape, starting at its `\`.
    const fn escape(&mut self) -> Result<(), TomlError> {
        let start = self.scanner.mark();
        self.scanner.skip_byte();
        let digits = match self.scanner.next_byte() {
            Some(b'b' | b't' | b'n' | b'f' | b'r' | b'e' | b'"' | b'\\') => return Ok(()),
            Some(b'x') => 2,
            Some(b'u') => 4,
            Some(b'U') => 8,
            _ => return Err(TomlError::new(start, Kind::InvalidEscape)),
        };
        let mut code = 0u32;
        whilst! { _i in 0..digits; {
            let digit = match self.scanner.next_byte() {
                Some(b @ b'0'..=b'9') => b - b'0',
                Some(b @ b'a'..=b'f') => b - b'a' + 10,
                Some(b @ b'A'..=b'F') => b - b'A' + 10,
                _ => return Err(TomlError::new(start, Kind::InvalidEscape)),
            };
            code = (code << 4) | digit as u32;
        }}
        // surrogates and values past the last code point aren't characters
        match char::from_u32(code) {
            Some(_) => Ok(()),
            None => Err(TomlError::new(start, Kind::InvalidEscape)),
        }
    }

    /// The error for a byte that can't be inside a one-line string.
    const fn fail_in_string(&self) -> TomlError {
        match self.scanner.peek_byte() {
            None | Some(b'\n') => TomlError::new(self.scanner.mark(), Kind::UnterminatedString),
            Some(b'\r') if self.scanner.starts_with(b"\r\n") => {
                TomlError::new(self.scanner.mark(), Kind::UnterminatedString)
            }
            _ => TomlError::new(self.scanner.mark(), Kind::ControlChar),
        }
    }
}

/// Spacing and helpers.
impl<'a> TomlEvents<'a> {
    /// Consumes a `\n` or `\r\n`.
    const fn eat_newline(&mut self) -> bool {
        self.scanner.eat_byte(b'\n') || self.scanner.eat_bytes(b"\r\n")
    }

    /// Consumes a comment, if there is one, up to its newline.
    const fn skip_comment(&mut self) -> Result<(), TomlError> {
        is! { !self.scanner.eat_byte(b'#'), return Ok(()) }
        loop {
            match self.scanner.peek_byte() {
                None | Some(b'\n') => return Ok(()),
                Some(b'\r') if self.scanner.starts_with(b"\r\n") => return Ok(()),
                Some(b) if is_control(b) => return Err(self.fail(Kind::ControlChar)),
                Some(_) => {
                    self.scanner.skip_byte();
                }
            }
        }
    }

    /// Consumes spaces, tabs, newlines and comments.
    const fn skip_blank(&mut self) -> Result<(), TomlError> {
        loop {
            self.scanner.skip_ascii_hws();
            is! { let Err(e) = self.skip_comment(), return Err(e) }
            is! { !self.eat_newline(), return Ok(()) }
        }
    }

    /// An error at the current byte.
    ///
    /// A control character that can't be there takes precedence over `kind`.
    const fn fail(&self, kind: Kind) -> TomlError {
        let kind = match self.scanner.peek_byte() {
            Some(b'\n') => kind,
            Some(b'\r') if self.scanner.starts_with(b"\r\n") => kind,
            Some(b) if is_control(b) => Kind::ControlChar,
            _ => kind,
        };
        TomlError::new(self.scanner.mark(), kind)
    }

    /// The range of `len` bytes from `start`.
    const fn range_of(&self, start: TextIndex, len: usize) -> TextRange {
        TextRange::new(start, TextIndex::new(start.as_usize() as u32 + len as u32))
    }

    /// The text of a range whose ends are next to ASCII bytes or the ends of the text.
    const fn text(&self, range: TextRange) -> &'a str {
        match self.scanner.slice_str(range) {
            Some(text) => text,
            None => unreachable!(),
        }
    }
}

const fn is_bare_key(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}
/// Whether a byte is a control character other than tab.
const fn is_control(b: u8) -> bool {
    b.is_ascii_control() && b != b'\t'
}

/// What an unquoted word is, as far as numbers go.
enum Number {
    /// A decimal integer.
    Integer,
    /// A decimal integer that breaks the rules, like `01`.
    Malformed,
    /// It may be a float, another kind of integer, or a date-time.
    Other,
    /// None of those.
    No,
}

const fn classify_number(word: &[u8]) -> Number {
    let (sign, digits) = match word {
        [b'+' | b'-', rest @ ..] => (true, rest),
        _ => (false, word),
    };
    match digits {
        [] => return if sign { Number::Malformed } else { Number::No },
        b"inf" | b"nan" => return Number::Other,
        [b'0'..=b'9', ..] => {}
        _ => return if sign { Number::Malformed } else { Number::No },
    }
    whilst! { i in 0..digits.len(); {
        is! { !digits[i].is_ascii_digit(), return Number::Other }
    }}
    if digits.len() > 1 && digits[0] == b'0' {
        Number::Malformed
    } else {
        Number::Integer
    }
}
