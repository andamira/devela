//
//! Translate decoded host events without inventing physical key codes.
//

use super::TermCrossterm;
use ::crossterm::event::{
    Event, KeyCode as C, KeyEventKind as K, KeyModifiers as M, MouseButton as B,
    MouseEventKind as A,
};
use devela::{
    EventButton as Button, EventButtonState as State, EventButtons, EventKey, EventKind,
    EventMouse, EventWheel, EventWheelUnit, EventWindow, Key, KeyMods, KeyState, ext, is,
};

const fn mods(m: M) -> KeyMods {
    let mut out = KeyMods::new();
    is! { m.contains(M::SHIFT), out.set_shift() }
    is! { m.contains(M::CONTROL), out.set_control() }
    is! { m.contains(M::ALT), out.set_alt() }
    is! { m.intersects(M::SUPER.union(M::META)), out.set_super() }
    out
}
const fn button(b: B) -> Button {
    match b {
        B::Left => Button::Left,
        B::Right => Button::Right,
        B::Middle => Button::Middle,
    }
}
impl TermCrossterm {
    pub(super) fn translate(&mut self, e: Event) -> Option<EventKind> {
        Some(match e {
            Event::Resize(w, h) => {
                self.size = Some(Self::cell_size((w, h)));
                EventKind::Window(EventWindow::Resized(Some(ext![w as u32, h as u32])))
            }
            Event::FocusGained => EventKind::Window(EventWindow::FocusGained),
            Event::FocusLost => EventKind::Window(EventWindow::FocusLost),
            Event::Key(k) => {
                let mut m = mods(k.modifiers);
                let key = match k.code {
                    C::Char(c) => Key::Char(c),
                    C::Esc => Key::Escape,
                    C::F(i) => Key::Fn(i),
                    C::BackTab => {
                        m.set_shift();
                        Key::Tab
                    }
                    C::Backspace => Key::Backspace,
                    C::Enter => Key::Enter,
                    C::Left => Key::Left,
                    C::Right => Key::Right,
                    C::Up => Key::Up,
                    C::Down => Key::Down,
                    C::Home => Key::Home,
                    C::End => Key::End,
                    C::PageUp => Key::PageUp,
                    C::PageDown => Key::PageDown,
                    C::Tab => Key::Tab,
                    C::Delete => Key::Delete,
                    C::Insert => Key::Insert,
                    _ => return None,
                };
                let state = match k.kind {
                    K::Press => KeyState::Press,
                    K::Repeat => KeyState::Repeat,
                    K::Release => KeyState::Release,
                };
                EventKind::Key(EventKey::new(key, Key::Unknown, m, state))
            }
            Event::Mouse(e) => {
                let mode = self.mode.get();
                if !(mode.has_mouse() || mode.has_mouse_motion() || mode.has_mouse_drag()) {
                    return None;
                }
                let (x, y, m) = (i32::from(e.column), i32::from(e.row), mods(e.modifiers));
                let (b, s) = match e.kind {
                    A::Down(b) => (Some(button(b)), State::Pressed),
                    A::Up(b) => (Some(button(b)), State::Released),
                    A::Drag(b) if mode.has_mouse_motion() || mode.has_mouse_drag() => {
                        (Some(button(b)), State::Moved)
                    }
                    A::Moved if mode.has_mouse_motion() => (None, State::Moved),
                    A::Moved | A::Drag(_) => return None,
                    a => {
                        let (dx, dy) = match a {
                            A::ScrollUp => (0, -1),
                            A::ScrollDown => (0, 1),
                            A::ScrollLeft => (-1, 0),
                            A::ScrollRight => (1, 0),
                            _ => return None,
                        };
                        return Some(EventKind::Wheel(EventWheel::new(
                            dx,
                            dy,
                            EventWheelUnit::Step,
                            x,
                            y,
                            EventButtons::new(),
                            m,
                        )));
                    }
                };
                let buttons = match (s, b) {
                    (State::Pressed | State::Moved, Some(b)) => b.to_mask(),
                    _ => EventButtons::new(),
                };
                EventKind::Mouse(EventMouse::new(x, y, b, s, buttons, m))
            }
            #[allow(unreachable_patterns)]
            _ => return None,
        })
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use ::crossterm::event::{KeyEvent, MouseEvent};
    use devela::{Cell, Rc, RunWait, TermBackend, TermMode, TimeDeadline, VecDeque};

    fn host() -> TermCrossterm {
        TermCrossterm {
            size: None,
            mode: Rc::new(Cell::new(TermMode::raw().mouse())),
            caps: TermCrossterm::default_caps(),
            typed: VecDeque::new(),
        }
    }

    #[test]
    fn back_tab_and_release() {
        let mut t = host();
        let k = KeyEvent::new_with_kind(C::BackTab, M::CONTROL, K::Release);
        let e = t.translate(Event::Key(k)).unwrap();
        let k = e.some_key().unwrap();
        assert_eq!(k.semantic, Key::Tab);
        assert!(k.mods.has_shift() && k.mods.has_control());
        assert_eq!(k.state, KeyState::Release);
    }
    #[test]
    fn resize_updates_cache() {
        let mut t = host();
        assert!(t.translate(Event::Resize(93, 41)).unwrap().is_window());
        let s = t.size().unwrap();
        assert_eq!((s.cols, s.rows), (93, 41));
    }
    #[test]
    fn motion_is_opt_in() {
        let mut t = host();
        let mouse = |kind| Event::Mouse(MouseEvent { kind, column: 0, row: 1, modifiers: M::NONE });
        assert!(t.translate(mouse(A::Moved)).is_none());
        assert!(t.translate(mouse(A::Down(B::Left))).is_some());
        t.mode.set(TermMode::raw().mouse_motion());
        assert!(t.translate(mouse(A::Moved)).is_some());
    }
    #[test]
    fn due_before_read() {
        let mut t = host();
        let now = t.wait_now();
        assert!(t.wait_event_until(TimeDeadline::At(now)).unwrap().is_none());
    }
}
