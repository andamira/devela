//
//! The joystick that is chosen, in the menu or in the command line.
//

use super::{
    args::Spectrum48Option as Opt,
    host::prelude::*,
    menu::{Item, position},
};
use devela::UiChoice;
use devela_micros::SpectrumJoystick as Joystick;

pub(super) const OPTION: Opt = Opt::value(
    "--joystick",
    "KIND",
    "none, kempston, sinclair or cursor. By default none.\nThe arrows move it, and Tab fires",
);

const NAMES: [&str; 4] = ["none", "kempston", "sinclair", "cursor"];
const KINDS: [Option<Joystick>; 4] =
    [None, Some(Joystick::Kempston), Some(Joystick::Sinclair), Some(Joystick::Cursor)];

/// Returns the control to choose it, with the one that is chosen.
pub(super) fn choice(joystick: Option<Joystick>) -> UiChoice<'static> {
    let index = KINDS.iter().position(|kind| *kind == joystick);
    Item::Joystick.choice(&NAMES, index.unwrap_or(0))
}
/// Returns the one chosen in the control.
pub(super) const fn chosen(choice: &UiChoice<'_>) -> Option<Joystick> {
    KINDS[choice.index()]
}
/// Returns the one given in the command line.
pub(super) fn from_text(value: &str) -> Result<Option<Joystick>, String> {
    position(&choice(None), OPTION.name, value).map(|index| KINDS[index])
}
/// Tells how it's used.
pub(super) const fn describe(joystick: Option<Joystick>) -> &'static str {
    match joystick {
        None => "The arrows move the cursor",
        Some(Joystick::Kempston) => "The arrows move it, and Tab fires",
        Some(Joystick::Sinclair) => "Arrows and Tab press 6, 7, 8, 9 and 0 to fire",
        Some(Joystick::Cursor) => "Arrows and Tab press 5, 6, 7, 8 and 0 to fire",
    }
}
