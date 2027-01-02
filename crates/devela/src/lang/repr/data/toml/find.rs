//
//! Finds values by their path.
//

use crate::{TextRange, TomlError, TomlEvent, TomlEvents, TomlKey, is};

impl<'a> TomlEvents<'a> {
    /// Returns the bytes covered by the value at `path` in `text`, if there's one.
    ///
    /// The path has the names of the tables and the key, as `["terminal", "style"]`,
    /// however they're written: as headers, dotted keys or inline tables.
    /// The value can be of any kind, including an array or an inline table.
    ///
    /// What's inside arrays and arrays of tables isn't found,
    /// nor are the tables made by headers or dotted keys.
    ///
    /// The whole document is read, but repeated definitions aren't detected:
    /// the first one is returned. See [`validate`][Self::validate].
    ///
    /// # Errors
    /// Returns a [`TomlError`] like [`next_event`][Self::next_event] does.
    ///
    /// # Example
    /// ```
    /// # use devela::{TomlError, TomlEvents};
    /// let text = "[terminal]\nstyle = 'half' # or octant";
    /// let range = TomlEvents::find(text, &["terminal", "style"])?.unwrap();
    /// assert_eq!(&text[range.start.as_usize()..range.end.as_usize()], "'half'");
    /// assert_eq!(TomlEvents::find(text, &["style"])?, None);
    /// # Ok::<(), TomlError>(())
    /// ```
    pub const fn find(text: &'a str, path: &[&str]) -> Result<Option<TextRange>, TomlError> {
        let mut events = Self::new(text);
        let mut found = None;
        // how many parts of the path the current table has matched, if it's on the path
        let mut base = Some(0);
        // how many parts the shortest array of tables on the path has
        let mut array = usize::MAX;
        loop {
            let event = match events.next_event() {
                Ok(Some(event)) => event,
                Ok(None) => return Ok(found),
                Err(e) => return Err(e),
            };
            match event {
                TomlEvent::Table(name) => {
                    base = match matched(name, path, 0) {
                        Some(len) if len < array => Some(len),
                        _ => None,
                    };
                }
                TomlEvent::ArrayTable(name) => {
                    is! { let Some(len) = matched(name, path, 0), {
                        is! { len < array, array = len }
                    }}
                    base = None;
                }
                TomlEvent::Key(key) => {
                    let len = match base {
                        Some(base) => matched(key, path, base),
                        None => None,
                    };
                    // the events that open and close a table on the path are the only
                    // others that get here, since every other value is skipped whole
                    let descend = match len {
                        Some(len) if len < path.len() && events.opens_table() => Some(len),
                        _ => None,
                    };
                    if let Some(len) = descend {
                        is! { let Err(e) = events.next_event(), return Err(e) }
                        base = Some(len);
                    } else {
                        let value = match events.skip_value() {
                            Ok(value) => value,
                            Err(e) => return Err(e),
                        };
                        if found.is_none() && matches!(len, Some(len) if len == path.len()) {
                            found = value;
                        }
                    }
                }
                // nothing else can add to an inline table once it's closed
                TomlEvent::InlineEnd => base = None,
                _ => (),
            }
        }
    }
}

/// Returns how many parts of `path` are matched after `key`, which starts at `from`.
const fn matched(key: TomlKey, path: &[&str], from: usize) -> Option<usize> {
    let mut parts = key.parts();
    let mut len = from;
    while let Some(part) = parts.next_part() {
        is! { len == path.len() || !part.decoded_eq(path[len]), return None }
        len += 1;
    }
    Some(len)
}
