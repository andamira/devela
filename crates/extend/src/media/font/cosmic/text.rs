use super::FontCosmic;
use cosmic_text::{Attrs, Buffer, Color, Family, Metrics, Shaping};
use devela::{RasterByteSlice, RasterFormat};

#[doc(inline)]
#[doc = crate::_tags!(font layout)]
/// Horizontal alignment for [`TextCosmic::set_text`].
#[doc = crate::_doc_meta!{ location("media/font", enum TextCosmicAlign) }]
/// Re-export of [`cosmic_text::Align`](https://docs.rs/cosmic-text/0.19/cosmic_text/enum.Align.html).
/// Pass `None` to follow the line's natural direction.
pub use cosmic_text::Align as TextCosmicAlign;

#[doc = crate::_tags!(font)]
/// A reusable [text buffer](https://docs.rs/cosmic-text/0.19/cosmic_text/struct.Buffer.html)
/// borrowing its font system.
#[doc = crate::_doc_meta!{
    location("media/font", struct TextCosmic),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TextCosmic<'_> = 80|640; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TextCosmic<'_> = 112|896; niche Option),
}]
pub struct TextCosmic<'a> {
    system: &'a mut FontCosmic,
    buffer: Buffer,
}

impl<'a> TextCosmic<'a> {
    pub(super) fn new(system: &'a mut FontCosmic, size: f32, height: f32) -> Option<Self> {
        if !size.is_finite() || size <= 0.0 || !height.is_finite() || height <= 0.0 {
            return None;
        }
        let buffer = Buffer::new(&mut system.fonts, Metrics::new(size, height));
        Some(Self { system, buffer })
    }

    /// Sets the wrapping width and visible height in pixels.
    pub fn set_size(&mut self, width: u32, height: u32) {
        self.buffer.set_size(Some(width as f32), Some(height as f32));
    }

    /// Shapes UTF-8 text with font fallback. Omit alignment for natural direction.
    pub fn set_text(&mut self, text: &str, family: Option<&str>, align: Option<TextCosmicAlign>) {
        let attrs = Attrs::new().family(family.map_or(Family::SansSerif, Family::Name));
        self.buffer.set_text(text, &attrs, Shaping::Advanced, align);
        self.buffer.shape_until_scroll(&mut self.system.fonts, false);
    }

    /// Visits visible glyphs with their line index, line-relative UTF-8 byte range
    /// and font-local glyph ID. Multiple glyphs may share a cluster.
    pub fn for_each_glyph(&mut self, mut visit: impl FnMut(usize, core::ops::Range<usize>, u16)) {
        self.buffer.shape_until_scroll(&mut self.system.fonts, false);
        for run in self.buffer.layout_runs() {
            for glyph in run.glyphs {
                visit(run.line_i, glyph.start..glyph.end, glyph.glyph_id);
            }
        }
    }

    /// Blends text over RGB8 at a signed top-left origin, clipping to the raster.
    /// Returns `None` for incompatible storage. Color is straight RGBA.
    pub fn draw_rgb8(
        &mut self,
        dst: &mut RasterByteSlice<&mut [u8]>,
        origin: [i32; 2],
        rgba: [u8; 4],
    ) -> Option<()> {
        let layout = dst.layout();
        let [width, height] = dst.extent().dim;
        if dst.format() != RasterFormat::RGB8
            || layout.bytes_per_pixel != 3
            || !layout.is_valid()
            || layout.min_len_bytes()? > dst.bytes().len()
        {
            return None;
        }
        let [r, g, b, a] = rgba;
        let bytes = dst.bytes_mut();
        self.buffer.draw(
            &mut self.system.fonts,
            &mut self.system.cache,
            Color::rgb(r, g, b),
            |x, y, w, h, color| {
                let x = i64::from(x) + i64::from(origin[0]);
                let y = i64::from(y) + i64::from(origin[1]);
                for row in y.max(0)..(y + i64::from(h)).min(i64::from(height)) {
                    let Some(off) = layout.row_offset_bytes(row as u32) else { continue };
                    for col in x.max(0)..(x + i64::from(w)).min(i64::from(width)) {
                        let i = off + col as usize * 3;
                        let ink = color.as_rgba();
                        Self::blend(&mut bytes[i..i + 3], ink, a);
                    }
                }
            },
        );
        Some(())
    }

    pub(super) fn blend(pixel: &mut [u8], rgba: [u8; 4], opacity: u8) {
        let a = (u32::from(rgba[3]) * u32::from(opacity) + 127) / 255;
        for (dst, src) in pixel.iter_mut().zip(rgba) {
            *dst = ((u32::from(src) * a + u32::from(*dst) * (255 - a) + 127) / 255) as u8;
        }
    }
}
