//
// TOC
// - mod control
// - mod csi_keys
// - mod csi_kitty
// - mod csi_replies
// - mod ascii_utf8
// - mod paste
// - mod focus WIP
// - mod mouse
// - mod wheel
// - mod pending
// - mod modified
// - mod _helper

use crate::assert_matches;
use crate::{EventButton, EventButtonState, EventButtons, EventMouse, EventWheel, EventWheelUnit};
use crate::{EventKey, EventKind, Key, KeyMods, KeyState, pos};
use crate::{TermDecModeStatus, TermInputParser, TermParsed, TermReply};

const BS: EventButtons = EventButtons::new();
const KM: KeyMods = KeyMods::new();

mod control {
    use super::*;

    #[test]
    fn enter_variants() {
        assert_key(b"\r", Key::Enter);
        assert_key(b"\n", Key::Enter);
    }
    #[test]
    fn tab() {
        assert_key(b"\t", Key::Tab);
    }
    #[test]
    fn backspace_variants() {
        assert_key(&[0x08], Key::Backspace);
        assert_key(&[0x7f], Key::Backspace);
    }
    #[test]
    fn escape_is_pending_until_flushed() {
        let mut p = TermInputParser::new();
        assert_eq!(p.feed(0x1b), None);
        let ev = p.flush_escape().expect("expected escaped key after flush");
        let k = key_from(ev);
        assert_eq!(k.semantic, Key::Escape);
        assert_eq!(k.physical, Key::Escape);
        assert_eq!(k.state, KeyState::Press);
    }
    #[test]
    fn ctrl_a_maps_to_control_char() {
        let mut p = TermInputParser::new();
        let ev = p.feed(0x01).expect("expected event");
        let k = key_from(ev);
        assert_eq!(k.semantic, Key::Char('a'));
        assert_eq!(k.physical, Key::Char('a'));
        assert!(k.mods.has_control());
    }
    #[test]
    fn ctrl_z_maps_to_control_char() {
        let mut p = TermInputParser::new();
        let ev = p.feed(0x1a).expect("expected event");
        let k = key_from(ev);
        assert_eq!(k.semantic, Key::Char('z'));
        assert_eq!(k.physical, Key::Char('z'));
        assert!(k.mods.has_control());
    }
    #[test]
    fn parse_control_named_controls() {
        let p = TermInputParser::new();
        assert_eq!(p.parse_control(b'\t'), TermParsed::Event(TermInputParser::key(Key::Tab)),);
        assert_eq!(p.parse_control(b'\n'), TermParsed::Event(TermInputParser::key(Key::Enter)),);
        assert_eq!(p.parse_control(b'\r'), TermParsed::Event(TermInputParser::key(Key::Enter)),);
        assert_eq!(p.parse_control(0x08), TermParsed::Event(TermInputParser::key(Key::Backspace)),);
        assert_eq!(p.parse_control(0x7f), TermParsed::Event(TermInputParser::key(Key::Backspace)),);
    }
    #[test]
    fn parse_control_letters() {
        let p = TermInputParser::new();
        let TermParsed::Event(EventKind::Key(k)) = p.parse_control(0x01) else {
            panic!("expected Ctrl-A key event");
        };
        assert_eq!(k.semantic, Key::Char('a'));
        assert_eq!(k.physical, Key::Char('a'));
        assert!(k.mods.has_control());
        let TermParsed::Event(EventKind::Key(k)) = p.parse_control(0x1a) else {
            panic!("expected Ctrl-Z key event");
        };
        assert_eq!(k.semantic, Key::Char('z'));
        assert_eq!(k.physical, Key::Char('z'));
        assert!(k.mods.has_control());
    }
    #[test]
    fn parse_control_punctuation() {
        let p = TermInputParser::new();
        let cases = [
            (0x00, Key::Space),
            (0x1c, Key::Char('\\')),
            (0x1d, Key::Char(']')),
            (0x1e, Key::Char('^')),
            (0x1f, Key::Char('_')),
        ];
        for (byte, key) in cases {
            let TermParsed::Event(EventKind::Key(k)) = p.parse_control(byte) else {
                panic!("expected control punctuation key event for {byte:#04x}");
            };
            assert_eq!(k.semantic, key);
            assert_eq!(k.physical, key);
            assert!(k.mods.has_control());
        }
    }
}
mod csi_keys {
    use super::*;

    #[test]
    fn csi_control_arrows() {
        let mut p = TermInputParser::new();
        for (byte, key) in b"ABCD".iter().zip([Key::Up, Key::Down, Key::Right, Key::Left]) {
            let k = key_from(feed_seq(&mut p, &[0x1b, b'[', b'1', b';', b'5', *byte]).unwrap());
            assert_eq!((k.semantic, k.physical, k.state), (key, key, KeyState::Press));
            assert!(k.mods.has_control());
        }
    }
    #[test]
    fn csi_back_tab() {
        let mut p = TermInputParser::new();
        let k = key_from(feed_seq(&mut p, b"\x1b[Z").unwrap());
        assert_eq!((k.semantic, k.physical, k.state), (Key::Tab, Key::Tab, KeyState::Press));
        assert!(k.mods.has_shift());
        assert_key(b"\t", Key::Tab);
    }
    #[test]
    fn csi_arrows() {
        assert_key(b"\x1b[A", Key::Up);
        assert_key(b"\x1b[B", Key::Down);
        assert_key(b"\x1b[C", Key::Right);
        assert_key(b"\x1b[D", Key::Left);
    }
    #[test]
    fn csi_home_end_plain() {
        assert_key(b"\x1b[H", Key::Home);
        assert_key(b"\x1b[F", Key::End);
    }
    #[test]
    fn csi_navigation_tilde() {
        assert_key(b"\x1b[1~", Key::Home);
        assert_key(b"\x1b[7~", Key::Home);
        assert_key(b"\x1b[4~", Key::End);
        assert_key(b"\x1b[8~", Key::End);
        assert_key(b"\x1b[5~", Key::PageUp);
        assert_key(b"\x1b[6~", Key::PageDown);
    }
    #[test]
    fn csi_editing_tilde() {
        assert_key(b"\x1b[2~", Key::Insert);
        assert_key(b"\x1b[3~", Key::Delete);
    }
}
mod csi_kitty {
    use super::*;
    use crate::{KeyMedia, KeyMod, KeyPad};

    fn parse(bytes: &[u8]) -> EventKey {
        let mut p = TermInputParser::new();
        let (last, start) = bytes.split_last().unwrap();
        for &byte in start {
            assert_eq!(p.feed(byte), None);
        }
        let key = key_from(p.feed(*last).expect("expected event"));
        assert!(!p.is_pending());
        key
    }
    fn mods(names: &str) -> KeyMods {
        let mut mods = KM;
        for name in names.chars() {
            match name {
                's' => mods.set_shift(),
                'a' => mods.set_alt(),
                'c' => mods.set_control(),
                'u' => mods.set_super(),
                'l' => mods.set_caps_lock(),
                'n' => mods.set_num_lock(),
                _ => unreachable!(),
            }
        }
        mods
    }

    #[test]
    fn text_keys() {
        use {Key as K, Key::Char as C, KeyState as S};
        for (bytes, semantic, physical, m, state) in [
            (&b"\x1b[97u"[..], C('a'), K::A, "", S::Press),
            (b"\x1b[97;;97u", C('a'), K::A, "", S::Press),
            (b"\x1b[97;1:2;97u", C('a'), K::A, "", S::Repeat),
            (b"\x1b[97;1:3u", C('a'), K::A, "", S::Release),
            (b"\x1b[97:65;2;65u", C('A'), K::A, "s", S::Press),
            (b"\x1b[97:65;2:3u", C('A'), K::A, "s", S::Release),
            (b"\x1b[97;65;65u", C('A'), K::A, "l", S::Press),
            (b"\x1b[105;5u", C('i'), K::I, "c", S::Press),
            (b"\x1b[91;3u", C('['), K::BracketLeft, "a", S::Press),
            (b"\x1b[32;;32u", K::Space, K::Space, "", S::Press),
            // other layouts
            (b"\x1b[241::59;;241u", C('ñ'), K::Semicolon, "", S::Press),
            (b"\x1b[241:209:59;2;209u", C('Ñ'), K::Semicolon, "s", S::Press),
            (b"\x1b[1089::99;5u", C('с'), K::C, "c", S::Press),
            (b"\x1b[1092:1060:97;2:1;1060u", C('Ф'), K::A, "s", S::Press),
            (b"\x1b[50;;64u", C('@'), K::Digit2, "", S::Press), // AltGr
            // composed, without a key
            (b"\x1b[0;;233u", C('é'), K::Unknown, "", S::Press),
        ] {
            let expected = EventKey::new(semantic, physical, mods(m), state);
            assert_eq!(parse(bytes), expected, "{:?}", bytes.escape_ascii());
        }
    }
    #[test]
    fn named_keys() {
        use {Key as K, KeyState as S};
        for (bytes, key, m, state) in [
            (&b"\x1b[27u"[..], K::Escape, "", S::Press),
            (b"\x1b[27;1:3u", K::Escape, "", S::Release),
            (b"\x1b[13;2u", K::Enter, "s", S::Press),
            (b"\x1b[9;1:3u", K::Tab, "", S::Release),
            (b"\x1b[127;5u", K::Backspace, "c", S::Press),
            (b"\x1b[1;1:3A", K::Up, "", S::Release),
            (b"\x1b[1;129D", K::Left, "n", S::Press),
            (b"\x1b[1;10H", K::Home, "su", S::Press),
            (b"\x1b[P", K::Fn(1), "", S::Press),
            (b"\x1b[1;1:3S", K::Fn(4), "", S::Release),
            (b"\x1b[13~", K::Fn(3), "", S::Press),
            (b"\x1b[15;1:3~", K::Fn(5), "", S::Release),
            (b"\x1b[21;6~", K::Fn(10), "sc", S::Press),
            (b"\x1b[24;1:2~", K::Fn(12), "", S::Repeat),
            (b"\x1b[3;5~", K::Delete, "c", S::Press),
            (b"\x1b[57376u", K::Fn(13), "", S::Press),
            (b"\x1b[57398u", K::Fn(35), "", S::Press),
            (b"\x1b[57358;65u", K::CapsLock, "l", S::Press),
            (b"\x1b[57441;2u", K::Mod(KeyMod::LeftShift), "s", S::Press),
            (b"\x1b[57448;1:3u", K::Mod(KeyMod::RightControl), "", S::Release),
            (b"\x1b[57453u", K::Mod(KeyMod::AltGr), "", S::Press),
            (b"\x1b[57404;129;53u", K::Pad(KeyPad::Num5), "n", S::Press),
            (b"\x1b[57414u", K::Pad(KeyPad::Enter), "", S::Press),
            (b"\x1b[57440u", K::Media(KeyMedia::MuteVolume), "", S::Press),
        ] {
            let expected = EventKey::new(key, key, mods(m), state);
            assert_eq!(parse(bytes), expected, "{:?}", bytes.escape_ascii());
        }
        let left = parse(b"\x1b[57417u");
        assert_eq!([left.semantic, left.physical], [K::Left, K::Pad(KeyPad::Num4)]);
    }
    #[test]
    fn not_keys() {
        for bytes in [
            &b"\x1b[u"[..],
            b"\x1b[?0u",
            b"\x1b[>1u",
            b"\x1b[97;1:4u",
            b"\x1b[1114112u",
            b"\x1b[0;;128105:8205:128187u",
            // too long, also after its first 32 bytes
            b"\x1b[97;1;1:2:3:4:5:6:7:8:9:10:11:12:13:14:15:16u",
        ] {
            let mut p = TermInputParser::new();
            for &byte in bytes {
                assert_eq!(p.feed(byte), None, "{:?}", bytes.escape_ascii());
            }
            assert!(!p.is_pending());
            assert_eq!(key_from(p.feed(b'x').unwrap()), EventKey::press(Key::Char('x')));
        }
        // the longest ones fit
        let long = parse(b"\x1b[65345:65313:97;256:3;65313u");
        assert_eq!((long.physical, long.state), (Key::A, KeyState::Release));
    }
}

mod csi_replies {
    use super::*;

    #[test]
    fn csi_cursor_position_reply() {
        let mut p = TermInputParser::new();
        assert_eq!(p.feed_parsed(0x1b), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'['), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'1'), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'2'), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b';'), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'4'), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'0'), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'R'), TermParsed::Reply(TermReply::CursorPosition(pos![40, 12])),);
    }
    #[test]
    fn public_feed_swallows_internal_replies() {
        let mut p = TermInputParser::new();
        let mut out = None;
        for &b in b"\x1b[12;40R" {
            out = p.feed(b);
        }
        assert_eq!(out, None);
    }
    #[test]
    fn csi_device_attributes_reply() {
        let mut p = TermInputParser::new();
        let mut parsed = TermParsed::Pending;
        for &b in b"\x1b[?1;2c" {
            parsed = p.feed_parsed(b);
        }
        assert_eq!(parsed, TermParsed::Reply(TermReply::DeviceAttributes));
    }
    #[test]
    fn decrpm_private_mode_reply_reset() {
        let mut p = TermInputParser::new();
        let mut parsed = TermParsed::Pending;
        for &b in b"\x1b[?1016;2$y" {
            parsed = p.feed_parsed(b);
        }
        assert_eq!(
            parsed,
            TermParsed::Reply(TermReply::DecPrivateMode {
                mode: 1016,
                status: TermDecModeStatus::Reset,
            })
        );
    }
    #[test]
    fn decrpm_private_mode_reply_not_recognized() {
        let mut p = TermInputParser::new();
        let mut parsed = TermParsed::Pending;
        for &b in b"\x1b[?1016;0$y" {
            parsed = p.feed_parsed(b);
        }
        assert_eq!(
            parsed,
            TermParsed::Reply(TermReply::DecPrivateMode {
                mode: 1016,
                status: TermDecModeStatus::NotRecognized,
            })
        );
    }
    #[test]
    fn csi_with_unexpected_final_byte_is_unknown_at_final_byte() {
        let mut p = TermInputParser::new();
        assert_eq!(p.feed_parsed(0x1b), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'['), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'<'), TermParsed::Pending);
        // `x` is a valid CSI final-byte position, so the CSI sequence ends here.
        assert_eq!(p.feed_parsed(b'x'), TermParsed::Unknown);
        // Remaining bytes are ground input, not part of the malformed CSI anymore.
        assert_eq!(p.feed_parsed(b';'), TermParsed::Event(TermInputParser::key(Key::Char(';'))));
    }
}
mod ascii_utf8 {
    use super::*;

    /* ascii */
    #[test]
    fn ascii_printable() {
        assert_key(b"a", Key::Char('a'));
        assert_key(b"Z", Key::Char('Z'));
        assert_key(b"7", Key::Char('7'));
    }
    #[test]
    fn ascii_space_is_space_key() {
        assert_key(b" ", Key::Space);
    }
    /* utf8 */
    #[test]
    fn utf8_two_bytes() {
        assert_key("ñ".as_bytes(), Key::Char('ñ'));
    }
    #[test]
    fn utf8_three_bytes() {
        assert_key("€".as_bytes(), Key::Char('€'));
    }
    #[test]
    fn utf8_four_bytes() {
        assert_key("🦀".as_bytes(), Key::Char('🦀'));
    }
    #[test]
    fn invalid_utf8_continuation_is_unknown() {
        let mut p = TermInputParser::new();
        assert_eq!(p.feed_parsed(0xC2), TermParsed::Pending);
        assert_eq!(p.feed_parsed(b'a'), TermParsed::Unknown);
    }
}
mod paste {
    use super::*;

    #[test]
    fn bracketed_paste_delimiters_toggle_paste_state() {
        let mut p = TermInputParser::new();
        for &b in b"\x1b[200~" {
            assert_eq!(p.feed(b), None);
        }
        assert!(p.is_pasting());
        for &b in b"\x1b[201~" {
            assert_eq!(p.feed(b), None);
        }
        assert!(!p.is_pasting());
    }
    #[test]
    fn bracketed_paste_payload_emits_chars_for_now() {
        let mut p = TermInputParser::new();
        for &b in b"\x1b[200~" {
            let _ = p.feed(b);
        }
        assert_matches!(
            p.feed(b'a'),
            Some(EventKind::Key(k)) if k.semantic == Key::Char('a')
        );
        for &b in b"\x1b[201~" {
            let _ = p.feed(b);
        }
        assert!(!p.is_pasting());
    }
}
mod focus {} // TODO
#[rustfmt::skip]
mod mouse {
    use super::{*, EventButton as Button, EventButtonState as State, EventButtons as Buttons};

    #[test]
    fn sgr_left_press() {
        assert_sgr_mouse(b"\x1b[<0;10;20M", 9, 19, Some(Button::Left),
        State::Pressed, BS.with(Buttons::LEFT), KM);
    }
    #[test]
    fn sgr_middle_press() {
        assert_sgr_mouse(b"\x1b[<1;10;20M", 9, 19, Some(Button::Middle),
        State::Pressed, BS.with(Buttons::MIDDLE), KM);
    }
    #[test]
    fn sgr_right_press() {
        assert_sgr_mouse(b"\x1b[<2;10;20M", 9, 19, Some(Button::Right),
        State::Pressed, BS.with(Buttons::RIGHT), KM);
    }
    #[test]
    fn sgr_left_release() {
        assert_sgr_mouse(b"\x1b[<0;10;20m", 9, 19, Some(Button::Left), State::Released, BS, KM);
    }
    #[test]
    fn sgr_release_without_specific_button() {
        assert_sgr_mouse(b"\x1b[<3;10;20m", 9, 19, None, State::Released, BS, KM);
    }
    #[test]
    fn sgr_left_drag_motion() {
        assert_sgr_mouse(b"\x1b[<32;10;20M", 9, 19, Some(Button::Left),
        State::Moved, BS.with(Buttons::LEFT), KM);
    }
    #[test]
    fn sgr_middle_drag_motion() {
        assert_sgr_mouse(b"\x1b[<33;10;20M", 9, 19, Some(Button::Middle),
        State::Moved, BS.with(Buttons::MIDDLE), KM);
    }
    #[test]
    fn sgr_right_drag_motion() {
        assert_sgr_mouse(b"\x1b[<34;10;20M", 9, 19, Some(Button::Right),
            State::Moved, BS.with(Buttons::RIGHT), KM);
    }
    #[test]
    fn sgr_plain_motion_without_button() {
        assert_sgr_mouse(b"\x1b[<35;10;20M", 9, 19, None, State::Moved, BS, KM);
    }
    #[test]
    fn sgr_coordinates_are_normalized_to_zero_based() {
        assert_sgr_mouse(b"\x1b[<0;1;1M", 0, 0, Some(Button::Left),
            State::Pressed, BS.with(Buttons::LEFT), KM);
    }
    #[test]
    fn malformed_sgr_mouse_is_unknown() {
        let mut p = TermInputParser::new();
        assert_eq!(feed_parsed_seq(&mut p, b"\x1b[<0;10M"), TermParsed::Unknown,);
        let mut p = TermInputParser::new();
        assert_eq!(feed_parsed_seq(&mut p, b"\x1b[<0;10;20;30M"), TermParsed::Unknown,);
    }
    #[test]
    fn sgr_mouse_shift_modifier() {
        assert_sgr_mouse(b"\x1b[<4;10;20M", 9, 19, Some(Button::Left),
            State::Pressed, BS.with(Buttons::LEFT), KM.with_shift());
    }
    #[test]
    fn sgr_mouse_alt_modifier() {
        assert_sgr_mouse(b"\x1b[<8;10;20M", 9, 19, Some(Button::Left),
            State::Pressed, BS.with(Buttons::LEFT), KM.with_alt());
    }
    #[test]
    fn sgr_mouse_control_modifier() {
        assert_sgr_mouse(b"\x1b[<16;10;20M", 9, 19, Some(Button::Left),
            State::Pressed, BS.with(Buttons::LEFT), KM.with_control());
    }
    #[test]
    fn sgr_mouse_combined_modifiers() {
        // 4 + 8 + 16
        assert_sgr_mouse(b"\x1b[<28;10;20M", 9, 19, Some(Button::Left),
            State::Pressed, BS.with(Buttons::LEFT), KM.with_shift().with_alt().with_control());
    }
    #[test]
    fn sgr_auxiliary_button_x1_press() {
        assert_sgr_mouse(b"\x1b[<128;10;20M", 9, 19, Some(Button::X1),
            State::Pressed, BS.with(Buttons::X1), KM);
    }
    #[test]
    fn sgr_auxiliary_button_x1_shift_drag() {
        // 128 + 32 motion + 4 shift + 0
        assert_sgr_mouse(b"\x1b[<164;10;20M", 9, 19, Some(Button::X1),
            State::Moved, BS.with(Buttons::X1), KM.with_shift());
    }
    #[test]
    fn sgr_auxiliary_button_x2_press() {
        assert_sgr_mouse(b"\x1b[<129;10;20M", 9, 19, Some(Button::X2),
            State::Pressed, BS.with(Buttons::X2), KM);
    }
    #[test]
    fn sgr_auxiliary_button_x3_press() {
        assert_sgr_mouse(b"\x1b[<130;10;20M", 9, 19, Some(Button::X3),
            State::Pressed, BS.with(Buttons::X3), KM);
    }
    #[test]
    fn sgr_auxiliary_button_x4_press() {
        assert_sgr_mouse(b"\x1b[<131;10;20M", 9, 19, Some(Button::X4),
            State::Pressed, BS.with(Buttons::X4), KM);
    }
    #[test]
    fn sgr_mouse_accepts_large_pixel_coordinates() {
        assert_sgr_mouse(b"\x1b[<0;1234;567M", 1233, 566, Some(Button::Left),
            State::Pressed, BS.with(Buttons::LEFT), KM);
    }
}
#[rustfmt::skip]
mod wheel {
    use super::*;

    #[test]
    fn sgr_wheel_up() {
        assert_sgr_wheel(b"\x1b[<64;10;20M", 0, -1, 9, 19, KM);
    }
    #[test]
    fn sgr_wheel_down() {
        assert_sgr_wheel(b"\x1b[<65;10;20M", 0, 1, 9, 19, KM);
    }
    #[test]
    fn sgr_wheel_left() {
        assert_sgr_wheel(b"\x1b[<66;10;20M", -1, 0, 9, 19, KM);
    }
    #[test]
    fn sgr_wheel_right() {
        assert_sgr_wheel(b"\x1b[<67;10;20M", 1, 0, 9, 19, KM);
    }
    #[test]
    fn sgr_wheel_coordinates_are_normalized_to_zero_based() {
        assert_sgr_wheel(b"\x1b[<64;1;1M", 0, -1, 0, 0, KM);
    }
    #[test]
    fn sgr_wheel_release_final_is_still_parsed() {
        // Odd but harmless: the wheel family is identified by Cb, not by M/m.
        assert_sgr_wheel(b"\x1b[<65;10;20m", 0, 1, 9, 19, KM);
    }
    #[test]
    fn sgr_wheel_with_shift_modifier() {
        // 64 wheel + 4 shift + 0 up
        assert_sgr_wheel(b"\x1b[<68;10;20M", 0, -1, 9, 19, KM.with_shift());
    }
    #[test]
    fn sgr_wheel_with_control_modifier() {
        // 64 wheel + 16 control + 1 down
        assert_sgr_wheel(b"\x1b[<81;10;20M", 0, 1, 9, 19, KM.with_control());
    }
    #[test]
    fn sgr_wheel_accepts_large_pixel_coordinates() {
        assert_sgr_wheel(b"\x1b[<65;1234;567M", 0, 1, 1233, 566, KM);
    }
}

use _helper::*;
mod pending {
    use super::*;

    fn flushed(bytes: &[u8]) -> Option<EventKind> {
        let mut p = TermInputParser::new();
        for &byte in bytes {
            assert_eq!(p.feed(byte), None);
        }
        assert!(p.is_pending());
        let event = p.flush();
        assert!(!p.is_pending());
        event
    }
    fn key(event: Option<EventKind>) -> (Key, KeyMods) {
        let event = event.unwrap();
        let key = event.some_key().unwrap();
        (key.semantic, key.mods)
    }

    #[test]
    fn flush_resolves_the_typed_ones() {
        let mut alt = KM;
        alt.set_alt();
        assert_eq!(key(flushed(b"\x1b")), (Key::Escape, KM));
        assert_eq!(key(flushed(b"\x1b[")), (Key::Char('['), alt));
        assert_eq!(key(flushed(b"\x1bO")), (Key::Char('O'), alt));
    }
    #[test]
    fn flush_discards_the_rest() {
        assert_eq!(flushed(b"\x1b[1;"), None);
        assert_eq!(flushed(&[0xC3]), None);
    }
    #[test]
    fn flush_escape_keeps_longer_sequences() {
        let mut p = TermInputParser::new();
        p.feed(0x1B);
        p.feed(b'[');
        assert_eq!(p.flush_escape(), None);
        assert_eq!(key(p.feed(b'A')), (Key::Up, KM));
    }
    #[test]
    fn alt_keys() {
        let mut alt = KM;
        alt.set_alt();
        let mut alt_control = alt;
        alt_control.set_control();
        for (bytes, expected, mods) in [
            (&b"\x1bx"[..], Key::Char('x'), alt),
            (b"\x1bX", Key::Char('X'), alt),
            (b"\x1b ", Key::Space, alt),
            (b"\x1b\r", Key::Enter, alt),
            (b"\x1b\x7f", Key::Backspace, alt),
            (b"\x1b\x01", Key::Char('a'), alt_control),
            ("\x1b\u{f1}".as_bytes(), Key::Char('\u{f1}'), alt),
        ] {
            let mut p = TermInputParser::new();
            let (last, start) = bytes.split_last().unwrap();
            for &byte in start {
                assert_eq!(p.feed(byte), None);
            }
            assert_eq!(key(p.feed(*last)), (expected, mods));
            assert!(!p.is_pending());
        }
    }
    #[test]
    fn two_escapes() {
        let mut p = TermInputParser::new();
        assert_eq!(p.feed(0x1B), None);
        assert_eq!(key(p.feed(0x1B)), (Key::Escape, KM));
        assert_eq!(key(p.flush_escape()), (Key::Escape, KM));
    }
    #[test]
    fn escape_restarts_a_sequence() {
        for start in [&b"\x1b["[..], b"\x1b[1;", b"\x1bO", &[0xC3]] {
            let mut p = TermInputParser::new();
            for &byte in start.iter().chain(b"\x1b[") {
                assert_eq!(p.feed(byte), None);
            }
            assert_eq!(key(p.feed(b'B')), (Key::Down, KM));
        }
    }
}

mod modified {
    use super::*;

    fn parsed(bytes: &[u8]) -> Option<(Key, KeyMods)> {
        let mut p = TermInputParser::new();
        let (last, start) = bytes.split_last().unwrap();
        for &byte in start {
            assert_eq!(p.feed(byte), None);
        }
        let event = p.feed(*last)?;
        assert!(!p.is_pending());
        event.some_key().map(|key| (key.semantic, key.mods))
    }
    fn mods(shift: bool, alt: bool, control: bool, meta: bool) -> KeyMods {
        let mut mods = KM;
        if shift {
            mods.set_shift();
        }
        if alt {
            mods.set_alt();
        }
        if control {
            mods.set_control();
        }
        if meta {
            mods.set_super();
        }
        mods
    }

    #[test]
    fn navigation_and_function_keys() {
        let shift = mods(true, false, false, false);
        let alt = mods(false, true, false, false);
        let control = mods(false, false, true, false);
        for (bytes, key, mods) in [
            (&b"\x1b[1;2A"[..], Key::Up, shift),
            (b"\x1b[1;3D", Key::Left, alt),
            (b"\x1b[1;5C", Key::Right, control),
            (b"\x1b[1;5H", Key::Home, control),
            (b"\x1b[1;2F", Key::End, shift),
            (b"\x1b[1;5P", Key::Fn(1), control),
            (b"\x1b[1;2R", Key::Fn(3), shift),
            (b"\x1b[1;3S", Key::Fn(4), alt),
            (b"\x1b[3;5~", Key::Delete, control),
            (b"\x1b[5;3~", Key::PageUp, alt),
            (b"\x1b[15;2~", Key::Fn(5), shift),
            (b"\x1b[24;8~", Key::Fn(12), mods(true, true, true, false)),
            (b"\x1b[1;9B", Key::Down, mods(false, false, false, true)),
            (b"\x1b[2;1~", Key::Insert, KM),
        ] {
            assert_eq!(parsed(bytes), Some((key, mods)), "{bytes:?}");
        }
    }
    #[test]
    fn other_forms_are_not_keys() {
        // cursor position reports, bad modifiers and unknown codes
        for bytes in [
            &b"\x1b[1;1R"[..],
            b"\x1b[12;40R",
            b"\x1b[1;80R",
            b"\x1b[1;0A",
            b"\x1b[1;17R",
            b"\x1b[2;2A",
            b"\x1b[99;2~",
            b"\x1b[1;2;3A",
        ] {
            assert_eq!(parsed(bytes), None, "{bytes:?}");
        }
    }
}

mod _helper {
    use super::*;
    pub(super) fn feed_seq(parser: &mut TermInputParser, bytes: &[u8]) -> Option<EventKind> {
        let mut out = None;
        for &b in bytes {
            out = parser.feed(b);
        }
        out
    }
    pub(super) fn key_from(kind: EventKind) -> EventKey {
        match kind {
            EventKind::Key(k) => k,
            other => panic!("expected key event, got {other:?}"),
        }
    }
    pub(super) fn assert_key(bytes: &[u8], expected: Key) {
        let mut p = TermInputParser::new();
        let k = key_from(feed_seq(&mut p, bytes).expect("expected event"));
        assert_eq!(k.semantic, expected);
        assert_eq!(k.physical, expected);
        assert_eq!(k.state, KeyState::Press);
        assert_eq!(k.mods, crate::KeyMods::new());
    }
    pub(super) fn feed_parsed_seq(parser: &mut TermInputParser, bytes: &[u8]) -> TermParsed {
        let mut out = TermParsed::Pending;
        for &b in bytes {
            out = parser.feed_parsed(b);
        }
        out
    }
    pub(super) fn mouse_from(kind: EventKind) -> EventMouse {
        match kind {
            EventKind::Mouse(m) => m,
            other => panic!("expected mouse event, got {other:?}"),
        }
    }
    pub(super) fn wheel_from(kind: EventKind) -> EventWheel {
        match kind {
            EventKind::Wheel(w) => w,
            other => panic!("expected wheel event, got {other:?}"),
        }
    }
    pub(super) fn assert_sgr_mouse(
        bytes: &[u8],
        x: i32,
        y: i32,
        button: Option<EventButton>,
        state: EventButtonState,
        buttons: EventButtons,
        mods: KeyMods,
    ) {
        let mut p = TermInputParser::new();
        let m = mouse_from(feed_seq(&mut p, bytes).expect("expected mouse event"));
        assert_eq!(m.x, x);
        assert_eq!(m.y, y);
        assert_eq!(m.button, button);
        assert_eq!(m.state, state);
        assert_eq!(m.buttons, buttons);
        assert_eq!(m.mods, mods);
    }
    pub(super) fn assert_sgr_wheel(
        bytes: &[u8],
        delta_x: i32,
        delta_y: i32,
        x: i32,
        y: i32,
        mods: KeyMods,
    ) {
        let mut p = TermInputParser::new();
        let w = wheel_from(feed_seq(&mut p, bytes).expect("expected wheel event"));
        assert_eq!(w.delta_x, delta_x);
        assert_eq!(w.delta_y, delta_y);
        assert_eq!(w.unit, EventWheelUnit::Step);
        assert_eq!(w.x, x);
        assert_eq!(w.y, y);
        assert_eq!(w.buttons, BS);
        assert_eq!(w.mods, mods);
    }
}
