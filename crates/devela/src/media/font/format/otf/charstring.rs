//
//! Decoding the Type 2 charstrings that draw the glyphs of a `CFF ` table.
//
// <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5177.Type2.pdf>

use super::cff::Index;
use crate::{PathCommand, Point2, is, whilst};

/// The most operands that can wait for their operator.
const MAX_STACK: usize = 48;
/// How deep subroutine calls can nest.
const MAX_CALLS: usize = 10;
/// The most numbers and operators that one glyph can run, to stop the calls
/// of a damaged font from multiplying without end.
const MAX_STEPS: u32 = 1 << 17;

/// The two-byte operators, marked to tell them apart.
const FLEX: u8 = 0x80;
const HFLEX: u8 = FLEX | 34;
const FLEX_FULL: u8 = FLEX | 35;
const HFLEX1: u8 = FLEX | 36;
const FLEX1: u8 = FLEX | 37;

/// Why a charstring can't be run.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fault {
    Damaged,
    /// It uses the arithmetic or the accent composing operators.
    Unsupported,
}

/// A charstring being run, one path command at a time.
#[derive(Clone, Copy, Debug)]
pub(super) struct Charstring<'a> {
    global: Index<'a>,
    local: Index<'a>,
    /// What's left to run of the glyph, and of each subroutine that got called.
    calls: [&'a [u8]; MAX_CALLS + 1],
    depth: usize,

    stack: [f32; MAX_STACK],
    len: usize,
    /// The operator whose operands are being drawn, or `0`, and how far it got.
    drawing: u8,
    at: usize,

    pen: [f32; 2],
    /// Whether a contour has been started and not closed.
    open: bool,
    /// The number of hints, which sets the size of the masks to skip.
    hints: u32,
    steps: u32,
    done: bool,
}

impl<'a> Charstring<'a> {
    pub(super) const fn new(code: &'a [u8], global: Index<'a>, local: Index<'a>) -> Self {
        let mut calls: [&[u8]; MAX_CALLS + 1] = [&[]; MAX_CALLS + 1];
        calls[0] = code;
        Self {
            global,
            local,
            calls,
            depth: 0,
            stack: [0.0; MAX_STACK],
            len: 0,
            drawing: 0,
            at: 0,
            pen: [0.0; 2],
            open: false,
            hints: 0,
            steps: 0,
            done: false,
        }
    }

    /// Runs until the next path command, returning `None` at the end.
    pub(super) const fn next(&mut self) -> Result<Option<PathCommand<f32>>, Fault> {
        loop {
            is! { self.done, return Ok(None) }
            if self.drawing != 0 {
                if let Some(command) = self.draw() {
                    return Ok(Some(command));
                }
                (self.drawing, self.len) = (0, 0);
                continue;
            }
            self.steps += 1;
            is! { self.steps > MAX_STEPS, return Err(Fault::Damaged) }

            // neither the glyph nor a subroutine can just run out
            let code = self.calls[self.depth];
            let Some((&operator, rest)) = code.split_first() else {
                return Err(Fault::Damaged);
            };
            self.calls[self.depth] = rest;

            match operator {
                28 | 32.. => {
                    let Some(value) = self.number(operator) else { return Err(Fault::Damaged) };
                    is! { self.len == MAX_STACK, return Err(Fault::Damaged) }
                    self.stack[self.len] = value;
                    self.len += 1;
                }
                // stem hints: pairs, after a width that may lead the first one
                1 | 3 | 18 | 23 => self.count_hints(),
                // hint masks, with one bit for each hint
                19 | 20 => {
                    self.count_hints();
                    let rest = self.calls[self.depth];
                    let mask = self.hints.div_ceil(8) as usize;
                    is! { mask > rest.len(), return Err(Fault::Damaged) }
                    let (_, after) = rest.split_at(mask);
                    self.calls[self.depth] = after;
                }
                // callsubr, callgsubr
                10 | 29 => {
                    is! { self.len == 0 || self.depth == MAX_CALLS, return Err(Fault::Damaged) }
                    self.len -= 1;
                    let index = is![operator == 10, self.local, self.global];
                    // the numbers are biased, so that short ones reach further
                    let bias = match index.count() {
                        0..1240 => 107,
                        1240..33_900 => 1131,
                        _ => 32_768,
                    };
                    let number = self.stack[self.len] as i32 + bias;
                    is! { number < 0 || number > u16::MAX as i32, return Err(Fault::Damaged) }
                    let Some(code) = index.get(number as u16) else { return Err(Fault::Damaged) };
                    self.depth += 1;
                    self.calls[self.depth] = code;
                }
                // return
                11 => {
                    is! { self.depth == 0, return Err(Fault::Damaged) }
                    self.depth -= 1;
                }
                // endchar
                14 => {
                    if self.open {
                        return Ok(Some(self.close(code)));
                    }
                    // four operands would compose an accented letter
                    is! { self.len >= 4, return Err(Fault::Unsupported) }
                    self.done = true;
                }
                // rmoveto, hmoveto, vmoveto
                21 | 22 | 4 => {
                    if self.open {
                        return Ok(Some(self.close(code)));
                    }
                    let needed = is![operator == 21, 2, 1];
                    is! { self.len < needed, return Err(Fault::Damaged) }
                    // the last ones, since a width may come first
                    let last = self.stack[self.len - 1];
                    let delta = match operator {
                        21 => [self.stack[self.len - 2], last],
                        22 => [last, 0.0],
                        _ => [0.0, last],
                    };
                    (self.len, self.open) = (0, true);
                    return Ok(Some(PathCommand::MoveTo(self.move_pen(delta))));
                }
                // lines and curves
                5..=8 | 24..=27 | 30 | 31 => {
                    let n = self.len;
                    let valid = match operator {
                        5 => n >= 2 && n.is_multiple_of(2),
                        6 | 7 => n >= 1,
                        8 => n >= 6 && n.is_multiple_of(6),
                        24 => n >= 8 && (n - 2).is_multiple_of(6),
                        25 => n >= 8 && (n - 6).is_multiple_of(2),
                        _ => n >= 4 && n % 4 <= 1,
                    };
                    is! { !valid || !self.open, return Err(Fault::Damaged) }
                    (self.drawing, self.at) = (operator, 0);
                }
                12 => {
                    let rest = self.calls[self.depth];
                    let Some((&second, after)) = rest.split_first() else {
                        return Err(Fault::Damaged);
                    };
                    self.calls[self.depth] = after;
                    let needed = match second {
                        34 => 7,
                        35 => 13,
                        36 => 9,
                        37 => 11,
                        _ => return Err(Fault::Unsupported),
                    };
                    is! { self.len != needed || !self.open, return Err(Fault::Damaged) }
                    (self.drawing, self.at) = (FLEX | second, 0);
                }
                _ => return Err(Fault::Damaged),
            }
        }
    }

    /* private */

    /// Reads the number that starts with the byte `first`.
    const fn number(&mut self, first: u8) -> Option<f32> {
        let rest = self.calls[self.depth];
        let (value, used) = match first {
            28 => {
                let [a, b, ..] = *rest else { return None };
                (i16::from_be_bytes([a, b]) as f32, 2)
            }
            32..=246 => ((first as i32 - 139) as f32, 0),
            247..=254 => {
                let [second, ..] = *rest else { return None };
                let value = match first {
                    247..=250 => (first as i32 - 247) * 256 + second as i32 + 108,
                    _ => -(first as i32 - 251) * 256 - second as i32 - 108,
                };
                (value as f32, 1)
            }
            // a fixed point number of 16.16 bits
            _ => {
                let [a, b, c, d, ..] = *rest else { return None };
                (i32::from_be_bytes([a, b, c, d]) as f32 / 65_536.0, 4)
            }
        };
        let (_, after) = rest.split_at(used);
        self.calls[self.depth] = after;
        Some(value)
    }

    const fn count_hints(&mut self) {
        self.hints = self.hints.saturating_add(self.len as u32 / 2);
        self.len = 0;
    }

    /// Closes the contour, leaving `code` to run again from its operator.
    const fn close(&mut self, code: &'a [u8]) -> PathCommand<f32> {
        self.calls[self.depth] = code;
        self.open = false;
        PathCommand::Close
    }

    const fn move_pen(&mut self, [dx, dy]: [f32; 2]) -> Point2<f32> {
        self.pen = [self.pen[0] + dx, self.pen[1] + dy];
        Point2::new(self.pen)
    }

    const fn line(&mut self, delta: [f32; 2]) -> PathCommand<f32> {
        PathCommand::LineTo(self.move_pen(delta))
    }

    /// A curve given by three steps: to each control point, and to its end.
    const fn curve(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> PathCommand<f32> {
        let control1 = self.move_pen(a);
        let control2 = self.move_pen(b);
        PathCommand::CubicTo(control1, control2, self.move_pen(c))
    }

    /// A curve whose steps are the six operands at `i`.
    const fn full_curve(&mut self, i: usize) -> PathCommand<f32> {
        let s = self.stack;
        self.curve([s[i], s[i + 1]], [s[i + 2], s[i + 3]], [s[i + 4], s[i + 5]])
    }

    /// Returns the next command of the drawing operator, until it's used up.
    const fn draw(&mut self) -> Option<PathCommand<f32>> {
        is! { self.drawing >= FLEX, return self.flex() }
        let (s, mut i) = (self.stack, self.at);
        let left = self.len - i;
        is! { left == 0, return None }
        let command = match self.drawing {
            // rlineto
            5 => {
                self.at += 2;
                self.line([s[i], s[i + 1]])
            }
            // hlineto, vlineto: lines along one axis, taking turns
            6 | 7 => {
                self.at += 1;
                let horizontal = (self.drawing == 6) == (i % 2 == 0);
                self.line(is![horizontal, [s[i], 0.0], [0.0, s[i]]])
            }
            // rrcurveto, and the curves of rcurveline
            8 => {
                self.at += 6;
                self.full_curve(i)
            }
            // rcurveline: curves, and a line at the end
            24 if left >= 8 => {
                self.at += 6;
                self.full_curve(i)
            }
            24 => {
                self.at += 2;
                self.line([s[i], s[i + 1]])
            }
            // rlinecurve: lines, and a curve at the end
            25 if left >= 8 => {
                self.at += 2;
                self.line([s[i], s[i + 1]])
            }
            25 => {
                self.at += 6;
                self.full_curve(i)
            }
            // vvcurveto, hhcurveto: curves that start and end along one axis;
            // an odd number of operands gives the first one its other part
            26 | 27 => {
                let mut other = 0.0;
                if left % 4 == 1 {
                    (other, i) = (s[i], i + 1);
                }
                self.at = i + 4;
                let (a, b, c, d) = (s[i], s[i + 1], s[i + 2], s[i + 3]);
                if self.drawing == 26 {
                    self.curve([other, a], [b, c], [0.0, d])
                } else {
                    self.curve([a, other], [b, c], [d, 0.0])
                }
            }
            // vhcurveto, hvcurveto: curves from one axis to the other, taking
            // turns; a last operand left over completes the last one
            _ => {
                let horizontal = (self.drawing == 31) == (i % 8 == 0);
                let (a, b, c, d) = (s[i], s[i + 1], s[i + 2], s[i + 3]);
                let other = is![left == 5, s[i + 4], 0.0];
                self.at += is![left == 5, 5, 4];
                if horizontal {
                    self.curve([a, 0.0], [b, c], [other, d])
                } else {
                    self.curve([0.0, a], [b, c], [d, other])
                }
            }
        };
        Some(command)
    }

    /// The flex operators draw two curves, which hinting could flatten.
    const fn flex(&mut self) -> Option<PathCommand<f32>> {
        let s = self.stack;
        let second = self.at == 1;
        is! { self.at > 1, return None }
        self.at += 1;
        Some(match (self.drawing, second) {
            (FLEX_FULL, false) => self.full_curve(0),
            (FLEX_FULL, true) => self.full_curve(6),
            (HFLEX, false) => self.curve([s[0], 0.0], [s[1], s[2]], [s[3], 0.0]),
            (HFLEX, true) => self.curve([s[4], 0.0], [s[5], -s[2]], [s[6], 0.0]),
            (HFLEX1, false) => self.curve([s[0], s[1]], [s[2], s[3]], [s[4], 0.0]),
            (HFLEX1, true) => {
                let back = -(s[1] + s[3] + s[7]);
                self.curve([s[5], 0.0], [s[6], s[7]], [s[8], back])
            }
            (FLEX1, false) => self.full_curve(0),
            _ => {
                // the last operand is the longer side of the way back to the start
                let (mut dx, mut dy) = (0.0, 0.0);
                whilst! { i in 0..5; { dx += s[i * 2]; dy += s[i * 2 + 1]; }}
                let end = is![dx.abs() > dy.abs(), [s[10], -dy], [-dx, s[10]]];
                self.curve([s[6], s[7]], [s[8], s[9]], end)
            }
        })
    }
}
