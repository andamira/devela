//
//! Defines [`SpectrumKeyboard`].
//

use super::joystick::Pressed;
use crate::{SpectrumJoystick, SpectrumKey as K, SpectrumKeys, is};
use devela::{EventKey, Key, KeyMod, KeyPad, KeyState};

/// The most host keys that can be held at once. The rest are ignored.
const CAP: usize = 16;

/// Frames that a tap is held, long enough for any program to see it.
const TAP: u8 = 8;
/// Frames between two taps of the same key, for the ROM to see that it was released.
const GAP: u8 = 6;
/// Frames without a repeated key until it counts as pressed again.
///
/// Hosts repeat a held key 20 times per second or more, and nobody types so fast.
const REPEAT: u8 = 4;

#[doc = crate::_tags!(hw interaction event)]
/// Converts the keys of a host keyboard into a [`SpectrumKeys`] matrix.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct SpectrumKeyboard),
    test_size_of(SpectrumKeyboard = 260|2080; niche Option),
}]
/// It holds each Spectrum key until the host keys that press it are released.
///
/// Letters and digits keep their position in the keyboard, when the host knows it.
/// Punctuation, cursors and editing keys press the chord that gives them, like
/// <kbd>Caps Shift</kbd>+<kbd>0</kbd> for backspace.
/// <kbd>Shift</kbd> is <kbd>Caps Shift</kbd> and <kbd>Control</kbd> is <kbd>Symbol Shift</kbd>.
///
/// - Use [`update`][Self::update] if the host tells when keys are released, like a window.
/// - Use [`tap`][Self::tap] if it doesn't, like most terminals,
///   and call [`tick`][Self::tick] after each frame.
///
/// With [`set_joystick`][Self::set_joystick] the arrows and <kbd>Tab</kbd> are a joystick.
///
/// # Example
/// ```
/// use devela::{EventKey, Key};
/// use devela_micros::{SpectrumKey, SpectrumKeyboard, SpectrumKeys};
///
/// let mut keyboard = SpectrumKeyboard::new();
/// keyboard.tap(EventKey::press(Key::Char('+')));
/// let plus = SpectrumKeys::NONE.with(SpectrumKey::SymbolShift).with(SpectrumKey::K);
/// assert_eq!(keyboard.keys(), plus);
/// (0..8).for_each(|_| keyboard.tick());
/// assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
/// ```
#[derive(Clone, Debug, Default)]
pub struct SpectrumKeyboard {
    held: [Option<Held>; CAP],
    symbols: bool,
    joystick: Option<SpectrumJoystick>,
    gamepad: Option<u8>,
}

/// A host key, and what it presses.
// Several host keys can share one Spectrum key (e.g. Left and 5).
#[derive(Clone, Copy, Debug)]
struct Held {
    host: Key,
    pressed: Pressed,
    /// Frames until it's pressed.
    gap: u8,
    /// Frames until it's released, for the ones that were tapped.
    left: Option<u8>,
}

impl SpectrumKeyboard {
    /// Returns a keyboard without any key held.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            held: [None; CAP],
            symbols: false,
            joystick: None,
            gamepad: None,
        }
    }

    /// Chooses what the digits of the top row do with <kbd>Shift</kbd>.
    ///
    /// They can type the symbol that they have in the host keyboard, or by default
    /// keep their position and press <kbd>Caps Shift</kbd> with the digit.
    pub const fn set_symbols(&mut self, symbols: bool) {
        self.symbols = symbols;
    }

    /// Chooses the joystick that the arrows and <kbd>Tab</kbd> act as,
    /// or by default `None`, for the arrows to move the cursor.
    pub const fn set_joystick(&mut self, joystick: Option<SpectrumJoystick>) {
        self.joystick = joystick;
    }
    /// Returns the joystick that was chosen.
    #[must_use]
    pub const fn joystick(&self) -> Option<SpectrumJoystick> {
        self.joystick
    }

    /// Sets the state of a gamepad, or `None` without one, with the bits of a Kempston joystick.
    ///
    /// It moves the joystick that was chosen, or a Kempston one if there isn't any,
    /// so that the arrows can still move the cursor.
    pub const fn set_gamepad(&mut self, gamepad: Option<u8>) {
        self.gamepad = gamepad;
    }
    /// Returns whether there's a gamepad.
    #[must_use]
    pub const fn has_gamepad(&self) -> bool {
        self.gamepad.is_some()
    }

    /// Returns the state of the Kempston joystick, if it's the chosen one,
    /// or if there's a gamepad without choosing any.
    ///
    /// It's the one that [`Spectrum48Bus`][crate::Spectrum48Bus] expects.
    #[must_use]
    pub fn kempston(&self) -> Option<u8> {
        match self.joystick {
            Some(SpectrumJoystick::Kempston) => {}
            None if self.gamepad.is_some() => {}
            _ => return None,
        }
        let bits = self
            .pressed()
            .fold(0, |bits, pressed| is![let Pressed::Kempston(bit) = pressed, bits | bit, bits]);
        Some(SpectrumJoystick::without_opposites(bits))
    }
    /// Returns the Spectrum keys that are pressed.
    #[must_use]
    pub fn keys(&self) -> SpectrumKeys {
        let held = || {
            self.pressed().filter_map(|pressed| match pressed {
                Pressed::Keys(key, extra) => Some((key, extra)),
                Pressed::Kempston(_) => None,
            })
        };
        let mut keys = SpectrumKeys::NONE;
        // A host Shift used to produce punctuation must not accidentally turn
        // a synthesized Symbol Shift chord into Extended Mode.
        let symbol = held().any(|(_, extra)| extra == Some(K::SymbolShift));
        for (key, extra) in held() {
            is! { symbol && key == K::CapsShift && extra.is_none(), continue }
            keys = keys.with(key);
            if let Some(extra) = extra {
                keys = keys.with(extra);
            }
        }
        keys
    }
    /// Returns what is pressed now.
    fn pressed(&self) -> impl Iterator<Item = Pressed> {
        let joystick = self.joystick.unwrap_or(SpectrumJoystick::Kempston);
        let gamepad = self.gamepad.unwrap_or(0);
        let held = self.held.iter().flatten().filter(|held| held.gap == 0);
        held.map(|held| held.pressed).chain(
            (0..5)
                .filter(move |bit| gamepad >> bit & 1 != 0)
                .map(move |bit| joystick.press_bit(bit)),
        )
    }

    /// Releases every key. Useful when the host loses the focus.
    pub fn release_all(&mut self) {
        self.held = [None; CAP];
        self.gamepad = self.gamepad.map(|_| 0);
    }

    /// Presses or releases a key, from a host that tells both things.
    pub fn update(&mut self, event: EventKey) {
        let host = Self::host_key(event);
        if event.state == KeyState::Release {
            self.release(|held| held.host == host);
        } else if self.find(host).is_none()
            && let Some(pressed) = self.mapping(host, event.semantic)
        {
            self.hold(Held { host, pressed, gap: 0, left: None });
        }
    }

    /// Presses a key for some frames, from a host that doesn't tell when it's released.
    ///
    /// The keys tapped before are released, but the joystick can fire while it moves. While the host repeats the event the key stays
    /// pressed. With Control it also presses <kbd>Symbol Shift</kbd>,
    /// except Control+C, which is <kbd>Break</kbd>.
    pub fn tap(&mut self, event: EventKey) {
        is! { event.state == KeyState::Release, return }
        let host = Self::host_key(event);
        let mut gap = 0;
        if let Some(held) = self.find(host)
            && let Some(left) = held.left
        {
            if held.gap > 0 || TAP.saturating_sub(left) < REPEAT {
                held.left = Some(TAP);
                return;
            }
            gap = GAP;
        }
        let Some(mut pressed) = self.mapping(host, event.semantic) else {
            return;
        };
        if event.mods.has_control()
            && let Pressed::Keys(key, _) = pressed
        {
            pressed = match key {
                K::C => Pressed::Keys(K::Space, Some(K::CapsShift)),
                _ => Pressed::Keys(key, Some(K::SymbolShift)),
            };
        }
        let fires = self.joystick.is_some() && SpectrumJoystick::is_fire(host);
        self.release(|held| {
            held.left.is_some() && !(fires && SpectrumJoystick::is_direction(held.host))
        });
        self.hold(Held { host, pressed, gap, left: Some(TAP) });
    }

    /// Counts a frame, releasing the tapped keys when it's time.
    pub fn tick(&mut self) {
        for held in self.held.iter_mut().flatten() {
            if held.gap > 0 {
                held.gap -= 1;
            } else if let Some(left) = &mut held.left {
                *left -= 1;
            }
        }
        self.release(|held| held.left == Some(0));
    }

    fn mapping(&self, host: Key, semantic: Key) -> Option<Pressed> {
        if let Some(pressed) = self.joystick.and_then(|joystick| joystick.press(host)) {
            return Some(pressed);
        }
        if self.symbols
            && is_digit(host)
            && let Some(key) = punctuation(semantic)
        {
            return Some(Pressed::Keys(key, Some(K::SymbolShift)));
        }
        mapping(host, semantic).map(|(key, extra)| Pressed::Keys(key, extra))
    }
    fn host_key(event: EventKey) -> Key {
        is![event.physical == Key::Unknown, event.semantic, event.physical]
    }
    fn find(&mut self, host: Key) -> Option<&mut Held> {
        self.held.iter_mut().flatten().find(|held| held.host == host)
    }
    fn hold(&mut self, held: Held) {
        if let Some(slot) = self.held.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(held);
        }
    }
    fn release(&mut self, which: impl Fn(&Held) -> bool) {
        for slot in &mut self.held {
            is! { slot.as_ref().is_some_and(&which), *slot = None }
        }
    }
}

#[rustfmt::skip]
const fn is_digit(host: Key) -> bool {
    matches!(host, Key::Digit0 | Key::Digit1 | Key::Digit2 | Key::Digit3 | Key::Digit4
        | Key::Digit5 | Key::Digit6 | Key::Digit7 | Key::Digit8 | Key::Digit9)
}

// Alphanumerics stay positional to preserve the original keyboard and game
// controls. Punctuation positions use their layout-dependent character.
#[rustfmt::skip]
fn mapping(physical: Key, semantic: Key) -> Option<(K, Option<K>)> {
    let caps = |k| Some((k, Some(K::CapsShift)));
    let symbol = |k| Some((k, Some(K::SymbolShift)));
    let key = match physical {
        Key::Mod(KeyMod::LeftShift | KeyMod::RightShift) => K::CapsShift,
        Key::Mod(KeyMod::LeftControl | KeyMod::RightControl) => K::SymbolShift,
        Key::Backspace | Key::Delete => return caps(K::Num0),
        Key::Left => return caps(K::Num5),
        Key::Down => return caps(K::Num6),
        Key::Up => return caps(K::Num7),
        Key::Right => return caps(K::Num8),
        Key::Escape => return caps(K::Num1), // EDIT
        Key::CapsLock => return caps(K::Num2),
        Key::Pause => return caps(K::Space), // BREAK
        Key::Tab => return Some((K::SymbolShift, Some(K::CapsShift))),
        Key::Enter | Key::Pad(KeyPad::Enter) => K::Enter,
        Key::Space => K::Space,
        Key::Digit1 | Key::Pad(KeyPad::Num1) => K::Num1,
        Key::Digit2 | Key::Pad(KeyPad::Num2) => K::Num2,
        Key::Digit3 | Key::Pad(KeyPad::Num3) => K::Num3,
        Key::Digit4 | Key::Pad(KeyPad::Num4) => K::Num4,
        Key::Digit5 | Key::Pad(KeyPad::Num5) => K::Num5,
        Key::Digit6 | Key::Pad(KeyPad::Num6) => K::Num6,
        Key::Digit7 | Key::Pad(KeyPad::Num7) => K::Num7,
        Key::Digit8 | Key::Pad(KeyPad::Num8) => K::Num8,
        Key::Digit9 | Key::Pad(KeyPad::Num9) => K::Num9,
        Key::Digit0 | Key::Pad(KeyPad::Num0) => K::Num0,
        Key::Pad(KeyPad::Add) => return symbol(K::K),
        Key::Pad(KeyPad::Subtract) => return symbol(K::J),
        Key::Pad(KeyPad::Multiply) => return symbol(K::B),
        Key::Pad(KeyPad::Divide) => return symbol(K::V),
        Key::Pad(KeyPad::Equal) => return symbol(K::L),
        Key::Pad(KeyPad::Decimal) => return symbol(K::M),
        Key::Pad(KeyPad::Comma) => return symbol(K::N),
        Key::A => K::A, Key::B => K::B, Key::C => K::C, Key::D => K::D, Key::E => K::E,
        Key::F => K::F, Key::G => K::G, Key::H => K::H, Key::I => K::I, Key::J => K::J,
        Key::K => K::K, Key::L => K::L, Key::M => K::M, Key::N => K::N, Key::O => K::O,
        Key::P => K::P, Key::Q => K::Q, Key::R => K::R, Key::S => K::S, Key::T => K::T,
        Key::U => K::U, Key::V => K::V, Key::W => K::W, Key::X => K::X, Key::Y => K::Y,
        Key::Z => K::Z,
        _ => return character(semantic).or_else(|| symbol(punctuation(semantic)?)),
    };
    Some((key, None))
}

#[rustfmt::skip]
// Hosts that only know the characters, like a terminal, give letters and digits here.
fn character(key: Key) -> Option<(K, Option<K>)> {
    let Key::Char(c) = key else { return None };
    let physical = match c.to_ascii_uppercase() {
        'A' => Key::A, 'B' => Key::B, 'C' => Key::C, 'D' => Key::D, 'E' => Key::E,
        'F' => Key::F, 'G' => Key::G, 'H' => Key::H, 'I' => Key::I, 'J' => Key::J,
        'K' => Key::K, 'L' => Key::L, 'M' => Key::M, 'N' => Key::N, 'O' => Key::O,
        'P' => Key::P, 'Q' => Key::Q, 'R' => Key::R, 'S' => Key::S, 'T' => Key::T,
        'U' => Key::U, 'V' => Key::V, 'W' => Key::W, 'X' => Key::X, 'Y' => Key::Y,
        'Z' => Key::Z, ' ' => Key::Space,
        '0' => Key::Digit0, '1' => Key::Digit1, '2' => Key::Digit2, '3' => Key::Digit3,
        '4' => Key::Digit4, '5' => Key::Digit5, '6' => Key::Digit6, '7' => Key::Digit7,
        '8' => Key::Digit8, '9' => Key::Digit9,
        _ => return None,
    };
    let (key, _) = mapping(physical, Key::Unknown)?;
    Some((key, c.is_ascii_uppercase().then_some(K::CapsShift)))
}

#[rustfmt::skip]
fn punctuation(key: Key) -> Option<K> {
    Some(match key {
        Key::Char('!') => K::Num1, Key::Char('@') => K::Num2,
        Key::Char('#') => K::Num3, Key::Char('$') => K::Num4,
        Key::Char('%') => K::Num5, Key::Char('&') => K::Num6,
        Key::Char('\'') | Key::Quote => K::Num7,
        Key::Char('(') => K::Num8, Key::Char(')') => K::Num9,
        Key::Char('_') => K::Num0,
        Key::Char('<') => K::R, Key::Char('>') => K::T,
        Key::Char('^' | '↑') => K::H,
        Key::Char(';') | Key::Semicolon => K::O,
        Key::Char('"') => K::P,
        Key::Char('-') | Key::Minus => K::J,
        Key::Char('+') => K::K,
        Key::Char('=') | Key::Equal => K::L,
        Key::Char(':') => K::Z, Key::Char('£') => K::X, Key::Char('?') => K::C,
        Key::Char('/') | Key::Slash => K::V, Key::Char('*') => K::B,
        Key::Char(',') | Key::Comma => K::N, Key::Char('.') | Key::Dot => K::M,
        _ => return None,
    })
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela::KeyMods;

    fn press(k: Key) -> EventKey {
        EventKey::press(k)
    }
    fn release(k: Key) -> EventKey {
        press(k).with_state(KeyState::Release)
    }

    #[test]
    fn held_chord() {
        let mut keyboard = SpectrumKeyboard::new();
        keyboard.update(press(Key::Mod(KeyMod::LeftShift)));
        keyboard.update(press(Key::Mod(KeyMod::RightShift)));
        keyboard.update(press(Key::Digit2));
        keyboard.update(release(Key::Mod(KeyMod::LeftShift)));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::CapsShift).with(K::Num2));
        keyboard.update(release(Key::Digit2));
        keyboard.update(release(Key::Mod(KeyMod::RightShift)));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
    }

    #[test]
    fn special_keys_and_overlapping_chords() {
        let mut keyboard = SpectrumKeyboard::new();
        for (host, key) in [
            (Key::Backspace, K::Num0),
            (Key::Delete, K::Num0),
            (Key::Left, K::Num5),
            (Key::Down, K::Num6),
            (Key::Up, K::Num7),
            (Key::Right, K::Num8),
            (Key::Escape, K::Num1),
            (Key::CapsLock, K::Num2),
            (Key::Pause, K::Space),
        ] {
            keyboard.update(press(host));
            assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::CapsShift).with(key));
            keyboard.update(release(host));
            assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
        }
        keyboard.update(press(Key::Left));
        keyboard.update(press(Key::Digit5));
        keyboard.update(press(Key::Backspace));
        keyboard.update(release(Key::Left));
        assert_eq!(
            keyboard.keys(),
            SpectrumKeys::NONE.with(K::CapsShift).with(K::Num5).with(K::Num0)
        );
        keyboard.update(release(Key::Backspace));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::Num5));
        keyboard.update(release(Key::Digit5));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
        keyboard.update(press(Key::Tab));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::CapsShift).with(K::SymbolShift));
    }

    #[test]
    fn punctuation_and_keypad() {
        let mut keyboard = SpectrumKeyboard::new();
        let shift = Key::Mod(KeyMod::LeftShift);
        keyboard.update(press(shift));
        // A Spanish physical slash is '-' or '_' rather than '/'.
        let event = EventKey::new(Key::Char('_'), Key::Slash, KeyMods::new(), KeyState::Press);
        keyboard.update(event);
        keyboard.update(event.with_state(KeyState::Repeat));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::SymbolShift).with(K::Num0));
        keyboard.update(release(shift));
        // Release may have a different semantic character after releasing Shift.
        keyboard.update(EventKey::new(
            Key::Char('-'),
            Key::Slash,
            KeyMods::new(),
            KeyState::Release,
        ));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
        keyboard.update(press(Key::Pad(KeyPad::Num1)));
        keyboard.update(press(Key::Digit1));
        keyboard.update(release(Key::Pad(KeyPad::Num1)));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::Num1));
    }
    #[test]
    fn symbols_of_the_digits() {
        let mut keyboard = SpectrumKeyboard::new();
        let shift = Key::Mod(KeyMod::LeftShift);
        let quote = EventKey { semantic: Key::Char('"'), ..press(Key::Digit2) };
        for (symbols, keys) in [(false, [K::CapsShift, K::Num2]), (true, [K::SymbolShift, K::P])] {
            keyboard.set_symbols(symbols);
            keyboard.update(press(shift));
            keyboard.update(quote);
            assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(keys[0]).with(keys[1]));
            // Shift is released first, so the digit is no longer a symbol
            keyboard.update(release(shift));
            keyboard.update(EventKey { semantic: Key::Char('2'), ..release(Key::Digit2) });
            assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
        }
        keyboard.update(EventKey { semantic: Key::Char('2'), ..press(Key::Digit2) });
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::Num2));
    }
    #[test]
    fn taps_and_repeats() {
        let mut keyboard = SpectrumKeyboard::new();
        let l = SpectrumKeys::NONE.with(K::L);
        let typed = |c| press(Key::Char(c));
        let frames = |keyboard: &mut SpectrumKeyboard, keys, n| {
            for i in 0..n {
                assert_eq!(keyboard.keys(), keys, "{i}");
                keyboard.tick();
            }
        };
        keyboard.tap(typed('l'));
        frames(&mut keyboard, l, TAP as usize);
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
        // repeated by the host
        for _ in 0..10 {
            keyboard.tap(typed('l'));
            frames(&mut keyboard, l, 2);
        }
        // typed again
        frames(&mut keyboard, l, 3);
        keyboard.tap(typed('l'));
        frames(&mut keyboard, SpectrumKeys::NONE, GAP as usize);
        frames(&mut keyboard, l, 2);
        // another key doesn't wait for it
        keyboard.tap(typed('B'));
        frames(&mut keyboard, SpectrumKeys::NONE.with(K::CapsShift).with(K::B), TAP as usize);
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
    }
    #[test]
    fn joysticks() {
        let mut keyboard = SpectrumKeyboard::new();
        let arrows = [Key::Right, Key::Left, Key::Down, Key::Up, Key::Tab];
        assert_eq!(keyboard.kempston(), None);
        keyboard.set_joystick(Some(SpectrumJoystick::Kempston));
        for (i, host) in arrows.into_iter().enumerate() {
            keyboard.update(press(host));
            assert_eq!(keyboard.kempston(), Some(1 << i));
            assert_eq!(keyboard.keys(), SpectrumKeys::NONE);
            keyboard.update(release(host));
        }
        // the rest are the ones of always, and it has diagonals but not opposites
        keyboard.update(press(Key::A));
        for (host, bits) in
            [(Key::Up, 0x08), (Key::Left, 0x0A), (Key::Tab, 0x1A), (Key::Right, 0x18)]
        {
            keyboard.update(press(host));
            assert_eq!(keyboard.kempston(), Some(bits));
        }
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::A));
        keyboard.update(release(Key::Left));
        assert_eq!(keyboard.kempston(), Some(0x19));
        keyboard.release_all();
        assert_eq!(keyboard.kempston(), Some(0));

        for (joystick, keys) in [
            (SpectrumJoystick::Sinclair, [K::Num7, K::Num6, K::Num8, K::Num9, K::Num0]),
            (SpectrumJoystick::Cursor, [K::Num8, K::Num5, K::Num6, K::Num7, K::Num0]),
        ] {
            keyboard.set_joystick(Some(joystick));
            assert_eq!(keyboard.kempston(), None);
            for (host, key) in arrows.into_iter().zip(keys) {
                keyboard.update(press(host));
                assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(key));
                keyboard.update(release(host));
            }
        }
    }
    #[test]
    fn gamepad() {
        let mut keyboard = SpectrumKeyboard::new();
        // without choosing a joystick it's a Kempston, and the arrows are the ones of always
        keyboard.set_gamepad(Some(0x11));
        keyboard.update(press(Key::Up));
        assert_eq!(keyboard.kempston(), Some(0x11));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::CapsShift).with(K::Num7));
        keyboard.release_all();
        assert_eq!((keyboard.kempston(), keyboard.has_gamepad()), (Some(0), true));
        // otherwise it's the chosen one, along with the arrows
        keyboard.set_joystick(Some(SpectrumJoystick::Kempston));
        keyboard.set_gamepad(Some(0x10));
        keyboard.update(press(Key::Up));
        assert_eq!(keyboard.kempston(), Some(0x18));
        keyboard.release_all();
        keyboard.set_joystick(Some(SpectrumJoystick::Sinclair));
        keyboard.set_gamepad(Some(0x12));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::Num6).with(K::Num0));
        keyboard.set_gamepad(None);
        assert_eq!((keyboard.keys(), keyboard.kempston()), (SpectrumKeys::NONE, None));
    }
    #[test]
    fn tapped_joystick() {
        let mut keyboard = SpectrumKeyboard::new();
        keyboard.set_joystick(Some(SpectrumJoystick::Kempston));
        keyboard.tap(press(Key::Right));
        keyboard.tick();
        // it fires while it moves, but a direction replaces another one
        keyboard.tap(press(Key::Tab));
        assert_eq!(keyboard.kempston(), Some(0x11));
        (1..TAP).for_each(|_| keyboard.tick());
        assert_eq!(keyboard.kempston(), Some(0x10));
        keyboard.tap(press(Key::Up));
        assert_eq!(keyboard.kempston(), Some(0x08));
        keyboard.tap(press(Key::Left));
        assert_eq!(keyboard.kempston(), Some(0x02));
    }
    #[test]
    fn taps_with_control() {
        let mut keyboard = SpectrumKeyboard::new();
        let mut mods = KeyMods::new();
        mods.set_control();
        for (c, keys) in [('q', [K::SymbolShift, K::Q]), ('c', [K::CapsShift, K::Space])] {
            keyboard.tap(EventKey::modified_press(Key::Char(c), mods));
            assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(keys[0]).with(keys[1]));
        }
        keyboard.tap(press(Key::Char('?')));
        assert_eq!(keyboard.keys(), SpectrumKeys::NONE.with(K::SymbolShift).with(K::C));
    }
}
