//
//! Renders a backend-neutral UI output to an X11 pixel surface.
//!
//! Usage: `cargo run -- [FONT] [DENSITY]`
//! - `FONT`: `termivela` (default), `bold`, `bit35` or `bit56`.
//! - `DENSITY`: whole output pixels per logical pixel (default 1).
//!
//! The layout never changes: every font is fitted into the same text cell.
//

use devela::{EventWindow, FontBitmap, Fonts, Key, is};
use devela::{Lunit, UiDensity, UiDraw, UiOutputView, UiPos, UiRect, UiRound, UiTextCell};
use devela::{XError, XFrontend, XSurfaceUi};

/* text and output geometry */

/// The logical size of one character, shared by every UI example.
const TEXT: UiTextCell = UiTextCell::DEFAULT;

const COLS: i32 = 60;
const ROWS: i32 = 16;

/// Returns the font named by `name`, drawn into `TEXT` cells.
fn font_named(name: &str) -> Option<&'static dyn FontBitmap> {
    Some(match name {
        "termivela" => &Fonts::TERMIVELA_8_16,
        "bold" => &Fonts::TERMIVELA_8_16_BOLD,
        "bit35" => &Fonts::BIT_3_5,
        "bit56" => &Fonts::BIT_5_6,
        _ => return None,
    })
}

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
    /// Resolves the demonstration's semantic styles into its dark theme.
    const fn dark(self) -> [u8; 4] {
        match self {
            Self::Background => [18, 20, 24, 255],
            Self::Panel => [34, 38, 46, 255],
            Self::Border => [91, 101, 119, 255],
            Self::Text => [226, 230, 238, 255],
            Self::Accent => [92, 156, 255, 255],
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
    // Pixel-surface background.
    UiDraw::rect_fill(cells(0, 0, 60, 16), DemoStyle::Background),
    // Panel.
    UiDraw::rect_fill(cells(2, 1, 56, 14), DemoStyle::Panel),
    UiDraw::rect_stroke(cells(2, 1, 56, 14), Lunit::px(2), DemoStyle::Border),
    // Heading.
    label(5, 3, "devela UI"),
    label(5, 5, "UiOutputView -> XSurfaceUi -> XSurfaceFrame"),
    // Button-like composition.
    UiDraw::rect_fill(cells(5, 8, 14, 3), DemoStyle::Accent),
    UiDraw::rect_stroke(cells(5, 8, 14, 3), Lunit::px(2), DemoStyle::Border),
    label(8, 9, "Continue"),
];

fn demo_output() -> UiOutputView<'static, DemoStyle> {
    UiOutputView::from_slices(&[], &[], &DEMO_DRAWS)
}

/* presentation */

struct Demo {
    ui: XSurfaceUi,
    font: &'static dyn FontBitmap,
    width: u16,
    height: u16,
}
impl Demo {
    fn from_args() -> Result<Self, XError> {
        let mut args = std::env::args().skip(1);
        let font = args.next().unwrap_or_else(|| "termivela".into());
        let font = font_named(&font).ok_or(XError::Other("unknown font"))?;
        let density = match args.next() {
            None => UiDensity::ONE,
            Some(d) => d
                .parse()
                .ok()
                .and_then(|d| UiDensity::from_ratio(d, 1))
                .ok_or(XError::Other("invalid density"))?,
        };
        let size = TEXT.extent(COLS, ROWS);
        let px = |v: Lunit| density.lunit_to_px(v, UiRound::Nearest) as u16;
        Ok(Self {
            ui: XSurfaceUi::new(density),
            font,
            width: px(size.w()),
            height: px(size.h()),
        })
    }
    fn draw(&self, front: &mut XFrontend) -> Result<(), XError> {
        let output = demo_output();
        let depth = front.display().depth();
        front.with_surface_frame(self.width, self.height, depth, true, |surface| {
            self.ui.render_with(output.draw_list(), surface, &TEXT, self.font, |s| s.dark())
        })
    }
}

fn main() -> Result<(), XError> {
    let demo = Demo::from_args()?;
    let mut front = XFrontend::open(100, 100, demo.width, demo.height)?;
    loop {
        let event = front.wait_event();
        is! { event.is_none(), break }

        if let Some(window) = event.some_window() {
            match window {
                EventWindow::RedrawRequested => demo.draw(&mut front)?,
                EventWindow::CloseRequested => break,
                _ => {}
            }
        } else if let Some(key) = event.some_key()
            && key.physical == Key::Q
        {
            break;
        }
    }
    Ok(())
}
