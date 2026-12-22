//
//! Printing, erasing, and moving cells.
//

use crate::{TermPen, TermScreen, TermScreenCell, TermStyle, TermelMeta, TermelText};
use crate::{TextelWidthMode, is, unwrap};

#[rustfmt::skip]
impl<T: TermelText, S> TermScreen<T, S>
where S: AsRef<[TermScreenCell<T>]> + AsMut<[TermScreenCell<T>]> {
    pub(super) const fn width(&self) -> usize { self.grid.width() }
    pub(super) const fn height(&self) -> usize { self.grid.height() }

    fn row_mut(&mut self, y: usize) -> &mut [TermScreenCell<T>] {
        self.damage_rows(y, y + 1);
        unwrap![some self.grid.row_mut(y)]
    }

    /* print */

    /// Prints a scalar at the cursor, and advances it.
    pub(super) fn print(&mut self, c: char) {
        let c = is! { self.cursor.graphics[self.cursor.charset as usize], dec_graphics(c), c };
        let columns = TextelWidthMode::Terminal.char_width(c).get();
        let (w, width) = (columns as usize, self.width());
        is! { w == 0, return self.combine(c) }
        is! { w > width, return }
        self.last = Some(c);

        if self.cursor.full || self.cursor.x + w > width {
            if self.modes.has_wrap() {
                self.cursor.x = 0;
                self.index();
            } else {
                self.cursor.x = width - w;
            }
        }
        is! { self.modes.has_insert(), self.insert_cells(w) }

        let (x, y) = (self.cursor.x, self.cursor.y);
        let (style, colors) = (*self.cursor.pen.style(), *self.cursor.pen.colors());
        self.cut(x, y);
        self.cut(x + w, y);
        let mut buf = [0; 4];
        let value = T::from_cluster(c.encode_utf8(&mut buf)).unwrap_or(T::REPLACEMENT);
        let row = self.row_mut(y);
        let cell = |value, meta| TermScreenCell::from_value_meta(value, style, colors, meta);
        row[x] = cell(value, unwrap![some TermelMeta::origin(columns)]);
        for k in 1..columns {
            row[x + k as usize] = cell(T::BLANK, unwrap![some TermelMeta::continuation(k)]);
        }
        self.cursor.full = x + w == width;
        self.cursor.x = is! { self.cursor.full, width - 1, x + w };
    }

    /// Adds a zero-width scalar to the text before the cursor, if it fits there.
    fn combine(&mut self, c: char) {
        let (x, y) = (self.cursor.x, self.cursor.y);
        let Some(x) = (is! { self.cursor.full, Some(x), x.checked_sub(1) }) else { return };
        let row = self.row_mut(y);
        let x = x - row[x].meta().origin_offset().unwrap_or(0) as usize;
        is! { !row[x].meta().is_origin(), return }
        let (value, mut text, mut buf) = (*row[x].value(), [0; 64], [0; 4]);
        let old = value.as_text(&mut buf);
        let len = old.len() + c.len_utf8();
        is! { len > text.len(), return }
        text[..old.len()].copy_from_slice(old.as_bytes());
        c.encode_utf8(&mut text[old.len()..]);
        let Ok(text) = core::str::from_utf8(&text[..len]) else { return };
        if let Some(value) = T::from_cluster(text) { row[x].set_value(value); }
    }

    /* erase */

    /// Returns an erased cell, which keeps the background color.
    fn erased(&self) -> TermScreenCell<T> {
        TermScreenCell::BLANK.with_bg(self.cursor.pen.bg())
    }
    /// Erases the cells of a line from `x0` to before `x1`.
    pub(super) fn erase(&mut self, y: usize, x0: usize, x1: usize) {
        let erased = self.erased();
        self.cut(x0, y);
        self.cut(x1, y);
        self.row_mut(y)[x0..x1].fill(erased);
    }
    /// Erases the lines from `y0` to before `y1`.
    pub(super) fn erase_rows(&mut self, y0: usize, y1: usize) {
        is! { y0 >= y1, return }
        let (erased, width) = (self.erased(), self.width());
        self.grid.as_mut_slice()[y0 * width..y1 * width].fill(erased);
        self.damage_rows(y0, y1);
    }
    /// Blanks the wide cell that starts before `x` and continues in it, if there's one.
    ///
    /// Changing the cells on just one side of `x` needs it, to not leave half of one.
    pub(super) fn cut(&mut self, x: usize, y: usize) {
        let row = unwrap![some self.grid.row_mut(y)];
        // Past the end, for the ones that have just been cut by a narrower screen.
        let back = if x == row.len() {
            let last = row[x - 1].meta();
            let back = last.origin_offset().unwrap_or(0) as usize;
            let span = row[x - 1 - back].meta().width().unwrap_or(1) as usize;
            is! { span <= back + 1, return }
            back + 1
        } else {
            let Some(back) = row[x].meta().origin_offset() else { return };
            back as usize
        };
        let start = x - back;
        for (i, cell) in row[start..].iter_mut().enumerate() {
            is! { i > 0 && !cell.meta().is_continuation(), break }
            cell.set_value(T::BLANK);
            cell.set_meta(TermelMeta::new());
        }
        self.damage_rows(y, y + 1);
    }

    /* move cells */

    /// Inserts `n` erased cells at the cursor, moving out the last ones of the line.
    pub(super) fn insert_cells(&mut self, n: usize) {
        let (x, y, width) = (self.cursor.x, self.cursor.y, self.width());
        let n = n.min(width - x);
        self.cut(x, y);
        self.cut(width - n, y);
        self.row_mut(y).copy_within(x..width - n, x + n);
        self.fill_moved(y, x, x + n);
    }
    /// Deletes `n` cells at the cursor, adding erased ones to the end of the line.
    pub(super) fn delete_cells(&mut self, n: usize) {
        let (x, y, width) = (self.cursor.x, self.cursor.y, self.width());
        let n = n.min(width - x);
        self.cut(x, y);
        self.cut(x + n, y);
        self.row_mut(y).copy_within(x + n.., x);
        self.fill_moved(y, width - n, width);
    }
    /// Erases cells whose contents have just been moved, so there's nothing to cut.
    fn fill_moved(&mut self, y: usize, x0: usize, x1: usize) {
        let erased = self.erased();
        self.row_mut(y)[x0..x1].fill(erased);
    }

    /* move lines */

    /// Moves up the lines from `top` to `bottom`, erasing the last `n`.
    pub(super) fn scroll_up(&mut self, top: usize, bottom: usize, n: usize) {
        let (n, width) = (n.min(bottom + 1 - top), self.width());
        self.grid.as_mut_slice().copy_within((top + n) * width..(bottom + 1) * width, top * width);
        self.damage_rows(top, bottom + 1);
        self.erase_rows(bottom + 1 - n, bottom + 1);
    }
    /// Moves down the lines from `top` to `bottom`, erasing the first `n`.
    pub(super) fn scroll_down(&mut self, top: usize, bottom: usize, n: usize) {
        let (n, width) = (n.min(bottom + 1 - top), self.width());
        self.grid.as_mut_slice()
            .copy_within(top * width..(bottom + 1 - n) * width, (top + n) * width);
        self.damage_rows(top, bottom + 1);
        self.erase_rows(top, top + n);
    }

    /* move the cursor between lines */

    /// Moves the cursor down a line, scrolling at the end of the region.
    pub(super) fn index(&mut self) {
        self.cursor.full = false;
        let (top, bottom) = self.region;
        if self.cursor.y == bottom { self.scroll_up(top, bottom, 1); }
        else if self.cursor.y + 1 < self.height() { self.cursor.y += 1; }
    }
    /// Moves the cursor up a line, scrolling at the start of the region.
    pub(super) fn reverse_index(&mut self) {
        self.cursor.full = false;
        let (top, bottom) = self.region;
        if self.cursor.y == top { self.scroll_down(top, bottom, 1); }
        else if self.cursor.y > 0 { self.cursor.y -= 1; }
    }

    /// Fills the screen with the letter E, for aligning old displays.
    pub(super) fn alignment_test(&mut self) {
        let value = T::from_cluster("E").unwrap_or(T::REPLACEMENT);
        let (style, colors) = (TermStyle::new(), *TermPen::PLAIN.colors());
        let meta = unwrap![some TermelMeta::origin(1)];
        self.grid.fill(TermScreenCell::from_value_meta(value, style, colors, meta));
        self.damage_all();
    }
}

/// Returns the scalar at the position of `c` in the DEC special graphics.
#[rustfmt::skip]
const fn dec_graphics(c: char) -> char {
    match c {
        '`' => '◆', 'a' => '▒', 'b' => '␉', 'c' => '␌', 'd' => '␍', 'e' => '␊',
        'f' => '°', 'g' => '±', 'h' => '␤', 'i' => '␋', 'j' => '┘', 'k' => '┐',
        'l' => '┌', 'm' => '└', 'n' => '┼', 'o' => '⎺', 'p' => '⎻', 'q' => '─',
        'r' => '⎼', 's' => '⎽', 't' => '├', 'u' => '┤', 'v' => '┴', 'w' => '┬',
        'x' => '│', 'y' => '≤', 'z' => '≥', '{' => 'π', '|' => '≠', '}' => '£', '~' => '·',
        _ => c,
    }
}
