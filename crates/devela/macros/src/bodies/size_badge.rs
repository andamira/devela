//
//! Body of `__size_badge!`.
//
// It takes `icon` alone, returning the badge's icon, or `[bits];` followed by either of:
// - `BYTES [align A]`, returning the text of a single size.
// - `KEY: BYTES [align A], ...`, returning a line for each different size.

use proc_macro::{Literal, TokenStream, TokenTree};

/// Keeps the spaces that HTML would otherwise collapse.
const SPACE: char = '\u{a0}';
const GAP: char = '\u{2003}';

/// The platforms devela checks sizes on, as `(name, width, u64 alignment)`.
///
/// Keep in sync with `tools/check.rs` and `_doc/reference/sizes.md`.
const PLATFORMS: &[(&str, &str, char)] = &[
    ("x86_64 Linux", "64-bit", '8'),
    ("x86_64 Windows", "64-bit", '8'),
    ("aarch64 macOS", "64-bit", '8'),
    ("armv7 Linux", "32-bit", '8'),
    ("wasm32", "32-bit", '8'),
    ("i686 Windows", "32-bit", '8'),
    ("i686 Linux", "32-bit", '4'),
    ("AVR", "16-bit", '1'),
    ("MSP430", "16-bit", '2'),
];

struct Entry {
    width: &'static str,
    /// The `u64` alignment named by the key, if any.
    u64_align: Option<char>,
    bytes: u64,
    align: Option<u64>,
}

pub(crate) fn body_size_badge(input: TokenStream) -> TokenStream {
    let tokens: Vec<String> = input.into_iter().map(|token| token.to_string()).collect();
    if tokens.len() == 1 && tokens[0] == "icon" {
        return TokenTree::Literal(Literal::string(&icon())).into();
    }
    let start = tokens.iter().position(|t| t == ";").expect("__size_badge!: expected `;`");
    let bits = start > 0;
    let mut entries = tokens[start + 1..].split(|t| t == ",").filter(|e| !e.is_empty()).peekable();

    let first = entries.peek().expect("__size_badge!: expected a size");
    let text = if first.get(1).is_some_and(|t| t == ":") {
        table(&entries.map(entry).collect::<Vec<_>>(), bits)
    } else {
        let (bytes, align) = size(first);
        let align = align.map_or(String::new(), |a| format!("{SPACE}{}", aligned(&[a])));
        format!("`{}`{align}", amount(bytes, bits, (0, 0, 0)))
    };
    TokenTree::Literal(Literal::string(&text)).into()
}

/// The badge's icon, linking to the reference page from devela's own docs.
///
/// Other crates can't link there, as Cargo builds devela for them without it.
fn icon() -> String {
    match std::env::var("CARGO_PKG_NAME").as_deref() {
        Ok("devela") => "[📦](devela::_doc::reference::sizes \"about these sizes\")".into(),
        _ => "📦".into(),
    }
}

/// The platforms whose size is the given one, according to the most precise key of each.
fn platforms_of(entries: &[Entry], bytes: u64) -> Vec<&'static str> {
    PLATFORMS
        .iter()
        .filter(|(_, width, align)| {
            let find = |w: &str, a: Option<char>| {
                entries.iter().find(|e| e.width == w && e.u64_align == a)
            };
            find(width, Some(*align))
                .or_else(|| find(width, None))
                .or_else(|| find("elsewhere", None))
                .is_some_and(|e| e.bytes == bytes)
        })
        .map(|p| p.0)
        .collect()
}

/// Parses `BYTES [align A]`, dropping an alignment that goes without saying:
/// a single byte, or none, is only ever expected to align to 1.
fn size(tokens: &[String]) -> (u64, Option<u64>) {
    let number = |t: &String| -> u64 {
        t.replace('_', "").parse().unwrap_or_else(|_| panic!("expected a number, not `{t}`"))
    };
    let bytes = number(&tokens[0]);
    (bytes, tokens.get(2).map(number).filter(|&align| !(align == 1 && bytes <= 1)))
}

/// Parses `KEY: BYTES [align A]`.
fn entry(tokens: &[String]) -> Entry {
    let (width, u64_align) = match tokens[0].as_str() {
        "_" => ("elsewhere", None),
        "64" => ("64-bit", None),
        "32" => ("32-bit", None),
        "32a4" => ("32-bit", Some('4')),
        "16" => ("16-bit", None),
        "16a1" => ("16-bit", Some('1')),
        "16a2" => ("16-bit", Some('2')),
        other => panic!("unknown platform key `{other}`"),
    };
    let (bytes, align) = size(&tokens[2..]);
    Entry { width, u64_align, bytes, align }
}

/// One line for each different size, followed by where it applies.
fn table(entries: &[Entry], bits: bool) -> String {
    let mut sizes: Vec<u64> = Vec::new();
    for e in entries {
        if !sizes.contains(&e.bytes) {
            sizes.push(e.bytes);
        }
    }
    let digits = |n: u64| n.to_string().len();
    let max = sizes.iter().copied().max().unwrap_or(0);
    let plural = usize::from(sizes.iter().any(|&n| n != 1));
    let widths = (digits(max), "byte".len() + plural, digits(max * 8));

    let lines: Vec<String> = sizes
        .iter()
        .map(|&bytes| {
            // the platforms with this size, each with its alignments
            let mut platforms: Vec<(String, Vec<u64>)> = Vec::new();
            for e in entries.iter().filter(|e| e.bytes == bytes) {
                // name the `u64` alignment only if the line would otherwise read the same
                // as one with a different size
                let ambiguous = entries
                    .iter()
                    .any(|o| o.bytes != bytes && o.width == e.width && o.align == e.align);
                let name = match e.u64_align {
                    Some(a) if ambiguous => format!("{} with {a}-aligned `u64`", e.width),
                    _ => e.width.to_string(),
                };
                let i = platforms.iter().position(|p| p.0 == name).unwrap_or_else(|| {
                    platforms.push((name, Vec::new()));
                    platforms.len() - 1
                });
                if let Some(a) = e.align.filter(|a| !platforms[i].1.contains(a)) {
                    platforms[i].1.push(a);
                }
            }
            let platforms: Vec<String> = platforms
                .into_iter()
                .map(|(name, aligns)| match aligns.is_empty() {
                    true => name,
                    false => format!("{name}{SPACE}{}", aligned(&aligns)),
                })
                .collect();
            let amount = amount(bytes, bits, widths);
            let line = format!("{GAP}{GAP}`{amount}`{GAP}{}", platforms.join(" · "));
            match platforms_of(entries, bytes) {
                names if names.is_empty() => line,
                names => {
                    format!("<span title='reference platforms: {}'>{line}</span>", names.join(", "))
                }
            }
        })
        .collect();
    lines.join("<br>")
}

/// `8 bytes / 64 bits`, padded to the given widths of its first number, unit, and second number.
fn amount(bytes: u64, bits: bool, (number, unit, bit_number): (usize, usize, usize)) -> String {
    let name = if bytes == 1 { "byte" } else { "bytes" };
    let mut text = format!("{bytes:>number$} {name:<unit$}");
    if bits {
        text.push_str(&format!(" / {:>bit_number$} bits", bytes * 8));
    }
    text.trim_end().replace(' ', &SPACE.to_string())
}

/// `(align 8)`, or `(align 1 or 2)` for several alignments.
fn aligned(aligns: &[u64]) -> String {
    let mut aligns = aligns.to_vec();
    aligns.sort_unstable();
    let list: Vec<String> = aligns.iter().map(u64::to_string).collect();
    format!("(align {})", list.join(" or ")).replace(' ', &SPACE.to_string())
}
