use super::Sdl3Backend;
use ::sdl3::{
    event::{Event as E, WindowEvent as W},
    keyboard::{Keycode as K, Mod as M},
    mouse::MouseButton as B,
};
use devela::{
    EventButton as Button, EventButtonState as State, EventButtons, EventKey, EventKind,
    EventMouse, EventWheel, EventWheelUnit, EventWindow as Window, Key, KeyMods, KeyState, ext,
};

impl Sdl3Backend {
    pub(super) fn translate(&mut self, e: E) -> Option<EventKind> {
        Some(match e {
            E::Quit { .. } => EventKind::Window(Window::CloseRequested),
            E::Window { win_event, .. } => EventKind::Window(match win_event {
                W::CloseRequested => Window::CloseRequested,
                W::Exposed | W::PixelSizeChanged(..) => Window::RedrawRequested,
                W::Resized(w, h) if w >= 0 && h >= 0 => {
                    Window::Resized(Some(ext![w as u32, h as u32]))
                }
                W::FocusGained => Window::FocusGained,
                W::FocusLost => {
                    self.buttons = EventButtons::new();
                    self.mods = KeyMods::new();
                    Window::FocusLost
                }
                W::Shown => Window::Shown,
                W::Hidden => Window::Hidden,
                W::Minimized => Window::Minimized,
                W::Maximized => Window::Maximized,
                W::Restored => Window::Restored,
                W::MouseEnter => Window::Entered,
                W::MouseLeave => Window::Left,
                _ => return None,
            }),
            E::KeyDown { keycode, keymod, repeat, .. }
            | E::KeyUp { keycode, keymod, repeat, .. } => {
                let mut m = KeyMods::new();
                if keymod.intersects(M::LSHIFTMOD | M::RSHIFTMOD) {
                    m.set_shift();
                }
                if keymod.intersects(M::LCTRLMOD | M::RCTRLMOD) {
                    m.set_control();
                }
                if keymod.intersects(M::LALTMOD | M::RALTMOD) {
                    m.set_alt();
                }
                if keymod.intersects(M::LGUIMOD | M::RGUIMOD) {
                    m.set_super();
                }
                self.mods = m;
                let state = if matches!(e, E::KeyUp { .. }) {
                    KeyState::Release
                } else if repeat {
                    KeyState::Repeat
                } else {
                    KeyState::Press
                };
                EventKind::Key(EventKey::new(Self::key(keycode?), Key::Unknown, m, state))
            }
            E::MouseWheel {
                integer_x, integer_y, direction, mouse_x, mouse_y, ..
            } => {
                if integer_x == 0 && integer_y == 0 {
                    return None;
                }
                let (dx, dy) = match direction {
                    ::sdl3::mouse::MouseWheelDirection::Flipped => {
                        (integer_x.saturating_neg(), integer_y)
                    }
                    _ => (integer_x, integer_y.saturating_neg()),
                };
                EventKind::Wheel(EventWheel::new(
                    dx,
                    dy,
                    EventWheelUnit::Step,
                    mouse_x as i32,
                    mouse_y as i32,
                    self.buttons,
                    self.mods,
                ))
            }
            E::MouseMotion { x, y, mousestate, .. } => {
                self.buttons = EventButtons::new();
                for (held, mask) in [
                    (mousestate.left(), EventButtons::LEFT),
                    (mousestate.right(), EventButtons::RIGHT),
                    (mousestate.middle(), EventButtons::MIDDLE),
                    (mousestate.x1(), EventButtons::X1),
                    (mousestate.x2(), EventButtons::X2),
                ] {
                    if held {
                        self.buttons = self.buttons.with(mask);
                    }
                }
                EventKind::Mouse(EventMouse::new(
                    x as i32,
                    y as i32,
                    None,
                    State::Moved,
                    self.buttons,
                    self.mods,
                ))
            }
            E::MouseButtonDown { x, y, mouse_btn, .. }
            | E::MouseButtonUp { x, y, mouse_btn, .. } => {
                let b = match mouse_btn {
                    B::Left => Button::Left,
                    B::Middle => Button::Middle,
                    B::Right => Button::Right,
                    B::X1 => Button::X1,
                    B::X2 => Button::X2,
                    _ => return None,
                };
                let state = if matches!(e, E::MouseButtonDown { .. }) {
                    self.buttons = self.buttons.with(b.to_mask());
                    State::Pressed
                } else {
                    self.buttons.remove(b.to_mask());
                    State::Released
                };
                EventKind::Mouse(EventMouse::new(
                    x as i32,
                    y as i32,
                    Some(b),
                    state,
                    self.buttons,
                    self.mods,
                ))
            }
            _ => return None,
        })
    }

    fn key(k: K) -> Key {
        match k {
            K::Space => Key::Space,
            K::Escape => Key::Escape,
            K::Return => Key::Enter,
            K::Tab => Key::Tab,
            K::Backspace => Key::Backspace,
            K::Delete => Key::Delete,
            K::Insert => Key::Insert,
            K::Left => Key::Left,
            K::Right => Key::Right,
            K::Up => Key::Up,
            K::Down => Key::Down,
            K::Home => Key::Home,
            K::End => Key::End,
            K::PageUp => Key::PageUp,
            K::PageDown => Key::PageDown,
            _ if (K::F1 as u32..=K::F12 as u32).contains(&(k as u32)) => {
                Key::Fn((k as u32 - K::F1 as u32 + 1) as u8)
            }
            _ => {
                char::from_u32(k as u32).filter(|c| !c.is_control()).map_or(Key::Unknown, Key::Char)
            }
        }
    }
}

#[test]
fn sdl3_keys() {
    assert_eq!(Sdl3Backend::key(K::Escape), Key::Escape);
    assert_eq!(Sdl3Backend::key(K::F12), Key::Fn(12));
    assert_eq!(Sdl3Backend::key(K::A), Key::Char('a'));
}
