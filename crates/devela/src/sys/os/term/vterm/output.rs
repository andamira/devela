//
//! Defines [`TermOutput`] and [`TermOutputCsi`].
//

use crate::is;

#[doc = crate::_tags!(term parser)]
/// An item of the output of a terminal program.
#[doc = crate::_doc_meta!{
    location("sys/os/term", enum TermOutput),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TermOutput<'_> = 20|160; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TermOutput<'_> = 32|256; niche Option),
}]
/// Parsed by [`TermOutputParser`][crate::TermOutputParser],
/// and applied to a [`TermScreen`][crate::TermScreen].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TermOutput<'a> {
    /// A scalar to print. Invalid UTF-8 becomes U+FFFD `�`.
    Print(char),
    /// A C0 control code, like a line feed or a bell.
    Control(u8),
    /// An escape sequence: `ESC`, an optional intermediate byte, and a final byte.
    Esc {
        /// The first intermediate byte (`0x20..=0x2F`), or 0 for none.
        intermediate: u8,
        /// The final byte (`0x30..=0x7E`).
        action: u8,
    },
    /// A control sequence: `ESC [ … final`.
    Csi(TermOutputCsi<'a>),
    /// The payload of an operating system command, like `0;title` or `52;c;…`.
    Osc(&'a [u8]),
    /// The payload of a device control string, like the ones of Sixel images.
    Dcs(&'a [u8]),
    /// The payload of an application program command, like the ones of Kitty images.
    Apc(&'a [u8]),
}

#[doc = crate::_tags!(term parser)]
/// A control sequence in the output of a terminal program.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermOutputCsi),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TermOutputCsi<'_> = 16|128; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TermOutputCsi<'_> = 24|192; niche Option),
}]
/// It has the form `ESC [ marker params intermediate action`.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TermOutputCsi<'a> {
    pub(super) params: &'a [u16],
    pub(super) subs: u32,
    pub(super) marker: u8,
    pub(super) intermediate: u8,
    pub(super) action: u8,
}
#[rustfmt::skip]
impl<'a> TermOutputCsi<'a> {
    /// Returns the final byte, which selects the function.
    #[must_use]
    pub const fn action(self) -> u8 { self.action }
    /// Returns the private marker: one of `<`, `=`, `>` or `?`, or 0 for none.
    #[must_use]
    pub const fn marker(self) -> u8 { self.marker }
    /// Returns the first intermediate byte (`0x20..=0x2F`), or 0 for none.
    #[must_use]
    pub const fn intermediate(self) -> u8 { self.intermediate }

    /// Returns all the parameters, with 0 for the omitted ones.
    #[must_use]
    pub const fn params(self) -> &'a [u16] { self.params }

    /// Returns the parameter at `index`, or `default` if it's 0, omitted or missing.
    #[must_use]
    pub const fn param_or(self, index: usize, default: u16) -> u16 {
        is! { index < self.params.len() && self.params[index] != 0, self.params[index], default }
    }
    /// Returns whether the parameter at `index` is a subparameter of the previous one,
    /// separated from it by `:` instead of `;`.
    #[must_use]
    pub const fn is_subparam(self, index: usize) -> bool {
        index < self.params.len() && self.subs & (1 << index) != 0
    }
}
