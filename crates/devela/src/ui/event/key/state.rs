//
//! Defines [`KeyState`].
//

use crate::ConstInit;

#[doc = crate::_tags!(interaction)]
/// Represents the state of a [`Key`][crate::Key].
#[doc = crate::_doc_meta!{
    location("ui/event", enum KeyState),
    test_size_of2(KeyState = 1 align 1; niche Option),
}]
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KeyState {
    #[doc = crate::_tags!(init)]
    /// The key was pressed.
    #[default]
    Press,
    /// The key was released.
    Release,
    /// The key was repeated.
    Repeat,
}
impl ConstInit for KeyState {
    const INIT: Self = Self::Press;
}
