//
//! Text writing operations for [`TermGrid`].
//
// TOC
// - impl text drawing of scalars
// - impl text drawing of clusters
// - helpers

#[cfg(feature = "grapheme")]
use crate::{GraphemeBoundary, GraphemeIter, TextelWidthMode};
use crate::{Position2, TermGrid, TermPen, Termel};
#[cfg(any(
    feature = "grapheme",
    all(feature = "braille", feature = "color", feature = "image", feature = "unitile")
))]
use crate::{TermelMeta, TermelText};

/// # Text drawing
#[rustfmt::skip]
impl<S: Copy, C: Copy, D> TermGrid<Termel<char, S, C>, D>
where D: AsRef<[Termel<char, S, C>]> + AsMut<[Termel<char, S, C>]> {
    /// Writes width-one Unicode scalars horizontally at `position`.
    ///
    /// Writing stops at the right grid edge. No wrapping, line-break handling,
    /// grapheme segmentation, or terminal-width calculation is performed.
    ///
    /// Returns the number of cells written.
    pub fn write_str_at(&mut self, position: Position2<usize>, text: &str, pen: TermPen<S, C>)
        -> usize {
        let [x, y] = position.dim;
        if x >= self.width() || y >= self.height() { return 0; }
        let row = self.row_mut(y).unwrap();
        let available = row.len() - x;
        let mut written = 0;
        for ch in text.chars().take(available) {
            if matches!(ch, '\r' | '\n') { break; }
            row[x + written] = pen.termel(ch);
            written += 1;
        }
        written
    }

    /// Writes width-one Unicode scalars horizontally at `(x, y)`.
    ///
    /// Returns the number of cells written.
    pub fn write_str_xy(&mut self, x: usize, y: usize, text: &str, pen: TermPen<S, C>) -> usize {
        self.write_str_at(Position2::new([x, y]), text, pen)
    }
}

/// # Text drawing
#[cfg(feature = "grapheme")]
#[cfg_attr(nightly_doc, doc(cfg(feature = "grapheme")))]
#[rustfmt::skip]
impl<T: TermelText, S: Copy, C: Copy, D> TermGrid<Termel<T, S, C, TermelMeta>, D>
where D: AsRef<[Termel<T, S, C, TermelMeta>]> + AsMut<[Termel<T, S, C, TermelMeta>]> {
    /// Writes `text` horizontally at `position`, one grapheme cluster at a time.
    ///
    /// Each cluster takes the cells `widths` gives it: an origin cell holding the
    /// cluster and its width, then continuation cells pointing back to it.
    /// A cluster that `T` can't hold is written as [`T::REPLACEMENT`][TermelText::REPLACEMENT],
    /// at the same width. Zero-width clusters are skipped.
    ///
    /// A wide cluster partly overwritten, on either side, is blanked.
    /// Writing stops at a line break, and before a cluster that doesn't fit
    /// the row. Widths over [`TermelMeta::MAX_SPAN`] are clamped.
    ///
    /// Returns the number of cells written.
    pub fn write_clusters_at(&mut self, position: Position2<usize>, text: &str,
        pen: TermPen<S, C>, widths: TextelWidthMode) -> usize {
        let [x0, y] = position.dim;
        if x0 >= self.width() || y >= self.height() { return 0; }
        let row = self.row_mut(y).unwrap();
        let (mut clusters, mut x) = (Clusters::new(text), x0);
        while let Some(cluster) = clusters.next() {
            if cluster.starts_with(['\r', '\n']) { break; }
            let width = widths.unit_width(cluster).get().min(TermelMeta::MAX_SPAN);
            if width == 0 { continue; }
            let w = width as usize;
            if x + w > row.len() { break; }
            unspan(row, x, w);
            let value = T::from_cluster(cluster).unwrap_or(T::REPLACEMENT);
            let meta = TermelMeta::origin(width).unwrap();
            row[x] = Termel::from_value_meta(value, *pen.style(), *pen.colors(), meta);
            for k in 1..width {
                let meta = TermelMeta::continuation(k).unwrap();
                row[x + k as usize] = Termel::from_value_meta(T::BLANK, *pen.style(), *pen.colors(), meta);
            }
            x += w;
        }
        x - x0
    }
    /// Writes `text` horizontally at `(x, y)`, one grapheme cluster at a time.
    ///
    /// Returns the number of cells written.
    pub fn write_clusters_xy(&mut self, x: usize, y: usize, text: &str, pen: TermPen<S, C>,
        widths: TextelWidthMode) -> usize {
        self.write_clusters_at(Position2::new([x, y]), text, pen, widths)
    }
}

/// Blanks the parts of wide clusters left outside the cells `x..x + w`.
#[cfg(any(
    feature = "grapheme",
    all(feature = "braille", feature = "color", feature = "image", feature = "unitile")
))]
pub(super) fn unspan<T: TermelText, S: Copy, C: Copy>(
    row: &mut [Termel<T, S, C, TermelMeta>],
    x: usize,
    w: usize,
) {
    // A cluster that starts before x and reaches into it.
    if let Some(back) = row[x].meta().origin_offset() {
        for cell in &mut row[x - back as usize..x] {
            blank(cell);
        }
    }
    // A cluster that starts inside and reaches past x + w.
    let mut after = x + w;
    while after < row.len() && row[after].meta().is_continuation() {
        blank(&mut row[after]);
        after += 1;
    }
}
#[cfg(any(
    feature = "grapheme",
    all(feature = "braille", feature = "color", feature = "image", feature = "unitile")
))]
fn blank<T: TermelText, S: Copy, C: Copy>(cell: &mut Termel<T, S, C, TermelMeta>) {
    cell.set_value(T::BLANK);
    cell.set_meta(TermelMeta::origin(1).unwrap());
}

/// The grapheme clusters of a text, as string slices.
#[cfg(feature = "grapheme")]
struct Clusters<'a> {
    text: &'a str,
    graphemes: GraphemeIter<'a, char>,
    ahead: Option<usize>,
}
#[cfg(feature = "grapheme")]
impl<'a> Clusters<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            graphemes: GraphemeIter::new(text),
            ahead: None,
        }
    }
    fn offset(&self) -> usize {
        self.text.len() - self.graphemes.remaining().len()
    }
    fn next(&mut self) -> Option<&'a str> {
        let start = if let Some(at) = self.ahead.take() {
            at
        } else {
            let at = self.offset();
            self.graphemes.next()?;
            at
        };
        loop {
            let at = self.offset();
            match self.graphemes.next() {
                Some((GraphemeBoundary::Split, _)) => {
                    self.ahead = Some(at);
                    break;
                }
                Some((GraphemeBoundary::Continue, _)) => {}
                None => break,
            }
        }
        let end = self.ahead.unwrap_or(self.text.len());
        Some(&self.text[start..end])
    }
}
