// devela::sys::device::audio::pulse::wire
//
//! Playback and capture through the native protocol of a PulseAudio server, without its library.
//
// The protocol is defined by the source of PulseAudio, in `src/pulsecore`:
// `pstream.c` frames the packets, `tagstruct.c` encodes their values,
// and `protocol-native.c` handles the commands.
//

crate::mods_in! {
    #[cfg(all(test, not(miri)))]
    mod _test;

    mod capture; // PulseWireCapture
    mod codec; // the packets and their values
    mod connection; // the socket of a stream
    mod places; // where the server and the cookie are
    mod error; // PulseWireError
    mod list; // the devices
    mod namespace; // PulseWire
    mod stream; // PulseWireStream
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            capture::*,
            error::*,
            namespace::*,
            stream::*,
        };
    }
}
