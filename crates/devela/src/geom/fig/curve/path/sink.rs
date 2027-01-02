//
//! Defines [`PathSink`].
//

use crate::{PathCommand, Point2};

#[doc = crate::_tags!(geom)]
/// Something that receives a 2-dimensional path, one step at a time.
#[doc = crate::_doc_meta!{location("geom/fig/curve", trait PathSink)}]
/// It lets whatever produces outlines, like a font, draw into whatever consumes
/// them, like a rasterizer, without storing the path in between.
///
/// # Examples
/// ```
/// use devela::{PathCommand, PathSink, Point2};
///
/// /// Counts the curves of a path.
/// struct Curves(usize);
///
/// impl PathSink<f32> for Curves {
///     fn move_to(&mut self, _: Point2<f32>) {}
///     fn line_to(&mut self, _: Point2<f32>) {}
///     fn quad_to(&mut self, _: Point2<f32>, _: Point2<f32>) {
///         self.0 += 1;
///     }
///     fn cubic_to(&mut self, _: Point2<f32>, _: Point2<f32>, _: Point2<f32>) {
///         self.0 += 1;
///     }
///     fn close(&mut self) {}
/// }
///
/// let mut curves = Curves(0);
/// let end = Point2::new([2.0, 0.0]);
/// curves.command(PathCommand::QuadTo(Point2::new([1.0, 1.0]), end));
/// assert_eq!(curves.0, 1);
/// ```
pub trait PathSink<T> {
    /// Starts a new contour at `point`.
    fn move_to(&mut self, point: Point2<T>);
    /// Adds a straight line to `end`.
    fn line_to(&mut self, end: Point2<T>);
    /// Adds a quadratic Bézier curve to `end`, pulled towards `control`.
    fn quad_to(&mut self, control: Point2<T>, end: Point2<T>);
    /// Adds a cubic Bézier curve to `end`, with the two control points
    /// `control1` and `control2`.
    fn cubic_to(&mut self, control1: Point2<T>, control2: Point2<T>, end: Point2<T>);
    /// Closes the current contour with a straight line back to its start.
    fn close(&mut self);

    /// Takes one `command`, calling the method that matches it.
    fn command(&mut self, command: PathCommand<T>) {
        match command {
            PathCommand::MoveTo(point) => self.move_to(point),
            PathCommand::LineTo(end) => self.line_to(end),
            PathCommand::QuadTo(control, end) => self.quad_to(control, end),
            PathCommand::CubicTo(control1, control2, end) => {
                self.cubic_to(control1, control2, end);
            }
            PathCommand::Close => self.close(),
        }
    }
}
