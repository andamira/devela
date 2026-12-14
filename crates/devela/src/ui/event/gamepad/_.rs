//
//! Gamepads.
//

mod controls;
mod state;

crate::mods_out! {
    _mods {
        pub use super::{
            state::GamepadState,
            controls::{EventGamepad, GamepadAxis, GamepadButton}
        };
    }
}
