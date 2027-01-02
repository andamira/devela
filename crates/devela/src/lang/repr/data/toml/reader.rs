//
//! Defines [`TomlEvents`].
//

use super::string::{line_continuation, unescape};
use super::word::{classify, is_date};
use crate::{TextIndex, TextRange, TextScanner, is};
use crate::{TomlError, TomlErrorKind, TomlEvent, TomlKey, TomlScalar, TomlStr, TomlStrKind};

type Kind = TomlErrorKind;

/// The deepest that arrays and inline tables can be nested.
pub(super) const MAX_DEPTH: u8 = 64;

/// What the reader expects next.
#[derive(Clone, Copy, Debug)]
enum State {
    /// A new line: a header, a key, blank lines and comments, or the end.
    Line,
    /// The value of a key.
    Value,
    /// A value or the `]`, inside an array.
    Item,
    /// A key or the `}`, inside an inline table.
    InlineKey,
    /// A `,` or the closing bracket, after a value inside an array or inline table.
    AfterItem,
    /// The end of the line, after a value or a header.
    LineEnd,
}

#[doc = crate::_tags!(lang parser)]
/// Reads a TOML document as a sequence of [`TomlEvent`]s.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlEvents),
    test_size_of(TomlEvents = {
        64: 56 align 8, 32: 40 align 4, 16a1: 31 align 1, 16a2: 32 align 2,
    }; niche Option),
}]
/// It borrows from the text, doesn't allocate, and doesn't recurse.
///
/// Every event returned is correct, but the document as a whole is only known
/// to be valid once [`next_event`][Self::next_event] returns `Ok(None)`.
/// After an error it keeps returning that same error.
///
/// # What's read
/// The whole grammar of [TOML 1.1](https://toml.io/en/v1.1.0),
/// with arrays and inline tables up to 64 deep.
///
/// Dates and times are checked to exist.
///
/// # What isn't checked
/// - Repeated or redefined keys and tables, which [`validate`][Self::validate] finds.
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
    /// A bit for each level of nesting, set in the inline tables.
    tables: [u8; MAX_DEPTH as usize / 8],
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
            tables: [0; MAX_DEPTH as usize / 8],
            range,
            error,
        }
    }

    /// Returns the next event, or `None` at the end of the document.
    ///
    /// # Errors
    /// Returns a [`TomlError`] if the text isn't valid TOML,
    /// or is nested [too deeply][Self#whats-read].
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

    /// Reads past the value of the last key, whole, even if it's an array
    /// or an inline table, and returns the bytes that it covers.
    ///
    /// Returns `None`, without reading anything, if the last event wasn't a key.
    ///
    /// # Errors
    /// Returns a [`TomlError`] like [`next_event`][Self::next_event] does.
    ///
    /// # Example
    /// ```
    /// # use devela::{TomlError, TomlEvent, TomlEvents};
    /// let text = "ignored = [1, { a = 2 }]\nnext = 3";
    /// let mut events = TomlEvents::new(text);
    /// events.next_event()?; // the first key
    /// let value = events.skip_value()?.unwrap();
    /// assert_eq!(&text[value.start.as_usize()..value.end.as_usize()], "[1, { a = 2 }]");
    /// assert!(matches!(events.next_event()?, Some(TomlEvent::Key(_))));
    /// # Ok::<(), TomlError>(())
    /// ```
    pub const fn skip_value(&mut self) -> Result<Option<TextRange>, TomlError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        is! { !matches!(self.state, State::Value), return Ok(None) }
        let depth = self.depth;
        is! { let Err(e) = self.next_event(), return Err(e) }
        let start = self.range.start;
        while self.depth != depth {
            is! { let Err(e) = self.next_event(), return Err(e) }
        }
        Ok(Some(TextRange::new(start, self.range.end)))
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
    /// Whether the value that comes next is an inline table.
    pub(super) const fn opens_table(&self) -> bool {
        let (bytes, mut at) = (self.scanner.bytes(), self.scanner.pos().as_usize());
        while at < bytes.len() && matches!(bytes[at], b' ' | b'\t') {
            at += 1;
        }
        at < bytes.len() && bytes[at] == b'{'
    }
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
                        Some(b']') => Ok(Some(self.close())),
                        _ => self.value(),
                    };
                }
                State::InlineKey => {
                    is! { let Err(e) = self.skip_blank(), return Err(e) }
                    return match self.scanner.peek_byte() {
                        Some(b'}') => Ok(Some(self.close())),
                        _ => self.key_of_pair(),
                    };
                }
                State::AfterItem => {
                    is! { let Err(e) = self.skip_blank(), return Err(e) }
                    let table = self.in_table();
                    if self.scanner.eat_byte(b',') {
                        self.state = if table { State::InlineKey } else { State::Item };
                    } else {
                        match self.scanner.peek_byte() {
                            Some(b'}') if table => return Ok(Some(self.close())),
                            Some(b']') if !table => return Ok(Some(self.close())),
                            _ => return Err(self.fail(Kind::ExpectedSeparator)),
                        }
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

    /// Reads a value, or what opens an array or an inline table.
    const fn value(&mut self) -> Result<Option<TomlEvent<'a>>, TomlError> {
        let start = self.scanner.pos();
        let scalar = match self.scanner.peek_byte() {
            Some(b'[') => return self.open(false),
            Some(b'{') => return self.open(true),
            Some(quote @ (b'"' | b'\'')) => match self.string(quote) {
                Ok(string) => TomlScalar::String(string),
                Err(e) => return Err(e),
            },
            _ => match self.word() {
                Ok(scalar) => scalar,
                Err(e) => return Err(e),
            },
        };
        self.range = TextRange::new(start, self.scanner.pos());
        self.state = self.after_value();
        Ok(Some(TomlEvent::Value(scalar)))
    }

    /// Consumes the `[` of an array, or the `{` of an inline table.
    const fn open(&mut self, table: bool) -> Result<Option<TomlEvent<'a>>, TomlError> {
        is! { self.depth == MAX_DEPTH, return Err(self.fail(Kind::TooDeep)) }
        let start = self.scanner.pos();
        self.scanner.skip_byte();
        let (byte, bit) = (self.depth as usize / 8, 1 << (self.depth % 8));
        if table {
            self.tables[byte] |= bit;
        } else {
            self.tables[byte] &= !bit;
        }
        self.depth += 1;
        self.range = TextRange::new(start, self.scanner.pos());
        self.state = if table { State::InlineKey } else { State::Item };
        Ok(Some(if table { TomlEvent::InlineStart } else { TomlEvent::ArrayStart }))
    }

    /// Consumes the `]` or `}` that closes the current level.
    const fn close(&mut self) -> TomlEvent<'a> {
        let table = self.in_table();
        let start = self.scanner.pos();
        self.scanner.skip_byte();
        self.depth -= 1;
        self.range = TextRange::new(start, self.scanner.pos());
        self.state = self.after_value();
        if table { TomlEvent::InlineEnd } else { TomlEvent::ArrayEnd }
    }

    /// Whether the innermost level is an inline table.
    const fn in_table(&self) -> bool {
        let level = self.depth.saturating_sub(1);
        self.depth != 0 && self.tables[level as usize / 8] & (1 << (level % 8)) != 0
    }
    const fn after_value(&self) -> State {
        if self.depth == 0 { State::LineEnd } else { State::AfterItem }
    }

    /// Reads an unquoted value: a boolean, a number or a date-time.
    const fn word(&mut self) -> Result<TomlScalar<'a>, TomlError> {
        let start = self.scanner.mark();
        self.skip_word();
        let mut text = self.text(self.scanner.range_from(start));
        // A space can separate a date from its time.
        if is_date(text.as_bytes())
            && let [.., b' ', b'0'..=b'9', b'0'..=b'9', b':'] = self.peek_time()
        {
            self.scanner.skip_byte();
            self.skip_word();
            text = self.text(self.scanner.range_from(start));
        }
        match classify(text) {
            Ok(scalar) => Ok(scalar),
            Err(kind) => {
                let _ = self.scanner.restore(start);
                Err(self.fail(kind))
            }
        }
    }
    const fn skip_word(&mut self) {
        while let Some(b) = self.scanner.peek_byte() {
            is! { matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b',' | b']' | b'}' | b'#'), break }
            self.scanner.skip_byte();
        }
    }
    /// The next 4 bytes, or nothing if there aren't as many.
    const fn peek_time(&self) -> &'a [u8] {
        let (bytes, at) = (self.scanner.bytes(), self.scanner.pos().as_usize());
        if bytes.len() - at < 4 {
            return &[];
        }
        let (_, rest) = bytes.split_at(at);
        rest.split_at(4).0
    }
}

/// Strings.
impl<'a> TomlEvents<'a> {
    /// Reads a string of any kind, starting at its `quote`.
    const fn string(&mut self, quote: u8) -> Result<TomlStr<'a>, TomlError> {
        let basic = quote == b'"';
        let multi = self.scanner.starts_with(if basic { b"\"\"\"" } else { b"'''" });
        let (written, kind) = match (basic, multi) {
            (true, false) => (self.basic_string(), TomlStrKind::Basic),
            (false, false) => (self.literal_string(), TomlStrKind::Literal),
            (true, true) => (self.multiline_string(quote), TomlStrKind::MultiBasic),
            (false, true) => (self.multiline_string(quote), TomlStrKind::MultiLiteral),
        };
        match written {
            Ok(written) => Ok(TomlStr::new(written, kind)),
            Err(e) => Err(e),
        }
    }

    /// Reads a `"""…"""` or `'''…'''` string and returns what's between the delimiters.
    const fn multiline_string(&mut self, quote: u8) -> Result<&'a str, TomlError> {
        let _ = self.scanner.advance(3);
        let start = self.scanner.mark();
        loop {
            match self.scanner.peek_byte() {
                Some(b) if b == quote => {
                    // Up to two quotes can be part of the text, also right before the end.
                    let mut count = 0;
                    while count < 5
                        && let Some(b) = self.scanner.peek_byte()
                        && b == quote
                    {
                        self.scanner.skip_byte();
                        count += 1;
                    }
                    if count >= 3 {
                        let end = self.scanner.pos().as_usize() - 3;
                        let end = TextIndex::new(end as u32);
                        return Ok(self.text(TextRange::new(start.index, end)));
                    }
                }
                Some(b'\\') if quote == b'"' => {
                    let at = self.scanner.pos().as_usize();
                    if line_continuation(self.scanner.bytes(), at).is_some() {
                        // The newlines and spaces that it trims are read as any other.
                        self.scanner.skip_byte();
                    } else {
                        is! { let Err(e) = self.escape(), return Err(e) }
                    }
                }
                Some(b'\n') => {
                    self.scanner.skip_byte();
                }
                Some(b'\r') if self.scanner.starts_with(b"\r\n") => {
                    let _ = self.scanner.advance(2);
                }
                Some(b) if !is_control(b) => {
                    self.scanner.skip_byte();
                }
                None => return Err(self.fail(Kind::UnterminatedString)),
                _ => return Err(self.fail(Kind::ControlChar)),
            }
        }
    }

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
        let at = self.scanner.pos().as_usize();
        match unescape(self.scanner.bytes(), at) {
            Some((_, next)) => {
                let _ = self.scanner.advance((next - at) as _);
                Ok(())
            }
            None => Err(TomlError::new(self.scanner.mark(), Kind::InvalidEscape)),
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
