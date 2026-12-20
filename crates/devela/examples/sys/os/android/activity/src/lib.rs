//! A NativeActivity with a software surface and no application thread.

mod board;
mod grid;
mod ndk;

use grid::{Grid, Selection};

use core::{
    ffi::{CStr, c_int, c_void},
    ptr::null_mut,
};
use devela::{
    AndroidInputQueue, AndroidLog, AndroidSurfaceUi, AndroidTouch, AndroidWindow, DiagLevel,
    EventButtonState, Fonts, UiDensity, UiDrawListView, UiTextCell,
};
use ndk::*;

fn log(message: &CStr) {
    AndroidLog::new(c"devela").write(DiagLevel::Info, message);
}

struct State {
    window: *mut c_void,
    queue: Option<AndroidInputQueue>,
    grid: Grid,
    draws: Vec<board::Draw>,
    selection: Selection,
}

// SAFETY: Android calls this entry with a live activity and writable callback table.
// All callbacks run on its main thread. No window or queue outlives its notification pair.
#[unsafe(no_mangle)]
unsafe extern "C" fn ANativeActivity_onCreate(a: *mut Activity, bytes: *mut c_void, len: usize) {
    log(c"activity create");
    let saved = if len == 1 && !bytes.is_null() { unsafe { *bytes.cast::<u8>() } } else { 40 };
    let state = State {
        window: null_mut(),
        queue: None,
        grid: Grid::default(),
        draws: Vec::with_capacity(2 * 81 + 1),
        selection: Selection::new(saved),
    };
    unsafe { (*a).instance = Box::into_raw(Box::new(state)).cast() };
    let cb = unsafe { &mut *(*a).callbacks };
    cb.start = Some(start);
    cb.resume = Some(resume);
    cb.save = Some(save);
    cb.pause = Some(pause);
    cb.stop = Some(stop);
    cb.destroy = Some(destroy);
    cb.created = Some(created);
    cb.resized = Some(draw);
    cb.redraw = Some(draw);
    cb.destroyed = Some(destroyed);
    cb.input_created = Some(attach);
    cb.input_destroyed = Some(detach);
}

extern "C" fn start(_: *mut Activity) {
    log(c"activity start");
}
extern "C" fn resume(_: *mut Activity) {
    log(c"activity resume");
}
unsafe extern "C" fn pause(a: *mut Activity) {
    log(c"activity pause");
    unsafe { (*(*a).instance.cast::<State>()).selection.cancel() };
}
extern "C" fn stop(_: *mut Activity) {
    log(c"activity stop");
}
unsafe extern "C" fn save(a: *mut Activity, size: *mut usize) -> *mut c_void {
    // Android frees the returned storage with free().
    unsafe {
        let p = malloc(1);
        *size = usize::from(!p.is_null());
        if !p.is_null() {
            p.cast::<u8>().write((*(*a).instance.cast::<State>()).selection.saved);
        }
        p
    }
}

unsafe extern "C" fn destroy(a: *mut Activity) {
    log(c"activity destroy");
    unsafe {
        let state = Box::from_raw((*a).instance.cast::<State>());
        (*a).instance = null_mut();
        drop(state);
    }
}
unsafe extern "C" fn destroyed(a: *mut Activity, _: *mut c_void) {
    log(c"window destroy");
    let state = unsafe { &mut *(*a).instance.cast::<State>() };
    state.window = null_mut();
    state.selection.cancel();
}

unsafe extern "C" fn created(a: *mut Activity, w: *mut c_void) {
    log(c"window create");
    unsafe { (*(*a).instance.cast::<State>()).window = w };
    // SAFETY: this callback begins the live window interval.
    let Some(mut window) = (unsafe { AndroidWindow::from_raw(w) }) else { return };
    if window.request_rgba8888().is_err() {
        log(c"window format request failed");
    }
    let state = unsafe { &mut *(*a).instance.cast::<State>() };
    paint(state, &mut window);
}

unsafe extern "C" fn draw(a: *mut Activity, w: *mut c_void) {
    let state = unsafe { &mut *(*a).instance.cast::<State>() };
    unsafe { render(state, w) };
}

unsafe fn render(state: &mut State, w: *mut c_void) {
    // SAFETY: the looper serializes draws and destruction clears the stored pointer.
    if let Some(mut window) = unsafe { AndroidWindow::from_raw(w) } {
        paint(state, &mut window);
    }
}

fn paint(state: &mut State, window: &mut AndroidWindow<'_>) {
    let result = window.with_surface_frame(board::PAGE, |frame| {
        let grid = Grid::new(frame.width() as usize, frame.height() as usize);
        if grid != state.grid {
            state.selection.cancel();
        }
        state.grid = grid;
        board::draw(&mut state.draws, state.selection.visible());
        let density = UiDensity::from_ratio(grid.cell as u32, board::CELL as u32).unwrap();
        AndroidSurfaceUi::new(density).at(grid.left as u32, grid.top as u32).render_with(
            &UiDrawListView::from_slice(&state.draws),
            frame,
            &UiTextCell::DEFAULT,
            &Fonts::TERMIVELA_8_16_BOLD,
            |&[r, g, b]| [r, g, b, 255],
        );
    });
    if result.is_err() {
        log(c"window frame failed");
    }
}

// The looper and lifecycle callbacks share the activity's main thread.
unsafe extern "C" fn attach(a: *mut Activity, q: *mut c_void) {
    // SAFETY: Android keeps q live until detach. The boxed state has a stable address.
    let data = unsafe { (*a).instance };
    let state = unsafe { &mut *data.cast::<State>() };
    state.queue = None;
    state.queue = unsafe { AndroidInputQueue::attach(q, drain, data) };
    if state.queue.is_none() {
        log(c"input queue attachment failed");
    }
}

unsafe extern "C" fn detach(a: *mut Activity, _: *mut c_void) {
    let state = unsafe { &mut *(*a).instance.cast::<State>() };
    state.queue = None;
    state.selection.cancel();
}

unsafe extern "C" fn drain(_: c_int, _: c_int, data: *mut c_void) -> c_int {
    // SAFETY: the registration is removed before the activity state is freed.
    let state = unsafe { &mut *data.cast::<State>() };
    let Some(queue) = state.queue.as_mut() else { return 0 };
    let before = state.selection.visible();
    let w = state.window;
    queue.drain_touch(|sample| {
        if w.is_null() {
            return false;
        }
        touch(&mut state.selection, state.grid, sample);
        true
    });
    if before != state.selection.visible() && !w.is_null() {
        unsafe { render(state, w) };
    }
    1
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
