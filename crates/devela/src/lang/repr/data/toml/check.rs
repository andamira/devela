//
//! Defines [`TomlSlot`], and the check of what's defined more than once.
//

use super::reader::MAX_DEPTH;
use crate::{
    _impl_init, Str, TextCursor, TomlError, TomlErrorKind as Kind, TomlEvent, TomlEvents, TomlKey,
    TomlKeyPart, TomlStr, TomlStrKind, is, whilst,
};

/// The parent of the keys and tables at the top level.
const ROOT: u16 = u16::MAX;

/// How a name was defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Defined {
    /// A table that only exists as part of the header of another.
    Implicit,
    /// A table with its header.
    Header,
    /// A table made by a dotted key.
    Dotted,
    /// An array of tables. Its slots are those of its last table.
    Array,
    /// A key with a value, which can't be extended.
    Value,
    /// Waiting to be removed.
    Dead,
}

#[doc = crate::_tags!(lang parser)]
/// The memory that [`TomlEvents::validate`] needs for each defined name.
#[doc = crate::_doc_meta!{
    location("lang/repr/data/toml", struct TomlSlot),
    test_size_of(TomlSlot = {
        64: 12 align 4, 32: 12 align 4, 16a1: 12 align 1, 16a2: 12 align 2,
    }),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TomlSlot {
    /// Where the name is written in the document, without quotes.
    start: u32,
    end: u32,
    /// The slot of the table that has it.
    parent: u16,
    defined: Defined,
    /// Whether the name can have escapes.
    basic: bool,
}
_impl_init![Self::EMPTY => TomlSlot];

impl TomlSlot {
    /// An unused slot.
    pub const EMPTY: Self = Self {
        start: 0,
        end: 0,
        parent: ROOT,
        defined: Defined::Dead,
        basic: false,
    };
}

/// A part of a key, and where its name is in the document.
#[derive(Clone, Copy)]
struct Name {
    start: usize,
    end: usize,
    basic: bool,
}

/// The names that have been defined, as a tree in a slice.
struct Names<'a, 's> {
    text: &'a str,
    slots: &'s mut [TomlSlot],
    len: usize,
}

impl<'a> Names<'a, '_> {
    const fn string(&self, start: usize, end: usize, basic: bool) -> TomlStr<'a> {
        let (bytes, _) = self.text.as_bytes().split_at(end);
        let (_, bytes) = bytes.split_at(start);
        let Ok(name) = Str::from_utf8(bytes) else { unreachable!() };
        TomlStr::new(name, if basic { TomlStrKind::Basic } else { TomlStrKind::Literal })
    }

    const fn find(&self, parent: u16, name: Name) -> Option<u16> {
        let wanted = self.string(name.start, name.end, name.basic);
        whilst! { i in 0..self.len; {
            let slot = self.slots[i];
            if slot.parent == parent {
                let other = self.string(slot.start as usize, slot.end as usize, slot.basic);
                is! { wanted.same_value(&other), return Some(i as u16) }
            }
        }}
        None
    }

    const fn add(&mut self, parent: u16, name: Name, defined: Defined) -> Result<u16, Kind> {
        is! { self.len == self.slots.len() || self.len == ROOT as usize, return Err(Kind::TooManyKeys) }
        self.slots[self.len] = TomlSlot {
            start: name.start as u32,
            end: name.end as u32,
            parent,
            defined,
            basic: name.basic,
        };
        self.len += 1;
        Ok(self.len as u16 - 1)
    }

    /// Forgets everything inside `node`, to free its slots.
    const fn forget_inside(&mut self, node: u16) {
        let first = node as usize + 1;
        // parents always come before their children
        let mut i = first;
        while i < self.len {
            let parent = self.slots[i].parent;
            if parent == node
                || (parent != ROOT && matches!(self.slots[parent as usize].defined, Defined::Dead))
            {
                self.slots[i].defined = Defined::Dead;
            }
            i += 1;
        }
        // the parents that will move get their new index
        let mut i = first;
        while i < self.len {
            let parent = self.slots[i].parent;
            if !matches!(self.slots[i].defined, Defined::Dead) && parent != ROOT && parent > node {
                let mut dead = 0;
                let mut j = first;
                while j < parent as usize {
                    dead += matches!(self.slots[j].defined, Defined::Dead) as u16;
                    j += 1;
                }
                self.slots[i].parent -= dead;
            }
            i += 1;
        }
        let mut len = first;
        let mut i = first;
        while i < self.len {
            if !matches!(self.slots[i].defined, Defined::Dead) {
                self.slots[len] = self.slots[i];
                len += 1;
            }
            i += 1;
        }
        self.len = len;
    }

    /// Defines the names of a key that starts at `at`, inside `table`.
    ///
    /// Returns the slot of the last one, or what's wrong and where.
    const fn define(
        &mut self,
        mut table: u16,
        key: TomlKey,
        at: usize,
        what: What,
    ) -> Result<u16, (usize, Kind)> {
        let written = key.as_written().len();
        let mut parts = key.parts();
        while let Some(part) = parts.next_part() {
            let consumed = at + written - parts.remaining();
            let name = match part {
                TomlKeyPart::Bare(name) => Name {
                    start: consumed - name.len(),
                    end: consumed,
                    basic: false,
                },
                TomlKeyPart::Quoted(string) => Name {
                    start: consumed - 1 - string.as_written().len(),
                    end: consumed - 1,
                    basic: matches!(string.kind(), TomlStrKind::Basic),
                },
            };
            let last = parts.remaining() == 0;
            let found = self.find(table, name);
            let defined = match found {
                Some(slot) => Some(self.slots[slot as usize].defined),
                None => None,
            };
            // what it becomes, if it's new or if it changes
            use Defined as D;
            let becomes = match (what, last, defined) {
                (What::Key, true, None) => D::Value,
                (What::Key, false, None | Some(D::Implicit)) => D::Dotted,
                (What::Key, false, Some(D::Dotted)) => D::Dotted,
                (What::Table, true, None | Some(D::Implicit)) => D::Header,
                (What::ArrayTable, true, None | Some(D::Array)) => D::Array,
                (What::Table | What::ArrayTable, false, None) => D::Implicit,
                (What::Table | What::ArrayTable, false, Some(D::Implicit)) => D::Implicit,
                (What::Table | What::ArrayTable, false, Some(D::Header)) => D::Header,
                (What::Table | What::ArrayTable, false, Some(D::Dotted)) => D::Dotted,
                (What::Table | What::ArrayTable, false, Some(D::Array)) => D::Array,
                _ => return Err((name.start, Kind::Redefined)),
            };
            table = match found {
                Some(slot) => {
                    // another table of the array starts empty
                    is! { last && matches!(becomes, D::Array), self.forget_inside(slot) }
                    self.slots[slot as usize].defined = becomes;
                    slot
                }
                None => match self.add(table, name, becomes) {
                    Ok(slot) => slot,
                    Err(kind) => return Err((name.start, kind)),
                },
            };
        }
        Ok(table)
    }
}

/// What a key is for.
#[derive(Clone, Copy)]
enum What {
    Key,
    Table,
    ArrayTable,
}

/// Validation.
impl<'a> TomlEvents<'a> {
    /// Checks that `text` is valid TOML, including that nothing is defined twice.
    ///
    /// The events don't check this, so call it before reading a document
    /// when repeated keys and tables must be rejected.
    ///
    /// It needs a [`TomlSlot`] for each different key and table. The slots of the keys
    /// inside inline tables and arrays of tables are reused for the next ones.
    /// The names are searched one by one, which suits documents of a moderate size.
    ///
    /// # Errors
    /// Returns a [`TomlError`] like [`next_event`][Self::next_event],
    /// and also [`Redefined`][Kind::Redefined] or [`TooManyKeys`][Kind::TooManyKeys].
    ///
    /// # Example
    /// ```
    /// # use devela::{TomlErrorKind, TomlEvents, TomlSlot};
    /// let mut slots = [TomlSlot::EMPTY; 16];
    /// assert!(TomlEvents::validate("[a]\nb = 1\n[c]\nb = 2", &mut slots).is_ok());
    ///
    /// let error = TomlEvents::validate("a.b = 1\n[a]", &mut slots).unwrap_err();
    /// assert_eq!(error.kind, TomlErrorKind::Redefined);
    /// ```
    pub const fn validate(text: &'a str, slots: &mut [TomlSlot]) -> Result<(), TomlError> {
        let mut events = TomlEvents::new(text);
        let mut names = Names { text, slots, len: 0 };
        // the current table, the last key, and the keys that opened inline tables
        let (mut table, mut key_slot) = (ROOT, ROOT);
        let (mut inline, mut level) = ([ROOT; MAX_DEPTH as usize], 0);
        loop {
            let event = match events.next_event() {
                Ok(Some(event)) => event,
                Ok(None) => return Ok(()),
                Err(e) => return Err(e),
            };
            let mut at = events.range().start.as_usize();
            let defined = match event {
                TomlEvent::Table(key) | TomlEvent::ArrayTable(key) => {
                    let (what, brackets) = match event {
                        TomlEvent::Table(_) => (What::Table, 1),
                        _ => (What::ArrayTable, 2),
                    };
                    at += brackets;
                    while matches!(text.as_bytes()[at], b' ' | b'\t') {
                        at += 1;
                    }
                    match names.define(ROOT, key, at, what) {
                        Ok(slot) => {
                            table = slot;
                            Ok(())
                        }
                        Err(e) => Err(e),
                    }
                }
                TomlEvent::Key(key) => {
                    let parent = if level == 0 { table } else { inline[level - 1] };
                    match names.define(parent, key, at, What::Key) {
                        Ok(slot) => {
                            key_slot = slot;
                            Ok(())
                        }
                        Err(e) => Err(e),
                    }
                }
                TomlEvent::InlineStart => {
                    inline[level] = key_slot;
                    level += 1;
                    Ok(())
                }
                TomlEvent::InlineEnd => {
                    level -= 1;
                    key_slot = inline[level];
                    // nothing can be added to it, and the next one of an array starts empty
                    names.forget_inside(key_slot);
                    Ok(())
                }
                _ => Ok(()),
            };
            if let Err((at, kind)) = defined {
                return Err(TomlError::new(TextCursor::new_prim(at as u32), kind));
            }
        }
    }
}
