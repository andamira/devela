//
//! Saves the display to a file.
//

use devela::Pnm;
use devela_micros::ComputerSpectrum48 as S;
use std::{fs, path::Path};

pub(super) type Screen = [u8; S::SCREEN_LEN as usize];

/// Saves the display as an `.scr` or `.ppm` file, depending on the extension of the path.
pub(super) fn save(screen: &Screen, path: &Path) -> Result<(), String> {
    match path.extension().and_then(|s| s.to_str()) {
        Some("scr") => fs::write(path, screen),
        Some("ppm") => fs::write(path, ppm(screen)?),
        _ => return Err("expected .scr or .ppm output".into()),
    }
    .map_err(|e| format!("{}: {e}", path.display()))
}

pub(super) fn ppm(screen: &Screen) -> Result<Vec<u8>, String> {
    let (w, h) = (S::SCREEN_WIDTH as usize, S::SCREEN_HEIGHT as usize);
    let mut rgb = vec![[[0; 3]; S::SCREEN_WIDTH as usize]; h];
    for (y, line) in rgb.iter_mut().enumerate() {
        assert!(S::screen_line_rgb8(screen, y as u8, false, line));
    }
    let bytes = rgb.as_flattened().as_flattened();
    let mut out = vec![0; bytes.len() + 32];
    let len = Pnm::encode_p6_rgb8(bytes, w, h, &mut out).map_err(|e| format!("{e:?}"))?;
    out.truncate(len);
    Ok(out)
}
