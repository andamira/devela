use crate::{Extent2, TermGrid, TermGridError, TermScreen, TermScreenCell, TermelText, Vec};
use crate::{is, vec_};

/// # Allocated storage
#[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
impl<T: TermelText> TermScreen<T, Vec<TermScreenCell<T>>> {
    /// Returns a new allocated screen of the given columns and rows.
    ///
    /// # Errors
    /// Returns an error if the extent overflows, or it's empty.
    pub fn with_size(extent: Extent2<usize>) -> Result<Self, TermGridError> {
        let len = Self::cells(extent)?;
        let cells = vec_![TermScreenCell::<T>::BLANK; len];
        Self::new(cells.clone(), cells, extent)
    }

    /// Changes the size of the screen like [`resize`][Self::resize],
    /// allocating more storage if it's needed.
    ///
    /// # Errors
    /// Returns an error if the extent overflows, or it's empty.
    pub fn resize_grow(&mut self, extent: Extent2<usize>) -> Result<(), TermGridError> {
        let len = Self::cells(extent)?;
        for grid in [&mut self.grid, &mut self.hidden] {
            if grid.storage().len() < len {
                let old = grid.extent();
                let empty = TermGrid::new(Vec::new(), Extent2::new([0, 0]))?;
                let mut cells = core::mem::replace(grid, empty).into_storage();
                is! { cells.len() < len, cells.resize(len, TermScreenCell::BLANK) }
                *grid = TermGrid::new(cells, old)?;
            }
        }
        self.resize(extent)
    }
}
