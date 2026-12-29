//
//! Defines [`UiChoice`].
//
// Boundary: UiChoice carries author input and derives semantic records.
// Identity resolution, routing, layout, and drawing remain external.
//

use crate::{Cmp, Str, UiAction, UiEntry, UiId, UiKey, UiRole, UiText, is, whilst};

#[doc = crate::_tags!(ui interaction)]
/// A control to choose one of some options, like in a settings menu.
#[doc = crate::_doc_meta! {
    location("ui/widget", struct UiChoice),
    #[cfg(target_pointer_width = "32")]
    test_size_of(UiChoice = 32|256; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(UiChoice = 56|448; niche Option),
}]
/// The options are known by their position, so it can be made each time from the value
/// that it represents, like an `enum` or a `bool`, and give the new one back.
///
/// Those that aren't available can be disabled. They are skipped,
/// but it's still possible to show them.
///
/// # Example
/// ```
/// # use devela::{UiChoice, UiKey};
/// const STYLES: [&str; 4] = ["kitty", "sixel", "octant", "half"];
///
/// let style = UiChoice::new(UiKey::new(1), "Style", &STYLES, 2).with_enabled(1, false);
/// assert_eq!(style.value(), "octant");
/// assert_eq!(style.next().value(), "half");
/// assert_eq!(style.prev().value(), "kitty");
///
/// let sound = UiChoice::new(UiKey::new(2), "Sound", &["off", "on"], usize::from(true));
/// assert_eq!(sound.next().index() == 1, false);
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UiChoice<'a> {
    key: UiKey,
    label: &'a str,
    options: &'a [&'a str],
    index: usize,
    /// A bit for each of the first options.
    disabled: u32,
}

impl<'a> UiChoice<'a> {
    /// How many of the options can be disabled: the first ones.
    pub const MAX_DISABLED: usize = u32::BITS as usize;

    /* constructors */

    /// Constructs a choice from a key, its label, its options, and the position of the chosen one.
    ///
    /// Beyond the last option, it's the last one.
    pub const fn new(key: UiKey, label: &'a str, options: &'a [&'a str], index: usize) -> Self {
        Self { key, label, options, index: 0, disabled: 0 }.with_index(index)
    }

    /* queries */

    /// Returns the stable identity seed.
    pub const fn key(&self) -> UiKey {
        self.key
    }
    /// Returns the label.
    #[must_use]
    pub const fn label(&self) -> &'a str {
        self.label
    }
    /// Returns every option, also the disabled ones.
    #[must_use]
    pub const fn options(&self) -> &'a [&'a str] {
        self.options
    }
    /// Returns the position of the chosen option.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }
    /// Returns the chosen option, or an empty string if there are none.
    #[must_use]
    pub const fn value(&self) -> &'a str {
        is![self.options.is_empty(), "", self.options[self.index]]
    }
    /// Returns whether the option at `index` can be chosen.
    #[must_use]
    pub const fn is_enabled(&self, index: usize) -> bool {
        index < self.options.len()
            && (index >= Self::MAX_DISABLED || self.disabled & (1 << index) == 0)
    }
    /// Returns the position of an option from its text, like the one of a configuration file.
    ///
    /// It can be a disabled one.
    #[must_use]
    pub const fn position(&self, option: &str) -> Option<usize> {
        whilst! { i in 0..self.options.len(); {
            is! { Str::eq(self.options[i], option), return Some(i) }
        }}
        None
    }

    /* modifiers */

    /// Returns this choice with the option at `index` chosen, even if it's disabled.
    ///
    /// Beyond the last option, it's the last one.
    pub const fn with_index(self, index: usize) -> Self {
        Self {
            index: Cmp(index).min(self.options.len().saturating_sub(1)),
            ..self
        }
    }
    /// Returns this choice with the option at `index` enabled or disabled.
    ///
    /// By default they are all enabled. The chosen one can be disabled,
    /// and it's kept until it changes.
    ///
    /// Beyond [`MAX_DISABLED`][Self::MAX_DISABLED] it does nothing.
    pub const fn with_enabled(self, index: usize, enabled: bool) -> Self {
        is! { index >= Self::MAX_DISABLED, return self }
        let bit = 1 << index;
        Self {
            disabled: is![enabled, self.disabled & !bit, self.disabled | bit],
            ..self
        }
    }

    /// Returns this choice with the next enabled option, after the last one the first.
    pub const fn next(self) -> Self {
        self.cycle(true)
    }
    /// Returns this choice with the previous enabled option, before the first one the last.
    pub const fn prev(self) -> Self {
        self.cycle(false)
    }
    const fn cycle(self, forward: bool) -> Self {
        let len = self.options.len();
        let mut index = self.index;
        whilst! { _i in 0..len; {
            index = match (forward, index) {
                (true, i) => is![i + 1 < len, i + 1, 0],
                (false, 0) => len - 1,
                (false, i) => i - 1,
            };
            is! { self.is_enabled(index), return Self { index, ..self } }
        }}
        self
    }

    /* semantic helpers */

    /// Returns the semantic entry for the resolved identity.
    pub const fn entry(&self, id: UiId) -> UiEntry {
        UiEntry::new(id, UiRole::Radio)
            .with_action(UiAction::Increment)
            .with_action(UiAction::Decrement)
    }
    /// Returns the semantic text for the resolved identity.
    pub const fn text(&self, id: UiId) -> UiText<'a> {
        UiText::from_parts(id, Some(self.label), None)
    }
}
