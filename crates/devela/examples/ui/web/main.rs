//
//! Renders a backend-neutral UI output to an HTML canvas.
//

#![no_std]

use devela::{Lunit, UiDensity, UiDraw, UiOutputView, UiPos, UiRect, UiTextCell, WebCanvasUi};

devela::set_panic_handler![web];

/* text and UI adapter */

/// The logical size of one character, shared by every UI example.
///
/// The canvas still draws text with the browser's font, so its runs may not
/// fill the boxes that this cell measured for them.
const TEXT: UiTextCell = UiTextCell::DEFAULT;

const CANVAS_UI: WebCanvasUi<'static> = WebCanvasUi::new("#canvas_ui", UiDensity::ONE);

/* demonstration style */

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DemoStyle {
    Background,
    Panel,
    Border,
    Text,
    Accent,
}

/// Resolves the demonstration's semantic styles into its dark theme.
const fn demo_dark_rgba(style: DemoStyle) -> [u8; 4] {
    match style {
        DemoStyle::Background => [18, 20, 24, 255],
        DemoStyle::Panel => [34, 38, 46, 255],
        DemoStyle::Border => [91, 101, 119, 255],
        DemoStyle::Text => [226, 230, 238, 255],
        DemoStyle::Accent => [92, 156, 255, 255],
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
    // Canvas background.
    UiDraw::rect_fill(cells(0, 0, 60, 16), DemoStyle::Background),
    // Panel.
    UiDraw::rect_fill(cells(2, 1, 56, 14), DemoStyle::Panel),
    UiDraw::rect_stroke(cells(2, 1, 56, 14), Lunit::px(2), DemoStyle::Border),
    // Heading.
    label(5, 3, "devela UI"),
    label(5, 5, "UiOutputView -> WebCanvasUi -> Canvas 2D"),
    // Button-like composition.
    UiDraw::rect_fill(cells(5, 8, 14, 3), DemoStyle::Accent),
    UiDraw::rect_stroke(cells(5, 8, 14, 3), Lunit::px(2), DemoStyle::Border),
    label(8, 9, "Continue"),
];

fn demo_output() -> UiOutputView<'static, DemoStyle> {
    UiOutputView::from_slices(&[], &[], &DEMO_DRAWS)
}

/// Renders the demonstration output.
fn draw() {
    let output = demo_output();

    CANVAS_UI.render_with(output.draw_list(), |style| demo_dark_rgba(*style));
}

/// Initializes and renders the web UI demonstration.
#[unsafe(no_mangle)]
pub extern "C" fn main() {
    draw();
}
