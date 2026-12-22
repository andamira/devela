//! A touch-controlled board on Android's main looper.

mod board;
mod grid;

use devela::{
    Android, AndroidActivity, AndroidActivityContext, AndroidLog, AndroidSurfaceUi, AndroidTouch,
    AndroidWindow,
};
use devela::{CStr, Duration, SystemInstant, c_void, is};
use devela::{DiagLevel, EventButtonState, Fonts, UiDensity, UiDrawListView, UiTextCell};
use grid::{Grid, Selection};

#[unsafe(no_mangle)]
unsafe extern "C" fn ANativeActivity_onCreate(a: *mut c_void, bytes: *mut c_void, len: usize) {
    // SAFETY: forward the NDK arguments once. Only devela drives the main looper callbacks.
    unsafe { Android::create_activity::<Board>(a, bytes, len) };
}

fn log(message: &CStr) {
    AndroidLog::new(c"devela").write(DiagLevel::Info, message);
}

struct Board {
    grid: Grid,
    draws: Vec<board::Draw>,
    selection: Selection,
    due: SystemInstant,
    pulse: bool,
}

impl AndroidActivity for Board {
    fn create(saved: &[u8]) -> Self {
        log(c"activity create");
        let selected = match saved {
            [cell] => *cell,
            _ => 40,
        };
        Self {
            grid: Grid::default(),
            draws: Vec::with_capacity(2 * 81 + 1),
            selection: Selection::new(selected),
            due: SystemInstant::now() + Duration::from_secs(1),
            pulse: false,
        }
    }

    fn create_with_context(saved: &[u8], context: &AndroidActivityContext<'_>) -> Self {
        is! { let Some(path) = context.internal_data_path(), log(path) }
        Self::create(saved)
    }

    fn start(&mut self) {
        log(c"activity start");
    }
    fn resume(&mut self) {
        log(c"activity resume");
        self.due = SystemInstant::now() + Duration::from_secs(1);
    }
    fn pause(&mut self) {
        log(c"activity pause");
    }
    fn stop(&mut self) {
        log(c"activity stop");
    }

    fn next_wake(&self) -> Option<Duration> {
        Some(self.due.saturating_duration_since(SystemInstant::now()))
    }

    fn wake(&mut self, _: &AndroidActivityContext<'_>) -> bool {
        self.pulse = !self.pulse;
        self.due = SystemInstant::now() + Duration::from_secs(1);
        log(c"activity wake");
        true
    }

    fn save(&mut self) -> &[u8] {
        core::slice::from_ref(&self.selection.saved)
    }

    fn draw(&mut self, window: &mut AndroidWindow<'_>) {
        let result = window.with_surface_frame(board::PAGE, |frame| {
            let grid = Grid::new(frame.width() as usize, frame.height() as usize);
            is! { grid != self.grid, self.selection.cancel() }
            self.grid = grid;
            board::draw(&mut self.draws, self.selection.visible(), self.pulse);
            let density = UiDensity::from_ratio(grid.cell as u32, board::CELL as u32).unwrap();
            AndroidSurfaceUi::new(density).at(grid.left as u32, grid.top as u32).render_with(
                &UiDrawListView::from_slice(&self.draws),
                frame,
                &UiTextCell::DEFAULT,
                &Fonts::TERMIVELA_8_16_BOLD,
                |&[r, g, b]| [r, g, b, 255],
            );
        });
        is! { result.is_err(), log(c"window frame failed") }
    }

    fn touch(&mut self, sample: AndroidTouch) -> bool {
        touch(&mut self.selection, self.grid, sample);
        true
    }
}

impl Drop for Board {
    fn drop(&mut self) {
        log(c"activity destroy");
    }
}

fn touch(selection: &mut Selection, grid: Grid, sample: AndroidTouch) {
    // The board accepts exactly one finger, even if the second one lifts first.
    let AndroidTouch::Pointer { event, count: 1 } = sample else {
        selection.cancel();
        return;
    };
    let (x, y) = (event.x as f32, event.y as f32);
    match event.state {
        EventButtonState::Pressed => selection.down(grid, x, y),
        EventButtonState::Moved => selection.drag(grid, x, y),
        EventButtonState::Released => selection.up(grid, x, y),
    }
}
