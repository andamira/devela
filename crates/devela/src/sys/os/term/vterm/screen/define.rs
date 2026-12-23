//
//! Defines [`TermScreen`] and [`TermScreenCell`].
//

use crate::{TermColors, TermGrid, TermPen, TermScreenMode, TermStyle, Termel, TermelMeta};

#[doc = crate::_tags!(term text)]
/// A cell of a [`TermScreen`].
#[doc = crate::_doc_meta!{
    location("sys/os/term", type TermScreenCell),
}]
/// Cells never written to, or erased, are [unoccupied][TermelMeta::is_unoccupied].
pub type TermScreenCell<T = char> = Termel<T, TermStyle, TermColors, TermelMeta>;

#[doc = crate::_tags!(term data_structure)]
/// The virtual screen of a terminal program.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermScreen),
}]
/// It keeps in a [`TermGrid`] what a terminal would be showing after the
/// [output][crate::TermOutput] of a program is applied to it.
///
/// It behaves like the common subset of `xterm`, so the program
/// should run with `TERM=xterm-256color`, or `TERM=xterm`.
///
/// `T` is the text of a cell. With `char`, the marks that combine with the previous
/// scalar are lost. Grapheme clusters like `GraphemeU8` keep the ones that fit.
///
/// `S` is the storage of the cells: two of them, for the main and the alternate screens.
///
/// # What it does
/// - Prints scalars at their [terminal width][crate::Char::width], with zero-width ones
///   added to the previous cell, wrapping lines after the last column.
/// - Moves the cursor, erases, inserts and deletes lines and cells, and sets tab stops.
/// - Scrolls, inside a region of lines too.
/// - Follows the styles of [`TermStyle`], and indexed and RGB colors.
/// - Draws lines with the DEC special graphics.
/// - Remembers the [modes][TermScreenMode] set by the program.
/// - Answers the queries of the program, through the [replies][Self::replies].
///
/// # What it doesn't do
/// - Keep the lines that scroll out of the screen.
/// - Handle titles, hyperlinks, images, or the clipboard. Those arrive as
///   [`Osc`][crate::TermOutput::Osc], [`Dcs`][crate::TermOutput::Dcs] and
///   [`Apc`][crate::TermOutput::Apc] items, for the caller to handle if desired.
/// - Rewrap the lines when resized.
///
/// # Methods
///
/// - Construction and size:
///   [new](#method.new),
///   [with_size](#method.with_size) <sup>`alloc`</sup>,
///   [extent](#method.extent),
///   [resize](#method.resize) ([*grow*](#method.resize_grow) <sup>`alloc`</sup>).
/// - Applying output:
///   [feed](#method.feed),
///   [apply](#method.apply),
///   [replies](#method.replies) ([*clear*](#method.clear_replies)).
/// - State:
///   [grid](#method.grid),
///   [cursor](#method.cursor) ([*shape*](#method.cursor_shape)),
///   [pen](#method.pen),
///   [modes](#method.modes),
///   [damage](#method.damage) ([*take*](#method.take_damage), [*all*](#method.damage_all)).
///
/// # Example
/// ```
/// # use devela::{TermOutputParser, TermScreen, TermScreenCell, ext};
/// let cells = [TermScreenCell::<char>::BLANK; 10 * 3];
/// let mut screen = TermScreen::new(cells, cells, ext!(10, 3)).unwrap();
/// let mut parser = TermOutputParser::<256>::new();
///
/// screen.feed(&mut parser, b"hello\r\n\x1b[1mworld\x1b[6n");
///
/// assert_eq!(*screen.grid().get_xy(0, 1).unwrap().value(), 'w');
/// assert_eq!(screen.cursor(), [5, 1].into());
/// assert_eq!(screen.replies(), b"\x1b[2;6R"); // to be sent to the program
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct TermScreen<T, S> {
    /// The grid being shown.
    pub(super) grid: TermGrid<TermScreenCell<T>, S>,
    /// The other one: the alternate, or the main one while in the alternate.
    pub(super) hidden: TermGrid<TermScreenCell<T>, S>,

    pub(super) cursor: Cursor,
    /// The cursors saved in the shown and hidden grids.
    pub(super) saved: [Cursor; 2],
    pub(super) modes: TermScreenMode,
    /// The first and last lines of the scrolling region.
    pub(super) region: (usize, usize),
    /// Which columns have a tab stop. The ones past 256 have one every 8, always.
    pub(super) tabs: [u32; 8],
    /// The last scalar printed, for repeating it.
    pub(super) last: Option<char>,
    pub(super) shape: u8,
    /// Whether the program can change the number of columns, which just clears the screen.
    pub(super) columns: bool,

    /// The changed lines, as a range that's empty if there are none.
    pub(super) damage: (usize, usize),
    pub(super) replies: [u8; REPLIES],
    pub(super) replies_len: usize,
}

/// The capacity for unsent replies, in bytes. The longest one takes less than 20.
pub(super) const REPLIES: usize = 128;

/// Where, and how, the next scalar is printed.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cursor {
    pub x: usize,
    pub y: usize,
    /// Whether the last column was just printed, and the next scalar goes in the next line.
    pub full: bool,
    pub pen: TermPen,
    /// Whether each of the two character sets is the DEC special graphics.
    pub graphics: [bool; 2],
    /// The character set in use.
    pub charset: u8,
    pub origin: bool,
}
impl Cursor {
    pub const HOME: Self = Self {
        x: 0,
        y: 0,
        full: false,
        pen: TermPen::PLAIN,
        graphics: [false; 2],
        charset: 0,
        origin: false,
    };
}
