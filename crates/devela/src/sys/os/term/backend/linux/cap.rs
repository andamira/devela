//
//! Implements capability methods for  [`TermLinux`].
//

#[allow(unused_imports, reason = "cap || (event && time)")]
use crate::LinuxResult;
#[cfg(feature = "cap")]
use crate::{
    ColorDepth, NonMaxU16, RunCap, RunCapColor, RunCapImage, RunCapInput, RunCapText, RunCapWindow,
    TermSize,
};
#[cfg(feature = "time")]
use crate::{Duration, Linux, LinuxPollFd, TermProbe, is};
use crate::{TermCaps, TermLinux};

/// # Capabilities
impl TermLinux {
    /// Returns the last known terminal protocol capabilities.
    pub const fn term_capabilities(&self) -> TermCaps {
        self.term_caps
    }
    /// Returns the last known runtime capabilities.
    #[cfg(feature = "cap")]
    pub const fn run_capabilities(&self) -> RunCap {
        self.run_cap
    }

    /// Probes terminal protocol capabilities exposed by the current terminal endpoint.
    ///
    /// It adds the replies of a [`TermProbe`][crate::TermProbe]
    /// to [`TermCaps::ANSI_BASE`].
    /// It's as fast as the terminal in replying, or takes half a second if it doesn't.
    /// With `event`, what the user types in the meantime is queued as events.
    ///
    /// # Features
    /// Available with the `time` feature,
    /// because probing uses bounded waits for terminal replies.
    // IMPROVE: add more queries
    #[cfg(feature = "time")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "time")))]
    pub fn probe_term_capabilities(&mut self) -> LinuxResult<TermCaps> {
        let _guard = Linux::scoped_event_mode()?;
        self.run_probe(TermProbe::new(TermCaps::ANSI_BASE))
    }

    /// Probes just the image protocols supported by the current terminal endpoint.
    ///
    /// It adds [`TermCap::Sixel`][crate::TermCap::Sixel] and
    /// [`TermCap::KittyImage`][crate::TermCap::KittyImage] to the known capabilities.
    /// It's as fast as the terminal in replying, or takes half a second if it doesn't.
    #[cfg(feature = "time")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "time")))]
    pub fn probe_image_capabilities(&mut self) -> LinuxResult<TermCaps> {
        let _guard = Linux::scoped_event_mode()?;
        self.run_probe(TermProbe::images(self.term_caps))
    }

    /// Probes terminal capabilities, refreshes size, and recomputes runtime capabilities.
    ///
    /// # Features
    /// Available with the `time` feature, because terminal probing uses bounded waits.
    #[cfg(all(feature = "cap", feature = "event", feature = "time"))]
    pub fn probe_run_capabilities(&mut self) -> LinuxResult<RunCap> {
        let _ = self.probe_term_capabilities()?;
        self.refresh_run_capabilities()
    }

    /// Refreshes runtime capabilities from cached terminal capabilities and current size.
    #[cfg(feature = "cap")]
    pub fn refresh_run_capabilities(&mut self) -> LinuxResult<RunCap> {
        self.refresh_size()?;
        self.run_cap = Self::derive_run_capabilities(self.term_caps, self.size);
        Ok(self.run_cap)
    }
}

// Private helpers
impl TermLinux {
    /// Does the I/O of a `probe`, and keeps the resulting capabilities.
    #[cfg(feature = "time")]
    fn run_probe(&mut self, mut probe: TermProbe) -> LinuxResult<TermCaps> {
        const TIMEOUT: Duration = Duration::from_millis(500);
        self.print(probe.query())?;
        let (mut buf, mut fds) = ([0; 128], [LinuxPollFd::new(0, LinuxPollFd::IN)]);
        while !probe.is_done() && Linux::poll_fds(&mut fds, Some(TIMEOUT))? > 0 {
            let n = Linux::read_fd(0, &mut buf)?;
            is! { n == 0, break }
            for &byte in &buf[..n] {
                let _typed = probe.feed(byte);
                #[cfg(feature = "event")]
                for &byte in _typed {
                    self.feed_byte_to_event_queue(byte);
                }
            }
        }
        if !probe.is_done() {
            let _typed = probe.finish();
            #[cfg(feature = "event")]
            for &byte in _typed {
                self.feed_byte_to_event_queue(byte);
            }
        }
        self.term_caps = probe.caps();
        Ok(self.term_caps)
    }

    /// Projects terminal capabilities into runtime capabilities.
    #[cfg(feature = "cap")]
    pub(super) const fn derive_run_capabilities(caps: TermCaps, _size: Option<TermSize>) -> RunCap {
        let depth = caps.color_depth();
        RunCap {
            color: if depth.has_color() {
                Some(RunCapColor {
                    depth,
                    palette_size: Self::palette_size(depth),
                    palette_set: caps.get_query_color() != 0,
                })
            } else {
                None
            },
            image: if caps.get_sixel() != 0
                || caps.get_kitty_image() != 0
                || caps.get_iterm_image() != 0
            {
                Some(RunCapImage {
                    max_bitmap_extent: None,
                    pixel_native: caps.get_kitty_image() != 0 || caps.get_iterm_image() != 0,
                })
            } else {
                None
            },
            input: Some(
                RunCapInput::new()
                    .with_if(caps.get_keyboard() != 0, RunCapInput::KEYBOARD)
                    .with_if(caps.get_mouse() != 0, RunCapInput::MOUSE),
            ),
            text: Some(
                RunCapText::new()
                    .with(RunCapText::WRITE)
                    .with(RunCapText::CELL_GRID)
                    .with_if(caps.get_cursor() != 0, RunCapText::CURSOR)
                    .with_if(caps.get_style() != 0, RunCapText::STYLE)
                    .with_if(caps.get_keyboard() != 0, RunCapText::EDIT)
                    .with_if(depth.has_color(), RunCapText::COLOR_PAIR),
            ),
            audio: None,
            system: None,
            window: if caps.get_resize() != 0 { Some(RunCapWindow { multi: false }) } else { None },
        }
    }
    #[cfg(feature = "cap")]
    const fn palette_size(depth: ColorDepth) -> Option<NonMaxU16> {
        match depth {
            ColorDepth::Palette2 => NonMaxU16::new(2),
            ColorDepth::Palette8 => NonMaxU16::new(8),
            ColorDepth::Palette16 => NonMaxU16::new(16),
            ColorDepth::Palette256 => NonMaxU16::new(256),
            _ => None,
        }
    }
}
