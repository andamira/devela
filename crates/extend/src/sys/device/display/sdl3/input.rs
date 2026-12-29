use super::Sdl3Backend;
use ::sdl3::{
    event::{Event as E, WindowEvent as W},
    keyboard::{Keycode as K, Mod as M, Scancode as S},
    mouse::MouseButton as B,
};
use devela::{
    EventButton as Button, EventButtonState as State, EventButtons, EventKey, EventKind,
    EventMouse, EventWheel, EventWheelUnit, EventWindow as Window, Key, KeyMod, KeyMods, KeyPad,
    KeyState, ext,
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
            E::KeyDown { keycode, scancode, keymod, repeat, .. }
            | E::KeyUp { keycode, scancode, keymod, repeat, .. } => {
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
                let physical = scancode.map_or(Key::Unknown, Self::physical_key);
                let semantic = match keycode.map_or(Key::Unknown, Self::key) {
                    // The event has the character without the modifiers.
                    Key::Char(c) => Key::Char(Self::typed_char(scancode, keymod).unwrap_or(c)),
                    Key::Unknown if !matches!(physical, Key::Scancode(_)) => physical,
                    key => key,
                };
                EventKind::Key(EventKey::new(semantic, physical, m, state))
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

    /// Returns the character that a key gives with its modifiers, except Control.
    fn typed_char(scancode: Option<S>, keymod: M) -> Option<char> {
        use ::sdl3::sys::{
            keyboard::SDL_GetKeyFromScancode,
            keycode::{SDL_Keymod, SDLK_SCANCODE_MASK},
            scancode::SDL_Scancode,
        };
        let (scancode, keymod) = (SDL_Scancode(scancode? as i32), SDL_Keymod(keymod.bits()));
        // The safe version only returns the keys that it knows, without most symbols.
        // SAFETY: it only takes plain values, and it's called on the main thread.
        let code = unsafe { SDL_GetKeyFromScancode(scancode, keymod, false) }.0;
        let c = (code & SDLK_SCANCODE_MASK.0 == 0).then(|| char::from_u32(code)).flatten()?;
        (!c.is_control()).then_some(c)
    }

    /// Returns the key in a position of the keyboard, whatever it has written.
    #[rustfmt::skip]
    fn physical_key(s: S) -> Key {
        match s {
            S::A => Key::A, S::B => Key::B, S::C => Key::C, S::D => Key::D, S::E => Key::E,
            S::F => Key::F, S::G => Key::G, S::H => Key::H, S::I => Key::I, S::J => Key::J,
            S::K => Key::K, S::L => Key::L, S::M => Key::M, S::N => Key::N, S::O => Key::O,
            S::P => Key::P, S::Q => Key::Q, S::R => Key::R, S::S => Key::S, S::T => Key::T,
            S::U => Key::U, S::V => Key::V, S::W => Key::W, S::X => Key::X, S::Y => Key::Y,
            S::Z => Key::Z,
            S::_1 => Key::Digit1, S::_2 => Key::Digit2, S::_3 => Key::Digit3,
            S::_4 => Key::Digit4, S::_5 => Key::Digit5, S::_6 => Key::Digit6,
            S::_7 => Key::Digit7, S::_8 => Key::Digit8, S::_9 => Key::Digit9,
            S::_0 => Key::Digit0,
            S::Return => Key::Enter, S::Escape => Key::Escape,
            S::Backspace => Key::Backspace, S::Tab => Key::Tab, S::Space => Key::Space,
            S::Minus => Key::Minus, S::Equals => Key::Equal,
            S::LeftBracket => Key::BracketLeft, S::RightBracket => Key::BracketRight,
            S::Backslash | S::NonUsHash => Key::Backslash,
            S::NonUsBackslash => Key::IntlBackslash,
            S::Semicolon => Key::Semicolon, S::Apostrophe => Key::Quote,
            S::Grave => Key::Backquote, S::Comma => Key::Comma, S::Period => Key::Dot,
            S::Slash => Key::Slash,
            S::CapsLock => Key::CapsLock, S::ScrollLock => Key::ScrollLock,
            S::NumLockClear => Key::NumLock, S::PrintScreen => Key::PrintScreen,
            S::Pause => Key::Pause, S::Application => Key::Menu,
            S::Insert => Key::Insert, S::Delete => Key::Delete,
            S::Home => Key::Home, S::End => Key::End,
            S::PageUp => Key::PageUp, S::PageDown => Key::PageDown,
            S::Left => Key::Left, S::Right => Key::Right, S::Up => Key::Up, S::Down => Key::Down,
            S::Kp0 => Key::Pad(KeyPad::Num0), S::Kp1 => Key::Pad(KeyPad::Num1),
            S::Kp2 => Key::Pad(KeyPad::Num2), S::Kp3 => Key::Pad(KeyPad::Num3),
            S::Kp4 => Key::Pad(KeyPad::Num4), S::Kp5 => Key::Pad(KeyPad::Num5),
            S::Kp6 => Key::Pad(KeyPad::Num6), S::Kp7 => Key::Pad(KeyPad::Num7),
            S::Kp8 => Key::Pad(KeyPad::Num8), S::Kp9 => Key::Pad(KeyPad::Num9),
            S::KpDivide => Key::Pad(KeyPad::Divide), S::KpMultiply => Key::Pad(KeyPad::Multiply),
            S::KpMinus => Key::Pad(KeyPad::Subtract), S::KpPlus => Key::Pad(KeyPad::Add),
            S::KpEnter => Key::Pad(KeyPad::Enter), S::KpPeriod => Key::Pad(KeyPad::Decimal),
            S::KpEquals => Key::Pad(KeyPad::Equal), S::KpComma => Key::Pad(KeyPad::Comma),
            S::LShift => Key::Mod(KeyMod::LeftShift), S::RShift => Key::Mod(KeyMod::RightShift),
            S::LCtrl => Key::Mod(KeyMod::LeftControl), S::RCtrl => Key::Mod(KeyMod::RightControl),
            S::LAlt => Key::Mod(KeyMod::LeftAlt), S::RAlt => Key::Mod(KeyMod::RightAlt),
            S::LGui => Key::Mod(KeyMod::LeftSuper), S::RGui => Key::Mod(KeyMod::RightSuper),
            S::Mode => Key::Mod(KeyMod::AltGr),
            _ if (S::F1 as i32..=S::F12 as i32).contains(&(s as i32)) => {
                Key::Fn((s as i32 - S::F1 as i32 + 1) as u8)
            }
            _ => Key::Scancode(s as i32 as u16),
        }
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
    assert_eq!(Sdl3Backend::key(K::LShift), Key::Unknown);
    for (scancode, key) in [
        (S::Z, Key::Z),
        (S::_0, Key::Digit0),
        (S::F12, Key::Fn(12)),
        (S::Kp5, Key::Pad(KeyPad::Num5)),
        (S::RCtrl, Key::Mod(KeyMod::RightControl)),
        (S::F13, Key::Scancode(104)),
    ] {
        assert_eq!(Sdl3Backend::physical_key(scancode), key);
    }
}
