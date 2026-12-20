// devela/examples/sys/os/term/clusters.rs
//
//! Writes the same lines into two terminal grids and renders them side by side.
//!
//! The left grid holds one scalar per cell (`write_str_xy`). The right one holds
//! one grapheme cluster per cell, at its width (`write_clusters_xy`). Where a
//! terminal agrees with the widths, the right frame's border lines up.
//!
//! Run with: `cargo run --example term_clusters -F term,grapheme,std`
//

use devela::{GraphemeU8, TermColors, TermGrid, TermPen, TermRenderer, TermStyle, Termel};
use devela::{TermelMeta, TermelText, TextelWidthMode, ext};
use std::io::{Write, stdout};

/// The lines to write, each with a short name.
const LINES: [&str; 7] = [
    "ascii text",
    "漢字 かな",
    "ｶﾀｶﾅ halfwidth",
    "e\u{301} n\u{303} combining",
    "❤\u{FE0F} 1\u{FE0F}\u{20E3} 🇪🇸 🇫🇷",
    "👍🏽 👩\u{200D}👩\u{200D}👧",
    "┌─┐ │ └─┘ ▀▄█",
];
const W: usize = 20; // inner width
const H: usize = LINES.len();

/// A cell holding a cluster of up to 31 bytes. With 15, the family emoji (18 bytes)
/// would print as U+FFFD, still two cells wide; with 7, the flags (8 bytes) too.
type Cluster = Termel<GraphemeU8<31>, TermStyle, TermColors, TermelMeta>;

fn main() {
    let pen = TermPen::PLAIN;

    let mut scalars =
        TermGrid::new([Termel::plain_const(' '); (W + 2) * (H + 2)], ext!(W + 2, H + 2))
            .expect("enough cells");
    scalars.write_str_xy(0, 0, &frame_line('┌', '┐'), pen);
    scalars.write_str_xy(0, H + 1, &frame_line('└', '┘'), pen);
    for (y, line) in LINES.iter().enumerate() {
        scalars.write_str_xy(0, y + 1, "│", pen);
        scalars.write_str_xy(1, y + 1, line, pen);
        scalars.write_str_xy(W + 1, y + 1, "│", pen);
    }

    let blank = Cluster::from_value_meta(
        GraphemeU8::BLANK,
        TermStyle::new(),
        TermColors::DEFAULT,
        TermelMeta::origin(1).expect("one column"),
    );
    let widths = TextelWidthMode::Terminal;
    let mut clusters =
        TermGrid::new([blank; (W + 2) * (H + 2)], ext!(W + 2, H + 2)).expect("enough cells");
    clusters.write_clusters_xy(0, 0, &frame_line('┌', '┐'), pen, widths);
    clusters.write_clusters_xy(0, H + 1, &frame_line('└', '┘'), pen, widths);
    for (y, line) in LINES.iter().enumerate() {
        clusters.write_clusters_xy(0, y + 1, "│", pen, widths);
        clusters.write_clusters_xy(1, y + 1, line, pen, widths);
        clusters.write_clusters_xy(W + 1, y + 1, "│", pen, widths);
    }

    let mut r = TermRenderer::from_buf([0u8; 8192], 80, 24);
    r.try_push_str("\x1b[2J").expect("room");
    r.try_push_str("\x1b[1;1Hone scalar per cell     one cluster per cell").expect("room");
    r.try_render_grid_at(&scalars, 0, 1).expect("rendered");
    r.try_render_grid_at(&clusters, W as u16 + 4, 1).expect("rendered");
    r.try_push_str(&format!("\x1b[{};1H", H + 5)).expect("room");
    let mut out = stdout();
    out.write_all(r.buffered()).expect("written");
    out.flush().expect("flushed");
}

/// Returns a horizontal frame line between two corners.
fn frame_line(left: char, right: char) -> String {
    let mut line = String::from(left);
    line.extend(core::iter::repeat_n('─', W));
    line.push(right);
    line
}
