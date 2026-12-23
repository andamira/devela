use super::define::{Cursor, REPLIES};
use crate::{Extent2, Position2, TermGrid, TermGridError, TermPen, TermScreen, TermScreenCell};
use crate::{TermOutputParser, TermScreenMode, TermelText, is};

/// The default tab stops: one every 8 columns.
const TABS: [u32; 8] = [0x0101_0101; 8];

/// # Construction
#[rustfmt::skip]
impl<T: TermelText, S> TermScreen<T, S>
where S: AsRef<[TermScreenCell<T>]> + AsMut<[TermScreenCell<T>]> {
    /// Returns a new blank screen of the given columns and rows,
    /// over the storage for its `main` and `alternate` cells.
    ///
    /// # Errors
    /// Returns an error if the extent overflows, if it's empty,
    /// or if any of the storages is too short.
    pub fn new(main: S, alternate: S, extent: Extent2<usize>) -> Result<Self, TermGridError> {
        Self::cells(extent)?;
        let mut screen = Self {
            grid: TermGrid::new(main, extent)?,
            hidden: TermGrid::new(alternate, extent)?,
            cursor: Cursor::HOME,
            saved: [Cursor::HOME; 2],
            modes: TermScreenMode::DEFAULT,
            region: (0, extent.dim[1] - 1),
            tabs: TABS,
            last: None,
            shape: 0,
            columns: false,
            damage: (0, extent.dim[1]),
            replies: [0; REPLIES],
            replies_len: 0,
        };
        screen.reset();
        Ok(screen)
    }

    /// Returns the number of cells of a valid extent.
    pub(super) fn cells(extent: Extent2<usize>) -> Result<usize, TermGridError> {
        let [width, height] = extent.dim;
        match width.checked_mul(height) {
            None => Err(TermGridError::ExtentOverflow),
            Some(0) => Err(TermGridError::EmptyExtent),
            Some(len) => Ok(len),
        }
    }

    /// Resets everything but the size and the pending replies.
    pub(super) fn reset(&mut self) {
        self.grid.fill(TermScreenCell::BLANK);
        self.hidden.fill(TermScreenCell::BLANK);
        is! { self.modes.has_alt_screen(), core::mem::swap(&mut self.grid, &mut self.hidden) }
        self.soft_reset();
        self.cursor = Cursor::HOME;
        self.saved = [Cursor::HOME; 2];
        self.modes = TermScreenMode::DEFAULT;
        self.tabs = TABS;
        self.last = None;
        self.columns = false;
        self.damage_all();
    }

    /// Changes the size of the screen, keeping its contents without rewrapping them.
    ///
    /// The lines are cut or extended at their end. If the cursor would be left
    /// under the last line, the lines at the top are removed instead of the ones
    /// at the bottom. The scrolling region becomes the whole screen.
    ///
    /// The program has to be told separately,
    /// for example with [`LinuxPty::set_size`][crate::LinuxPty::set_size].
    ///
    /// # Errors
    /// Returns an error, without changing anything, if the extent overflows,
    /// if it's empty, or if the storage is too short.
    pub fn resize(&mut self, extent: Extent2<usize>) -> Result<(), TermGridError> {
        let required = Self::cells(extent)?;
        let available = self.grid.storage_slice().len().min(self.hidden.storage_slice().len());
        if available < required {
            return Err(TermGridError::not_enough_elements(required, available));
        }
        let [width, height] = extent.dim;

        // The cursor of the main screen, while in the alternate, is the one saved in it.
        let main = is! { self.modes.has_alt_screen(), self.saved[1].y, self.cursor.y };
        let (over_shown, over_hidden) = is! { self.modes.has_alt_screen(),
            ((self.cursor.y + 1).saturating_sub(height), (main + 1).saturating_sub(height)),
            ((main + 1).saturating_sub(height), 0) };
        for (grid, over) in [(&mut self.grid, over_shown), (&mut self.hidden, over_hidden)] {
            let skip = over * grid.width();
            grid.as_mut_slice().copy_within(skip.., 0);
            grid.resize_with(extent, TermScreenCell::BLANK)?;
        }
        self.cursor.y -= over_shown;
        self.saved[0].y = self.saved[0].y.saturating_sub(over_shown);
        self.saved[1].y = self.saved[1].y.saturating_sub(over_hidden);
        for y in 0..height {
            self.cut(width, y);
            core::mem::swap(&mut self.grid, &mut self.hidden);
            self.cut(width, y);
            core::mem::swap(&mut self.grid, &mut self.hidden);
        }
        for cursor in [&mut self.cursor].into_iter().chain(&mut self.saved) {
            is! { cursor.x >= width, cursor.x = width - 1 }
            is! { cursor.y >= height, cursor.y = height - 1 }
            cursor.full = false;
        }
        self.region = (0, height - 1);
        self.damage_all();
        Ok(())
    }
}

/// # State
#[rustfmt::skip]
impl<T, S: AsRef<[TermScreenCell<T>]>> TermScreen<T, S> {
    /// Returns the cells being shown.
    pub const fn grid(&self) -> &TermGrid<TermScreenCell<T>, S> { &self.grid }
    /// Returns the number of columns and rows.
    pub const fn extent(&self) -> Extent2<usize> { self.grid.extent() }

    /// Returns the position of the cursor, which is always inside the screen.
    pub const fn cursor(&self) -> Position2<usize> {
        Position2::new([self.cursor.x, self.cursor.y])
    }
    /// Returns the shape of the cursor asked by the program.
    ///
    /// It's the parameter of `DECSCUSR`: 0 for the default one, 1 and 2 for a block,
    /// 3 and 4 for an underline, and 5 and 6 for a bar. The odd ones blink.
    #[must_use]
    pub const fn cursor_shape(&self) -> u8 { self.shape }
    /// Returns the style and colors of the next text.
    pub const fn pen(&self) -> TermPen { self.cursor.pen }
    /// Returns the modes set by the program.
    pub const fn modes(&self) -> TermScreenMode { self.modes }

    /// Returns the replies to the queries of the program, which should be written to its input.
    ///
    /// They're kept until [cleared][Self::clear_replies]. The ones that don't fit are lost.
    #[must_use]
    pub const fn replies(&self) -> &[u8] { crate::slice![&self.replies, ..self.replies_len] }
    /// Clears the replies, after sending them.
    pub const fn clear_replies(&mut self) { self.replies_len = 0; }
}

/// # Damage
#[rustfmt::skip]
impl<T, S: AsRef<[TermScreenCell<T>]>> TermScreen<T, S> {
    /// Returns the range of lines that may have changed since the damage was last
    /// [taken][Self::take_damage]. It's empty if there are none.
    ///
    /// It doesn't include moving the cursor.
    #[must_use]
    pub const fn damage(&self) -> core::ops::Range<usize> { self.damage.0..self.damage.1 }
    /// Returns the range of lines that may have changed, and marks them as unchanged.
    ///
    /// Together with [`TermGrid::view_rows`], it allows rendering only those.
    #[must_use]
    pub const fn take_damage(&mut self) -> core::ops::Range<usize> {
        let damage = self.damage();
        self.damage = (0, 0);
        damage
    }
    /// Marks all the lines as changed.
    pub const fn damage_all(&mut self) { self.damage = (0, self.grid.height()); }

    /// Marks the lines from `y0` to before `y1` as changed.
    pub(super) const fn damage_rows(&mut self, y0: usize, y1: usize) {
        if self.damage.0 == self.damage.1 {
            self.damage = (y0, y1);
        } else {
            is! { y0 < self.damage.0, self.damage.0 = y0 }
            is! { y1 > self.damage.1, self.damage.1 = y1 }
        }
    }
}

/// # Applying output
#[rustfmt::skip]
impl<T: TermelText, S> TermScreen<T, S>
where S: AsRef<[TermScreenCell<T>]> + AsMut<[TermScreenCell<T>]> {
    /// Parses the output of a program, and applies all its items.
    ///
    /// To handle titles or other strings, call instead
    /// [`TermOutputParser::parse_next`] and [`apply`][Self::apply] in a loop.
    pub fn feed<const CAP: usize>(&mut self, parser: &mut TermOutputParser<CAP>, mut bytes: &[u8]) {
        while let Some(output) = parser.parse_next(&mut bytes) { self.apply(output); }
    }
}
