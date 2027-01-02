//
//! Decoding the records of the `glyf` table.
//

use super::define::u16_at;
use crate::{AffineMap2, FontGlyphId, Point2, is, whilst};

/* flags of each point of a simple glyph */

pub(super) const ON_CURVE: u8 = 0x01;
const X_SHORT: u8 = 0x02;
const Y_SHORT: u8 = 0x04;
const REPEAT: u8 = 0x08;
/// For a short `x`, that it's positive; else, that it doesn't change.
const X_SAME: u8 = 0x10;
/// For a short `y`, that it's positive; else, that it doesn't change.
const Y_SAME: u8 = 0x20;

/* flags of each component of a compound glyph */

const ARGS_ARE_WORDS: u16 = 0x0001;
const ARGS_ARE_OFFSETS: u16 = 0x0002;
const HAS_SCALE: u16 = 0x0008;
const MORE_COMPONENTS: u16 = 0x0020;
const HAS_XY_SCALE: u16 = 0x0040;
const HAS_MATRIX: u16 = 0x0080;
const SCALED_OFFSET: u16 = 0x0800;
const UNSCALED_OFFSET: u16 = 0x1000;

/// The points of one simple glyph, decoded one at a time.
#[derive(Clone, Copy, Debug)]
pub(super) struct Simple<'a> {
    /// The last point of each contour still to be finished.
    ends: &'a [u8],
    /* what's left of each array */
    flags: &'a [u8],
    xs: &'a [u8],
    ys: &'a [u8],
    /* decoding */
    pub(super) index: u32,
    pub(super) points: u32,
    flag: u8,
    repeat: u8,
    x: i32,
    y: i32,
}

impl<'a> Simple<'a> {
    /// A glyph without points.
    pub(super) const EMPTY: Self = Self {
        ends: &[],
        flags: &[],
        xs: &[],
        ys: &[],
        index: 0,
        points: 0,
        flag: 0,
        repeat: 0,
        x: 0,
        y: 0,
    };

    /// Reads the simple glyph in `data`, which has `contours` of them,
    /// checking that its points can all be decoded.
    pub(super) const fn new(data: &'a [u8], contours: u16) -> Option<Self> {
        is! { contours == 0, return Some(Self::EMPTY) }

        // the header, the last point of each contour, and the instructions
        let ends_len = contours as u32 * 2;
        is! { 12 + ends_len as u64 > data.len() as u64, return None }
        let (_, rest) = data.split_at(10);
        let (ends, _) = rest.split_at(ends_len as usize);
        let mut previous: i32 = -1;
        whilst! { i in 0..contours as usize; {
            let Some(end) = u16_at(ends, i * 2) else { return None };
            is! { end as i32 <= previous, return None }
            previous = end as i32;
        }}
        let points = previous as u32 + 1;
        let Some(instructions) = u16_at(data, 10 + ends_len as usize) else {
            return None;
        };
        let flags_at = 12 + ends_len as u64 + instructions as u64;
        is! { flags_at > data.len() as u64, return None }
        let (_, flags) = data.split_at(flags_at as usize);

        // walk the flags to find where the coordinates start and end
        let (mut at, mut counted) = (0, 0_u32);
        let (mut x_len, mut y_len) = (0_u32, 0_u32);
        while counted < points {
            is! { at >= flags.len(), return None }
            let flag = flags[at];
            at += 1;
            let mut run = 1;
            if flag & REPEAT != 0 {
                is! { at >= flags.len(), return None }
                run += flags[at] as u32;
                at += 1;
            }
            is! { run > points - counted, return None }
            x_len += run * delta_len(flag, X_SHORT, X_SAME);
            y_len += run * delta_len(flag, Y_SHORT, Y_SAME);
            counted += run;
        }
        let (flags, rest) = flags.split_at(at);
        is! { x_len as u64 + y_len as u64 > rest.len() as u64, return None }
        let (xs, rest) = rest.split_at(x_len as usize);
        let (ys, _) = rest.split_at(y_len as usize);

        Some(Self { ends, flags, xs, ys, points, ..Self::EMPTY })
    }

    /// Decodes the next point, with its flags,
    /// and whether it's the last one of its contour.
    ///
    /// The caller checks that there are points left.
    pub(super) const fn read_point(&mut self) -> (Point2<f32>, u8, bool) {
        if self.repeat > 0 {
            self.repeat -= 1;
        } else if let [flag, rest @ ..] = self.flags {
            (self.flag, self.flags) = (*flag, rest);
            if self.flag & REPEAT != 0 {
                if let [repeat, rest @ ..] = self.flags {
                    (self.repeat, self.flags) = (*repeat, rest);
                }
            }
        }
        // At most `65_536` deltas of an `i16` each: it can't overflow.
        self.x += read_delta(&mut self.xs, self.flag, X_SHORT, X_SAME);
        self.y += read_delta(&mut self.ys, self.flag, Y_SHORT, Y_SAME);
        self.index += 1;

        let mut last = false;
        if let [high, low, rest @ ..] = self.ends {
            if u16::from_be_bytes([*high, *low]) as u32 + 1 == self.index {
                (last, self.ends) = (true, rest);
            }
        }
        (Point2::new([self.x as f32, self.y as f32]), self.flag, last)
    }
}

/// One part of a compound glyph.
pub(super) struct Component<'a> {
    /// The glyph to draw.
    pub(super) glyph: FontGlyphId,
    /// Where to draw it, within the compound glyph.
    pub(super) map: AffineMap2<f32>,
    /// The records of the parts after this one.
    pub(super) rest: &'a [u8],
}

/// Why a component can't be used.
pub(super) enum ComponentError {
    /// Its record is cut short.
    Damaged,
    /// It gets placed by making two points meet.
    PointMatching,
}

impl<'a> Component<'a> {
    /// Reads the component at the start of `records`.
    pub(super) const fn read(records: &'a [u8]) -> Result<Self, ComponentError> {
        use ComponentError::{Damaged, PointMatching};
        let (Some(flags), Some(glyph)) = (u16_at(records, 0), u16_at(records, 2)) else {
            return Err(Damaged);
        };
        is! { flags & ARGS_ARE_OFFSETS == 0, return Err(PointMatching) }

        let (x, y, mut at) = if flags & ARGS_ARE_WORDS != 0 {
            let (Some(x), Some(y)) = (u16_at(records, 4), u16_at(records, 6)) else {
                return Err(Damaged);
            };
            (x.cast_signed() as f32, y.cast_signed() as f32, 8)
        } else {
            is! { records.len() < 6, return Err(Damaged) }
            (records[4].cast_signed() as f32, records[5].cast_signed() as f32, 6)
        };

        // `x' = a·x + b·y` and `y' = c·x + d·y`
        let [[a, b], [c, d]] = if flags & HAS_SCALE != 0 {
            let Some(s) = fixed_at(records, at) else { return Err(Damaged) };
            at += 2;
            [[s, 0.0], [0.0, s]]
        } else if flags & HAS_XY_SCALE != 0 {
            let (Some(a), Some(d)) = (fixed_at(records, at), fixed_at(records, at + 2)) else {
                return Err(Damaged);
            };
            at += 4;
            [[a, 0.0], [0.0, d]]
        } else if flags & HAS_MATRIX != 0 {
            // stored by columns
            let (Some(a), Some(c), Some(b), Some(d)) = (
                fixed_at(records, at),
                fixed_at(records, at + 2),
                fixed_at(records, at + 4),
                fixed_at(records, at + 6),
            ) else {
                return Err(Damaged);
            };
            at += 8;
            [[a, b], [c, d]]
        } else {
            [[1.0, 0.0], [0.0, 1.0]]
        };

        // the offset is in the units of the compound glyph, unless asked otherwise
        let offset = if flags & (SCALED_OFFSET | UNSCALED_OFFSET) == SCALED_OFFSET {
            [a * x + b * y, c * x + d * y]
        } else {
            [x, y]
        };

        let rest: &[u8] = if flags & MORE_COMPONENTS == 0 {
            &[]
        } else {
            is! { at >= records.len(), return Err(Damaged) }
            records.split_at(at).1
        };
        let map = AffineMap2::new([[a, b], [c, d]], offset);
        Ok(Self { glyph: FontGlyphId::new(glyph), map, rest })
    }
}

/* helpers */

/// Reads a signed fixed point number with 14 fractional bits.
const fn fixed_at(bytes: &[u8], at: usize) -> Option<f32> {
    match u16_at(bytes, at) {
        Some(value) => Some(value.cast_signed() as f32 / 16_384.0),
        None => None,
    }
}
/// The bytes that the coordinate of a point takes.
const fn delta_len(flag: u8, short: u8, same: u8) -> u32 {
    is! { flag & short != 0, return 1 }
    is![flag & same != 0, 0, 2]
}
/// Takes the change in a coordinate from the bytes left for it.
const fn read_delta(bytes: &mut &[u8], flag: u8, short: u8, same: u8) -> i32 {
    if flag & short != 0 {
        if let [delta, rest @ ..] = *bytes {
            *bytes = rest;
            return is![flag & same != 0, *delta as i32, -(*delta as i32)];
        }
    } else if flag & same == 0 {
        if let [high, low, rest @ ..] = *bytes {
            *bytes = rest;
            return i16::from_be_bytes([*high, *low]) as i32;
        }
    }
    0
}
