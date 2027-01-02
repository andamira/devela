use crate::{AffineMap2, Point2};

const P: Point2<f32> = Point2::new([3.0, -2.0]);

#[test]
fn identity_translation_and_scaling() {
    assert_eq!(AffineMap2::IDENTITY.apply(P), P);
    assert_eq!(AffineMap2::translating(1.0, 2.0).apply(P).coords, [4.0, 0.0]);
    assert_eq!(AffineMap2::scaling(2.0, -1.0).apply(P).coords, [6.0, 2.0]);
}
#[test]
fn composition_applies_self_first() {
    const A: AffineMap2<f32> = AffineMap2::new([[2.0, 1.0], [0.0, 3.0]], [5.0, -1.0]);
    const B: AffineMap2<f32> = AffineMap2::new([[0.0, -1.0], [1.0, 0.5]], [2.0, 4.0]);
    const AB: AffineMap2<f32> = A.then(&B);
    assert_eq!(AB.apply(P), B.apply(A.apply(P)));
    assert_eq!(A.then(&AffineMap2::IDENTITY), A);
    assert_eq!(AffineMap2::IDENTITY.then(&A), A);
}
