//
//! The ways of showing a picture in a terminal.
//

use super::super::menu::Item;
use devela::{TermCap, TermCaps, TermTile, UiChoice, is, whilst};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    /// Images with the Kitty graphics protocol.
    Kitty,
    /// Sixel images.
    Sixel,
    /// Characters that divide each cell.
    Tile(TermTile),
}

impl Style {
    pub(super) const ALL: [Self; 6] = [
        Self::Kitty,
        Self::Sixel,
        Self::Tile(TermTile::Octant),
        Self::Tile(TermTile::Sextant),
        Self::Tile(TermTile::Quadrant),
        Self::Tile(TermTile::Half),
    ];
    pub(super) const NAMES: [&'static str; 6] = {
        let mut names = [""; 6];
        whilst! { i in 0..6; { names[i] = Self::ALL[i].name(); }}
        names
    };

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Kitty => "kitty",
            Self::Sixel => "sixel",
            Self::Tile(TermTile::Octant) => "octant",
            Self::Tile(TermTile::Sextant) => "sextant",
            Self::Tile(TermTile::Quadrant) => "quadrant",
            Self::Tile(TermTile::Half) => "half",
            Self::Tile(TermTile::Braille) => "braille",
        }
    }
    /// Returns the ways of drawing in a terminal, with the chosen one.
    pub(super) fn choice(self, caps: TermCaps) -> UiChoice<'static> {
        let at = Self::ALL.iter().position(|&style| style == self).unwrap_or(0);
        let choice = Item::Style.choice(&Self::NAMES, at);
        let styles = Self::ALL.iter().enumerate();
        styles.fold(choice, |choice, (i, style)| choice.with_enabled(i, style.is_supported(caps)))
    }

    /// Whether the terminal says that it can show it. There's no way to ask about characters.
    fn is_supported(self, caps: TermCaps) -> bool {
        match self {
            Self::Kitty => caps.has(TermCap::KittyImage),
            Self::Sixel => caps.has(TermCap::Sixel),
            Self::Tile(_) => true,
        }
    }
    /// Returns the best style that is sure to work.
    ///
    /// Inside tmux sixel goes first: tmux has to translate the Kitty images, which
    /// takes it a lot of work, and makes everything slow.
    pub(super) fn best(caps: TermCaps, in_tmux: bool) -> Self {
        let images = is![in_tmux, [Self::Sixel, Self::Kitty], [Self::Kitty, Self::Sixel]];
        let images = images.into_iter();
        // Many fonts still don't have the octants.
        images.clone().find(|s| s.is_supported(caps)).unwrap_or(Self::Tile(TermTile::Quadrant))
    }
}

#[cfg(test)]
#[test]
fn styles() {
    let (none, sixel) = (TermCaps::new(), TermCaps::new().with_cap(TermCap::Sixel));
    let best = |caps, in_tmux| Style::best(caps, in_tmux).name();
    assert_eq!([best(none, false), best(sixel, false)], ["quadrant", "sixel"]);
    let both = sixel.with_cap(TermCap::KittyImage);
    assert_eq!([best(both, false), best(both, true)], ["kitty", "sixel"]);
    for (i, style) in Style::ALL.into_iter().enumerate() {
        let choice = style.choice(sixel);
        assert_eq!((choice.index(), choice.value()), (i, style.name()));
        assert!(!choice.is_enabled(0) && (1..6).all(|i| choice.is_enabled(i)));
    }
}
