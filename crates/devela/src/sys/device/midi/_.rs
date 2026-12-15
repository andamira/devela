//
//! MIDI performance messages.
//

crate::mods_in! {
    mod message;
}
crate::mods_out! {
    _mods {
        pub use super::message::MidiMessage;
    }
}
