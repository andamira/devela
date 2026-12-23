crate::mods_in! {
    mod core;
    mod text;
    mod draw;
    #[cfg(all(feature = "braille", feature = "color", feature = "image", feature = "unitile"))]
    mod image; // draw_indexed
}
