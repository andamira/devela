//
//! MIDI performance messages.
//

crate::mods_in! {
    mod decoder;
    mod message;
}
crate::mods_out! {
    _mods {
        pub use super::decoder::{MidiDecoder, MidiSysEx};
        pub use super::message::MidiMessage;
    }
}
