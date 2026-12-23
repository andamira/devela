use crate::{TermColor, TermColors, TermGrid, TermGridError, TermPen, TermStyle, Termel};
use crate::{ext, pos, region};

#[test]
fn construction_and_geometry() {
    let storage = [0u8; 16];
    let grid = TermGrid::new(storage, ext!(3usize, 4usize)).unwrap();
    assert_eq!(grid.extent(), ext!(3, 4));
    assert_eq!(grid.width(), 3);
    assert_eq!(grid.height(), 4);
    assert_eq!(grid.len(), 12);
    assert_eq!(grid.spare_len(), 4);
    assert_eq!(grid.as_slice(), &[0; 12]);
}
#[test]
fn insufficient_storage() {
    let error = TermGrid::new([0u8; 5], ext!(3usize, 2usize)).unwrap_err();
    assert_eq!(error, TermGridError::NotEnoughElements { required: 6, available: 5 },);
}
#[test]
fn coordinate_mapping() {
    let grid = TermGrid::new([0u8; 12], ext!(4usize, 3usize)).unwrap();
    assert_eq!(grid.index_of(pos!(0usize, 0usize)), Some(0));
    assert_eq!(grid.index_of(pos!(3usize, 2usize)), Some(11));
    assert_eq!(grid.index_of(pos!(4usize, 2usize)), None);
    assert_eq!(grid.position_of(0), Some(pos!(0usize, 0usize)));
    assert_eq!(grid.position_of(11), Some(pos!(3usize, 2usize)));
    assert_eq!(grid.position_of(12), None);
}
#[test]
fn access_and_rows() {
    let mut grid = TermGrid::new([0, 1, 2, 3, 4, 5], ext!(3usize, 2usize)).unwrap();
    assert_eq!(grid.get_xy(1, 0), Some(&1));
    assert_eq!(grid.get_xy(2, 1), Some(&5));
    assert_eq!(grid.get_xy(3, 0), None);
    assert_eq!(grid.row(0), Some(&[0, 1, 2][..]));
    assert_eq!(grid.row(1), Some(&[3, 4, 5][..]));
    assert_eq!(grid.row(2), None);
    assert!(grid.set_xy(1, 1, 9));
    assert!(!grid.set_xy(3, 1, 9));
    assert_eq!(grid.row(1), Some(&[3, 9, 5][..]));
}
mod draw {
    use super::*;

    #[test]
    fn fill_only_affects_active_grid() {
        let mut grid = TermGrid::new([1u8; 8], ext!(3usize, 2usize)).unwrap();
        grid.fill(7);
        assert_eq!(grid.as_slice(), &[7; 6]);
        assert_eq!(grid.storage_slice(), &[7, 7, 7, 7, 7, 7, 1, 1]);
    }
    #[test]
    fn fill_region_clips() {
        let mut grid = TermGrid::new([0u8; 20], ext!(5, 4)).unwrap();
        grid.fill_region(region!(3, 2, 4, 4), 7);
        assert_eq!(grid.row(0).unwrap(), &[0, 0, 0, 0, 0]);
        assert_eq!(grid.row(1).unwrap(), &[0, 0, 0, 0, 0]);
        assert_eq!(grid.row(2).unwrap(), &[0, 0, 0, 7, 7]);
        assert_eq!(grid.row(3).unwrap(), &[0, 0, 0, 7, 7]);
    }
    #[test]
    fn lines_clip() {
        let mut grid = TermGrid::new([0u8; 15], ext!(5, 3)).unwrap();
        grid.hline(3, 0, 8, 1);
        grid.vline(1, 1, 8, 2);
        assert_eq!(grid.row(0).unwrap(), &[0, 0, 0, 1, 1]);
        assert_eq!(grid.row(1).unwrap(), &[0, 2, 0, 0, 0]);
        assert_eq!(grid.row(2).unwrap(), &[0, 2, 0, 0, 0]);
    }
    #[test]
    fn frame_handles_thin_regions() {
        let mut grid = TermGrid::new([0u8; 15], ext!(5, 3)).unwrap();
        grid.frame(region!(1, 0, 3, 3), 1);
        assert_eq!(grid.row(0).unwrap(), &[0, 1, 1, 1, 0]);
        assert_eq!(grid.row(1).unwrap(), &[0, 1, 0, 1, 0]);
        assert_eq!(grid.row(2).unwrap(), &[0, 1, 1, 1, 0]);
    }
    #[test]
    fn blit_at_clips_destination() {
        let source = TermGrid::new([1u8, 2, 3, 4, 5, 6], ext!(3, 2)).unwrap();
        let mut destination = TermGrid::new([0u8; 12], ext!(4, 3)).unwrap();
        destination.blit_at(&source, pos!(2, 1));
        assert_eq!(destination.row(0).unwrap(), &[0, 0, 0, 0]);
        assert_eq!(destination.row(1).unwrap(), &[0, 0, 1, 2]);
        assert_eq!(destination.row(2).unwrap(), &[0, 0, 4, 5]);
    }
    #[test]
    fn blit_region_clips_source() {
        let source = TermGrid::new([1u8, 2, 3, 4, 5, 6, 7, 8, 9], ext!(3, 3)).unwrap();
        let mut destination = TermGrid::new([0u8; 6], ext!(3, 2)).unwrap();
        destination.blit_region_at(&source, region!(1, 1, 8, 8), pos!(0, 0));
        assert_eq!(destination.row(0).unwrap(), &[5, 6, 0]);
        assert_eq!(destination.row(1).unwrap(), &[8, 9, 0]);
    }
    #[test]
    fn pen_constructs_termels() {
        let colors = TermColors::new(TermColor::indexed(2), TermColor::indexed(0));
        let pen = TermPen::new(TermStyle::BOLD, colors);
        let termel = pen.termel('●');
        assert_eq!(*termel.textel().value(), '●');
        assert_eq!(*termel.style(), TermStyle::BOLD);
        assert_eq!(*termel.colors(), colors);
    }
}
mod text {
    use super::*;

    #[test]
    fn write_str_clips_right() {
        let blank = Termel::plain_const(' ');
        let mut grid = TermGrid::new([blank; 10], ext!(5, 2)).unwrap();
        let written = grid.write_str_xy(3, 0, "abcd", TermPen::PLAIN);
        assert_eq!(written, 2);
        let row = grid.row(0).unwrap();
        assert!(row.iter().map(|cell| *cell.textel().value()).eq([' ', ' ', ' ', 'a', 'b']),);
    }
    #[test]
    fn write_str_outside_writes_nothing() {
        let blank = Termel::plain_const(' ');
        let mut grid = TermGrid::new([blank; 5], ext!(5, 1)).unwrap();
        assert_eq!(grid.write_str_xy(5, 0, "abc", TermPen::PLAIN), 0);
        assert_eq!(grid.write_str_xy(0, 1, "abc", TermPen::PLAIN), 0);
    }
    #[test]
    fn write_str_returns_scalar_cell_count() {
        let blank = Termel::plain_const(' ');
        let mut grid = TermGrid::new([blank; 5], ext!(5, 1)).unwrap();
        let written = grid.write_str_xy(0, 0, "Aλ🦀", TermPen::PLAIN);
        assert_eq!(written, 3);
        assert_eq!(*grid.get_xy(0, 0).unwrap().textel().value(), 'A');
        assert_eq!(*grid.get_xy(1, 0).unwrap().textel().value(), 'λ');
        assert_eq!(*grid.get_xy(2, 0).unwrap().textel().value(), '🦀');
    }
    #[test]
    fn write_str_stops_at_line_break() {
        let blank = Termel::plain_const(' ');
        let mut grid = TermGrid::new([blank; 5], ext!(5, 1)).unwrap();
        let written = grid.write_str_xy(0, 0, "ab\ncd", TermPen::PLAIN);
        assert_eq!(written, 2);
        assert_eq!(*grid.get_xy(0, 0).unwrap().textel().value(), 'a');
        assert_eq!(*grid.get_xy(1, 0).unwrap().textel().value(), 'b');
        assert_eq!(*grid.get_xy(2, 0).unwrap().textel().value(), ' ');
    }
}

#[cfg(feature = "grapheme")]
mod clusters {
    use super::*;
    use crate::{GraphemeU8, TermelMeta, TermelSpan, TermelText, TextelWidthMode};
    #[cfg(feature = "alloc")]
    use crate::{String, ToString, Vec};

    type Cell = Termel<GraphemeU8<7>, TermStyle, TermColors, TermelMeta>;
    const TERM: TextelWidthMode = TextelWidthMode::Terminal;

    fn blank() -> Cell {
        Termel::from_value_meta(
            GraphemeU8::BLANK,
            TermStyle::new(),
            TermColors::DEFAULT,
            TermelMeta::origin(1).unwrap(),
        )
    }
    /// The text and span of every cell of a row.
    #[cfg(feature = "alloc")]
    fn cells(grid: &TermGrid<Cell, [Cell; 8]>) -> Vec<(String, u8)> {
        let mut buf = [0; 4];
        let row = grid.row(0).unwrap();
        row.iter().map(|c| (c.value().as_text(&mut buf).to_string(), c.meta().span())).collect()
    }

    #[test]
    #[cfg(feature = "alloc")]
    fn clusters_take_their_widths() {
        let mut grid = TermGrid::new([blank(); 8], ext!(8, 1)).unwrap();
        let written = grid.write_clusters_xy(0, 0, "a漢❤\u{FE0F}e\u{301}b", TermPen::PLAIN, TERM);
        assert_eq!(written, 7);
        let spans: Vec<u8> = cells(&grid).iter().map(|c| c.1).collect();
        assert_eq!(spans, [1, 2, 0, 2, 0, 1, 1, 1]);
        assert_eq!(cells(&grid)[3].0, "❤\u{FE0F}");
        assert_eq!(cells(&grid)[5].0, "e\u{301}");
        assert_eq!(grid.get_xy(2, 0).unwrap().meta().origin_offset(), Some(1));
    }
    #[test]
    #[cfg(feature = "alloc")]
    fn overwriting_half_a_cluster_blanks_the_other_half() {
        let mut grid = TermGrid::new([blank(); 8], ext!(8, 1)).unwrap();
        grid.write_clusters_xy(0, 0, "漢字", TermPen::PLAIN, TERM);
        grid.write_clusters_xy(1, 0, "ab", TermPen::PLAIN, TERM); // the right of 漢, the left of 字
        let row = cells(&grid);
        assert_eq!(row[..4], [(" ".into(), 1), ("a".into(), 1), ("b".into(), 1), (" ".into(), 1)]);
    }
    #[test]
    #[cfg(feature = "alloc")]
    fn edges_and_replacements() {
        let mut grid = TermGrid::new([blank(); 8], ext!(8, 1)).unwrap();
        assert_eq!(grid.write_clusters_xy(6, 0, "a漢", TermPen::PLAIN, TERM), 1); // 漢 doesn't fit
        // Too long for 7 bytes: a replacement character, at the cluster's width.
        assert_eq!(grid.write_clusters_xy(0, 0, "👩\u{200D}👩\u{200D}👧", TermPen::PLAIN, TERM), 2);
        assert_eq!(cells(&grid)[0], ("\u{FFFD}".into(), 2));
        // Zero-width clusters take no cell; line breaks stop.
        assert_eq!(grid.write_clusters_xy(2, 0, "\u{301}x\ny", TermPen::PLAIN, TERM), 1);
        assert_eq!(cells(&grid)[2].0, "x");
    }
    #[test]
    fn char_cells_hold_single_scalars() {
        assert_eq!(char::from_cluster("a"), Some('a'));
        assert_eq!(char::from_cluster("e\u{301}"), None);
        assert_eq!(GraphemeU8::<7>::from_cluster("🇪🇸🇫🇷"), None); // 8 bytes, more than 7
        assert_eq!(GraphemeU8::<8>::from_cluster("🇪🇸").unwrap().as_str(), "🇪🇸");
    }
    /// Writes the same clusters into a row of 8 cells of `T`, returning their texts.
    #[cfg(feature = "alloc")]
    fn texts_of<T: TermelText + core::fmt::Debug>() -> Vec<String> {
        let cell = Termel::from_value_meta(
            T::BLANK,
            TermStyle::new(),
            TermColors::DEFAULT,
            TermelMeta::origin(1).unwrap(),
        );
        let mut grid = TermGrid::new([cell; 8], ext!(8, 1)).unwrap();
        grid.write_clusters_xy(0, 0, "aé漢e\u{301}❤\u{FE0F}", TermPen::PLAIN, TERM);
        let mut buf = [0; 4];
        grid.row(0).unwrap().iter().map(|c| c.value().as_text(&mut buf).to_string()).collect()
    }
    #[test]
    #[cfg(feature = "alloc")]
    fn every_text_type_holds_what_it_can() {
        use crate::{GraphemeNonNul, char7, char8, char16, charu, charu_niche};
        const R: &str = "\u{FFFD}";
        let scalars = ["a", "é", "漢", " ", R, R, " ", " "];
        assert_eq!(texts_of::<char>(), scalars);
        assert_eq!(texts_of::<charu>(), scalars);
        assert_eq!(texts_of::<charu_niche>(), scalars);
        assert_eq!(texts_of::<char16>(), scalars);
        assert_eq!(texts_of::<char8>(), ["a", "é", "?", " ", "?", "?", " ", " "]);
        assert_eq!(texts_of::<char7>(), ["a", "?", "?", " ", "?", "?", " ", " "]);
        let clusters = ["a", "é", "漢", " ", "e\u{301}", "❤\u{FE0F}", " ", " "];
        assert_eq!(texts_of::<GraphemeU8<7>>(), clusters);
        assert_eq!(texts_of::<GraphemeNonNul<7>>(), clusters);
        // Too small for U+FFFD (3 bytes): a question mark.
        assert_eq!(texts_of::<GraphemeNonNul<2>>()[2], "?");
    }
}
#[test]
fn view_rows() {
    let grid = TermGrid::new([0u8, 1, 2, 3, 4, 5, 9], ext!(2usize, 3usize)).unwrap();
    assert_eq!(grid.view_rows(1..2).as_slice(), &[2, 3]);
    assert_eq!(grid.view_rows(1..9).extent(), ext!(2, 2));
    assert!(grid.view_rows(5..9).is_empty());
}
#[test]
fn resize_with() {
    let mut grid = TermGrid::new([1u8, 2, 3, 4, 5, 6, 0, 0, 0], ext!(3usize, 2usize)).unwrap();
    grid.resize_with(ext!(2, 3), 8).unwrap();
    assert_eq!(grid.as_slice(), &[1, 2, 4, 5, 8, 8]);
    grid.resize_with(ext!(4, 2), 9).unwrap();
    assert_eq!(grid.as_slice(), &[1, 2, 9, 9, 4, 5, 9, 9]);
    let error = grid.resize_with(ext!(5, 2), 0).unwrap_err();
    assert_eq!(error, TermGridError::NotEnoughElements { required: 10, available: 9 });
    assert_eq!(grid.extent(), ext!(4, 2));
}
#[cfg(all(feature = "braille", feature = "color", feature = "image", feature = "unitile"))]
mod images {
    use super::*;
    use crate::{Octant, Palette, RasterIndexed8, TermTile, TermelMeta};

    const RED: TermColor = TermColor::rgb([255, 0, 0]);
    const PINK: TermColor = TermColor::rgb([255, 90, 90]);
    const BLUE: TermColor = TermColor::rgb([0, 0, 255]);
    const GRAY: TermColor = TermColor::indexed(8);

    type Cell = Termel<char, TermStyle, TermColors, TermelMeta>;

    /// Draws some pixels over two gray cells, and returns them.
    fn draw(width: u32, pixels: &[u8], tile: TermTile) -> [Cell; 2] {
        let extent = ext!(width, pixels.len() as u32 / width);
        let colors = [RED, BLUE, PINK];
        let raster = RasterIndexed8::dense(extent, pixels, Palette::new(&colors[..])).unwrap();
        let mut grid = TermGrid::new([Cell::BLANK.with_bg(GRAY); 2], ext!(2usize, 1usize)).unwrap();
        grid.draw_indexed(raster, tile, pos!(0, 0));
        [grid.as_slice()[0], grid.as_slice()[1]]
    }
    fn parts(cell: Cell) -> (char, TermColor, TermColor) {
        (*cell.value(), cell.fg(), cell.bg())
    }
    #[test]
    fn halves() {
        let cells = draw(2, &[0, 9, 1, 1], TermTile::Half);
        assert_eq!(parts(cells[0]), ('▀', RED, BLUE));
        assert_eq!(parts(cells[1]), ('▄', BLUE, GRAY)); // over the previous background
        let cells = draw(2, &[0, 9, 0, 9], TermTile::Half);
        assert_eq!(parts(cells[0]), ('█', RED, RED));
        assert_eq!(cells[1], Cell::BLANK.with_bg(GRAY)); // unchanged
    }
    #[test]
    fn more_pixels() {
        let quadrants = draw(2, &[0, 1, 1, 0], TermTile::Quadrant)[0];
        assert_eq!(parts(quadrants), ('▚', RED, BLUE));
        let sextants = draw(2, &[0, 9, 9, 9, 9, 0], TermTile::Sextant)[0];
        assert_eq!(parts(sextants), ('🬟', RED, GRAY));
        let octants = draw(2, &[0, 9, 0, 9, 0, 9, 0, 9], TermTile::Octant)[0];
        assert_eq!(parts(octants), ('▌', RED, GRAY));
        // The dots never change the background.
        let braille = draw(2, &[1, 1, 1, 1, 1, 1, 0, 0], TermTile::Braille)[0];
        assert_eq!(parts(braille), ('⣿', BLUE, GRAY));
        let braille = draw(2, &[9, 0, 9, 9, 9, 9, 9, 9], TermTile::Braille)[0];
        assert_eq!(parts(braille), ('⠈', RED, GRAY));
    }
    #[test]
    fn a_third_color_takes_the_closest() {
        let cell = draw(2, &[0, 0, 1, 1, 0, 2, 1, 1], TermTile::Octant)[0];
        assert_eq!((cell.fg(), cell.bg()), (BLUE, RED));
        assert_eq!(*cell.value(), Octant::encode(0b0101_0101)); // the blue rows
    }
    #[test]
    fn covers_half_of_a_wide_cell() {
        let mut grid = TermGrid::new([Cell::BLANK; 2], ext!(2usize, 1usize)).unwrap();
        let cell = |c, meta| Cell::BLANK.with_value(c).with_meta(meta);
        grid.as_mut_slice()[0] = cell('漢', TermelMeta::origin(2).unwrap());
        grid.as_mut_slice()[1] = cell(' ', TermelMeta::continuation(1).unwrap());
        let colors = [RED];
        let raster = RasterIndexed8::dense(ext!(1, 2), &[0, 0], Palette::new(&colors[..])).unwrap();
        grid.draw_indexed(raster, TermTile::Half, pos!(1, 0));
        assert_eq!((*grid.as_slice()[0].value(), *grid.as_slice()[1].value()), (' ', '█'));
        // The rest doesn't fit.
        grid.draw_indexed(raster, TermTile::Half, pos!(5, 0));
        grid.draw_indexed(raster, TermTile::Half, pos!(0, 5));
    }
}
