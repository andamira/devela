//
//! Read a selection or keep serving copied text until Enter.
//

use devela_extend::ClipboardArboard;
use std::{env, error::Error, io};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let (primary, args) = match args.as_slice() {
        #[cfg(target_os = "linux")]
        [flag, rest @ ..] if flag == "--primary" => (true, rest),
        rest => (false, rest),
    };
    let mut clipboard = match args {
        [cmd] if cmd == "read" => ClipboardArboard::open()?,
        [cmd, _] if cmd == "write" => ClipboardArboard::open()?,
        _ => return Err("expected read or write \"text\"".into()),
    };
    let label = if primary { "PRIMARY" } else { "clipboard" };
    if let [_, text] = args {
        match primary {
            #[cfg(target_os = "linux")]
            true => clipboard.write_primary(text)?,
            _ => clipboard.write_text(text)?,
        }
        eprintln!("Serving {label}. Paste elsewhere, then press Enter to exit.");
        io::stdin().read_line(&mut String::new())?;
    } else {
        let text = match primary {
            #[cfg(target_os = "linux")]
            true => clipboard.read_primary()?,
            _ => clipboard.read_text()?,
        };
        print!("{text}");
    }
    Ok(())
}
