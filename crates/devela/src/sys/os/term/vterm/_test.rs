use crate::{TermColor, TermOutput as Out, TermOutputParser, TermScreen, TermScreenCell};
use crate::{TermColors, TermGrid, TermRenderer, TermScreenMode as Mode, TermStyle, TermelText};
use crate::{ext, pos};

const W: usize = 10;
const H: usize = 4;
type Screen<T = char> = TermScreen<T, [TermScreenCell<T>; W * H]>;

fn screen<T: TermelText>(output: &str) -> Screen<T> {
    let cells = [TermScreenCell::BLANK; W * H];
    let mut screen = TermScreen::new(cells, cells, ext!(W, H)).unwrap();
    feed(&mut screen, output);
    screen
}
fn feed<T: TermelText>(screen: &mut Screen<T>, output: &str) {
    screen.feed(&mut TermOutputParser::<64>::new(), output.as_bytes());
}
/// Checks the text of the rows, without the spaces at their end, and the cursor.
#[track_caller]
fn check<T: TermelText>(screen: &Screen<T>, rows: [&str; H], cursor: [usize; 2]) {
    for (y, expected) in rows.iter().enumerate() {
        let (mut buf, mut row, mut len) = ([0; 4], [0; 256], 0);
        for cell in screen.grid().row(y).unwrap().iter().filter(|c| !c.meta().is_continuation()) {
            let text = cell.value().as_text(&mut buf).as_bytes();
            row[len..len + text.len()].copy_from_slice(text);
            len += text.len();
        }
        assert_eq!(str::from_utf8(&row[..len]).unwrap().trim_end(), *expected, "row {y}");
    }
    assert_eq!(screen.cursor(), pos!(cursor[0], cursor[1]));
}

/* parser */

#[test]
fn parser_splits_anywhere() {
    let output = "a漢\x1b[?25h\x1b]0;tí\x07\x1b[38:2::1:2:3;4m\
        \x1bPq#0\x1b\\\x1b_Gi=1\x1b\\\x1b(0\n";
    let mut parser = TermOutputParser::<16>::new();
    let mut n = 0;
    for byte in output.as_bytes().chunks(1) {
        let mut byte = byte;
        while let Some(item) = parser.parse_next(&mut byte) {
            match (n, item) {
                (0, Out::Print('a')) | (1, Out::Print('漢')) | (8, Out::Control(b'\n')) => {}
                (2, Out::Csi(csi)) => {
                    assert_eq!((csi.marker(), csi.params(), csi.action()), (b'?', &[25][..], b'h'));
                }
                (3, Out::Osc(osc)) => assert_eq!(osc, "0;tí".as_bytes()),
                (4, Out::Csi(csi)) => {
                    assert_eq!(csi.params(), [38, 2, 0, 1, 2, 3, 4]);
                    assert!(!csi.is_subparam(0) && csi.is_subparam(1) && csi.is_subparam(5));
                    assert!(!csi.is_subparam(6) && !csi.is_subparam(7));
                }
                (5, Out::Dcs(dcs)) => assert_eq!(dcs, b"q#0"),
                (6, Out::Apc(apc)) => assert_eq!(apc, b"Gi=1"),
                (7, Out::Esc { intermediate: b'(', action: b'0' }) => {}
                other => panic!("{other:?}"),
            }
            n += 1;
        }
    }
    assert_eq!(n, 9);
}
#[test]
fn parser_recovers() {
    let mut parser = TermOutputParser::<4>::new();
    let mut check = |mut bytes: &[u8], expected: &[Out<'_>]| {
        for item in expected {
            assert_eq!(parser.parse_next(&mut bytes), Some(*item));
        }
        assert_eq!(parser.parse_next(&mut bytes), None);
    };
    let bad = Out::Print('\u{FFFD}');
    // Truncated, overlong, and surrogate scalars.
    check(b"\xE6\xBCa", &[bad, Out::Print('a')]);
    check(b"\xC0\x80", &[bad, bad]);
    check(b"\xED\xA0\x80", &[bad, bad, bad]);
    // C1 controls are ignored, in both forms.
    check(b"\xC2\x9Ba", &[Out::Print('a')]);
    // Invalid, cancelled, and interrupted sequences.
    check(b"\x1b[1?2ma", &[Out::Print('a')]);
    check(b"\x1b[1\x18a", &[Out::Control(0x18), Out::Print('a')]);
    check(b"\x1b[1\x1b7", &[Out::Esc { intermediate: 0, action: b'7' }]);
    check(b"\x1b]0;\x1b7", &[Out::Esc { intermediate: 0, action: b'7' }]);
    // Strings that don't fit, or aren't used.
    check(b"\x1b]12345\x07a", &[Out::Print('a')]);
    check(b"\x1b^12\x1b\\a", &[Out::Print('a')]);
    check(b"\x1b]1234\x07", &[Out::Osc(b"1234")]);
}
#[test]
fn parser_param_limits() {
    let mut parser = TermOutputParser::<0>::new();
    let mut bytes = &b"\x1b[99999;1;2;3;4;5;6;7;8;9;10;11;12;13;14;15;16;17;18;19;20;21;22;23;24;\
        25;26;27;28;29;30;31;32:33;34m"[..];
    let Some(Out::Csi(csi)) = parser.parse_next(&mut bytes) else { panic!() };
    assert_eq!((csi.params().len(), csi.param_or(0, 1), csi.params()[31]), (32, u16::MAX, 31));
}
#[test]
fn parser_is_const() {
    const {
        let mut parser = TermOutputParser::<0>::new();
        let mut bytes: &[u8] = b"\xC3\xA9";
        assert!(matches!(parser.parse_next(&mut bytes), Some(Out::Print('é'))));
    }
}

/* screen */

#[test]
fn text_wraps_and_scrolls() {
    let mut s = screen::<char>("0123456789");
    check(&s, ["0123456789", "", "", ""], [9, 0]); // it doesn't wrap until the next one
    feed(&mut s, "ab\r\nc\r\nd\r\ne");
    check(&s, ["ab", "c", "d", "e"], [1, 3]);
    let s = screen::<char>("\x1b[?7l0123456789ab");
    check(&s, ["012345678b", "", "", ""], [9, 0]);
}
#[test]
fn full_line_then_erase() {
    // Programs draw full lines and then erase what's to their right.
    let s = screen::<char>("0123456789\x1b[K\r\nab\x1b[J");
    check(&s, ["0123456789", "ab", "", ""], [2, 1]);
}
#[test]
fn wide_cells() {
    let s = screen::<char>("abcdefghi漢");
    check(&s, ["abcdefghi", "漢", "", ""], [2, 1]);
    // Overwriting, or erasing, half of one blanks the other half.
    let s = screen::<char>("漢字漢字\x1b[2Gx\x1b[5G\x1b[K");
    check(&s, [" x字", "", "", ""], [4, 0]);
    let s = screen::<char>("漢字漢字\x1b[2G\x1b[P");
    check(&s, [" 字漢字", "", "", ""], [1, 0]);
}
#[test]
#[cfg(feature = "grapheme")]
fn combining_marks() {
    use crate::GraphemeU8;
    let output = "e\u{301}漢\u{301}\r\n\u{301}012345678e\u{301}";
    let last = "012345678e\u{301}";
    check(&screen::<GraphemeU8<8>>(output), ["e\u{301}漢\u{301}", last, "", ""], [9, 1]);
    // They're left out if they don't fit.
    check(&screen::<GraphemeU8<3>>(output), ["e\u{301}漢", last, "", ""], [9, 1]);
    check(&screen::<char>(output), ["e漢", "012345678e", "", ""], [9, 1]);
}
#[test]
fn edits_and_region() {
    let mut s = screen::<char>("a\r\nb\r\nc\r\nd\x1b[2;3r\x1b[2;1H\x1b[L");
    check(&s, ["a", "", "b", "d"], [0, 1]);
    feed(&mut s, "\x1b[M\n\n");
    check(&s, ["a", "", "", "d"], [0, 2]);
    feed(&mut s, "\x1b[r\x1b[Hxyz\x1b[2G\x1b[2@\x1b[4hw\x1b[4l\x1b[3b");
    check(&s, ["xwwwwz", "", "", "d"], [5, 0]);
    feed(&mut s, "\x1b[2;4r\x1b[?6h\x1bMu\x1b[9;9H\x1b[?6l");
    check(&s, ["xwwwwz", "u", "", ""], [0, 0]);
}
#[test]
fn tabs() {
    let s = screen::<char>("a\tb\tc");
    check(&s, ["a       bc", "", "", ""], [9, 0]);
    let s = screen::<char>("\x1b[3g\x1b[4G\x1bH\r\ta\tb\x1b[2Zc");
    check(&s, ["c  a     b", "", "", ""], [1, 0]);
}
#[test]
fn styles() {
    let s = screen::<char>(
        "\x1b[1;4;31;48;5;200ma\x1b[22;38:2::1:2:3;4:0mb\x1b[38;2;4;5;6;7mc\x1b[mde",
    );
    let cell = |x| *s.grid().get_xy(x, 0).unwrap();
    assert_eq!(*cell(0).style(), TermStyle::BOLD | TermStyle::UNDERLINE);
    assert_eq!((cell(0).fg(), cell(0).bg()), (TermColor::indexed(1), TermColor::indexed(200)));
    assert_eq!((*cell(1).style(), cell(1).fg()), (TermStyle::new(), TermColor::rgb([1, 2, 3])));
    assert_eq!((*cell(2).style(), cell(2).fg()), (TermStyle::INVERSE, TermColor::rgb([4, 5, 6])));
    assert_eq!((*cell(3).style(), cell(3).bg()), (TermStyle::new(), TermColor::DEFAULT));
    // Erased cells keep the background color, and nothing else.
    let s = screen::<char>("\x1b[1;31;42m\x1b[K");
    let erased = TermScreenCell::BLANK.with_bg(TermColor::indexed(2));
    assert_eq!(*s.grid().get_xy(9, 0).unwrap(), erased);
}
#[test]
fn line_drawing() {
    let s = screen::<char>("\x1b(0lqk\x1b(Bq\x1b)0\x0Ex\x0Fx");
    check(&s, ["┌─┐q│x", "", "", ""], [6, 0]);
}
#[test]
fn alternate_screen() {
    let mut s = screen::<char>("main\x1b[?1049h\x1b[2;2Halt");
    check(&s, ["", " alt", "", ""], [4, 1]);
    assert!(s.modes().has_alt_screen());
    feed(&mut s, "\x1b[?1049l!");
    check(&s, ["main!", "", "", ""], [5, 0]);
    feed(&mut s, "\x1b[?1049h");
    check(&s, ["", "", "", ""], [5, 0]);
}
#[test]
fn changing_columns_clears() {
    let mut s = screen::<char>("a\r\nb\x1b[?3l");
    check(&s, ["a", "b", "", ""], [1, 1]);
    feed(&mut s, "\x1b[?40h\x1b[2;3r\x1b[2;2H\x1b[?3h");
    check(&s, ["", "", "", ""], [0, 0]);
    feed(&mut s, "\x1b[4;1Ha\n");
    check(&s, ["", "", "a", ""], [1, 3]); // the region is the whole screen
}
#[test]
fn replies() {
    let mut s = screen::<char>("ab\x1b[6n\x1b[5n\x1b[c\x1b[?25$p\x1b[?2027$p\x1b[4$p");
    let expected = b"\x1b[1;3R\x1b[0n\x1b[?62;22c\x1b[?25;1$y\x1b[?2027;0$y\x1b[4;2$y";
    assert_eq!(s.replies(), expected);
    s.clear_replies();
    for _ in 0..100 {
        feed(&mut s, "\x1b[6n");
    }
    assert_eq!(s.replies().len(), 126); // whole ones
}
#[test]
fn damage() {
    let mut s = screen::<char>("a");
    assert_eq!(s.take_damage(), 0..H);
    feed(&mut s, "\x1b[2;2H\x1b[31m");
    assert!(s.damage().is_empty());
    feed(&mut s, "b\r\nc");
    assert_eq!(s.take_damage(), 1..3);
    assert_eq!(*s.grid().view_rows(1..9).get_xy(1, 0).unwrap().value(), 'b');
}
#[test]
fn resizing() {
    let cells = [TermScreenCell::BLANK; 12 * 4];
    let mut s = TermScreen::new(cells, cells, ext!(8, 4)).unwrap();
    let mut parser = TermOutputParser::<0>::new();
    s.feed(&mut parser, "a漢字b\r\nc\r\nd\r\ne".as_bytes());
    let row = |s: &TermScreen<char, _>, y| {
        let mut row = ['.'; 12];
        for (c, cell) in row.iter_mut().zip(s.grid().row(y).unwrap()) {
            *c = *cell.value();
        }
        row
    };
    // The top lines go away to keep the cursor inside.
    s.resize(ext!(12, 3)).unwrap();
    assert_eq!((row(&s, 0)[..2] == ['c', ' '], s.cursor()), (true, pos!(1, 2)));
    s.feed(&mut parser, "\x1b[H漢字漢".as_bytes());
    // A wide cell that's cut in half is blanked.
    s.resize(ext!(3, 4)).unwrap();
    assert_eq!(row(&s, 0)[..4], ['漢', ' ', ' ', '.']);
    assert_eq!(row(&s, 2)[..4], ['e', ' ', ' ', '.']);
    assert_eq!(s.cursor(), pos!(2, 0));
    assert!(s.resize(ext!(12, 5)).is_err() && s.resize(ext!(0, 5)).is_err());
    assert_eq!(s.extent(), ext!(3, 4));
}

/* modes */

#[test]
fn modes_given_to_another_terminal() {
    let render = |from, to, expected: &[u8]| {
        let mut r = TermRenderer::from_buf([0; 128], 8, 1);
        assert_eq!(r.try_screen_modes(from, to).unwrap().buffered(), expected);
    };
    let s = screen::<char>("\x1b[?1h\x1b=\x1b[?2004;25l\x1b[?1002;1006h");
    render(Mode::DEFAULT, s.modes(), b"\x1b=\x1b[?1h\x1b[?1006h\x1b[?1002h");
    render(s.modes(), Mode::DEFAULT, b"\x1b>\x1b[?1l\x1b[?1006l\x1b[?1002l");
    render(s.modes(), s.modes(), b"");
    // Unsetting a mouse mode unsets them all, so the ones that stay are set again.
    let to = Mode::MOUSE;
    render(to | Mode::MOUSE_DRAG, to, b"\x1b[?1000l\x1b[?1002l\x1b[?1000h");
}

/* rendering */

/// What's rendered from a grid has to give the same grid when it's read back.
#[test]
fn rendered_colors_are_read_back() {
    const W: usize = 2 * 25; // each of the pairs, after the one of its row
    const H: usize = 5; // a row for each kind, as both foreground and background
    let kinds = [
        TermColor::DEFAULT,
        TermColor::indexed(1),
        TermColor::indexed(9),
        TermColor::indexed(214),
        TermColor::rgb([1, 20, 255]),
    ];
    let blank = [TermScreenCell::<char>::BLANK; W * H];
    let mut cells = blank;
    for (n, cell) in cells.iter_mut().enumerate() {
        let (row, col) = (n / W, n % W);
        let i = if col % 2 == 0 { row * 6 } else { col / 2 };
        let style = if i % 3 == 0 { TermStyle::BOLD } else { TermStyle::INVERSE };
        *cell = cell.with_colors(TermColors::new(kinds[i % 5], kinds[i / 5])).with_style(style);
    }
    let grid = TermGrid::new(cells, ext!(W, H)).unwrap();
    let mut render = TermRenderer::from_buf([0; W * H * 64], W as u16, H as u16);
    render.try_render_grid(&grid).unwrap();
    let mut screen = TermScreen::new(blank, blank, ext!(W, H)).unwrap();
    screen.feed(&mut TermOutputParser::<0>::new(), render.buffered());
    for (i, (a, b)) in grid.as_slice().iter().zip(screen.grid().as_slice()).enumerate() {
        assert_eq!((a.style(), a.colors()), (b.style(), b.colors()), "cell {i}");
    }
}
