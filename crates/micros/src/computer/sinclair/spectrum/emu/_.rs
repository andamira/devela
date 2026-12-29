//
#![doc = crate::_DOC_COMPUTER_SINCLAIR_SPECTRUM_EMU!()] // public
#![doc = crate::_doc!(modules: crate::computer::sinclair::spectrum; emu)]
#![doc = crate::_doc!(flat:"computer")]
#![doc = crate::_doc!(hr)]
//!
//! What is needed outside of the computer, to run its programs in another one.
//! The types that both sides share are in [`spectrum`][super].
//!
//! - [`Spectrum48Machine`] runs the Z80 instructions over a [`Spectrum48Bus`],
//!   with the timing of the ULA, the border, and a [`SpectrumTape`].
//!   Its state can be saved, and restored from a [`SpectrumSnapshot`].
//! - [`Spectrum48Host`] runs a machine at its pace, with a [`SpectrumKeyboard`]
//!   that maps the keys of the host, also to a [`SpectrumJoystick`], a [`Spectrum48Picture`] and a [`SpectrumSound`].
//!
//! They don't need `std`, or to allocate.
#![cfg_attr(
    feature = "emu_app",
    doc = "\nThe feature `emu_app` adds [`Spectrum48App`], the program around them, for any\n\
    [`Spectrum48Frontend`] that shows a [`Spectrum48Session`]. There's one for terminals,\n\
    [`Spectrum48Term`], and [`Spectrum48Window`] draws what a window shows."
)]
//

crate::mods_in! {
    mod joystick;
    mod keyboard;
    mod sound;
    mod tape;

    mod_ s48;

    #[cfg(feature = "emu_app")]
    mod_ app;
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            joystick::SpectrumJoystick,
            keyboard::SpectrumKeyboard,
            s48::{
                Spectrum48Border, Spectrum48BorderFrame, Spectrum48Bus, Spectrum48Host,
                Spectrum48Machine, Spectrum48Picture, SpectrumSnapshot, SpectrumSnapshotError,
            },
            sound::SpectrumSound,
            tape::{SpectrumTapError, SpectrumTape},
        };
        #[cfg(feature = "emu_app")]
        pub use super::app::*;
    }
}
