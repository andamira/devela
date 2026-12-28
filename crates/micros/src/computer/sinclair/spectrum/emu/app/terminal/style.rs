//
//! The ways of showing a picture in a terminal.
//

use devela::{TermCap, TermCaps, TermTile};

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
    pub(super) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.name() == name)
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
    pub(super) fn best(caps: TermCaps) -> Self {
        let images = [Self::Kitty, Self::Sixel].into_iter();
        // Many fonts still don't have the octants.
        images.clone().find(|s| s.is_supported(caps)).unwrap_or(Self::Tile(TermTile::Quadrant))
    }
    /// Returns the next one among the supported.
    pub(super) fn next(self, caps: TermCaps) -> Self {
        let at = Self::ALL.iter().position(|&style| style == self).unwrap_or(0);
        let mut others = Self::ALL.into_iter().cycle().skip(at + 1);
        others.find(|style| style.is_supported(caps)).unwrap_or(self)
    }
}

#[cfg(test)]
#[test]
fn styles() {
    let (none, sixel) = (TermCaps::new(), TermCaps::new().with_cap(TermCap::Sixel));
    assert_eq!([Style::best(none), Style::best(sixel)].map(Style::name), ["quadrant", "sixel"]);
    assert_eq!(Style::Tile(TermTile::Half).next(none).name(), "octant");
    assert_eq!(Style::Tile(TermTile::Half).next(sixel).name(), "sixel");
    for style in Style::ALL {
        assert_eq!(Style::from_name(style.name()), Some(style));
    }
    assert_eq!(Style::from_name("braille"), None);
}
