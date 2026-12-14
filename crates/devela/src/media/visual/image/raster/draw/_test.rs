use crate::{Coverage8, Extent2, IteratorFused, Position2, Slice, const_assert, ext, pos};
use crate::{RasterElement, RasterGrid};

mod line_iter {
    use super::*;
    use crate::RasterLineIter;

    const GRID: RasterGrid = RasterGrid::new(ext![8, 8]);
    const CONST_LINE: [RasterElement; 5] = {
        let mut iter = RasterLineIter::new(GRID, pos![1_i64, 1], pos![5_i64, 3]);
        let mut elements = [RasterElement::full(pos![0_u32, 0]); 5];
        let mut len = 0;
        while let Some(element) = iter.next() {
            if len == elements.len() {
                panic!("too many raster-line elements");
            }
            elements[len] = element;
            len += 1;
        }
        if len != elements.len() {
            panic!("too few raster-line elements");
        }
        elements
    };

    #[test]
    const fn construction_and_iteration_are_const() {
        const_assert!(Slice::<u32>::eq(&CONST_LINE[0].coord().dim, &[1, 1],));
        const_assert!(Slice::<u32>::eq(&CONST_LINE[1].coord().dim, &[2, 2],));
        const_assert!(Slice::<u32>::eq(&CONST_LINE[2].coord().dim, &[3, 2],));
        const_assert!(Slice::<u32>::eq(&CONST_LINE[3].coord().dim, &[4, 3],));
        const_assert!(Slice::<u32>::eq(&CONST_LINE[4].coord().dim, &[5, 3],));
        const_assert!(CONST_LINE[0].coverage().is_full());
        const_assert!(CONST_LINE[1].coverage().is_full());
        const_assert!(CONST_LINE[2].coverage().is_full());
        const_assert!(CONST_LINE[3].coverage().is_full());
        const_assert!(CONST_LINE[4].coverage().is_full());
    }
    #[test]
    fn accepts_positions_beyond_i32() {
        let grid = RasterGrid::new(Extent2::new([4, 4]));
        let mut line = RasterLineIter::new(
            grid,
            Position2::new([i32::MAX as i64 + 1, 0]),
            Position2::new([i32::MAX as i64 + 10, 0]),
        );
        assert_eq!(line.next(), None);
    }
    #[test]
    fn covers_every_octant() {
        let grid = RasterGrid::new(ext![11, 11]);
        let origin = [5_i64, 5_i64];
        // Caller traversal agrees with canonical positive-major traversal.
        const BASE_FORWARD: [[i64; 2]; 5] = [[0, 0], [1, 1], [2, 1], [3, 2], [4, 2]];
        // Caller traversal runs opposite the canonical direction.
        //
        // This is the canonical sequence traversed backward
        // and expressed relative to the caller's starting point.
        const BASE_BACKWARD: [[i64; 2]; 5] = [[0, 0], [1, 0], [2, 1], [3, 1], [4, 2]];
        for swap in [false, true] {
            for sign_x in [-1_i64, 1] {
                for sign_y in [-1_i64, 1] {
                    let transform = |coord: [i64; 2]| -> Position2<u32> {
                        let [x, y] = coord;
                        let [x, y] = if swap { [y, x] } else { [x, y] };
                        pos![(origin[0] + x * sign_x) as u32, (origin[1] + y * sign_y) as u32]
                    };
                    let end = transform([4, 2]);
                    let end_signed = pos![end.dim[0] as i64, end.dim[1] as i64];
                    // The delta of magnitude four is the major axis.
                    let major_sign = if swap { sign_y } else { sign_x };
                    let expected = if major_sign > 0 { BASE_FORWARD } else { BASE_BACKWARD };
                    let mut line =
                        RasterLineIter::new(grid, pos![origin[0], origin[1]], end_signed);
                    for relative in expected {
                        assert_eq!(
                            line.next().map(RasterElement::coord),
                            Some(transform(relative)),
                        );
                    }
                    assert_eq!(line.next(), None);
                }
            }
        }
    }
    #[test]
    fn reversing_endpoints_reverses_the_exact_sequence() {
        let grid = RasterGrid::new(ext![8, 8]);
        let mut forward = RasterLineIter::new(grid, pos![1, 1], pos![5, 3]);
        let mut backward = RasterLineIter::new(grid, pos![5, 3], pos![1, 1]);
        let expected_forward =
            [pos![1_u32, 1], pos![2_u32, 2], pos![3_u32, 2], pos![4_u32, 3], pos![5_u32, 3]];
        let expected_backward = [
            expected_forward[4],
            expected_forward[3],
            expected_forward[2],
            expected_forward[1],
            expected_forward[0],
        ];
        for expected in expected_forward {
            assert_eq!(forward.next().map(RasterElement::coord), Some(expected),);
        }
        for expected in expected_backward {
            assert_eq!(backward.next().map(RasterElement::coord), Some(expected),);
        }
        assert_eq!(forward.next(), None);
        assert_eq!(backward.next(), None);
    }
    #[test]
    fn clips_by_skipping_external_cells() {
        let grid = RasterGrid::new(ext![5, 4]);
        let mut line = RasterLineIter::new(grid, pos![-2, 1], pos![6, 1]);
        for x in 0..5 {
            let element = line.next().unwrap();
            assert_eq!(element.coord(), pos![x, 1]);
            assert_eq!(element.coverage(), Coverage8::FULL);
        }
        assert_eq!(line.next(), None);
    }
    #[test]
    fn clipped_reversal_is_exact() {
        let grid = RasterGrid::new(ext![5, 4]);
        let mut forward = RasterLineIter::new(grid, pos![-2, 1], pos![6, 1]);
        let mut backward = RasterLineIter::new(grid, pos![6, 1], pos![-2, 1]);
        for x in 0..5 {
            assert_eq!(forward.next().map(RasterElement::coord), Some(pos![x, 1]),);
            assert_eq!(backward.next().map(RasterElement::coord), Some(pos![4 - x, 1]),);
        }
        assert_eq!(forward.next(), None);
        assert_eq!(backward.next(), None);
    }
    #[test]
    fn coincident_endpoint_is_one_element() {
        let mut inside = RasterLineIter::new(GRID, pos![3, 4], pos![3, 4]);
        assert_eq!(inside.next(), Some(RasterElement::full(pos![3, 4])),);
        assert!(inside.is_finished());
        assert_eq!(inside.next(), None);
        let mut outside = RasterLineIter::new(GRID, pos![-1, 4], pos![-1, 4]);
        assert!(outside.is_finished());
        assert_eq!(outside.next(), None);
    }
    #[test]
    fn empty_and_trivially_disjoint_lines_finish_immediately() {
        let empty = RasterGrid::new(ext![0, u32::MAX]);
        let mut line = RasterLineIter::new(empty, pos![0, 0], pos![20, 20]);
        assert!(line.is_finished());
        assert_eq!(line.next(), None);
        let mut negative = RasterLineIter::new(GRID, pos![i64::MIN, 0], pos![i64::MIN + 1, 1]);
        assert!(negative.is_finished());
        assert_eq!(negative.next(), None);
    }
    #[test]
    fn iterator_contract() {
        fn assert_fused<I: IteratorFused>(_iter: I) {}
        let mut line = RasterLineIter::new(GRID, pos![1, 1], pos![5, 3]);
        assert_fused(line.clone());
        assert_eq!(line.size_hint(), (0, Some(5)));
        assert!(line.next().is_some());
        assert_eq!(line.size_hint(), (0, Some(4)));
        while line.next().is_some() {}
        assert!(line.is_finished());
        assert_eq!(line.size_hint(), (0, Some(0)));
        assert_eq!(line.next(), None);
        assert_eq!(line.next(), None);
    }
    #[test]
    fn lines_obey_structural_raster_invariants() {
        let grid = RasterGrid::new(ext![11, 11]);
        let origin = Position2::new([5_i64, 5]);
        let cases: [(Position2<i64>, Position2<i64>); 11] = [
            // Eight octants.
            (origin, Position2::new([9, 7])),
            (origin, Position2::new([7, 9])),
            (origin, Position2::new([3, 9])),
            (origin, Position2::new([1, 7])),
            (origin, Position2::new([1, 3])),
            (origin, Position2::new([3, 1])),
            (origin, Position2::new([7, 1])),
            (origin, Position2::new([9, 3])),
            // Axial and degenerate cases.
            (origin, Position2::new([10, 5])),
            (origin, Position2::new([5, 0])),
            (origin, origin),
        ];
        for (start, end) in cases {
            let dx = start.dim[0].abs_diff(end.dim[0]);
            let dy = start.dim[1].abs_diff(end.dim[1]);
            let major_axis = if dx >= dy { 0 } else { 1 };
            let major_delta = if dx >= dy { dx } else { dy };
            let expected_start = grid.checked_coord(start).unwrap();
            let expected_end = grid.checked_coord(end).unwrap();
            let mut line = RasterLineIter::new(grid, start, end);
            let mut previous: Option<Position2<u32>> = None;
            let mut count = 0;
            while let Some(element) = line.next() {
                let coord = element.coord();
                assert!(element.coverage().is_full());
                if count == 0 {
                    assert_eq!(coord, expected_start);
                }
                if let Some(previous) = previous {
                    let step_x = coord.dim[0].abs_diff(previous.dim[0]);
                    let step_y = coord.dim[1].abs_diff(previous.dim[1]);
                    // Every pair is adjacent and no coordinate is repeated.
                    assert!(step_x <= 1);
                    assert!(step_y <= 1);
                    assert_ne!(step_x + step_y, 0);
                    // Exactly one major-axis position is consumed per element.
                    assert_eq!(coord.dim[major_axis].abs_diff(previous.dim[major_axis]), 1,);
                }
                previous = Some(coord);
                count += 1;
            }
            assert_eq!(previous, Some(expected_end));
            assert_eq!(count, major_delta + 1);
            assert!(line.is_finished());
            assert_eq!(line.next(), None);
        }
    }
    #[test]
    fn clips_extreme_horizontal_line_to_grid_candidate_span() {
        let grid = RasterGrid::new(ext![5, 4]);
        let mut forward = RasterLineIter::new(grid, pos![i64::MIN, 1], pos![i64::MAX, 1]);
        assert_eq!(forward.size_hint(), (0, Some(5)));
        for x in 0..5 {
            assert_eq!(forward.next().map(RasterElement::coord), Some(pos![x, 1]),);
        }
        assert_eq!(forward.next(), None);
        let mut backward = RasterLineIter::new(grid, pos![i64::MAX, 1], pos![i64::MIN, 1]);
        assert_eq!(backward.size_hint(), (0, Some(5)));
        for x in (0..5).rev() {
            assert_eq!(backward.next().map(RasterElement::coord), Some(pos![x, 1]),);
        }
        assert_eq!(backward.next(), None);
    }
    #[test]
    fn clips_extreme_diagonal_without_losing_exact_state() {
        let grid = RasterGrid::new(ext![4, 4]);
        let mut line =
            RasterLineIter::new(grid, pos![i64::MIN, i64::MIN], pos![i64::MAX, i64::MAX]);
        assert_eq!(line.size_hint(), (0, Some(4)));
        for i in 0..4 {
            assert_eq!(line.next().map(RasterElement::coord), Some(pos![i, i]),);
        }
        assert_eq!(line.next(), None);
    }
}

mod triangle_iter {
    use super::*;
    use crate::RasterTriangleIter;

    /// Prepare the reference fill rule once per triangle.
    fn fill_rule(v: [[i64; 2]; 3]) -> impl Fn([i64; 2]) -> bool {
        let [a, mut b, mut c] = v.map(|q| q.map(i128::from));
        let cross = |o: [i128; 2], q: [i128; 2], s: [i128; 2]| {
            (q[0] - o[0]) * (s[1] - o[1]) - (q[1] - o[1]) * (s[0] - o[0])
        };
        let area = cross(a, b, c);
        if area < 0 {
            core::mem::swap(&mut b, &mut c);
        }
        let edges = [(a, b), (b, c), (c, a)].map(|(o, q)| {
            let inclusive = q[1] < o[1] || (q[1] == o[1] && q[0] > o[0]);
            (o, q, inclusive)
        });
        move |[x, y]| {
            let p = [i128::from(x), i128::from(y)];
            area != 0
                && edges.iter().all(|&(o, q, inclusive)| {
                    let e = cross(o, q, p);
                    e > 0 || (e == 0 && inclusive)
                })
        }
    }
    fn tri(grid: RasterGrid, v: [[i64; 2]; 3]) -> RasterTriangleIter {
        RasterTriangleIter::new(
            grid,
            Position2::new(v[0]),
            Position2::new(v[1]),
            Position2::new(v[2]),
        )
    }
    /// Adds one to every cell the triangle emits.
    fn stamp<const W: usize, const H: usize>(count: &mut [[u8; W]; H], v: [[i64; 2]; 3]) {
        let grid = RasterGrid::new(ext![W as u32, H as u32]);
        for element in tri(grid, v) {
            let [x, y] = element.coord().dim;
            count[y as usize][x as usize] += 1;
        }
    }
    /// Deterministic coordinates in `lo..hi`.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, lo: i64, hi: i64) -> i64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            lo + ((self.0 >> 33) % (hi - lo) as u64) as i64
        }
    }

    const GRID: RasterGrid = RasterGrid::new(ext![8, 8]);
    const CONST_TRIANGLE: [RasterElement; 9] = {
        let mut iter =
            RasterTriangleIter::new(GRID, pos![0_i64, 0], pos![4_i64, 0], pos![0_i64, 3]);
        let mut elements = [RasterElement::full(pos![0_u32, 0]); 9];
        let mut len = 0;
        while let Some(element) = iter.next() {
            if len == elements.len() {
                panic!("too many raster-triangle elements");
            }
            elements[len] = element;
            len += 1;
        }
        if len != elements.len() {
            panic!("too few raster-triangle elements");
        }
        elements
    };

    #[test]
    const fn construction_and_iteration_are_const() {
        // Rows of 4, 3 and 2 cells: the hypotenuse and the vertex (4, 0) are excluded.
        const_assert!(Slice::<u32>::eq(&CONST_TRIANGLE[0].coord().dim, &[0, 0]));
        const_assert!(Slice::<u32>::eq(&CONST_TRIANGLE[3].coord().dim, &[3, 0]));
        const_assert!(Slice::<u32>::eq(&CONST_TRIANGLE[4].coord().dim, &[0, 1]));
        const_assert!(Slice::<u32>::eq(&CONST_TRIANGLE[6].coord().dim, &[2, 1]));
        const_assert!(Slice::<u32>::eq(&CONST_TRIANGLE[7].coord().dim, &[0, 2]));
        const_assert!(Slice::<u32>::eq(&CONST_TRIANGLE[8].coord().dim, &[1, 2]));
        const_assert!(CONST_TRIANGLE[0].coverage().is_full());
        const_assert!(CONST_TRIANGLE[8].coverage().is_full());
    }
    #[test]
    fn split_rectangle_covers_its_half_open_region_once() {
        let mut count = [[0_u8; 8]; 6];
        stamp(&mut count, [[1, 1], [5, 1], [5, 4]]);
        stamp(&mut count, [[1, 1], [5, 4], [1, 4]]);
        for (y, row) in count.iter().enumerate() {
            for (x, &n) in row.iter().enumerate() {
                let inside = (1..5).contains(&x) && (1..4).contains(&y);
                assert_eq!(n, u8::from(inside), "cell ({x}, {y})");
            }
        }
    }
    #[test]
    fn windings_cover_the_same_cells_in_the_same_order() {
        let grid = RasterGrid::new(ext![12, 12]);
        let mut ccw = tri(grid, [[2, 1], [10, 5], [4, 11]]);
        let mut cw = tri(grid, [[2, 1], [4, 11], [10, 5]]);
        loop {
            let (a, b) = (ccw.next(), cw.next());
            assert_eq!(a, b);
            if a.is_none() {
                break;
            }
        }
    }
    #[test]
    fn degenerate_triangles_cover_nothing() {
        let grid = RasterGrid::new(ext![8, 8]);
        assert_eq!(tri(grid, [[0, 0], [2, 2], [5, 5]]).next(), None);
        assert_eq!(tri(grid, [[3, 3], [3, 3], [6, 1]]).next(), None);
        assert_eq!(tri(grid, [[4, 4], [4, 4], [4, 4]]).next(), None);
    }
    #[test]
    fn agrees_with_the_fill_rule_and_clips() {
        const W: usize = 12;
        const H: usize = 10;
        let grid = RasterGrid::new(ext![W as u32, H as u32]);
        let mut rng = Lcg(7);
        let cases = if cfg!(miri) { 16 } else { 2000 };
        for _ in 0..cases {
            let v = [0; 3].map(|_| [rng.next(-6, 18), rng.next(-6, 16)]);
            let mut count = [[0_u8; W]; H];
            let upper = tri(grid, v).size_hint().1.unwrap();
            let mut emitted = 0;
            for element in tri(grid, v) {
                let [x, y] = element.coord().dim;
                count[y as usize][x as usize] += 1;
                emitted += 1;
            }
            assert!(emitted <= upper);
            let covered = fill_rule(v);
            for (y, row) in count.iter().enumerate() {
                for (x, &n) in row.iter().enumerate() {
                    let expected = covered([x as i64, y as i64]);
                    assert_eq!(n, u8::from(expected), "{v:?} at ({x}, {y})");
                }
            }
        }
    }
    #[test]
    fn a_mesh_covers_each_cell_once() {
        // A 5×5-vertex grid with jittered vertices, each quad split along a diagonal
        // that alternates direction, as a terrain mesh would be.
        const W: usize = 24;
        const H: usize = 20;
        let mut rng = Lcg(42);
        let mut v = [[[0_i64; 2]; 5]; 5];
        for (j, row) in v.iter_mut().enumerate() {
            for (i, p) in row.iter_mut().enumerate() {
                *p = [2 + i as i64 * 5 + rng.next(-1, 2), 2 + j as i64 * 4 + rng.next(-1, 2)];
            }
        }
        let mut count = [[0_u8; W]; H];
        for j in 0..4 {
            for i in 0..4 {
                let (a, b, c, d) = (v[j][i], v[j][i + 1], v[j + 1][i + 1], v[j + 1][i]);
                if (i + j) % 2 == 0 {
                    stamp(&mut count, [a, b, c]);
                    stamp(&mut count, [a, c, d]);
                } else {
                    stamp(&mut count, [a, b, d]);
                    stamp(&mut count, [b, c, d]);
                }
            }
        }
        for (y, row) in count.iter().enumerate() {
            for (x, &n) in row.iter().enumerate() {
                assert!(n <= 1, "cell ({x}, {y}) covered {n} times");
                // Well inside the jittered border, every cell is covered.
                if (4..20).contains(&x) && (4..16).contains(&y) {
                    assert_eq!(n, 1, "cell ({x}, {y}) uncovered");
                }
            }
        }
    }
    #[test]
    fn runs_resume_where_elements_left_off() {
        let grid = RasterGrid::new(ext![16, 16]);
        let v = [[1, 2], [14, 4], [5, 13]];
        let mut cells = tri(grid, v);
        let mut runs = tri(grid, v);
        // Two single elements, then the rest of that row as a run.
        let first = runs.next().unwrap();
        let second = runs.next().unwrap();
        assert_eq!(cells.next(), Some(first));
        assert_eq!(cells.next(), Some(second));
        while let Some(run) = runs.next_run() {
            assert_eq!(run.h(), 1);
            assert!(run.w() > 0);
            for x in run.x()..run.x() + run.w() {
                assert_eq!(cells.next().map(RasterElement::coord), Some(pos![x, run.y()]));
            }
        }
        assert_eq!(cells.next(), None);
        assert!(runs.is_finished());
    }
    #[test]
    fn accepts_positions_beyond_i32() {
        let grid = RasterGrid::new(Extent2::new([4, 4]));
        let far = i32::MAX as i64 + 1;
        let mut outside = tri(grid, [[far, 0], [far + 9, 0], [far, 9]]);
        assert_eq!(outside.next(), None);
        // A huge triangle covering the whole grid.
        let big = 1_i64 << 40;
        let covering = tri(grid, [[-big, -big], [3 * big, -big], [-big, 3 * big]]);
        assert_eq!(covering.count(), 16);
    }
    #[test]
    fn rejects_vertices_beyond_the_range() {
        let grid = RasterGrid::new(Extent2::new([4, 4]));
        let huge = 1_i64 << 62;
        assert_eq!(tri(grid, [[-huge, -1], [3, -1], [0, 3]]).next(), None);
        assert!(tri(grid, [[-huge + 1, -1], [3, -1], [0, 3]]).next().is_some());
    }
    #[test]
    fn iterator_is_fused() {
        fn assert_fused<I: IteratorFused>(_: &I) {}
        let mut iter = tri(RasterGrid::new(ext![4, 4]), [[0, 0], [3, 0], [0, 3]]);
        assert_fused(&iter);
        while iter.next().is_some() {}
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next_run(), None);
    }
}
