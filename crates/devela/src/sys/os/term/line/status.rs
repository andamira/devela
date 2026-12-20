//
//! Defines [`TermStatusLine`].
//
// TOC
// - struct TermStatusLine
// - impl standard error
// - impl core
// - impl Drop
// - helpers
// - tests

use crate::{
    Char, Duration, Env, Io, IoIsTerminal, IoResult, IoWrite, Stderr, String, SystemInstant, Vec,
};

#[doc = crate::_tags!(term io)]
/// A live status line kept under a stream of ordinary lines.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermStatusLine),
}]
/// In live mode (a terminal), the status is redrawn in place with a carriage return
/// and an erase to the end of the line. Ordinary lines go above it: the status is
/// erased, the line written, and the status drawn again. No terminal mode changes,
/// so there is nothing to restore beyond ending on a fresh line.
///
/// In plain mode (a pipe, a file, `TERM=dumb`), the status is kept but not drawn,
/// ordinary lines pass through, and [`finish`][Self::finish] writes the last status once.
///
/// The status is cut to one column less than [`cols`][Self::cols], so the terminal
/// never wraps it. [`update`][Self::update] draws at most once per interval
/// (100 ms by default) and always keeps the latest text, which the next draw shows.
///
/// # Example
/// ```no_run
/// # use devela::{TermStatusLine, TextBar};
/// let mut status = TermStatusLine::stderr();
/// let bar = if status.is_unicode() { TextBar::EIGHTHS } else { TextBar::DIGITS };
/// let (mut cells, total) = ([0u8; 128], 40);
/// for done in 1..=total {
///     status.println(&format!("item {done}"))?;
///     let run = bar.to_str(&mut cells, 30, done, total).unwrap_or("");
///     status.update(&format!("{:>3}% |{run}|", done * 100 / total))?;
/// }
/// status.finish()?;
/// # Ok::<(), devela::IoError>(())
/// ```
#[derive(Debug)]
#[cfg_attr(nightly_doc, doc(cfg(feature = "std")))]
pub struct TermStatusLine<W: IoWrite> {
    out: W,
    live: bool,
    unicode: bool,
    cols: u16,
    min_interval: Duration,
    last_draw: Option<SystemInstant>,
    /// Whether the status is visible on the current terminal line.
    shown: bool,
    /// The latest status text.
    line: String,
    /// The bytes of the next write.
    frame: Vec<u8>,
}

/// # Standard error
impl TermStatusLine<Stderr> {
    /// Returns a status line on standard error, guessing its environment.
    ///
    /// - Live if standard error is a terminal and `TERM` isn't `dumb`.
    /// - Unicode if the first set of `LC_ALL`, `LC_CTYPE` and `LANG` names UTF-8.
    /// - The width of the terminal on standard error, where it can be asked
    ///   (on Linux with the `linux` feature), or 80 columns.
    pub fn stderr() -> Self {
        let err = Io::stderr();
        let live = err.is_terminal() && Env::var_os("TERM").is_none_or(|term| term != "dumb");
        Self::new(err, live)
            .with_unicode(locale_is_utf8())
            .with_cols(terminal_cols().unwrap_or(80))
    }
}

#[rustfmt::skip]
impl<W: IoWrite> TermStatusLine<W> {
    /// Returns a status line over `out`, live or plain.
    ///
    /// It assumes Unicode, 80 columns, and draws at most every 100 ms.
    pub fn new(out: W, live: bool) -> Self {
        Self {
            out,
            live,
            unicode: true,
            cols: 80,
            min_interval: Duration::from_millis(100),
            last_draw: None,
            shown: false,
            line: String::new(),
            frame: Vec::new(),
        }
    }
    /// Returns `self` with a known width, in columns.
    pub fn with_cols(mut self, cols: u16) -> Self { self.cols = cols; self }
    /// Returns `self` assuming the output can show non-ASCII glyphs, or not.
    pub fn with_unicode(mut self, unicode: bool) -> Self { self.unicode = unicode; self }
    /// Returns `self` drawing at most once per `interval` from [`update`][Self::update].
    pub fn with_min_interval(mut self, interval: Duration) -> Self {
        self.min_interval = interval; self
    }

    /// Returns `true` if the status is drawn in place.
    #[must_use]
    pub fn is_live(&self) -> bool { self.live }
    /// Returns `true` if the output is assumed to show non-ASCII glyphs.
    #[must_use]
    pub fn is_unicode(&self) -> bool { self.unicode }
    /// Returns the width the status line must fit, in columns.
    #[must_use]
    pub fn cols(&self) -> u16 { self.cols }
    /// Sets the width, in columns. For example, after the terminal is resized.
    pub fn set_cols(&mut self, cols: u16) { self.cols = cols; }
    /// Returns the latest status text.
    #[must_use]
    pub fn line(&self) -> &str { &self.line }
    /// Returns a shared reference to the output.
    #[must_use]
    pub fn get_ref(&self) -> &W { &self.out }

    /// Replaces the status text, and draws it if the interval has passed since the last draw.
    ///
    /// Returns `true` if it was drawn.
    pub fn update(&mut self, line: &str) -> IoResult<bool> {
        self.update_at(line, SystemInstant::now())
    }

    /// Draws the latest status text now.
    pub fn redraw(&mut self) -> IoResult<()> {
        if self.live { self.draw(SystemInstant::now()) } else { Ok(()) }
    }

    /// Writes an ordinary line above the status.
    ///
    /// A newline is added after `text`.
    pub fn println(&mut self, text: &str) -> IoResult<()> {
        self.frame.clear();
        if self.live && self.shown {
            self.frame.extend_from_slice(ERASE);
            self.shown = false;
        }
        self.frame.extend_from_slice(text.as_bytes());
        self.frame.push(b'\n');
        if self.live && !self.line.is_empty() {
            self.push_status();
        }
        self.out.write_all(&self.frame)?;
        self.out.flush()
    }

    /// Erases the status, runs `f`, and draws the status again.
    ///
    /// For writing to another stream that shares the terminal, such as standard output.
    pub fn suspend<R>(&mut self, f: impl FnOnce() -> R) -> IoResult<R> {
        self.clear()?;
        let result = f();
        if self.live && !self.line.is_empty() {
            self.draw(SystemInstant::now())?;
        }
        Ok(result)
    }

    /// Erases the visible status, keeping its text.
    pub fn clear(&mut self) -> IoResult<()> {
        if self.live && self.shown {
            self.out.write_all(ERASE)?;
            self.out.flush()?;
            self.shown = false;
        }
        Ok(())
    }

    /// Leaves the latest status as the last line of output.
    ///
    /// In live mode it is drawn and followed by a newline.
    /// In plain mode it is written as a line.
    /// Afterwards the status text is empty.
    pub fn finish(&mut self) -> IoResult<()> {
        if self.line.is_empty() { return Ok(()); }
        if self.live {
            self.draw(SystemInstant::now())?;
            self.out.write_all(b"\n")?;
            self.shown = false;
        } else {
            self.out.write_all(self.line.as_bytes())?;
            self.out.write_all(b"\n")?;
        }
        self.line.clear();
        self.out.flush()
    }

    /* private */

    fn update_at(&mut self, line: &str, now: SystemInstant) -> IoResult<bool> {
        self.line.clear();
        self.line.push_str(line);
        if !self.live { return Ok(false); }
        let due = !self.shown
            || self.last_draw.is_none_or(|last| now.duration_since(last) >= self.min_interval);
        if due { self.draw(now)?; }
        Ok(due)
    }

    fn draw(&mut self, now: SystemInstant) -> IoResult<()> {
        self.frame.clear();
        self.push_status();
        self.out.write_all(&self.frame)?;
        self.out.flush()?;
        self.last_draw = Some(now);
        Ok(())
    }

    /// Appends a carriage return, the status cut to `cols - 1`, and an erase to the end.
    ///
    /// The status ends at its first line break.
    fn push_status(&mut self) {
        self.frame.push(b'\r');
        let mut budget = (self.cols as usize).saturating_sub(1);
        for c in self.line.chars() {
            if c == '\n' || c == '\r' { break; }
            let width = Char(c).width();
            if width > budget { break; }
            budget -= width;
            self.frame.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
        }
        self.frame.extend_from_slice(ERASE_END);
        self.shown = true;
    }
}

impl<W: IoWrite> Drop for TermStatusLine<W> {
    /// Ends on a fresh line, leaving the last drawn status visible.
    fn drop(&mut self) {
        if self.live && self.shown {
            let _ = self.out.write_all(b"\n");
            let _ = self.out.flush();
        }
    }
}

/* helpers */

/// Erases the whole line, from its start.
const ERASE: &[u8] = b"\r\x1b[K";
/// Erases from the cursor to the end of the line.
const ERASE_END: &[u8] = b"\x1b[K";

/// Returns `true` if the locale's character set is UTF-8.
///
/// `LC_ALL` overrides `LC_CTYPE`, which overrides `LANG`; the first set one decides.
fn locale_is_utf8() -> bool {
    for var in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Some(value) = Env::var_os(var).filter(|v| !v.is_empty()) {
            let value = value.to_string_lossy().to_ascii_lowercase();
            return value.contains("utf-8") || value.contains("utf8");
        }
    }
    false
}

#[crate::macro_apply(crate::_linux_syscall)]
fn terminal_cols() -> Option<u16> {
    let size = crate::Linux::terminal_size_fd(crate::LINUX_FILENO::STDERR).ok();
    size.map(|size| size.cols).filter(|&cols| cols > 0)
}
#[crate::macro_apply(crate::_not_linux_syscall)]
fn terminal_cols() -> Option<u16> {
    None
}

#[cfg(test)]
mod _test {
    use super::*;

    fn out(s: &TermStatusLine<Vec<u8>>) -> &str {
        crate::Str::from_utf8(s.get_ref()).unwrap()
    }

    #[test]
    fn live_protocol() {
        let mut s =
            TermStatusLine::new(Vec::new(), true).with_cols(20).with_min_interval(Duration::ZERO);
        s.update("a 10%").unwrap();
        s.println("first line").unwrap();
        s.update("a 20%").unwrap();
        s.finish().unwrap();
        assert_eq!(
            out(&s),
            "\ra 10%\x1b[K\r\x1b[Kfirst line\n\ra 10%\x1b[K\ra 20%\x1b[K\ra 20%\x1b[K\n"
        );
        assert_eq!(s.line(), "");
    }
    #[test]
    fn throttles_but_keeps_latest() {
        let mut s =
            TermStatusLine::new(Vec::new(), true).with_min_interval(Duration::from_secs(60));
        let t = SystemInstant::now();
        assert!(s.update_at("1", t).unwrap());
        assert!(!s.update_at("2", t + Duration::from_millis(10)).unwrap());
        assert!(s.update_at("3", t + Duration::from_secs(61)).unwrap());
        assert!(!s.update_at("4", t + Duration::from_secs(62)).unwrap());
        s.println("x").unwrap(); // the redraw shows the latest text
        assert_eq!(out(&s), "\r1\x1b[K\r3\x1b[K\r\x1b[Kx\n\r4\x1b[K");
    }
    #[test]
    fn cuts_to_width() {
        let mut s = TermStatusLine::new(Vec::new(), true).with_cols(5);
        s.update("abcdefgh").unwrap();
        assert_eq!(out(&s), "\rabcd\x1b[K");
    }
    #[test]
    fn cuts_wide_and_multiline() {
        let mut s =
            TermStatusLine::new(Vec::new(), true).with_cols(6).with_min_interval(Duration::ZERO);
        s.update("音声ab").unwrap(); // 4 + 2 columns; 5 fit
        s.set_cols(80);
        s.redraw().unwrap();
        s.update("one\ntwo").unwrap();
        assert_eq!(out(&s), "\r音声a\x1b[K\r音声ab\x1b[K\rone\x1b[K");
    }
    #[test]
    fn plain_passes_lines_and_summarizes() {
        let mut s = TermStatusLine::new(Vec::new(), false);
        assert!(!s.update("50%").unwrap());
        s.println("line").unwrap();
        s.update("100%").unwrap();
        s.redraw().unwrap();
        s.clear().unwrap();
        s.finish().unwrap();
        assert_eq!(out(&s), "line\n100%\n");
    }
    #[test]
    fn suspend_erases_and_redraws() {
        let mut s = TermStatusLine::new(Vec::new(), true);
        s.update("st").unwrap();
        assert_eq!(s.suspend(|| 7).unwrap(), 7);
        assert_eq!(out(&s), "\rst\x1b[K\r\x1b[K\rst\x1b[K");
    }
    #[test]
    fn drop_ends_on_a_fresh_line() {
        let mut v = Vec::new();
        {
            let mut s = TermStatusLine::new(&mut v, true);
            s.update("st").unwrap();
        }
        assert_eq!(v, b"\rst\x1b[K\n");
        let mut v = Vec::new();
        {
            let mut s = TermStatusLine::new(&mut v, true);
            s.update("st").unwrap();
            s.finish().unwrap();
        }
        assert_eq!(v, b"\rst\x1b[K\rst\x1b[K\n");
    }
}
