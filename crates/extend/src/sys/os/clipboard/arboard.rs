//
//! Desktop text transfer.
//

use ::arboard::Clipboard;
#[cfg(target_os = "linux")]
use ::arboard::{GetExtLinux, LinuxClipboardKind, SetExtLinux};

#[doc(inline)]
#[doc = crate::_tags!(error platform)]
/// Errors returned by [Arboard](https://docs.rs/arboard/3/arboard/enum.Error.html).
#[doc = crate::_doc_meta!{ location("sys/os/clipboard", enum ClipboardArboardError) }]
pub use ::arboard::Error as ClipboardArboardError;

#[doc = crate::_tags!(text platform)]
/// A persistent [desktop clipboard](https://docs.rs/arboard/3/arboard/struct.Clipboard.html).
#[doc = crate::_doc_meta!{
    location("sys/os/clipboard", struct ClipboardArboard),
    #[cfg(target_pointer_width = "32")]
    test_size_of(ClipboardArboard = 4|32; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(ClipboardArboard = 8|64; niche Option),
}]
/// Keep the handle alive while other applications may request the copied data.
/// On Linux, dropping the last handle can release ownership of the selection.
#[must_use]
pub struct ClipboardArboard(Clipboard);

impl ClipboardArboard {
    /// Connects to the system clipboard.
    pub fn open() -> Result<Self, ClipboardArboardError> {
        Clipboard::new().map(Self)
    }

    /// Reads plain text. An empty clipboard or incompatible format can return
    /// [`ContentNotAvailable`](ClipboardArboardError::ContentNotAvailable).
    pub fn read_text(&mut self) -> Result<String, ClipboardArboardError> {
        self.0.get_text()
    }

    /// Replaces the clipboard contents with plain text.
    pub fn write_text(&mut self, text: &str) -> Result<(), ClipboardArboardError> {
        self.0.set_text(text)
    }

    /// Clears the system clipboard, including non-text contents.
    pub fn clear(&mut self) -> Result<(), ClipboardArboardError> {
        self.0.clear()
    }

    /// Reads the PRIMARY selection, conventionally pasted with the middle button.
    #[cfg(target_os = "linux")]
    pub fn read_primary(&mut self) -> Result<String, ClipboardArboardError> {
        self.0.get().clipboard(LinuxClipboardKind::Primary).text()
    }

    /// Sets PRIMARY independently of the ordinary clipboard, where supported.
    #[cfg(target_os = "linux")]
    pub fn write_primary(&mut self, text: &str) -> Result<(), ClipboardArboardError> {
        self.0.set().clipboard(LinuxClipboardKind::Primary).text(text)
    }
}

#[test]
#[ignore = "requires a desktop session and replaces the clipboard contents"]
fn clipboard_text_roundtrip() -> Result<(), ClipboardArboardError> {
    let mut clipboard = ClipboardArboard::open()?;
    let text = "devela · ¡Hola! 🦀";
    clipboard.write_text(text)?;
    assert_eq!(clipboard.read_text()?, text);
    Ok(())
}
