use crate::{Extent2, PathCommand, PathSink, Point2, RasterGrid, RasterPathFill};

const W: usize = 16;
const H: usize = 12;

const fn grid(w: u32, h: u32) -> RasterGrid {
    RasterGrid::new(Extent2::new([w, h]))
}
const fn p(x: f32, y: f32) -> Point2<f32> {
    Point2::new([x, y])
}
/// Renders the path drawn by `draw` into a `W × H` image.
fn render(draw: impl FnOnce(&mut RasterPathFill)) -> [u8; W * H] {
    let mut cells = [f32::NAN; (W + 1) * H];
    let mut fill = RasterPathFill::new(grid(W as u32, H as u32), &mut cells).unwrap();
    draw(&mut fill);
    let mut image = [0; W * H];
    for element in fill.elements() {
        let [x, y] = element.coord().dim;
        image[y as usize * W + x as usize] = element.coverage().get();
    }
    image
}
fn polygon(fill: &mut RasterPathFill, points: &[(f32, f32)]) {
    fill.move_to(p(points[0].0, points[0].1));
    for &(x, y) in &points[1..] {
        fill.line_to(p(x, y));
    }
}
fn rect(fill: &mut RasterPathFill, x0: f32, y0: f32, x1: f32, y1: f32) {
    polygon(fill, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
}
fn at(image: &[u8], x: usize, y: usize) -> u8 {
    image[y * W + x]
}
/// The covered area, in cells.
fn area(image: &[u8]) -> f32 {
    image.iter().map(|&v| v as f32 / 255.0).sum()
}

#[test]
fn buffer_and_grid_limits() {
    let mut cells = [0.0; 9];
    assert_eq!(RasterPathFill::cells_len(grid(4, 2)), Some(10));
    assert!(RasterPathFill::new(grid(4, 2), &mut cells).is_none());
    assert!(RasterPathFill::new(grid(2, 3), &mut cells).is_some());
    assert_eq!(RasterPathFill::cells_len(grid(RasterPathFill::MAX_EXTENT + 1, 1)), None);
    for empty in [grid(0, 0), grid(0, 5), grid(5, 0)] {
        let mut fill = RasterPathFill::new(empty, &mut cells).unwrap();
        rect(&mut fill, -1.0, -1.0, 9.0, 9.0);
        assert_eq!(fill.elements().next(), None);
    }
}
#[test]
fn fills_at_compile_time() {
    const COVERAGE: u8 = {
        let mut cells = [0.0; 4];
        let Some(mut fill) = RasterPathFill::new(grid(1, 2), &mut cells) else {
            panic!()
        };
        fill.line_to(p(1.0, 0.0));
        fill.line_to(p(0.0, 2.0));
        let Some(element) = fill.elements().next() else { panic!() };
        element.coverage().get()
    };
    assert_eq!(COVERAGE, 191); // three quarters of the top cell
}
#[test]
fn aligned_and_half_cell_rectangles() {
    let image = render(|f| rect(f, 2.0, 1.0, 6.0, 4.0));
    assert_eq!(area(&image), 12.0);
    assert_eq!((at(&image, 2, 1), at(&image, 5, 3), at(&image, 6, 3)), (255, 255, 0));

    let image = render(|f| rect(f, 2.5, 1.5, 6.5, 4.5));
    assert_eq!((at(&image, 2, 1), at(&image, 6, 4)), (64, 64));
    assert_eq!((at(&image, 3, 1), at(&image, 2, 2), at(&image, 6, 2)), (128, 128, 128));
    assert_eq!(at(&image, 4, 3), 255);
}
#[test]
fn a_thin_sliver_keeps_its_area() {
    let image = render(|f| rect(f, 3.25, 0.0, 3.75, 4.0));
    for y in 0..4 {
        assert_eq!((at(&image, 3, y), at(&image, 4, y)), (128, 0));
    }
}
#[test]
fn either_winding_fills_the_same() {
    let a = render(|f| polygon(f, &[(1.0, 1.0), (14.0, 3.0), (5.0, 11.0)]));
    let b = render(|f| polygon(f, &[(1.0, 1.0), (5.0, 11.0), (14.0, 3.0)]));
    assert_eq!(a, b);
    // the triangle's area: |13·10 - 4·2| / 2
    assert!((area(&a) - 61.0).abs() < 0.1, "{}", area(&a));
}
#[test]
fn non_zero_winding_makes_holes() {
    let hole = render(|f| {
        rect(f, 1.0, 1.0, 10.0, 10.0);
        polygon(f, &[(3.0, 3.0), (3.0, 8.0), (8.0, 8.0), (8.0, 3.0)]);
    });
    assert_eq!((at(&hole, 2, 2), at(&hole, 5, 5)), (255, 0));
    let nested = render(|f| {
        rect(f, 1.0, 1.0, 10.0, 10.0);
        rect(f, 3.0, 3.0, 8.0, 8.0);
    });
    assert_eq!((at(&nested, 2, 2), at(&nested, 5, 5)), (255, 255));
}
#[test]
fn clips_on_every_side() {
    let all = render(|f| rect(f, -5.0, -5.0, 100.0, 100.0));
    assert!(all.iter().all(|&v| v == 255));
    for (x0, y0, x1, y1) in [(-9.0, 0.0, -1.0, 9.0), (20.0, 0.0, 30.0, 9.0), (0.0, -9.0, 9.0, -1.0)]
    {
        assert_eq!(render(|f| rect(f, x0, y0, x1, y1)), [0; W * H]);
    }
    let edge = render(|f| rect(f, -5.0, 2.0, 1.5, 3.0));
    assert_eq!((at(&edge, 0, 2), at(&edge, 1, 2), at(&edge, 2, 2)), (255, 128, 0));
}
#[test]
fn a_clipped_path_matches_a_window_of_a_whole_one() {
    let shape = [(1.3, 0.7), (14.9, 2.2), (9.4, 11.6), (7.1, 4.3), (0.2, 9.8)];
    let whole = render(|f| polygon(f, &shape));
    // shift the shape so that each side in turn leaves the grid
    for (dx, dy) in [(-6, 0), (7, 0), (0, -5), (0, 4), (-9, -6)] {
        let moved = shape.map(|(x, y)| (x + dx as f32, y + dy as f32));
        let window = render(|f| polygon(f, &moved));
        for y in 0..H {
            for x in 0..W {
                let (sx, sy) = (x as i32 - dx, y as i32 - dy);
                if (0..W as i32).contains(&sx) && (0..H as i32).contains(&sy) {
                    let expected = at(&whole, sx as usize, sy as usize);
                    assert!(at(&window, x, y).abs_diff(expected) <= 1, "{dx},{dy}: {x},{y}");
                }
            }
        }
    }
}
#[test]
fn contours_close_by_themselves() {
    let open = render(|f| {
        polygon(f, &[(1.0, 1.0), (6.0, 1.0), (6.0, 6.0)]);
        polygon(f, &[(8.0, 1.0), (13.0, 1.0), (13.0, 6.0)]);
    });
    let closed = render(|f| {
        polygon(f, &[(1.0, 1.0), (6.0, 1.0), (6.0, 6.0), (1.0, 1.0)]);
        f.close();
        polygon(f, &[(8.0, 1.0), (13.0, 1.0), (13.0, 6.0), (8.0, 1.0)]);
        f.close();
    });
    assert_eq!(open, closed);
}
#[test]
fn ignores_what_is_not_finite() {
    let clean = render(|f| rect(f, 1.0, 1.0, 6.0, 6.0));
    let dirty = render(|f| {
        f.move_to(p(1.0, 1.0));
        f.move_to(p(f32::NAN, 0.0));
        f.line_to(p(6.0, 1.0));
        f.line_to(p(f32::INFINITY, 2.0));
        f.quad_to(p(f32::NAN, 2.0), p(3.0, 3.0));
        f.cubic_to(p(0.0, 0.0), p(0.0, f32::NEG_INFINITY), p(3.0, 3.0));
        f.line_to(p(6.0, 6.0));
        f.line_to(p(1.0, 6.0));
    });
    assert_eq!(clean, dirty);
    // huge but finite coordinates must not panic
    let _ = render(|f| {
        polygon(f, &[(-f32::MAX, -f32::MAX), (f32::MAX, 3.0), (-f32::MAX, f32::MAX)]);
        // this curve takes the most lines there can be, too many for miri
        if !cfg!(miri) {
            f.quad_to(p(1e30, -1e30), p(2.0, 2.0));
        }
    });
}
#[test]
fn reading_twice_and_clearing() {
    let mut cells = [0.0; (W + 1) * H];
    let mut fill = RasterPathFill::new(grid(W as u32, H as u32), &mut cells).unwrap();
    rect(&mut fill, 0.0, 0.0, 2.0, 2.0);
    assert_eq!(fill.elements().count(), 4);
    assert_eq!(fill.elements().count(), 4);
    fill.clear();
    assert_eq!(fill.elements().count(), 0);
}
#[test]
fn curves_enclose_their_area() {
    // a quadratic covers two thirds of its control triangle
    let quad = render(|f| {
        f.move_to(p(1.0, 1.0));
        f.quad_to(p(8.0, 15.0), p(15.0, 1.0));
    });
    assert!((area(&quad) - 14.0 * 14.0 / 3.0).abs() < 1.0, "{}", area(&quad));
    // a circle of radius 5, as four cubics
    let circle = render(|f| {
        // chords cut inside a convex curve, by up to the tolerance all around
        const K: f32 = 5.0 * 0.552_284_8;
        f.move_to(p(13.0, 6.0));
        f.cubic_to(p(13.0, 6.0 + K), p(8.0 + K, 11.0), p(8.0, 11.0));
        f.cubic_to(p(8.0 - K, 11.0), p(3.0, 6.0 + K), p(3.0, 6.0));
        f.cubic_to(p(3.0, 6.0 - K), p(8.0 - K, 1.0), p(8.0, 1.0));
        f.cubic_to(p(8.0 + K, 1.0), p(13.0, 6.0 - K), p(13.0, 6.0));
    });
    let (exact, perimeter) = (core::f32::consts::PI * 25.0, core::f32::consts::PI * 10.0);
    let lost = exact - area(&circle);
    assert!(lost > -0.1 && lost < perimeter * RasterPathFill::TOLERANCE, "{lost}");
}
#[test]
fn commands_draw_like_the_methods() {
    use PathCommand as C;
    let commands = [
        C::MoveTo(p(1.0, 1.0)),
        C::LineTo(p(9.0, 1.0)),
        C::QuadTo(p(14.0, 5.0), p(9.0, 9.0)),
        C::CubicTo(p(7.0, 12.0), p(3.0, 6.0), p(1.0, 9.0)),
        C::Close,
    ];
    let by_methods = render(|fill| {
        fill.move_to(p(1.0, 1.0));
        fill.line_to(p(9.0, 1.0));
        fill.quad_to(p(14.0, 5.0), p(9.0, 9.0));
        fill.cubic_to(p(7.0, 12.0), p(3.0, 6.0), p(1.0, 9.0));
        fill.close();
    });
    let by_command = render(|fill| commands.iter().for_each(|&c| fill.command(c)));
    let by_trait = render(|fill| {
        fn draw(sink: &mut impl PathSink<f32>, commands: &[PathCommand<f32>]) {
            commands.iter().for_each(|&c| sink.command(c));
        }
        draw(fill, &commands);
    });
    assert_eq!(by_methods, by_command);
    assert_eq!(by_methods, by_trait);
}
