use crate::{AffineMap2, Bezier, BezierCubic, BezierQuad, Point2};

const fn p(x: f32, y: f32) -> Point2<f32> {
    Point2::new([x, y])
}
const QUAD: BezierQuad<f32, 2> = Bezier::new([p(0.0, 0.0), p(50.0, 100.0), p(100.0, 0.0)]);
const CUBIC: BezierCubic<f32, 2> =
    Bezier::new([p(0.0, 0.0), p(0.0, 90.0), p(100.0, -40.0), p(80.0, 60.0)]);

fn close(a: Point2<f32>, b: Point2<f32>) -> bool {
    (a.x() - b.x()).abs() < 1e-3 && (a.y() - b.y()).abs() < 1e-3
}
/// The distance from `q` to the segment from `a` to `b`, squared.
fn distance_squared(q: Point2<f32>, a: Point2<f32>, b: Point2<f32>) -> f32 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((q.x() - a.x()) * dx + (q.y() - a.y()) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (x, y) = (a.x() + t * dx - q.x(), a.y() + t * dy - q.y());
    x * x + y * y
}
/// Checks that every chord stays within `tolerance` of its part of the curve.
fn assert_within<const N: usize>(curve: Bezier<f32, 2, N>, tolerance: f32) {
    let n = curve.segments(tolerance);
    for i in 0..n {
        let (from, to) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (a, b) = (curve.point_at(from), curve.point_at(to));
        for j in 1..16 {
            let q = curve.point_at(from + (to - from) * j as f32 / 16.0);
            assert!(distance_squared(q, a, b) <= tolerance * tolerance * 1.001);
        }
    }
}

#[test]
fn ends_and_middle() {
    assert_eq!(QUAD.point_at(0.0), p(0.0, 0.0));
    assert_eq!(QUAD.point_at(1.0), p(100.0, 0.0));
    assert_eq!(QUAD.point_at(0.5), p(50.0, 50.0));
    assert_eq!(CUBIC.point_at(1.0), p(80.0, 60.0));
    assert_eq!(Bezier::new([p(1.0, 2.0)]).point_at(0.7), p(1.0, 2.0));
}
#[test]
fn split_traces_the_same_curve() {
    let (before, after) = CUBIC.split_at(0.3);
    for i in 0..=10 {
        let s = i as f32 / 10.0;
        assert!(close(before.point_at(s), CUBIC.point_at(0.3 * s)));
        assert!(close(after.point_at(s), CUBIC.point_at(0.3 + 0.7 * s)));
    }
}
#[test]
fn segments_keep_within_tolerance() {
    for tolerance in [4.0, 1.0, 0.1, 0.01] {
        assert_within(QUAD, tolerance);
        assert_within(CUBIC, tolerance);
    }
}
#[test]
fn segments_bounds() {
    const LINE: Bezier<f32, 2, 2> = Bezier::new([p(0.0, 0.0), p(1e9, 5.0)]);
    const STRAIGHT: BezierQuad<f32, 2> = Bezier::new([p(0.0, 0.0), p(5.0, 5.0), p(10.0, 10.0)]);
    const HUGE: BezierQuad<f32, 2> = Bezier::new([p(0.0, 0.0), p(1e30, 1e30), p(0.0, 0.0)]);
    const N: u32 = QUAD.segments(0.1);
    assert_eq!(LINE.segments(0.1), 1);
    assert_eq!(STRAIGHT.segments(0.1), 1);
    assert_eq!(STRAIGHT.segments(0.0), 1);
    assert_eq!(HUGE.segments(0.1), 65_536);
    assert_eq!(QUAD.segments(0.0), 65_536);
    // ⌈√(2 · 200 / (8 · 0.1))⌉
    assert_eq!(N, 23);
}
#[test]
fn mapping_the_points_maps_the_curve() {
    let map = AffineMap2::new([[0.5, -2.0], [1.0, 0.25]], [7.0, -3.0]);
    let mapped = CUBIC.mapped(&map);
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        assert!(close(mapped.point_at(t), map.apply(CUBIC.point_at(t))));
    }
}
