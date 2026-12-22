//
//! Shared drawing and picking geometry in window pixels.
//

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Grid {
    pub left: usize,
    pub top: usize,
    pub cell: usize,
}

impl Grid {
    pub fn new(w: usize, h: usize) -> Self {
        let cell = (w.min(h) / 10).max(1);
        let left = w.saturating_sub(9 * cell) / 2;
        let top = h.saturating_sub(9 * cell) / 2;
        Self { left, top, cell }
    }

    // Include the narrow visual gap at each tile's leading edges.
    fn pick(self, x: f32, y: f32) -> Option<u8> {
        let (u, v) = (x - self.left as f32, y - self.top as f32);
        let side = (9 * self.cell) as f32;
        if u >= 0. && v >= 0. && u < side && v < side {
            Some(((v as usize / self.cell) * 9 + u as usize / self.cell) as u8)
        } else {
            None
        }
    }
}

pub struct Selection {
    pub saved: u8,
    tracking: bool,
    preview: Option<u8>,
}

impl Selection {
    pub fn new(saved: u8) -> Self {
        Self {
            saved: if saved < 81 { saved } else { 40 },
            tracking: false,
            preview: None,
        }
    }

    pub fn visible(&self) -> u8 {
        self.preview.unwrap_or(self.saved)
    }

    pub fn cancel(&mut self) {
        self.tracking = false;
        self.preview = None;
    }

    pub fn down(&mut self, grid: Grid, x: f32, y: f32) {
        self.preview = grid.pick(x, y);
        self.tracking = self.preview.is_some();
    }

    pub fn drag(&mut self, grid: Grid, x: f32, y: f32) {
        if self.tracking {
            self.preview = grid.pick(x, y);
        }
    }

    pub fn up(&mut self, grid: Grid, x: f32, y: f32) {
        self.drag(grid, x, y);
        self.saved = self.visible();
        self.cancel();
    }
}

#[test]
fn corners_and_margins() {
    for g in [Grid::new(1080, 2400), Grid::new(2400, 1080)] {
        let (x, y) = (g.left as f32, g.top as f32);
        assert_eq!(g.pick(x - 0.5, y), None);
        assert_eq!(g.pick(x, y), Some(0));
        assert_eq!(g.pick(x + 971.5, y + 971.5), Some(80));
        assert_eq!(g.pick(x, y + 972.), None);
        for i in 0..81 {
            assert_eq!(
                g.pick(x + (i % 9 * 108 + 54) as f32, y + (i / 9 * 108 + 54) as f32),
                Some(i as u8)
            );
        }
    }
}

#[test]
fn only_release_inside_commits() {
    let g = Grid::new(100, 100);
    let mut s = Selection::new(255);
    s.down(g, 6., 6.);
    s.drag(g, 94., 94.);
    assert_eq!((s.visible(), s.saved), (80, 40));
    s.cancel();
    s.up(g, 6., 6.);
    assert_eq!(s.visible(), 40);
    s.down(g, 0., 0.);
    s.up(g, 6., 6.);
    assert_eq!(s.saved, 40);
    s.down(g, 6., 6.);
    s.up(g, 0., 0.);
    assert_eq!(s.saved, 40);
    s.down(g, 6., 6.);
    s.up(g, 94., 94.);
    assert_eq!(s.saved, 80);
}
