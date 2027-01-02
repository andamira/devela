//
//! Tests of the TOML reader.
//

use crate::{TextLineColumn, TomlErrorKind as K, TomlEvent as E, TomlEvents, TomlScalar as S};
use crate::{TomlKeyPart, TomlSlot, TomlStr, TomlStrKind, whilst};

/// Checks the events of `text`, written as a compact list.
#[track_caller]
fn reads(text: &str, expected: &[&str]) {
    let mut events = TomlEvents::new(text);
    let mut n = 0;
    while let Some(event) = events.next_event().unwrap() {
        let (tag, body) = match event {
            E::Table(k) => ('t', k.as_written()),
            E::ArrayTable(k) => ('a', k.as_written()),
            E::Key(k) => ('k', k.as_written()),
            E::Value(S::String(s)) if s.kind() == TomlStrKind::Basic => ('s', s.as_written()),
            E::Value(S::Datetime(d)) => ('d', d),
            E::Value(S::String(s)) => ('l', s.as_written()),
            E::Value(S::Integer(i)) => ('i', i),
            E::Value(S::Bool(b)) => ('b', if b { "true" } else { "false" }),
            E::Value(_) => ('?', ""),
            E::ArrayStart => ('[', ""),
            E::ArrayEnd => (']', ""),
            E::InlineStart => ('{', ""),
            E::InlineEnd => ('}', ""),
        };
        let mut chars = expected[n].chars();
        assert_eq!((chars.next(), chars.as_str()), (Some(tag), body), "event {n}");
        n += 1;
    }
    assert_eq!(n, expected.len());
}

/// Checks that `text` fails with `kind` at the byte `at`, and stays failed.
#[track_caller]
fn fails(text: &str, kind: K, at: usize) {
    let mut events = TomlEvents::new(text);
    let err = loop {
        match events.next_event() {
            Ok(Some(_)) => {}
            Ok(None) => panic!("no error for {text:?}"),
            Err(err) => break err,
        }
    };
    assert_eq!((err.kind, err.at.index.as_usize()), (kind, at), "{text:?}");
    assert_eq!(events.next_event(), Err(err));
}

/// Returns `a = <value>`, written in `buf`.
fn assign<'a>(buf: &'a mut [u8], value: &str) -> &'a str {
    buf[..4].copy_from_slice(b"a = ");
    buf[4..4 + value.len()].copy_from_slice(value.as_bytes());
    crate::Str::from_utf8(&buf[..4 + value.len()]).unwrap()
}

/// Checks the value of `a = <value>`.
#[track_caller]
fn scalar(value: &str, is: impl Fn(S) -> bool) {
    let mut buf = [0; 64];
    let mut events = TomlEvents::new(assign(&mut buf, value));
    events.next_event().unwrap();
    let event = events.next_event().unwrap();
    assert!(matches!(event, Some(E::Value(v)) if is(v)), "{value}: {event:?}");
    assert_eq!(events.next_event(), Ok(None), "{value}");
}

/// Checks that `a = <value>` fails at the start of the value.
#[track_caller]
fn wrong(value: &str, kind: K) {
    let mut buf = [0; 64];
    fails(assign(&mut buf, value), kind, 4);
}

#[test]
fn toml_empty_and_comments() {
    reads("", &[]);
    reads("  \n\r\n\t# a comment ñ\n#", &[]);
    reads("\u{FEFF}a=1", &["ka", "i1"]);
}
#[test]
fn toml_keys_and_headers() {
    reads("a = 1\nb-2_C= 2\r\n3 =3", &["ka", "i1", "kb-2_C", "i2", "k3", "i3"]);
    reads("a . \"b c\" .'d'  = 1", &["ka . \"b c\" .'d'", "i1"]);
    reads("\"\" = 1\n'' = 2", &["k\"\"", "i1", "k''", "i2"]);
    reads("[a]\n[ b . c ] # x\n[[d]]\n[[ e.f ]]", &["ta", "tb . c", "ad", "ae.f"]);
}
#[test]
fn toml_scalars() {
    reads(
        r#"a = "x\n\t\"\\\e\x41\u00f1\U0001F600""#,
        &["ka", r#"sx\n\t\"\\\e\x41\u00f1\U0001F600"#],
    );
    reads(r#"a = 'C:\path "q"'"#, &["ka", r#"lC:\path "q""#]);
    reads("a = \"tab\there ñ # no comment\"", &["ka", "stab\there ñ # no comment"]);
    reads("a=true\nb=false#c", &["ka", "btrue", "kb", "bfalse"]);
    reads("a=0\nb=+0\nc=-17\nd=+99", &["ka", "i0", "kb", "i+0", "kc", "i-17", "kd", "i+99"]);
}
#[test]
fn toml_arrays() {
    reads("a = []", &["ka", "[", "]"]);
    reads("a = [1,2, ]", &["ka", "[", "i1", "i2", "]"]);
    reads(
        "a = [ # c\n  [\"x\"],\n  [[]]\n  , # d\n] # e\nb=1",
        &["ka", "[", "[", "sx", "]", "[", "[", "]", "]", "]", "kb", "i1"],
    );
}
#[test]
fn toml_errors() {
    fails("= 1", K::ExpectedKey, 0);
    fails("a.= 1", K::ExpectedKey, 2);
    fails("ñ = 1", K::ExpectedKey, 0);
    fails("[]", K::ExpectedKey, 1);
    fails("a b", K::ExpectedEquals, 2);
    fails("a", K::ExpectedEquals, 1);
    fails("a =", K::ExpectedValue, 3);
    fails("a =\n1", K::ExpectedValue, 3);
    fails("a = yes", K::ExpectedValue, 4);
    fails("a = True", K::ExpectedValue, 4);
    fails("a = [,]", K::ExpectedValue, 5);
    fails("a = 1 b = 2", K::ExpectedNewline, 6);
    fails("[a] b = 1", K::ExpectedNewline, 4);
    fails("a = []]", K::ExpectedNewline, 6);
    fails("a = [1 2]", K::ExpectedSeparator, 7);
    fails("a = [1", K::ExpectedSeparator, 6);
    fails("a = [", K::ExpectedValue, 5);
    fails("[a", K::ExpectedHeaderEnd, 2);
    fails("[[a]", K::ExpectedHeaderEnd, 3);
    fails("[[a] ]", K::ExpectedHeaderEnd, 3);
    fails("[ [a]]", K::ExpectedKey, 2);
    fails("a = \"x", K::UnterminatedString, 6);
    fails("a = 'x\ny'", K::UnterminatedString, 6);
    fails("a = \"x\r\n\"", K::UnterminatedString, 6);
    fails(r#"a = "\0""#, K::InvalidEscape, 5);
    fails(r#"a = "\x4""#, K::InvalidEscape, 5);
    fails(r#"a = "\uD800""#, K::InvalidEscape, 5);
    fails(r#"a = "\U00110000""#, K::InvalidEscape, 5);
    fails("a = 1\rb = 2", K::ControlChar, 5);
    fails("a = 'x\u{1}'", K::ControlChar, 6);
    fails("a = \"x\u{7f}\"", K::ControlChar, 6);
    fails("# x\u{0}", K::ControlChar, 3);
    fails("a\u{b}= 1", K::ControlChar, 1);
    fails("a = 01", K::InvalidNumber, 4);
    fails("a = -", K::InvalidNumber, 4);
    fails("a = +x", K::InvalidNumber, 4);
}
#[test]
fn toml_inline_tables() {
    reads("a = {}", &["ka", "{", "}"]);
    reads("a = {b=1, c.d = {}}", &["ka", "{", "kb", "i1", "kc.d", "{", "}", "}"]);
    reads(
        "a = { # c\n b = [{}],\n c = 2, # d\n}\ne = 3",
        &["ka", "{", "kb", "[", "{", "}", "]", "kc", "i2", "}", "ke", "i3"],
    );
    fails("a = {,}", K::ExpectedKey, 5);
    fails("a = {b}", K::ExpectedEquals, 6);
    fails("a = {b\n= 1}", K::ExpectedEquals, 6);
    fails("a = {b =\n1}", K::ExpectedValue, 8);
    fails("a = {b = 1 c = 2}", K::ExpectedSeparator, 11);
    fails("a = {b = 1]", K::ExpectedSeparator, 10);
    fails("a = [1}", K::ExpectedSeparator, 6);
    fails("a = [}", K::ExpectedValue, 5);
    fails("a = {", K::ExpectedKey, 5);
}
#[test]
fn toml_numbers() {
    for text in ["0", "-0", "+1_000", "5_3_21", "0xDEAD_beef", "0x00ff", "0o755", "0b0_1"] {
        scalar(text, |v| matches!(v, S::Integer(s) if s == text));
    }
    for text in [
        "1.5",
        "-0.0",
        "6.022e23",
        "1e06",
        "-2E-2",
        "5e+2_2",
        "9_224.617_5",
        "inf",
        "+inf",
        "-nan",
    ] {
        scalar(text, |v| matches!(v, S::Float(s) if s == text));
    }
    for text in [
        "01", "-", "+x", "1__0", "_1_", "1_", "1._5", "1.", "1.e2", "1e", "1e_2", "00.1", "0x",
        "0x_1", "0X1", "+0x1", "0b2", "0o8", "1.2.3",
    ] {
        let kind = if text.starts_with('_') { K::ExpectedValue } else { K::InvalidNumber };
        wrong(text, kind);
    }
    wrong(".5", K::ExpectedValue);
    wrong("infinity", K::ExpectedValue);
}
#[test]
fn toml_datetimes() {
    for text in [
        "1979-05-27T07:32:00Z",
        "1979-05-27t00:32:00.999999-07:00",
        "1979-05-27 07:32z",
        "1979-05-27T07:32",
        "1979-05-27",
        "2000-02-29",
        "07:32",
        "23:59:60.5",
    ] {
        scalar(text, |v| matches!(v, S::Datetime(s) if s == text));
    }
    for text in [
        "1979-5-27",
        "1900-02-29",
        "1979-13-01",
        "1979-04-31",
        "1979-05-00",
        "24:00",
        "07:60",
        "07:32:61",
        "07:32:00.",
        "07:32Z",
        "1979-05-27T",
        "1979-05-27Z",
        "1979-05-27T07:32+24:00",
        "1979-05-27T07:32+0700",
    ] {
        wrong(text, K::InvalidDatetime);
    }
    // a space only joins a time
    reads("a = 1979-05-27 # c", &["ka", "d1979-05-27"]);
    reads("a = [1979-05-27 , 07:32]", &["ka", "[", "d1979-05-27", "d07:32", "]"]);
    fails("a = 1979-05-27 7", K::ExpectedNewline, 15);
}
#[test]
fn toml_multiline_strings() {
    for (written, value) in [
        (r#""""""""#, ""),
        ("\"\"\"\nx\ny\n\"\"\"", "x\ny\n"),
        ("\"\"\"\r\n\r\nx\"\"\"", "\r\nx"),
        (r#""""a "b" ""c""""#, r#"a "b" ""c"#),
        (r#""""""a""""""#, r#"""a"""#),
        ("\"\"\"a \\ \t\n\n  b\\\n\"\"\"", "a b"),
        (
            r#""""\t\\
x""""#,
            "\t\\\nx",
        ),
        ("'''\n\\a\\\n'b'''''", "\\a\\\n'b''"),
        ("''''''", ""),
    ] {
        let mut text = [0; 64];
        let text = assign(&mut text, written);
        let s = string(text);
        let mut buf = [0; 64];
        assert_eq!(s.decode(&mut buf), Some(value), "{written:?}");
        assert!(s.decoded_eq(value), "{written:?}");
    }
    // borrowed without its first newline
    assert_eq!(string("a = '''\nx'''").as_str(), Some("x"));
    assert_eq!(string("a = \"\"\"\nx\"\"\"").as_str(), Some("x"));
    assert_eq!(string("a = \"\"\"\nx\"\"\"").as_written(), "\nx");
    fails("a = \"\"\"x\"\"", K::UnterminatedString, 10);
    fails("a = '''", K::UnterminatedString, 7);
    fails("a = \"\"\"x\ry\"\"\"", K::ControlChar, 8);
    fails("a = \"\"\"\\ x\"\"\"", K::InvalidEscape, 7);
    fails("a = \"\"\"\"\"\"\"\"\"", K::ExpectedNewline, 12);
    fails("\"\"\"k\"\"\" = 1", K::ExpectedEquals, 2);
}
#[test]
fn toml_depth() {
    // 64 arrays can be open, but not 65
    let mut buf = [b'['; 67];
    buf[..2].copy_from_slice(b"a=");
    fails(crate::Str::from_utf8(&buf[..66]).unwrap(), K::ExpectedValue, 66);
    fails(crate::Str::from_utf8(&buf).unwrap(), K::TooDeep, 66);
}
#[test]
fn toml_ranges() {
    let text = "[t]\nk.l = [ \"x\", 12 ]\n";
    let mut events = TomlEvents::new(text);
    let mut ranges = [""; 8];
    let mut n = 0;
    while events.next_event().unwrap().is_some() {
        let r = events.range();
        ranges[n] = &text[r.start.as_usize()..r.end.as_usize()];
        n += 1;
    }
    assert_eq!(&ranges[..n], ["[t]", "k.l", "[", "\"x\"", "12", "]"]);
    let mut events = TomlEvents::new("a=1\n  b=2");
    whilst! { _i in 0..3; { events.next_event().unwrap(); }}
    let at = events.range().start;
    assert_eq!(TextLineColumn::locate(b"a=1\n  b=2", at), TextLineColumn { line: 2, column: 3 });
}
#[test]
fn toml_never_panics() {
    // every short combination of the bytes the grammar cares about
    const ALPHABET: [&str; 16] = [
        "a=", "1", " ", "\n", "\r", ".", ",", "[", "]", "{", "}", "\"\"\"", "'''", "\\", "-", ":",
    ];
    let mut buf = [0u8; 16];
    // miri takes a sample: parsing all of them takes hours there
    let step = if cfg!(miri) { 509 } else { 1 };
    for n in (0..16usize.pow(5)).step_by(step) {
        let (mut rest, mut len) = (n, 0);
        for _ in 0..5 {
            let s = ALPHABET[rest % 16].as_bytes();
            buf[len..len + s.len()].copy_from_slice(s);
            len += s.len();
            rest /= 16;
        }
        let text = crate::Str::from_utf8(&buf[..len]).unwrap();
        let _ = TomlEvents::validate(text, &mut [TomlSlot::EMPTY; 3]);
        let mut events = TomlEvents::new(text);
        let mut steps = 0;
        while let Ok(Some(event)) = events.next_event() {
            let mut out = [0; 16];
            match event {
                E::Key(k) | E::Table(k) | E::ArrayTable(k) => {
                    for part in k.parts() {
                        assert!(part.decode(&mut out).is_some());
                    }
                }
                E::Value(S::String(s)) => assert!(s.decode(&mut out).is_some()),
                _ => {}
            }
            steps += 1;
            assert!(steps <= len);
        }
    }
}
const _: () = {
    let mut events = TomlEvents::new("a = 1");
    assert!(matches!(events.next_event(), Ok(Some(E::Key(_)))));
    assert!(matches!(events.next_event(), Ok(Some(E::Value(S::Integer(_))))));
    assert!(matches!(events.next_event(), Ok(None)));
};

/// The value of `a` in `a = <written>`.
fn string(text: &str) -> TomlStr<'_> {
    let mut events = TomlEvents::new(text);
    events.next_event().unwrap();
    let Some(E::Value(S::String(s))) = events.next_event().unwrap() else {
        panic!("{text}")
    };
    s
}
#[test]
fn toml_decode_strings() {
    let s = string(r#"a = "x\b\t\n\f\r\e\"\\\x41\u00f1\u20AC\U0001F600y""#);
    let value = "x\u{8}\t\n\u{c}\r\u{1b}\"\\Añ€😀y";
    let mut buf = [0; 64];
    assert_eq!(s.as_str(), None);
    assert_eq!(s.decode(&mut buf), Some(value));
    assert!(s.decoded_eq(value));
    assert!(!s.decoded_eq(&value[1..]));
    assert!(!s.decoded_eq("x"));
    assert!(!s.decoded_eq(""));
    // exactly enough room, and one byte less
    assert_eq!(s.decode(&mut buf[..value.len()]), Some(value));
    assert_eq!(s.decode(&mut buf[..value.len() - 1]), None);
    assert_eq!(s.decode(&mut buf[..0]), None);

    // nothing to decode: borrowed, whatever the buffer
    for text in ["a = \"ñ b\"", r"a = 'C:\x'", "a = ''"] {
        let s = string(text);
        assert_eq!(s.as_str(), Some(s.as_written()));
        assert_eq!(s.decode(&mut []), Some(s.as_written()));
        assert!(s.decoded_eq(s.as_written()));
    }
}
#[test]
fn toml_key_parts() {
    let mut events = TomlEvents::new(r#"a . "b.\"c" .'d\' ."" = 1"#);
    let Some(E::Key(key)) = events.next_event().unwrap() else { panic!() };
    let path = ["a", "b.\"c", "d\\", ""];
    let mut parts = key.parts();
    let mut buf = [0; 16];
    for name in path {
        assert_eq!(parts.next_part().unwrap().decode(&mut buf), Some(name));
    }
    assert_eq!(parts.next_part(), None);
    assert_eq!(key.parts().next(), Some(TomlKeyPart::Bare("a")));
    assert!(key.decoded_eq(&path));
    assert!(!key.decoded_eq(&path[..3]));
    assert!(!key.decoded_eq(&["a", "b.\"c", "d\\", "", ""]));
    assert!(!key.decoded_eq(&[]));
}
#[test]
fn toml_skip_value() {
    let text = "[t]\na = 1\nb = [ [2], {c = 3} ] # x\nd = {e = {}}\nf = [";
    let mut events = TomlEvents::new(text);
    // only after a key
    assert_eq!(events.skip_value(), Ok(None));
    events.next_event().unwrap();
    assert_eq!(events.skip_value(), Ok(None));
    for value in ["1", "[ [2], {c = 3} ]", "{e = {}}"] {
        events.next_event().unwrap();
        let range = events.skip_value().unwrap().unwrap();
        assert_eq!(&text[range.start.as_usize()..range.end.as_usize()], value);
        assert_eq!(events.skip_value(), Ok(None));
    }
    // inside an inline table too
    let mut events = TomlEvents::new("a = {b = [1], c = 2}");
    whilst! { _i in 0..3; { events.next_event().unwrap(); }}
    assert!(events.skip_value().unwrap().is_some());
    assert!(matches!(events.next_event(), Ok(Some(E::Key(k))) if k.as_written() == "c"));
    // errors stay
    let mut events = TomlEvents::new("f = [");
    events.next_event().unwrap();
    let error = events.skip_value().unwrap_err();
    assert_eq!(events.skip_value(), Err(error));
    assert_eq!(events.next_event(), Err(error));
}
#[test]
#[cfg(feature = "alloc")]
fn toml_to_cow() {
    use crate::Cow;
    let borrowed = string("a = 'x\\y'").to_cow();
    assert!(matches!(borrowed, Cow::Borrowed("x\\y")));
    let owned = string("a = \"x\\ty\"").to_cow();
    assert!(matches!(owned, Cow::Owned(ref s) if s == "x\ty"));
    let mut events = TomlEvents::new("a.\"\\x62\" = 1");
    let Some(E::Key(key)) = events.next_event().unwrap() else { panic!() };
    assert!(key.parts().map(|part| part.to_cow()).eq(["a", "b"]));
}
/// Checks where a document is rejected for defining something twice.
#[track_caller]
fn redefines(text: &str, at: u32) {
    let error = TomlEvents::validate(text, &mut [TomlSlot::EMPTY; 32]).unwrap_err();
    assert_eq!((error.kind, error.at.index.0), (K::Redefined, at), "{text:?}");
}

#[test]
fn toml_validate() {
    for text in [
        "",
        "a = 1\nb = 2\n[c]\na = 3",
        "a.b = 1\na.c = 2\n[a.d]\ne = 3",
        "[a.b.c]\n[a]\nx = 1",
        "[[a]]\nb = 1\n[a.c]\n[[a]]\nb = 2\n[a.c]",
        "[[a.b]]\n[[a.b]]\n[a.b.c]",
        "a = [{b = 1}, {b = {b = 2}}, [{b = 3}]]",
        "a = {b.c = 1, b.d = 2, e = {b = 3}}",
        "'' = 1\na = 2\n\"a \" = 3",
    ] {
        let mut slots = [TomlSlot::EMPTY; 32];
        assert_eq!(TomlEvents::validate(text, &mut slots), Ok(()), "{text:?}");
    }
    redefines("a = 1\na = 2", 6);
    redefines("a = 1\n\"\\x61\" = 2", 7);
    redefines("'b' = 1\n b = 2", 9);
    redefines("[a]\n[ a ]", 6);
    redefines("a = 1\n[a]", 7);
    redefines("a = 1\na.b = 2", 6);
    redefines("a.b = 1\na = 2", 8);
    redefines("a.b = 1\n[a]", 9);
    redefines("[a.b]\n[a]\nb = 1", 10);
    redefines("[a.b]\n[a]\nb.x = 1", 10);
    redefines("[a]\nb.c = 1\n[a.b]", 15);
    redefines("a = []\n[[a]]", 9);
    redefines("[[a]]\n[a]", 7);
    redefines("[a]\n[[a]]", 6);
    redefines("a = {}\n[a.b]", 8);
    redefines("a = {b = 1, b = 2}", 12);
    redefines("a = {b = {}, b.c = 2}", 13);
    redefines("a = [{b = 1}, {c = 1, c = 2}]", 22);
    redefines("[[a]]\nb = 1\nb = 2", 12);
}
#[test]
fn toml_validate_slots() {
    let mut slots = [TomlSlot::EMPTY; 3];
    let full = |error: crate::TomlError| (error.kind, error.at.index.0);
    let error = TomlEvents::validate("a = 1\nb = 2\nc = 3\nd = 4", &mut slots).unwrap_err();
    assert_eq!(full(error), (K::TooManyKeys, 18));
    // those of arrays of tables and inline tables are reused
    for text in ["[[a]]\nb=1\nc=1\n[[a]]\nb=1\nc=1", "a = [{b=1, c=1}, {d=1, e=1}]"] {
        assert_eq!(TomlEvents::validate(text, &mut slots), Ok(()), "{text:?}");
    }
    // the ones that stay keep their parents when others are removed
    let mut slots = [TomlSlot::EMPTY; 8];
    let text = "[[a]]\nb=1\n[x.y]\nz=1\n[[a]]\n[x]\ny.z=2";
    let error = TomlEvents::validate(text, &mut slots).unwrap_err();
    assert_eq!(full(error), (K::Redefined, 30));
    // syntax errors are reported too
    let error = TomlEvents::validate("a = ", &mut slots).unwrap_err();
    assert_eq!(full(error), (K::ExpectedValue, 4));
}

const _: () = {
    let mut events = TomlEvents::new(r#"[a."\x62"]"#);
    let Ok(Some(E::Table(table))) = events.next_event() else { panic!() };
    assert!(table.decoded_eq(&["a", "b"]));
};

#[test]
fn toml_writer_round_trips() {
    use crate::{TomlScalar, TomlWriter};
    // every ASCII character and some longer ones, both as key and as value
    let mut text = [0; 128 + 6];
    for (i, byte) in text.iter_mut().take(128).enumerate() {
        *byte = i as u8;
    }
    text[128..].copy_from_slice("ñ€a".as_bytes());
    let text = core::str::from_utf8(&text).unwrap();

    let mut out = [0; 1024];
    let mut toml = TomlWriter::from_slice(&mut out);
    toml.key(text).string(text);
    let written = toml.finish().unwrap();

    let mut events = TomlEvents::new(written);
    let Ok(Some(E::Key(key))) = events.next_event() else { panic!("{written:?}") };
    assert!(key.decoded_eq(&[text]));
    let Ok(Some(E::Value(TomlScalar::String(value)))) = events.next_event() else {
        panic!()
    };
    assert!(value.decoded_eq(text));
    assert_eq!(events.next_event(), Ok(None));
}
#[test]
fn toml_writer_layout() {
    use crate::TomlWriter;
    let mut out = [0; 256];
    let mut toml = TomlWriter::from_slice(&mut out);
    toml.comment("one\n\ntwo");
    toml.dotted_key(&["a", "b c", ""]).integer(i64::MIN);
    toml.key("empty").array().end();
    toml.key("none").inline_table().end();
    toml.key("t").inline_table();
    toml.key("x")
        .array()
        .integer(0)
        .inline_table()
        .end()
        .value("1979-05-27 07:32:00Z")
        .end();
    toml.key("y").value("+inf").end();
    toml.array_table(&["p", "q.r"]).key("k").bool(false);
    toml.blank().comment("end");
    let expected = "# one\n#\n# two\n\
        a.\"b c\".\"\" = -9223372036854775808\n\
        empty = []\n\
        none = {}\n\
        t = { x = [0, {}, 1979-05-27 07:32:00Z], y = +inf }\n\
        \n\
        [[p.\"q.r\"]]\n\
        k = false\n\
        \n\
        # end\n";
    let written = toml.finish().unwrap();
    assert_eq!(written, expected);
    let mut slots = [TomlSlot::EMPTY; 16];
    assert_eq!(TomlEvents::validate(written, &mut slots), Ok(()));
}
#[test]
fn toml_writer_errors() {
    use crate::{TomlBuf, TomlWriteError as W, TomlWriter};
    #[track_caller]
    fn fails(expected: W, write: impl FnOnce(&mut TomlWriter<TomlBuf>)) {
        let mut out = [0; 512];
        let mut toml = TomlWriter::from_slice(&mut out);
        write(&mut toml);
        assert_eq!(toml.finish(), Err(expected));
    }
    fails(W::Misplaced, |t| _ = t.bool(true));
    fails(W::Misplaced, |t| _ = t.key("a").key("b"));
    fails(W::Misplaced, |t| _ = t.key("a").table(&["b"]));
    fails(W::Misplaced, |t| _ = t.key("a").array().key("b"));
    fails(W::Misplaced, |t| _ = t.key("a").inline_table().integer(1));
    fails(W::Misplaced, |t| _ = t.key("a").array().comment("c"));
    fails(W::Misplaced, |t| _ = t.key("a").inline_table().key("b").end());
    fails(W::Misplaced, |t| _ = t.end());
    fails(W::Misplaced, |t| _ = t.table(&[]));
    fails(W::Unfinished, |t| _ = t.key("a"));
    fails(W::Unfinished, |t| _ = t.key("a").array());
    fails(W::InvalidValue, |t| _ = t.key("a").value("1 # no"));
    fails(W::InvalidValue, |t| _ = t.key("a").value("\"s\""));
    fails(W::ControlChar, |t| _ = t.comment("a\r\nb"));
    fails(W::TooDeep, |t| {
        t.key("a");
        for _ in 0..65 {
            t.array();
        }
    });
    // the first error is kept, and a full slice isn't written past
    let mut out = [b'.'; 8];
    let mut toml = TomlWriter::from_slice(&mut out[..6]);
    toml.key("ab").string("cdef").end();
    assert_eq!(toml.error(), Some(W::Full));
    assert_eq!(&out, b"ab = \"..");
}
#[test]
fn toml_writer_io() {
    use crate::{IoErrorKind, TomlWriteError, TomlWriter};
    let mut out = [0; 64];
    let mut toml = TomlWriter::new(&mut out[..]);
    toml.key("a").float(1.0).key("b").float(1e100).key("c").float(f64::NAN);
    toml.key("d").float(f64::NEG_INFINITY).key("e").string("x");
    let len = 64 - toml.finish().unwrap().len(); // what's left of the slice
    assert_eq!(&out[..len], b"a = 1.0\nb = 1e100\nc = nan\nd = -inf\ne = \"x\"\n");

    let mut out = [0; 4];
    let mut toml = TomlWriter::new(&mut out[..]);
    toml.key("long").bool(true);
    assert!(matches!(toml.finish(), Err(TomlWriteError::Io(IoErrorKind::WriteZero))));
}

const _: () = {
    let mut out = [0; 32];
    let mut toml = crate::TomlWriter::from_slice(&mut out);
    toml.table(&["a b"]).key("c").array().integer(-1).string("\"").end();
    let text = crate::unwrap![ok toml.finish()];
    assert!(crate::Str::eq(text, "[\"a b\"]\nc = [-1, \"\\\"\"]\n"));
};

#[test]
fn toml_find() {
    #[track_caller]
    fn finds(text: &str, path: &[&str], expected: Option<&str>) {
        let found = TomlEvents::find(text, path).unwrap();
        let found = found.map(|r| &text[r.start.as_usize()..r.end.as_usize()]);
        assert_eq!(found, expected, "{text:?} {path:?}");
    }
    finds("a = 1", &["a"], Some("1"));
    finds("a = 1", &[], None);
    finds("a = 1", &["a", "b"], None);
    finds("[t]\na = 1", &["a"], None);
    finds("[t]\na = 1", &["t"], None);
    finds("[t]\na = 1", &["t", "a"], Some("1"));
    finds("t.a = 'x' # c", &["t", "a"], Some("'x'"));
    finds("[t.u]\nv.w = [1, 2]", &["t", "u", "v", "w"], Some("[1, 2]"));
    finds("[ \"t\" . 'u' ]\n\"\\x61\" = 1", &["t", "u", "a"], Some("1"));
    finds("t = { u = { a = 1 }, b = 2 }", &["t", "u", "a"], Some("1"));
    finds("t = { u = { a = 1 }, b = 2 }", &["t", "u"], Some("{ a = 1 }"));
    finds("t = { u = { a = 1 }, b = 2 }", &["t", "b"], Some("2"));
    // the keys after a closed inline table aren't taken as its own
    finds("t = { u = { a = 1 }, x = 2 }", &["t", "u", "x"], None);
    finds("t = {}\nx = 2", &["t", "x"], None);
    finds("t = [{ a = 1 }]\n[u]\na = 2", &["t", "a"], None);
    finds("t = [\n{ a = 1 },\n]\nb = 2", &["b"], Some("2"));
    finds("[[t]]\na = 1\n[t.u]\nb = 2\n[v]\nc = 3", &["t", "a"], None);
    finds("[[t]]\na = 1\n[t.u]\nb = 2\n[v]\nc = 3", &["t", "u", "b"], None);
    finds("[[t]]\na = 1\n[t.u]\nb = 2\n[v]\nc = 3", &["v", "c"], Some("3"));
    finds("[t]\na = 1\n[[t.u]]\nb = 2", &["t", "a"], Some("1"));
    // syntax errors are reported, even after the value
    assert!(TomlEvents::find("a = 1\nb =", &["a"]).is_err());
}
#[test]
fn toml_writer_replace() {
    use crate::{TextIndex, TextRange, TomlValue as V, TomlWriteError as W, TomlWriter};
    let text = "# ñ\nvolume  =  3  # loud\nkeys = [\n 'a',\n]\n";
    let find = |name| TomlEvents::find(text, &[name]).unwrap().unwrap();
    let mut out = [0; 128];
    let new = TomlWriter::from_slice(&mut out).replace(text, find("volume"), V::Integer(-12));
    assert_eq!(new, Ok("# ñ\nvolume  =  -12  # loud\nkeys = [\n 'a',\n]\n"));
    let values = [V::Bool(true), V::Array(&[V::String("b\n"), V::Formatted("1.5")])];
    let new = TomlWriter::from_slice(&mut out).replace(text, find("keys"), V::Array(&values));
    assert_eq!(new, Ok("# ñ\nvolume  =  3  # loud\nkeys = [true, [\"b\\n\", 1.5]]\n"));

    let range = |a, b| TextRange::new(TextIndex(a), TextIndex(b));
    for (bad, value, error) in [
        (range(3, 4), V::Bool(true), W::Misplaced), // inside the `ñ`
        (range(0, 999), V::Bool(true), W::Misplaced),
        (find("volume"), V::Formatted("no"), W::InvalidValue),
    ] {
        let new = TomlWriter::from_slice(&mut out).replace(text, bad, value);
        assert_eq!(new, Err(error), "{bad:?}");
    }
    let mut out = [0; 8];
    let new = TomlWriter::from_slice(&mut out).replace(text, find("volume"), V::Integer(1));
    assert_eq!(new, Err(W::Full));
}
#[test]
fn toml_writer_put() {
    use crate::{TomlValue as V, TomlWriter};
    let mut out = [0; 128];
    let mut toml = TomlWriter::from_slice(&mut out);
    toml.key("a").put(V::Integer(1));
    toml.key("b").array().put(V::Array(&[])).put(V::String("x")).end();
    assert_eq!(toml.finish(), Ok("a = 1\nb = [[], \"x\"]\n"));
}
