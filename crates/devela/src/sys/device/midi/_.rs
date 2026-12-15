//
//! MIDI performance messages.
//

crate::mods_in! {
    mod decoder;
    mod message;
    mod sysex;
}
crate::mods_out! {
    _mods {
        pub use super::decoder::{MidiDecoder, MidiSysEx};
        pub use super::message::MidiMessage;
        pub use super::sysex::{MidiSysExId, MidiSysExRef};
    }
}
