//
//! Embedding of the available ROMs.
//

use super::Build;
use std::{fs, path::Path};

/// Where the ROMs are, with their licenses. They aren't in the published package.
const DIR: &str = "assets/spectrum";

/// The flag, file name and size in bytes of each known ROM.
const ROMS: &[(&str, &str, u64)] = &[("rom_spectrum48··", "48.rom", 16_384)];

pub(crate) fn main() -> Result<(), Box<dyn core::error::Error>> {
    let dir = Path::new(DIR);
    // Watching a missing path would run this script every time.
    if dir.exists() {
        Build::rerun_if_changed(DIR);
    }
    for (flag, file, size) in ROMS {
        let path = dir.join(file);
        let found = fs::metadata(&path).ok().map(|data| data.len());
        if let Some(len) = found
            && len != *size
        {
            return Err(format!("{}: expected {size} bytes, found {len}", path.display()).into());
        }
        Build::emit_flag_if(flag, found.is_some());
    }
    Ok(())
}
