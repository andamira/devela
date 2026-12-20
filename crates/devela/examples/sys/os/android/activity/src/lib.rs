//! A NativeActivity with a software surface and no application thread.

mod board;
mod grid;
mod ndk;

use grid::{Grid, Selection};

use core::{
    ffi::{CStr, c_int, c_void},
    ptr::null_mut,
};
use devela::{AndroidLog, AndroidWindow, DiagLevel};
use ndk::*;

fn log(message: &CStr) {
    AndroidLog::new(c"devela").write(DiagLevel::Info, message);
}

struct State {
    window: *mut c_void,
    queue: *mut c_void,
    grid: Grid,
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
        queue: null_mut(),
        grid: Grid::default(),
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
        if !state.queue.is_null() {
            AInputQueue_detachLooper(state.queue);
        }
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
        let Ok(()) = board::draw(frame, grid, state.selection.visible());
    });
    if result.is_err() {
        log(c"window frame failed");
    }
}

// The looper and lifecycle callbacks share the activity's main thread.
unsafe extern "C" fn attach(a: *mut Activity, q: *mut c_void) {
    unsafe {
        let data = (*a).instance;
        (*data.cast::<State>()).queue = q;
        AInputQueue_attachLooper(q, ALooper_forThread(), -1, drain, data);
    }
}

unsafe extern "C" fn detach(a: *mut Activity, q: *mut c_void) {
    unsafe { AInputQueue_detachLooper(q) };
    let state = unsafe { &mut *(*a).instance.cast::<State>() };
    state.queue = null_mut();
    state.selection.cancel();
}

unsafe extern "C" fn drain(_: c_int, _: c_int, data: *mut c_void) -> c_int {
    let state = unsafe { &mut *data.cast::<State>() };
    let q = state.queue;
    if q.is_null() {
        return 0;
    }
    let before = state.selection.visible();
    let mut event = null_mut();
    unsafe {
        while AInputQueue_getEvent(q, &mut event) >= 0 {
            if AInputQueue_preDispatchEvent(q, event) != 0 {
                continue;
            }
            let handled = !state.window.is_null()
                && AInputEvent_getType(event) == MOTION
                && AInputEvent_getSource(event) & TOUCHSCREEN == TOUCHSCREEN
                && touch(&mut state.selection, state.grid, event);
            AInputQueue_finishEvent(q, event, handled.into());
        }
        // Coalesce movement and skip frames while the finger stays on one square.
        if before != state.selection.visible() && !state.window.is_null() {
            let w = state.window;
            render(state, w);
        }
    }
    1
}

unsafe fn touch(selection: &mut Selection, grid: Grid, event: *const c_void) -> bool {
    let action = unsafe { AMotionEvent_getAction(event) } & 0xff;
    match action {
        // Ignore the rest of a multi-finger sequence until the next DOWN.
        CANCEL | POINTER_DOWN | POINTER_UP => selection.cancel(),
        DOWN | MOVE | UP => {
            let x = unsafe { AMotionEvent_getX(event, 0) };
            let y = unsafe { AMotionEvent_getY(event, 0) };
            match action {
                DOWN => selection.down(grid, x, y),
                MOVE => selection.drag(grid, x, y),
                _ => selection.up(grid, x, y),
            }
        }
        _ => return false,
    }
    true
}
