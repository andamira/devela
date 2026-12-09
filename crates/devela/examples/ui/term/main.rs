//
//! Renders a backend-neutral UI output to a terminal cell grid.
//

use devela::{Error, ansi, ext};
use devela::{Lunit, TermCellUi, UiCellMetric, UiDraw, UiOutputView, UiPos, UiRect, UiTextCell};
use devela::{TermColor, TermColorMode, TermColors, TermGrid, TermRenderer, TermStyle, Termel};

/* text and output geometry */

/// The logical size of one character, shared by every UI example.
const TEXT: UiTextCell = UiTextCell::DEFAULT;

/// Native terminal text puts one character in each terminal cell.
const TERM_UI: TermCellUi = TermCellUi::new(UiCellMetric::from_text_cell(TEXT));

const COLS: usize = 60;
const ROWS: usize = 16;

type Cell = Termel<char>;

/* demonstration style */

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DemoStyle {
    Background,
    Panel,
    Border,
    Text,
    Accent,
}
impl DemoStyle {
    /// Resolves the demonstration's semantic styles into terminal cells.
    const fn dark(self) -> Cell {
        const S: TermStyle = TermStyle::new();
        type Colors = TermColors;
        const WHITE_BLUE: TermColor = TermColor::rgb([226, 230, 238]);
        const LIGHT_BLUE: TermColor = TermColor::rgb([92, 156, 255]);
        const DARK_BLUE: TermColor = TermColor::rgb([91, 101, 119]);
        const BLACK_BLUE1: TermColor = TermColor::rgb([18, 20, 24]);
        const BLACK_BLUE2: TermColor = TermColor::rgb([34, 38, 46]);
        const TRANSPARENT: TermColor = TermColor::default_with_mode(TermColorMode::Transparent);
        match self {
            Self::Background => Termel::from_value(' ', S, Colors::new(WHITE_BLUE, BLACK_BLUE1)),
            Self::Panel => Termel::from_value(' ', S, Colors::new(WHITE_BLUE, BLACK_BLUE2)),
            Self::Border => Termel::from_value(' ', S, Colors::new(DARK_BLUE, DARK_BLUE)),
            Self::Text => Termel::from_value(' ', S, Colors::new(WHITE_BLUE, TRANSPARENT)),
            Self::Accent => Termel::from_value(' ', S, Colors::new(BLACK_BLUE1, LIGHT_BLUE)),
        }
    }
}

/* demonstration output */

type DemoDraw = UiDraw<DemoStyle>;

/// Returns a rectangle of `cols` by `rows` text cells, starting at cell `(x, y)`.
const fn cells(x: i32, y: i32, cols: i32, rows: i32) -> UiRect {
    let (pos, ext) = (TEXT.extent(x, y), TEXT.extent(cols, rows));
    UiRect::from_xy_wh(pos.w(), pos.h(), ext.w(), ext.h())
}
/// Returns a text run whose box, as `TEXT` measures it, starts at cell `(x, y)`.
const fn label(x: i32, y: i32, text: &'static str) -> DemoDraw {
    let pos = TEXT.extent(x, y);
    let rect = TEXT.measure_run(text).rect_at(UiPos::new([pos.w(), pos.h()]));
    UiDraw::text(rect, text, DemoStyle::Text)
}

static DEMO_DRAWS: [DemoDraw; 8] = [
    // Complete logical output background
    UiDraw::rect_fill(cells(0, 0, 60, 16), DemoStyle::Background),
    // Main panel
    UiDraw::rect_fill(cells(2, 1, 56, 14), DemoStyle::Panel),
    UiDraw::rect_stroke(cells(2, 1, 56, 14), Lunit::px(2), DemoStyle::Border),
    // Heading
    label(5, 3, "devela UI"),
    label(5, 5, "UiOutputView -> TermCellUi -> TermGrid"),
    // Button-like composition
    UiDraw::rect_fill(cells(5, 8, 14, 3), DemoStyle::Accent),
    UiDraw::rect_stroke(cells(5, 8, 14, 3), Lunit::px(2), DemoStyle::Border),
    label(8, 9, "Continue"),
];

fn demo_output() -> UiOutputView<'static, DemoStyle> {
    UiOutputView::from_slices(&[], &[], &DEMO_DRAWS)
}

/* presentation */

fn main() -> Result<(), Box<dyn Error>> {
    let mut grid = TermGrid::new([Cell::plain_const(' '); COLS * ROWS], ext![COLS, ROWS])?;
    let output = demo_output();
    TERM_UI.render_with(output.draw_list(), &mut grid, |style| style.dark());
    let mut renderer = TermRenderer::from_buf([0_u8; 8192], COLS as u16, ROWS as u16);
    renderer.try_push_bytes(ansi![b: cursor_invisible, erase_screen, cursor_home])?;
    renderer.try_render_grid(&grid)?;
    renderer.try_push_bytes(ansi![b: reset, cursor_visible])?;
    renderer.try_push_bytes(b"\r\n")?;
    renderer.present()?;
    Ok(())
}
