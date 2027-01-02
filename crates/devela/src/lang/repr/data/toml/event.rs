//
//! Defines [`TomlEvent`], [`TomlScalar`].
//

use crate::{TomlKey, TomlStr};

#[doc = crate::_tags!(lang parser)]
/// One piece of a TOML document, in the order it's written.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", enum TomlEvent),
    test_size_of2(TomlEvent = {
        64: 24 align 8, 32: 12 align 4, 16a1: 5 align 1, 16a2: 6 align 2,
    }; niche Option),
}]
/// A key is followed by its value: a [`Value`][Self::Value],
/// an array, or an inline table.
///
/// For example:
/// ```toml
/// [goal.spectrum]             # Table(goal.spectrum)
/// needs = ["z80", 'rom']      # Key(needs), ArrayStart, Value, Value, ArrayEnd
/// ```
///
/// Equality compares what's written, not what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TomlEvent<'a> {
    /// A table header, like `[a.b]`.
    Table(TomlKey<'a>),
    /// An array of tables header, like `[[a.b]]`.
    ArrayTable(TomlKey<'a>),
    /// The key of a key and value pair.
    Key(TomlKey<'a>),
    /// A value that isn't an array or a table.
    Value(TomlScalar<'a>),
    /// The `[` that opens an array.
    ArrayStart,
    /// The `]` that closes an array.
    ArrayEnd,
    /// The `{` that opens an inline table.
    InlineStart,
    /// The `}` that closes an inline table.
    InlineEnd,
}

#[doc = crate::_tags!(lang parser)]
/// A TOML value that isn't an array or a table.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", enum TomlScalar),
    test_size_of2(TomlScalar = {
        64: 24 align 8, 32: 12 align 4, 16a1: 5 align 1, 16a2: 6 align 2,
    }; niche Option),
}]
/// Except for booleans, it holds the text as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TomlScalar<'a> {
    /// A string, of any of the four kinds.
    String(TomlStr<'a>),
    /// An integer, like `-17`, `1_000` or `0xff`.
    Integer(&'a str),
    /// A float, like `6.5`, `5e+22`, `inf` or `nan`.
    Float(&'a str),
    /// An offset or local date-time, a local date, or a local time.
    Datetime(&'a str),
    /// A boolean, `true` or `false`.
    Bool(bool),
}
