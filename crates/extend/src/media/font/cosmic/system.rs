use super::TextCosmic;
use cosmic_text::{FontSystem, SwashCache, fontdb::Database};

#[doc = crate::_tags!(font)]
/// A [font system](https://docs.rs/cosmic-text/0.19/cosmic_text/struct.FontSystem.html)
/// with a shared glyph rasterization cache.
#[doc = crate::_doc_meta!{
    location("media/font", struct FontCosmic),
    #[cfg(target_pointer_width = "32")]
    test_size_of(FontCosmic = 768|6144; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(FontCosmic = 1384|11072; niche Option),
}]
pub struct FontCosmic {
    pub(super) fonts: FontSystem,
    pub(super) cache: SwashCache,
}

impl FontCosmic {
    /// Discovers installed fonts. Reuse the result across layouts.
    pub fn system() -> Self {
        Self { fonts: FontSystem::new(), cache: SwashCache::new() }
    }

    /// Uses only the supplied font data, without scanning system fonts.
    ///
    /// The first face supplies the default family. Returns `None` if no face loads.
    pub fn from_bytes(bytes: Vec<u8>) -> Option<Self> {
        let mut db = Database::new();
        db.load_font_data(bytes);
        let family = db.faces().next()?.families.first()?.0.clone();
        db.set_sans_serif_family(family);
        let fonts = FontSystem::new_with_locale_and_db("und".into(), db);
        Some(Self { fonts, cache: SwashCache::new() })
    }

    /// Begins a layout with the given font size and line height in pixels.
    /// Both must be positive and finite.
    pub fn layout(&mut self, size: f32, line_height: f32) -> Option<TextCosmic<'_>> {
        TextCosmic::new(self, size, line_height)
    }
}
