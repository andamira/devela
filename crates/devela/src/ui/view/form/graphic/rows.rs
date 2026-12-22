//
//! Defines (`UiRows`), the software drawing shared by pixel surfaces.
//

use crate::{FontBitmap, RegionS2, is};
use crate::{Lunit, UiDensity, UiDrawKind, UiDrawListView, UiRect, UiRound, UiTextMeasure};

type PixelRect = RegionS2<i32>;

/// Visible four-byte pixels only. Each adapter hides its own row padding.
pub(crate) trait UiRows: Sized {
    const BGRX: bool;
    fn height_px(&self) -> i32;
    fn row(&mut self, y: usize) -> &mut [u8];

    fn render<S, T, M, F>(
        &mut self,
        density: UiDensity,
        draws: &UiDrawListView<'_, S, T>,
        face: &M,
        font: &F,
        mut resolve: impl FnMut(&S) -> [u8; 4],
    ) where
        T: AsRef<str>,
        M: UiTextMeasure + ?Sized,
        F: FontBitmap + ?Sized,
    {
        for draw in draws.iter() {
            let rect = density.rect_to_px(draw.rect(), UiRound::Nearest);

            match draw.kind() {
                UiDrawKind::RectFill { style } => self.fill_rect(rect, resolve(style)),
                UiDrawKind::RectStroke { width, style } => {
                    let width = density.lunit_to_px(*width, UiRound::Nearest);
                    render_inner_stroke(self, rect, width, resolve(style));
                }
                UiDrawKind::Text { text, style } => {
                    let rgba = resolve(style);
                    let run = TextRun { rect: draw.rect(), text: text.as_ref(), face, font };
                    run.render(density, &mut |x, y| self.put_pixel(x, y, rgba));
                }
            }
        }
    }

    fn fill_rect(&mut self, rect: PixelRect, rgba: [u8; 4]) {
        if rect.w() <= 0 || rect.h() <= 0 || rgba[3] == 0 {
            return;
        }
        let x0 = rect.x().max(0) as usize;
        let x1 = rect.x().saturating_add(rect.w()).max(0) as usize;
        let bottom = rect.y().saturating_add(rect.h()).min(self.height_px());
        for y in rect.y().max(0)..bottom {
            let row = self.row(y as usize);
            let width = row.len() / 4;
            if x0 >= width {
                continue;
            }
            for pixel in row[x0 * 4..x1.min(width) * 4].chunks_exact_mut(4) {
                composite::<Self>(pixel, rgba);
            }
        }
    }

    fn put_pixel(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if x < 0 || y < 0 || y >= self.height_px() || rgba[3] == 0 {
            return;
        }
        let row = self.row(y as usize);
        let x = x as usize;
        if x < row.len() / 4 {
            composite::<Self>(&mut row[x * 4..][..4], rgba);
        }
    }
}

#[inline]
fn composite<R: UiRows>(pixel: &mut [u8], [r, g, b, a]: [u8; 4]) {
    let [first, last, pad] = if R::BGRX { [b, r, 0] } else { [r, b, 255] };
    if a == 255 {
        pixel.copy_from_slice(&[first, g, last, pad]);
    } else {
        pixel[0] = blend_channel(pixel[0], first, a);
        pixel[1] = blend_channel(pixel[1], g, a);
        pixel[2] = blend_channel(pixel[2], last, a);
        pixel[3] = pad;
    }
}

fn blend_channel(under: u8, over: u8, alpha: u8) -> u8 {
    let alpha = alpha as u16;
    let inverse = u8::MAX as u16 - alpha;
    ((over as u16 * alpha + under as u16 * inverse + 127) / 255) as u8
}

/* drawing helpers */

fn render_inner_stroke(pixels: &mut impl UiRows, rect: PixelRect, width: i32, rgba: [u8; 4]) {
    let (x, y, w, h) = (rect.x(), rect.y(), rect.w(), rect.h());
    is! { width <= 0 || w <= 0 || h <= 0, return }
    let double_width = width.saturating_mul(2);
    if double_width >= w || double_width >= h {
        pixels.fill_rect(rect, rgba);
        return;
    }
    let middle_y = y.saturating_add(width);
    let middle_h = h.saturating_sub(double_width);
    let bottom_y = y.saturating_add(h.saturating_sub(width));
    let right_x = x.saturating_add(w.saturating_sub(width));
    pixels.fill_rect(PixelRect::from_xy_wh(x, y, w, width), rgba);
    pixels.fill_rect(PixelRect::from_xy_wh(x, bottom_y, w, width), rgba);
    pixels.fill_rect(PixelRect::from_xy_wh(x, middle_y, width, middle_h), rgba);
    pixels.fill_rect(PixelRect::from_xy_wh(right_x, middle_y, width, middle_h), rgba);
}

/// One unwrapped text run, measured by a face and drawn with a bitmap font.
struct TextRun<'a, M: ?Sized, F: ?Sized> {
    /// The logical rectangle whose top-left corner is the run's line top.
    rect: UiRect,
    text: &'a str,
    face: &'a M,
    font: &'a F,
}

impl<M: UiTextMeasure + ?Sized, F: FontBitmap + ?Sized> TextRun<'_, M, F> {
    /// Calls `put(x, y)` for every text pixel, clipped to the run's rectangle.
    ///
    /// Line breaks terminate the run.
    fn render(&self, density: UiDensity, put: &mut dyn FnMut(i32, i32)) {
        let clip = density.rect_to_px(self.rect, UiRound::Nearest);
        is! { self.text.is_empty() || clip.w() <= 0 || clip.h() <= 0, return }
        let (right, bottom) =
            (clip.x().saturating_add(clip.w()), clip.y().saturating_add(clip.h()));
        let scale = self.font_scale(density);
        let baseline = to_px(density, self.rect.y().sat_add(self.face.ascent()));
        let glyph_top = baseline.saturating_sub((self.font.ascent() as i32).saturating_mul(scale));
        let mut pen = self.rect.x();
        for c in self.chars() {
            let (x0, x1) = (to_px(density, pen), to_px(density, pen.sat_add(self.face.advance(c))));
            pen = pen.sat_add(self.face.advance(c));
            is! { x0 >= right, break }
            // A scaled glyph narrower than its advance is centered in it.
            let glyph_width = (self.font.advance(c) as i32).saturating_mul(scale);
            let left =
                x0.saturating_add((x1.saturating_sub(x0).saturating_sub(glyph_width) / 2).max(0));
            self.font.glyph_pixels(c, &mut |gx, gy| {
                let x = left.saturating_add(gx.saturating_mul(scale));
                let y = glyph_top.saturating_add(gy.saturating_mul(scale));
                for py in y.max(clip.y())..y.saturating_add(scale).min(bottom) {
                    for px in x.max(clip.x())..x.saturating_add(scale).min(right) {
                        put(px, py);
                    }
                }
            });
        }
    }

    /// Returns the largest whole font scale that fits the face's line box
    /// and every glyph advance of the run, and at least 1.
    fn font_scale(&self, density: UiDensity) -> i32 {
        let top = to_px(density, self.rect.y());
        let line = to_px(density, self.rect.y().sat_add(self.face.line_height())) - top;
        let mut scale = line / (self.font.line_advance() as i32).max(1);
        let mut pen = self.rect.x();
        for c in self.chars() {
            let x0 = to_px(density, pen);
            pen = pen.sat_add(self.face.advance(c));
            let advance = self.font.advance(c) as i32;
            is! { advance > 0, scale = scale.min((to_px(density, pen) - x0) / advance) }
        }
        scale.max(1)
    }

    /// Returns the Unicode scalars of the run, before its first line break.
    fn chars(&self) -> impl Iterator<Item = char> + '_ {
        self.text.chars().take_while(|c| !matches!(c, '\n' | '\r'))
    }
}

/// Projects a logical coordinate to the nearest pixel.
const fn to_px(density: UiDensity, value: Lunit) -> i32 {
    density.lunit_to_px(value, UiRound::Nearest)
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::{FontBitmap, Fonts, UiExt, UiTextCell, UiTextFont};

    const W: usize = 48;
    const H: usize = 40;

    /// Renders `text` in a 48×40 pixel mask.
    fn mask<M: UiTextMeasure + ?Sized, F: FontBitmap + ?Sized>(
        density: UiDensity,
        rect: UiRect,
        text: &str,
        face: &M,
        font: &F,
    ) -> [[bool; W]; H] {
        let mut grid = [[false; W]; H];
        TextRun { rect, text, face, font }.render(density, &mut |x, y| {
            if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
                grid[y as usize][x as usize] = true;
            }
        });
        grid
    }
    /// Places the glyph mask of `c` scaled by `k` with its top-left at `(x, y)`.
    fn glyph<F: FontBitmap>(grid: &mut [[bool; W]; H], font: &F, c: char, x: i32, y: i32, k: i32) {
        font.glyph_pixels(c, &mut |gx, gy| {
            for sy in 0..k {
                for sx in 0..k {
                    grid[(y + gy * k + sy) as usize][(x + gx * k + sx) as usize] = true;
                }
            }
        });
    }
    const fn rect(x: i32, y: i32, w: i32, h: i32) -> UiRect {
        UiRect::from_xy_wh(Lunit::px(x), Lunit::px(y), Lunit::px(w), Lunit::px(h))
    }

    #[test]
    #[cfg(feature = "dvbf")]
    fn termivela_fills_the_default_cell_exactly() {
        let font = Fonts::TERMIVELA_8_16;
        let cell = UiTextCell::DEFAULT;
        let got = mask(UiDensity::ONE, rect(0, 0, 48, 16), "AB", &cell, &font);
        let mut expected = [[false; W]; H];
        glyph(&mut expected, &font, 'A', 0, 0, 1);
        glyph(&mut expected, &font, 'B', 8, 0, 1);
        assert_eq!(got, expected);
        // The same layout at twice the density doubles every glyph pixel.
        let got = mask(UiDensity::XHDPI, rect(0, 0, 24, 16), "AB", &cell, &font);
        let mut expected = [[false; W]; H];
        glyph(&mut expected, &font, 'A', 0, 0, 2);
        glyph(&mut expected, &font, 'B', 16, 0, 2);
        assert_eq!(got, expected);
    }
    #[test]
    fn other_fonts_are_fitted_on_the_baseline() {
        // BIT_3_5 has a 4×6 line box: scaled by 2 into an 8×16 cell,
        // with its 4-pixel ascent (8 scaled) ending at the cell's baseline (12).
        let font = Fonts::BIT_3_5;
        let got = mask(UiDensity::ONE, rect(0, 0, 48, 16), "17", &UiTextCell::DEFAULT, &font);
        let mut expected = [[false; W]; H];
        glyph(&mut expected, &font, '1', 0, 12 - 8, 2);
        glyph(&mut expected, &font, '7', 8, 12 - 8, 2);
        assert_eq!(got, expected);
    }
    #[test]
    fn narrow_fonts_are_centered_in_their_advance() {
        // BIT_3_5 in a 10×16 cell: still scaled by 2, centered in 10 pixels.
        let font = Fonts::BIT_3_5;
        let cell = UiTextCell::from_px(10, 12, 4).unwrap();
        let got = mask(UiDensity::ONE, rect(0, 0, 48, 16), "11", &cell, &font);
        let mut expected = [[false; W]; H];
        glyph(&mut expected, &font, '1', 1, 4, 2);
        glyph(&mut expected, &font, '1', 11, 4, 2);
        assert_eq!(got, expected);
    }
    #[test]
    fn font_faces_draw_where_they_measure() {
        let font = Fonts::BIT_5_6;
        let face = UiTextFont::new(&font, UiExt::new([Lunit::px(1), Lunit::px(2)]));
        let run = face.measure_run("ab");
        assert_eq!((run.width(), run.height()), (Lunit::px(12), Lunit::px(16)));
        // The vertical unit fits a scale of 2, but the horizontal one only fits 1.
        let got = mask(UiDensity::ONE, rect(0, 0, 48, 16), "ab", &face, &font);
        let mut expected = [[false; W]; H];
        glyph(&mut expected, &font, 'a', 0, 10 - 5, 1);
        glyph(&mut expected, &font, 'b', 6, 10 - 5, 1);
        assert_eq!(got, expected);
    }
    #[test]
    fn text_is_clipped_to_its_rectangle_and_line_breaks() {
        let font = Fonts::BIT_3_5;
        let cell = UiTextCell::DEFAULT;
        let got = mask(UiDensity::ONE, rect(0, 0, 8, 16), "11", &cell, &font);
        let mut expected = [[false; W]; H];
        glyph(&mut expected, &font, '1', 0, 4, 2);
        assert_eq!(got, expected);
        assert_eq!(mask(UiDensity::ONE, rect(0, 0, 48, 16), "1\n1", &cell, &font), expected);
    }
}

#[cfg(test)]
mod row_tests {
    use super::*;

    struct Frame<const B: bool>([[u8; 12]; 3]);
    impl<const B: bool> UiRows for Frame<B> {
        const BGRX: bool = B;
        fn height_px(&self) -> i32 {
            3
        }
        fn row(&mut self, y: usize) -> &mut [u8] {
            &mut self.0[y]
        }
    }

    #[test]
    fn clipped_fill_and_blend() {
        let mut frame = Frame::<false>([[0; 12]; 3]);
        frame.fill_rect(PixelRect::from_xy_wh(-1, -1, 2, 2), [255, 0, 0, 255]);
        frame.put_pixel(0, 0, [0, 0, 255, 128]);
        frame.put_pixel(3, 0, [255; 4]);
        frame.put_pixel(0, 3, [255; 4]);
        let mut expected = [[0; 12]; 3];
        expected[0][..4].copy_from_slice(&[127, 0, 128, 255]);
        assert_eq!(frame.0, expected);
    }

    #[test]
    fn xrgb_stroke_blends_corners_once() {
        let mut frame = Frame::<true>([[0; 12]; 3]);
        render_inner_stroke(&mut frame, PixelRect::from_xy_wh(0, 0, 3, 3), 1, [255, 0, 0, 128]);
        for (i, px) in frame.0.as_flattened().chunks_exact(4).enumerate() {
            assert_eq!(px, if i == 4 { [0; 4] } else { [0, 0, 128, 0] });
        }
    }
}
