//
//! Defines [`TomlError`], [`TomlErrorKind`], [`TomlWriteError`].
//

use crate::{_impl_init, IoErrorKind, TextCursor, TextLineColumn, impl_trait};

#[doc = crate::_tags!(lang parser error)]
/// Why a TOML document couldn't be read.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", enum TomlErrorKind),
    test_size_of(TomlErrorKind = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TomlErrorKind {
    /// A key was expected.
    ExpectedKey,
    /// An `=` was expected after a key.
    ExpectedEquals,
    /// A value was expected.
    ExpectedValue,
    /// The line should end here, except for spaces and a comment.
    ExpectedNewline,
    /// A `,` or the closing bracket was expected.
    ExpectedSeparator,
    /// The closing `]` or `]]` of a table header was expected.
    ExpectedHeaderEnd,
    /// A string isn't closed.
    UnterminatedString,
    /// An escape is unknown or malformed.
    InvalidEscape,
    /// A control character that isn't allowed here, like a lone `\r`.
    ControlChar,
    /// A number is malformed.
    InvalidNumber,
    /// A date or time is malformed, or doesn't exist.
    InvalidDatetime,
    /// Arrays and inline tables are nested too deeply.
    TooDeep,
    /// The text is too long, over `u32::MAX` bytes.
    TooLong,
    /// A key or table is defined twice, or extends something that can't be.
    Redefined,
    /// There aren't enough slots for the keys and tables.
    TooManyKeys,
}
_impl_init![Self::ExpectedKey => TomlErrorKind];
impl_trait![fmt::Display for TomlErrorKind |self, f| {
    use TomlErrorKind as K;
    f.write_str(match self {
        K::ExpectedKey => "expected a key",
        K::ExpectedEquals => "expected `=`",
        K::ExpectedValue => "expected a value",
        K::ExpectedNewline => "expected the end of the line",
        K::ExpectedSeparator => "expected `,` or a closing bracket",
        K::ExpectedHeaderEnd => "expected the end of the table header",
        K::UnterminatedString => "unterminated string",
        K::InvalidEscape => "invalid escape",
        K::ControlChar => "control character not allowed",
        K::InvalidNumber => "invalid number",
        K::InvalidDatetime => "invalid date or time",
        K::TooDeep => "nested too deeply",
        K::TooLong => "text too long",
        K::Redefined => "repeated or redefined key or table",
        K::TooManyKeys => "too many keys and tables",
    })
}];

#[doc = crate::_tags!(lang parser error)]
/// A TOML reading failure and where it was detected.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlError),
    test_size_of(TomlError = {
        64: 8 align 4, 32: 8 align 4, 16a1: 5 align 1, 16a2: 6 align 2,
    }; niche Option),
}]
/// It displays the byte position. To report a line and column instead,
/// combine [`line_column`][Self::line_column] with the kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TomlError {
    /// Where the failure was detected.
    pub at: TextCursor,
    /// What went wrong.
    pub kind: TomlErrorKind,
}
_impl_init![Self { at: TextCursor::INIT, kind: TomlErrorKind::INIT } => TomlError];
impl_trait![fmt::Display+Error for TomlError |self, f|
    write!(f, "TOML error at byte {}: {}", self.at.index.as_usize(), self.kind)
];

impl TomlError {
    /// Creates an error from its position and kind.
    pub const fn new(at: TextCursor, kind: TomlErrorKind) -> Self {
        Self { at, kind }
    }
    /// Returns the line and column of the error within `text`,
    /// which must be the document that was being read.
    pub const fn line_column(&self, text: &str) -> TextLineColumn {
        TextLineColumn::locate(text.as_bytes(), self.at.index)
    }
}

#[doc = crate::_tags!(lang error)]
/// Why a TOML document couldn't be written.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", enum TomlWriteError),
    test_size_of(TomlWriteError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TomlWriteError {
    /// The document doesn't fit in the slice.
    Full,
    /// Writing into the sink failed.
    Io(IoErrorKind),
    /// This can't be written here, like a value without a key.
    Misplaced,
    /// A key has no value, or an array or inline table wasn't closed.
    Unfinished,
    /// Arrays and inline tables are nested too deeply.
    TooDeep,
    /// An already formatted value isn't a number, a boolean or a date-time.
    InvalidValue,
    /// A comment has a control character.
    ControlChar,
}
impl_trait![fmt::Display+Error for TomlWriteError |self, f| {
    use TomlWriteError as E;
    match self {
        E::Full => f.write_str("the document doesn't fit"),
        E::Io(kind) => write!(f, "writing failed: {kind:?}"),
        E::Misplaced => f.write_str("can't be written here"),
        E::Unfinished => f.write_str("unfinished key, array or inline table"),
        E::TooDeep => f.write_str("nested too deeply"),
        E::InvalidValue => f.write_str("invalid value"),
        E::ControlChar => f.write_str("control character not allowed"),
    }
}];

#[cfg(test)]
mod _test {
    use crate::{TextCursor, TextLineColumn, TomlError, TomlErrorKind};

    #[test]
    fn toml_error_line_column() {
        let text = "a = 1\nb 2";
        let err = TomlError::new(TextCursor::new_prim(8), TomlErrorKind::ExpectedEquals);
        assert_eq!(err.line_column(text), TextLineColumn { line: 2, column: 3 });
        #[cfg(feature = "alloc")]
        assert_eq!(crate::format!("{err}"), "TOML error at byte 8: expected `=`");
    }
}
