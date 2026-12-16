#!/usr/bin/env -S cargo +nightly -Zscript
---cargo
[package]
edition = "2024"
---
//
//! Generates devela's Unicode tables from the Unicode Character Database.
//!
//! Usage: `tools/gen_unicode.rs VERSION [--ucd DIR] [--out DIR] [--wcwidth]`
//!
//! Each run regenerates every table for one Unicode version, so they agree:
//! - **graphemes**: the grapheme property trie and its conformance cases.
//! - **widths**: the cells each scalar takes in a terminal.
//!
//! It prints what changed against the current tables. Then `cargo test`.
//! Each September: run it with the new version, read the changes, and test.
//!
//! Options:
//! - `VERSION`: a released Unicode version, like `18.0.0`.
//! - `--ucd DIR`: reads the UCD files from `DIR` (laid out as in the UCD).
//!   Otherwise they are cached in `target/ucd/VERSION/`,
//!   downloading the missing ones with `curl`.
//! - `--out DIR`: writes the generated files under `DIR`,
//!   instead of replacing them in the source tree.
//! - `--wcwidth`: compares the widths with this system's `wcwidth` (Linux),
//!   and writes nothing.
//!
//! # Graphemes
//!
//! Under `src/text/unicode/grapheme/scanner/`:
//! - `trie.rs`: the property lookup, its tables, and their Unicode version.
//! - `machine/_test/trie.rs`: the cases of `GraphemeBreakTest.txt`.
//!
//! `cargo test` runs the machine against the new cases. Failures there
//! mean the rules of UAX #29 changed, and `machine/state.rs` needs updating.
//!
//! ## The trie
//!
//! Each scalar maps to one byte: `Grapheme_Cluster_Break` in the low nibble
//! (with `Extended_Pictographic` as one more value), and `Indic_Conjunct_Break`
//! in bits 4-5, as `GraphemeProps` expects.
//!
//! The trie is walked by the UTF-8 bytes of a scalar. Blocks are 64 bytes,
//! one entry per continuation byte. A pointer `p` read from the tables names
//! the block at byte offset `(p << 6) + 0x80`, so a raw continuation byte
//! (`0x80..=0xBF`) can be added to `p << 6` without masking.
//! - `GRAPHEMES_VALUES` begins with the 128 ASCII values, then the all-zero
//!   leaf (pointer 0), then the unique leaves in first-use order.
//! - `GRAPHEMES_INDEX` begins with three zero blocks, the third being the
//!   all-zero node (pointer 0); then the root, at `0xC0..=0xFF`, indexed by
//!   lead bytes; then the unique nodes, each stored after its children.
//! - Leaves are reached from a 2-byte lead, from a 3-byte lead's node, or
//!   from a 4-byte lead's node's node. Pointers are bytes, so each table
//!   holds at most 256 blocks beyond its preamble.
//!
//! This layout is the one of the tables vendored from `grapheme_machine`,
//! whose generator was lost. Given the same data, this produces the same bytes.
//!
//! # Widths
//!
//! `src/text/unicode/width/table.rs`: the ranges of scalars that don't take
//! one cell, as a `CharMap` read by `Char::width`. Each range notes the rules
//! that decided it. They follow `wcwidth`, derived from the UCD, the first rule
//! that applies deciding:
//! 1. 0: General_Category Cc, Zl and Zp (`wcwidth` says -1), Mn and Me.
//! 2. 0: Cf, except U+00AD SOFT HYPHEN and the Prepended_Concatenation_Marks,
//!    which print.
//! 3. 0: Hangul_Syllable_Type V and T: vowels and final consonants,
//!    which join a leading consonant.
//! 4. 0: unassigned Default_Ignorable_Code_Points, kept for format characters.
//! 5. 2: East_Asian_Width W and F, including the unassigned code points
//!    of wide blocks, which `EastAsianWidth.txt` lists.
//! 6. 1, marked ambiguous: East_Asian_Width A, two cells in East Asian contexts.
//! 7. 1: the rest.
//!
//! Every Emoji_Presentation scalar is W but the regional indicators, which pair
//! into flags. The tool stops if that changes, since emoji would need a rule.
//! Clusters (flags, keycaps, presentation selectors) are decided over these widths.
//!
//! On Unicode 15.1.0, `--wcwidth` finds glibc 2.39 agreeing on every assigned
//! scalar but controls and separators (-1 there), U+3248..324F (2 there, A in
//! the UCD), and U+4DC0..4DFF (2 there, W since Unicode 16.0).
//
// TOC
// - config
// - main
// - ucd: fetch, read, parse
// - graphemes
//   - props: per scalar properties
//   - trie: build, lookup, parse
//   - tests: GraphemeBreakTest cases
//   - emit: trie.rs, _test/trie.rs
//   - report
// - widths
//   - rules: per scalar widths
//   - map: build, lookup, parse
//   - emit: table.rs
//   - report
//   - wcwidth
// - helpers

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

type Result<T> = std::result::Result<T, String>;

/* config */

/// The generated files, relative to the devela crate root.
const TRIE_RS: &str = "src/text/unicode/grapheme/scanner/trie.rs";
const TEST_RS: &str = "src/text/unicode/grapheme/scanner/machine/_test/trie.rs";
const WIDTHS_RS: &str = "src/text/unicode/width/table.rs";

/// Where the UCD files are published, and the ones read.
const UCD_URL: &str = "https://www.unicode.org/Public/{V}/ucd/";
const GCB_TXT: &str = "auxiliary/GraphemeBreakProperty.txt"; // Grapheme_Cluster_Break
const TEST_TXT: &str = "auxiliary/GraphemeBreakTest.txt"; // conformance cases
const EMOJI_TXT: &str = "emoji/emoji-data.txt"; // Extended_Pictographic, Emoji_Presentation
const CORE_TXT: &str = "DerivedCoreProperties.txt"; // Indic_Conjunct_Break, Default_Ignorable…
const GC_TXT: &str = "extracted/DerivedGeneralCategory.txt"; // General_Category
const EAW_TXT: &str = "EastAsianWidth.txt"; // East_Asian_Width
const HST_TXT: &str = "HangulSyllableType.txt"; // Hangul_Syllable_Type
const PROP_TXT: &str = "PropList.txt"; // Prepended_Concatenation_Mark
#[rustfmt::skip]
const UCD_FILES: [&str; 8] = [
    GCB_TXT, TEST_TXT, EMOJI_TXT, CORE_TXT, GC_TXT, EAW_TXT, HST_TXT, PROP_TXT,
];

/// The encoding of the properties. In sync with `scanner/properties.rs`.
#[rustfmt::skip]
const GCB: [(&str, u8); 13] = [
    ("CR", 0x01), ("Control", 0x02), ("Extend", 0x03), ("L", 0x05), ("LF", 0x06),
    ("LV", 0x07), ("LVT", 0x08), ("Prepend", 0x09), ("Regional_Indicator", 0x0a),
    ("SpacingMark", 0x0b), ("T", 0x0c), ("V", 0x0d), ("ZWJ", 0x0e),
];
const EXT_PICT: u8 = 0x04;
const INCB: [(&str, u8); 3] = [("Consonant", 0x10), ("Extend", 0x20), ("Linker", 0x30)];

/// The flag of East Asian Ambiguous widths. In sync with `width/table.rs`.
const AMBIGUOUS: u8 = 0x80;

const SCALARS: usize = 0x11_0000;
const BLOCK: usize = 64;

/* main */

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args = Args::parse()?;
    let (repo, krate) = find_roots()?;
    let v = args.version.as_str();

    let ucd = match &args.ucd {
        Some(dir) => dir.clone(),
        None => {
            let target = env::var_os("CARGO_TARGET_DIR").map_or(repo.join("target"), PathBuf::from);
            fetch(v, &target.join("ucd").join(v))?
        }
    };
    let read = |file: &str| read_ucd(&ucd, file, v);
    let (emoji, core, gc) = (read(EMOJI_TXT)?, read(CORE_TXT)?, read(GC_TXT)?);
    println!("Unicode {v}:");

    // graphemes
    let props = properties(&read(GCB_TXT)?, &emoji, &core)?;
    let trie = Trie::build(&props)?;
    trie.verify(&props)?;
    let printable = printable(&gc)?;
    let tests = parse_tests(&read(TEST_TXT)?)?;
    let old = fs::read_to_string(krate.join(TRIE_RS)).ok().and_then(|s| Trie::parse(&s));
    report_graphemes(&props, &trie, old.as_ref(), tests.len());

    // widths
    let ucd = Ucd {
        gc: &gc,
        eaw: &read(EAW_TXT)?,
        hst: &read(HST_TXT)?,
        prop: &read(PROP_TXT)?,
    };
    let rules = width_rules(&ucd, &core, &emoji, &props)?;
    let map = WidthMap::build(&rules);
    map.verify(&rules)?;
    let old = fs::read_to_string(krate.join(WIDTHS_RS)).ok().and_then(|s| WidthMap::parse(&s));
    report_widths(&rules, &map, old.as_ref());

    if args.wcwidth {
        return compare_wcwidth(&rules, &values(&gc)?);
    }
    let out = args.out.as_ref().map_or(krate.clone(), |o| o.clone());
    write(&out.join(TRIE_RS), &emit_trie(v, &trie))?;
    write(&out.join(TEST_RS), &emit_tests(v, &tests, &printable))?;
    write(&out.join(WIDTHS_RS), &emit_widths(v, &map))?;
    Ok(())
}

struct Args {
    version: String,
    ucd: Option<PathBuf>,
    out: Option<PathBuf>,
    wcwidth: bool,
}
impl Args {
    fn parse() -> Result<Self> {
        let (mut version, mut ucd, mut out, mut wcwidth) = (None, None, None, false);
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    println!("usage: gen_unicode.rs VERSION [--ucd DIR] [--out DIR] [--wcwidth]");
                    std::process::exit(0);
                }
                "--ucd" => ucd = Some(args.next().ok_or("--ucd needs a directory")?.into()),
                "--out" => out = Some(args.next().ok_or("--out needs a directory")?.into()),
                "--wcwidth" => wcwidth = true,
                _ if version.is_none() && is_version(&arg) => version = Some(arg),
                _ => return Err(format!("unexpected argument `{arg}` (try --help)")),
            }
        }
        let version = version.ok_or("missing the Unicode VERSION, like 18.0.0 (try --help)")?;
        Ok(Self { version, ucd, out, wcwidth })
    }
}

/// Returns the repository root and the devela crate root, searching upwards.
fn find_roots() -> Result<(PathBuf, PathBuf)> {
    let cwd = env::current_dir().map_err(|e| e.to_string())?;
    let has_scanner = |krate: &Path| krate.join(TRIE_RS).parent().is_some_and(Path::is_dir);
    // the crate lives in crates/devela, or at the root
    for krate in ["crates/devela", "."] {
        if let Some(dir) = cwd.ancestors().find(|dir| has_scanner(&dir.join(krate))) {
            return Ok((dir.to_path_buf(), dir.join(krate)));
        }
    }
    Err("run it from inside the devela repository".into())
}

/* ucd */

/// Downloads the missing UCD files into `dir`.
fn fetch(version: &str, dir: &Path) -> Result<PathBuf> {
    let base = UCD_URL.replace("{V}", version);
    for file in UCD_FILES {
        let path = dir.join(file);
        if path.is_file() {
            continue;
        }
        let url = format!("{base}{file}");
        eprintln!("fetching {url}");
        let status = Command::new("curl")
            .args(["-fsSL", "--create-dirs", "-o"])
            .arg(&path)
            .arg(&url)
            .status()
            .map_err(|e| format!("can't run curl: {e}"))?;
        if !status.success() {
            let _ = fs::remove_file(&path);
            return Err(format!("couldn't download {url}\n(or pass the files with --ucd DIR)"));
        }
    }
    Ok(dir.to_path_buf())
}

/// Reads a UCD file, checking the version its first line declares, if any.
fn read_ucd(dir: &Path, file: &str, version: &str) -> Result<String> {
    let path = dir.join(file);
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let first = text.lines().next().unwrap_or("");
    let stem = file.rsplit('/').next().unwrap().trim_end_matches(".txt");
    if let Some(declared) =
        first.strip_prefix("# ").and_then(|s| s.strip_prefix(stem)?.strip_prefix('-'))
    {
        let declared = declared.trim_end_matches(".txt");
        if declared != version {
            return Err(format!("{} declares {declared}, not {version}", path.display()));
        }
    }
    Ok(text)
}

/// Yields the ranges and fields of each data line of a UCD file.
fn ucd_lines(text: &str) -> impl Iterator<Item = Result<(u32, u32, Vec<&str>)>> {
    text.lines().filter_map(|line| ucd_fields(line.split('#').next().unwrap(), line))
}

/// Yields the ranges and values of the `# @missing:` defaults of a UCD file.
fn ucd_missing(text: &str) -> impl Iterator<Item = Result<(u32, u32, Vec<&str>)>> {
    text.lines().filter_map(|line| ucd_fields(line.strip_prefix("# @missing:")?, line))
}

fn ucd_fields<'a>(data: &'a str, line: &str) -> Option<Result<(u32, u32, Vec<&'a str>)>> {
    let data = data.trim();
    if data.is_empty() {
        return None;
    }
    let mut fields = data.split(';').map(str::trim);
    let range = fields.next().unwrap();
    let (lo, hi) = range.split_once("..").unwrap_or((range, range));
    let parse = |s: &str| u32::from_str_radix(s, 16).map_err(|_| format!("bad line: {line}"));
    Some(parse(lo).and_then(|lo| Ok((lo, parse(hi)?, fields.collect()))))
}

/// Returns the value of a property of a single-property file for every code point:
/// its `@missing` defaults, then its data lines.
fn values(text: &str) -> Result<Vec<&str>> {
    let mut values = vec![""; SCALARS];
    for line in ucd_missing(text).chain(ucd_lines(text)) {
        let (lo, hi, fields) = line?;
        values[lo as usize..=hi as usize].fill(fields[0]);
    }
    Ok(values)
}

/// Returns whether each code point has the binary property `name`.
fn flags(text: &str, name: &str) -> Result<Vec<bool>> {
    let mut flags = vec![false; SCALARS];
    for line in ucd_lines(text) {
        let (lo, hi, fields) = line?;
        if fields[0] == name {
            flags[lo as usize..=hi as usize].fill(true);
        }
    }
    if !flags.contains(&true) {
        return Err(format!("no code point has {name}"));
    }
    Ok(flags)
}

/* graphemes: props */

/// Returns the property byte of every scalar, indexed by code point.
fn properties(gcb: &str, emoji: &str, core: &str) -> Result<Vec<u8>> {
    let mut props = vec![0u8; SCALARS];
    for line in ucd_lines(gcb) {
        let (lo, hi, fields) = line?;
        let value = lookup_name(&GCB, fields[0])
            .ok_or_else(|| format!("new Grapheme_Cluster_Break value: {}", fields[0]))?;
        props[lo as usize..=hi as usize].fill(value);
    }
    for line in ucd_lines(emoji) {
        let (lo, hi, fields) = line?;
        if fields[0] != "Extended_Pictographic" {
            continue;
        }
        for (cp, p) in props.iter_mut().enumerate().take(hi as usize + 1).skip(lo as usize) {
            if *p != 0 {
                return Err(format!(
                    "U+{cp:04X} is Extended_Pictographic but has a Grapheme_Cluster_Break; \
                     the property byte can't encode both"
                ));
            }
            *p = EXT_PICT;
        }
    }
    for line in ucd_lines(core) {
        let (lo, hi, fields) = line?;
        if fields[0] != "InCB" {
            continue;
        }
        let value = lookup_name(&INCB, fields[1])
            .ok_or_else(|| format!("new Indic_Conjunct_Break value: {}", fields[1]))?;
        props[lo as usize..=hi as usize].iter_mut().for_each(|p| *p |= value);
    }
    Ok(props)
}

/// Whether each scalar prints as itself in a test comment, as Python's `repr` decides.
fn printable(gc: &str) -> Result<Vec<bool>> {
    let mut printable = vec![false; SCALARS]; // unlisted scalars are unassigned
    for line in ucd_lines(gc) {
        let (lo, hi, fields) = line?;
        let hidden = matches!(fields[0], "Cc" | "Cf" | "Cs" | "Co" | "Cn" | "Zl" | "Zp" | "Zs");
        printable[lo as usize..=hi as usize].fill(!hidden);
    }
    printable[' ' as usize] = true;
    Ok(printable)
}

/* graphemes: trie */

struct Trie {
    values: Vec<u8>,
    index: Vec<u8>,
}

impl Trie {
    fn build(props: &[u8]) -> Result<Self> {
        let mut b = Builder {
            values: props[..0x80].to_vec(),
            index: vec![0; 4 * BLOCK],
            leaves: HashMap::from([([0; BLOCK], 0)]),
            nodes: HashMap::from([([0; BLOCK], 0)]),
        };
        b.values.extend([0; BLOCK]);
        for lead in 0xC0..=0xFF_u8 {
            b.index[lead as usize] = match lead {
                0xC0..=0xDF => b.leaf(props, &[lead])?,
                0xE0..=0xEF => b.node(props, &[lead], 1)?,
                0xF0..=0xF7 => b.node(props, &[lead], 2)?,
                _ => 0,
            };
        }
        Ok(Trie { values: b.values, index: b.index })
    }

    /// Looks up a scalar, exactly as the generated `graphemes_lookup` does.
    fn lookup(&self, c: char) -> Option<u8> {
        let mut buf = [0; 4];
        let s = c.encode_utf8(&mut buf).as_bytes();
        let (v, x) = (&self.values, &self.index);
        let (last, inner) = s.split_last()?;
        if inner.is_empty() {
            return v.get(*last as usize).copied();
        }
        let mut i = *x.get(inner[0] as usize)? as usize;
        for &b in &inner[1..] {
            i = *x.get((i << 6) + b as usize)? as usize;
        }
        v.get((i << 6) + *last as usize).copied()
    }

    /// Checks that every scalar finds its properties.
    fn verify(&self, props: &[u8]) -> Result<()> {
        for c in (0..SCALARS as u32).filter_map(char::from_u32) {
            if self.lookup(c) != Some(props[c as usize]) {
                return Err(format!("the trie fails for U+{:04X}", c as u32));
            }
        }
        Ok(())
    }

    /// Recovers the tables from a generated `trie.rs`.
    fn parse(src: &str) -> Option<Self> {
        let table = |name: &str| -> Option<Vec<u8>> {
            let start = src.find(&format!("static {name}:"))?;
            let body = &src[start..];
            let body = &body[body.find("= [")? + 3..body.find("];")?];
            let bytes = body.lines().map(|l| l.split("//").next().unwrap());
            let bytes = bytes.flat_map(|l| l.split(',')).map(str::trim).filter(|t| !t.is_empty());
            bytes.map(|t| u8::from_str_radix(t.strip_prefix("0x")?, 16).ok()).collect()
        };
        Some(Trie {
            values: table("GRAPHEMES_VALUES")?,
            index: table("GRAPHEMES_INDEX")?,
        })
    }
}

struct Builder {
    values: Vec<u8>,
    index: Vec<u8>,
    leaves: HashMap<[u8; BLOCK], u8>,
    nodes: HashMap<[u8; BLOCK], u8>,
}

impl Builder {
    /// Interns the leaf of the scalars whose UTF-8 starts with `prefix`.
    fn leaf(&mut self, props: &[u8], prefix: &[u8]) -> Result<u8> {
        let mut block = [0; BLOCK];
        for (cont, entry) in (0x80..=0xBF_u8).zip(&mut block) {
            let bytes = [prefix, &[cont]].concat();
            if let Some(c) = std::str::from_utf8(&bytes).ok().and_then(|s| s.chars().next()) {
                *entry = props[c as usize];
            }
        }
        intern(&mut self.leaves, &mut self.values, block, "GRAPHEMES_VALUES")
    }

    /// Interns the node for `prefix`, with `depth` continuation bytes still to read.
    fn node(&mut self, props: &[u8], prefix: &[u8], depth: u8) -> Result<u8> {
        let mut block = [0; BLOCK];
        for (cont, entry) in (0x80..=0xBF_u8).zip(&mut block) {
            let prefix = [prefix, &[cont]].concat();
            *entry = match depth {
                1 => self.leaf(props, &prefix)?,
                _ => self.node(props, &prefix, depth - 1)?,
            };
        }
        intern(&mut self.nodes, &mut self.index, block, "GRAPHEMES_INDEX")
    }
}

/// Returns the pointer of `block` in `table`, appending it if it's new.
fn intern(
    seen: &mut HashMap<[u8; BLOCK], u8>,
    table: &mut Vec<u8>,
    block: [u8; BLOCK],
    name: &str,
) -> Result<u8> {
    if let Some(&p) = seen.get(&block) {
        return Ok(p);
    }
    let p = u8::try_from(table.len() / BLOCK - 2)
        .map_err(|_| format!("{name} needs more than 256 blocks: pointers must grow to u16"))?;
    table.extend(block);
    seen.insert(block, p);
    Ok(p)
}

/* graphemes: tests */

struct TestCase {
    desc: String,
    clusters: Vec<String>,
}

/// Parses `÷ 0020 × 0308 ÷ 0020 ÷ # comment` lines.
fn parse_tests(text: &str) -> Result<Vec<TestCase>> {
    let mut tests = Vec::new();
    for line in text.lines() {
        let (data, desc) = line.split_once('#').unwrap_or((line, ""));
        if data.trim().is_empty() {
            continue;
        }
        let mut clusters: Vec<String> = Vec::new();
        for token in data.split_whitespace() {
            match token {
                "÷" => clusters.push(String::new()),
                "×" => {}
                hex => {
                    let c = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
                    let cluster = clusters.last_mut().ok_or(format!("bad test: {line}"))?;
                    cluster.push(c.ok_or(format!("bad test: {line}"))?);
                }
            }
        }
        clusters.retain(|c| !c.is_empty());
        tests.push(TestCase { desc: desc.trim().to_string(), clusters });
    }
    Ok(tests)
}

/* graphemes: emit */

const LOOKUP: &str = r#"use crate::charu;

/// Traverses the trie represented by [`GRAPHEMES_INDEX`] and
/// [`GRAPHEMES_VALUES`] to find its properties as a raw value in the form
/// expected by [`GraphemeProps`][crate::GraphemeProps].
#[doc = crate::_doc_meta!{
    location("text/unicode/grapheme", fn graphemes_lookup),
}]
/// The trie is designed to be traversed by UTF-8 bytes, so shorter UTF-8
/// sequences need fewer lookup steps and we don't need to decode the UTF-8
/// representation of a code point to find its properties.
pub const fn graphemes_lookup(s: charu) -> u8 {
    let mut buf = [0u8; 4];
    let s = s.as_bytes_into(&mut buf);

    match s.len() {
        1 => GRAPHEMES_VALUES[s[0] as usize],
        2 => {
            let i = GRAPHEMES_INDEX[s[0] as usize] as usize;
            graphemes_lookup_value(i, s[1])
        }
        3 => {
            let i = GRAPHEMES_INDEX[s[0] as usize] as usize;
            let o = (i << 6) + s[1] as usize;
            let i = GRAPHEMES_INDEX[o] as usize;
            graphemes_lookup_value(i, s[2])
        }
        4 => {
            let i = GRAPHEMES_INDEX[s[0] as usize] as usize;
            let o = (i << 6) + s[1] as usize;
            let i = GRAPHEMES_INDEX[o] as usize;
            let o = (i << 6) + s[2] as usize;
            let i = GRAPHEMES_INDEX[o] as usize;
            graphemes_lookup_value(i, s[3])
        }
        _ => unreachable!(),
    }
}

const fn graphemes_lookup_value(n: usize, b: u8) -> u8 {
    GRAPHEMES_VALUES[(n << 6) + (b as usize)]
}
"#;

fn emit_trie(version: &str, trie: &Trie) -> String {
    let mut s = format!(
        "//\n//! The grapheme property trie, for Unicode {version}.\n//\n\
         // Generated by `tools/gen_unicode.rs {version}`. Do not edit by hand.\n\
         // Sources: {GCB_TXT}, {EMOJI_TXT}, {CORE_TXT}\n\
         // from {}\n\n",
        UCD_URL.replace("{V}", version)
    );
    s.push_str(LOOKUP);
    let v: Vec<u8> = version.split('.').map(|n| n.parse().unwrap()).collect();
    let _ = write!(
        s,
        "\n/// The Unicode version of these tables.\n\
         pub(crate) const GRAPHEMES_UNICODE_VERSION: (u8, u8, u8) = ({}, {}, {});\n",
        v[0], v[1], v[2]
    );
    for (name, table) in [("GRAPHEMES_VALUES", &trie.values), ("GRAPHEMES_INDEX", &trie.index)] {
        let _ = writeln!(s, "\nstatic {name}: [u8; {}] = [", table.len());
        for (n, block) in table.chunks(BLOCK).enumerate() {
            let _ = writeln!(s, "    // block {n:#x} starting at index {:#x}", n * BLOCK);
            for line in block.chunks(16) {
                let line: Vec<_> = line.iter().map(|b| format!("{b:#04x},")).collect();
                let _ = writeln!(s, "    {}", line.join(" "));
            }
        }
        s.push_str("];\n");
    }
    s
}

fn emit_tests(version: &str, tests: &[TestCase], printable: &[bool]) -> String {
    let mut s = format!(
        "//\n//! The extended grapheme cluster conformance cases, for Unicode {version}.\n//\n\
         // Generated by `tools/gen_unicode.rs {version}` from {TEST_TXT}.\n\
         // Do not edit by hand.\n\n"
    );
    s.push_str(
        "pub(super) struct SegmentationTest {\n    pub desc: &'static str,\n    \
         pub input: &'static [u8],\n    pub expected: &'static [&'static [u8]],\n}\n\n\
         pub(super) static UNICODE_GRAPHEME_CLUSTER_TESTS: &[SegmentationTest] = &[\n",
    );
    let comment = |text: &str| format!("// \"{}\"", escape_comment(text, printable));
    for test in tests {
        let input = test.clusters.concat();
        let desc = format!("\"{}\"", escape_str(&test.desc));
        let _ = writeln!(s, "    SegmentationTest {{\n{}", field("desc", &desc, ""));
        let _ = writeln!(s, "{}", field("input", &byte_str(&input), &comment(&input)));
        s.push_str("        expected: &[\n");
        // trailing comments aligned, as rustfmt does
        let items: Vec<_> = test.clusters.iter().map(|c| format!("{},", byte_str(c))).collect();
        let width = items.iter().map(String::len).max().unwrap_or(0);
        for (item, cluster) in items.iter().zip(&test.clusters) {
            let _ = writeln!(s, "            {item:width$} {}", comment(cluster));
        }
        s.push_str("        ],\n    },\n");
    }
    s.push_str("];\n");
    s
}

/// A field of a test case. As rustfmt does, a byte string that overflows
/// moves to the next line if it fits there, but a string never moves.
fn field(name: &str, value: &str, comment: &str) -> String {
    let (same, next) = (8 + name.len() + 2 + value.len() + 1, 12 + value.len());
    let wrap = value.starts_with('b') && same > 100 && next <= 100;
    let sep = if wrap { "\n            " } else { " " };
    let comment = if comment.is_empty() { String::new() } else { format!(" {comment}") };
    format!("        {name}:{sep}{value},{comment}")
}

/* graphemes: report */

fn report_graphemes(props: &[u8], trie: &Trie, old: Option<&Trie>, tests: usize) {
    let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
    let mut incb: BTreeMap<u8, usize> = BTreeMap::new();
    for c in (0..SCALARS as u32).filter_map(char::from_u32) {
        let p = props[c as usize];
        *counts.entry(p & 0xF).or_default() += 1;
        *incb.entry(p & 0x30).or_default() += 1;
    }
    println!("graphemes:");
    let gcb = counts.iter().filter(|(v, _)| **v != 0);
    let gcb: Vec<_> = gcb.map(|(v, n)| format!("{} {n}", describe(*v))).collect();
    println!("  {}", gcb.join(", "));
    let incb = incb.iter().filter(|(v, _)| **v != 0);
    let incb: Vec<_> = incb.map(|(v, n)| format!("{} {n}", describe(*v))).collect();
    println!("  {}", incb.join(", "));
    for (name, table) in [("GRAPHEMES_VALUES", &trie.values), ("GRAPHEMES_INDEX", &trie.index)] {
        let used = table.len() / BLOCK - 2;
        println!("  {name}: {} bytes, {used} of 256 pointers", table.len());
    }
    println!("  {tests} conformance cases");

    let Some(old) = old else { return };
    let mut changes: BTreeMap<(u8, u8), Vec<u32>> = BTreeMap::new();
    for c in (0..SCALARS as u32).filter_map(char::from_u32) {
        let (was, is) = (old.lookup(c).unwrap_or(0), props[c as usize]);
        if was != is {
            changes.entry((was, is)).or_default().push(c as u32);
        }
    }
    let total: usize = changes.values().map(Vec::len).sum();
    if total == 0 {
        println!("  same properties as the current trie.rs");
        return;
    }
    println!("  {total} scalars change properties from the current trie.rs:");
    for ((was, is), cps) in changes {
        println!("    {} → {}: {}", describe(was), describe(is), counted(&cps));
    }
}

/// Names a property byte, like `Extend+InCB=Linker`.
fn describe(p: u8) -> String {
    let gcb = match p & 0xF {
        0 => "Other",
        EXT_PICT => "ExtPict",
        v => GCB.iter().find(|(_, x)| *x == v).map_or("?", |(n, _)| n),
    };
    match INCB.iter().find(|(_, x)| *x == p & 0x30) {
        Some((n, _)) if p & 0xF == 0 => format!("InCB={n}"),
        Some((n, _)) => format!("{gcb}+InCB={n}"),
        None => gcb.to_string(),
    }
}

/* widths: rules */

/// The single-property UCD files the widths read.
struct Ucd<'a> {
    gc: &'a str,
    eaw: &'a str,
    hst: &'a str,
    prop: &'a str,
}

/// The rules deciding the width of a scalar, in the order they apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Rule {
    Cc,
    Zl,
    Zp,
    Mn,
    Me,
    Cf,
    JamoVT,
    Ignorable,
    W,
    F,
    A,
    Rest,
}
impl Rule {
    /// Returns the width byte: cells in the low nibble, and the ambiguous flag.
    fn cells(self) -> u8 {
        match self {
            Rule::W | Rule::F => 2,
            Rule::A => 1 | AMBIGUOUS,
            Rule::Rest => 1,
            _ => 0,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Rule::Cc => "Cc",
            Rule::Zl => "Zl",
            Rule::Zp => "Zp",
            Rule::Mn => "Mn",
            Rule::Me => "Me",
            Rule::Cf => "Cf",
            Rule::JamoVT => "jamo V/T",
            Rule::Ignorable => "ignorable",
            Rule::W => "W",
            Rule::F => "F",
            Rule::A => "A",
            Rule::Rest => "rest",
        }
    }
}

/// Returns the rule deciding the width of every code point.
fn width_rules(ucd: &Ucd, core: &str, emoji: &str, props: &[u8]) -> Result<Vec<Rule>> {
    let (gc, eaw, hst) = (values(ucd.gc)?, values(ucd.eaw)?, values(ucd.hst)?);
    let pcm = flags(ucd.prop, "Prepended_Concatenation_Mark")?;
    let ignorable = flags(core, "Default_Ignorable_Code_Point")?;
    let mut rules = Vec::with_capacity(SCALARS);
    for cp in 0..SCALARS {
        rules.push(match (gc[cp], eaw[cp]) {
            ("Cc", _) => Rule::Cc,
            ("Zl", _) => Rule::Zl,
            ("Zp", _) => Rule::Zp,
            ("Mn", _) => Rule::Mn,
            ("Me", _) => Rule::Me,
            ("Cf", _) if cp != 0xAD && !pcm[cp] => Rule::Cf,
            _ if matches!(hst[cp], "V" | "T") => Rule::JamoVT,
            ("Cn", _) if ignorable[cp] => Rule::Ignorable,
            (_, "W") => Rule::W,
            (_, "F") => Rule::F,
            (_, "A") => Rule::A,
            (_, "N" | "Na" | "H") => Rule::Rest,
            (_, other) => return Err(format!("U+{cp:04X} has a new East_Asian_Width: `{other}`")),
        });
    }
    // emoji are wide by their East_Asian_Width, but the regional indicators of flags
    let ri = lookup_name(&GCB, "Regional_Indicator").unwrap();
    let presentation = flags(emoji, "Emoji_Presentation")?;
    for cp in (0..SCALARS).filter(|&cp| presentation[cp]) {
        if !matches!(rules[cp], Rule::W | Rule::F) && props[cp] & 0xF != ri {
            return Err(format!(
                "U+{cp:04X} is Emoji_Presentation but not East Asian Wide; \
                 emoji widths need their own rule"
            ));
        }
    }
    Ok(rules)
}

/* widths: map */

/// The ranges of scalars that don't take one cell, as `WIDTHS` holds them.
struct WidthMap {
    ranges: Vec<(u32, u32, u8)>,
    /// The rules that decided each range.
    notes: Vec<String>,
}

impl WidthMap {
    fn build(rules: &[Rule]) -> Self {
        let mut map = WidthMap { ranges: Vec::new(), notes: Vec::new() };
        for cp in scalars() {
            let rule = rules[cp as usize];
            let cells = rule.cells();
            if cells == 1 {
                continue;
            }
            match map.ranges.last_mut() {
                Some((_, hi, c)) if *hi + 1 == cp && *c == cells => {
                    *hi = cp;
                    let note = map.notes.last_mut().unwrap();
                    if !note.split(", ").any(|n| n == rule.name()) {
                        let _ = write!(note, ", {}", rule.name());
                    }
                }
                _ => {
                    map.ranges.push((cp, cp, cells));
                    map.notes.push(rule.name().to_string());
                }
            }
        }
        map
    }

    /// Looks up a scalar, exactly as `CharMap::get` does; unlisted ones take one cell.
    fn lookup(&self, cp: u32) -> u8 {
        let (mut lo, mut hi) = (0, self.ranges.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (start, end, cells) = self.ranges[mid];
            if cp < start {
                hi = mid;
            } else if cp > end {
                lo = mid + 1;
            } else {
                return cells;
            }
        }
        1
    }

    /// Checks that every scalar finds its width.
    fn verify(&self, rules: &[Rule]) -> Result<()> {
        for cp in scalars() {
            if self.lookup(cp) != rules[cp as usize].cells() {
                return Err(format!("the width map fails for U+{cp:04X}"));
            }
        }
        Ok(())
    }

    /// Recovers the ranges from a generated `table.rs`.
    fn parse(src: &str) -> Option<Self> {
        let scalar = |s: &str| {
            let hex = s.strip_prefix("'\\u{")?.strip_suffix("}'")?;
            u32::from_str_radix(hex, 16).ok()
        };
        let mut ranges = Vec::new();
        for line in src.lines().map(str::trim).filter(|l| l.starts_with("('")) {
            let mut fields = line[1..].split(')').next()?.split(',').map(str::trim);
            let (lo, hi) = (scalar(fields.next()?)?, scalar(fields.next()?)?);
            let cells = fields.next()?;
            let cells = match cells.strip_prefix("0x") {
                Some(hex) => u8::from_str_radix(hex, 16).ok()?,
                None => cells.parse().ok()?,
            };
            ranges.push((lo, hi, cells));
        }
        (!ranges.is_empty()).then_some(WidthMap { ranges, notes: Vec::new() })
    }
}

/* widths: emit */

const WIDTHS_HEAD: &str = r#"use super::CharMap;

/// The flag of East Asian Ambiguous scalars in [`WIDTHS`]:
/// one cell, two in East Asian contexts.
pub(crate) const WIDTH_AMBIGUOUS: u8 = 0x80;

/// The cells each Unicode scalar takes in a terminal, drawn alone.
///
/// Lists the scalars of zero cells (`0`), of two cells (`2`), and the
/// East Asian Ambiguous ones (`0x81`: one cell, flagged [`WIDTH_AMBIGUOUS`]).
/// The cells are in the low nibble. Unlisted scalars take one cell.
pub(crate) const WIDTHS: CharMap = CharMap(&WIDTH_RANGES);
"#;

fn emit_widths(version: &str, map: &WidthMap) -> String {
    let mut s = format!(
        "//\n//! The terminal width of each Unicode scalar, for Unicode {version}.\n//\n\
         // Generated by `tools/gen_unicode.rs {version}`. Do not edit by hand.\n\
         // Sources: {EAW_TXT}, {GC_TXT}, {HST_TXT},\n\
         //          {PROP_TXT}, {CORE_TXT}\n\
         // from {}\n\n",
        UCD_URL.replace("{V}", version)
    );
    s.push_str(WIDTHS_HEAD);
    let v: Vec<u8> = version.split('.').map(|n| n.parse().unwrap()).collect();
    let _ = write!(
        s,
        "\n/// The Unicode version of [`WIDTHS`].\n\
         pub(crate) const WIDTHS_UNICODE_VERSION: (u8, u8, u8) = ({}, {}, {});\n",
        v[0], v[1], v[2]
    );
    let _ = writeln!(
        s,
        "\n/// The ranges of [`WIDTHS`], each noting the rules that decided it.\n\
         #[rustfmt::skip]\n\
         static WIDTH_RANGES: [(char, char, u8); {}] = [",
        map.ranges.len()
    );
    for (&(lo, hi, cells), note) in map.ranges.iter().zip(&map.notes) {
        let cells = match cells & AMBIGUOUS {
            0 => cells.to_string(),
            _ => format!("{cells:#04x}"),
        };
        let _ = writeln!(s, "    ('\\u{{{lo:04X}}}', '\\u{{{hi:04X}}}', {cells}), // {note}");
    }
    s.push_str("];\n");
    s
}

/* widths: report */

fn report_widths(rules: &[Rule], map: &WidthMap, old: Option<&WidthMap>) {
    let mut counts: BTreeMap<Rule, usize> = BTreeMap::new();
    for cp in scalars() {
        *counts.entry(rules[cp as usize]).or_default() += 1;
    }
    println!("widths:");
    for (cells, label) in [(0, "0 cells"), (2, "2 cells"), (1 | AMBIGUOUS, "ambiguous")] {
        let counts = counts.iter().filter(|(r, _)| r.cells() == cells);
        let counts: Vec<_> = counts.map(|(r, n)| format!("{} {n}", r.name())).collect();
        println!("  {label}: {}", counts.join(", "));
    }
    let bytes = map.ranges.len() * size_of::<(char, char, u8)>();
    println!("  WIDTHS: {} ranges, {bytes} bytes", map.ranges.len());

    let Some(old) = old else { return };
    let mut changes: BTreeMap<(u8, u8), Vec<u32>> = BTreeMap::new();
    for cp in scalars() {
        let (was, is) = (old.lookup(cp), map.lookup(cp));
        if was != is {
            changes.entry((was, is)).or_default().push(cp);
        }
    }
    let total: usize = changes.values().map(Vec::len).sum();
    if total == 0 {
        println!("  same widths as the current table.rs");
        return;
    }
    println!("  {total} scalars change width from the current table.rs:");
    let name = |c: u8| if c & AMBIGUOUS != 0 { format!("{}A", c & 0xF) } else { c.to_string() };
    for ((was, is), cps) in changes {
        println!("    {} → {}: {}", name(was), name(is), counted(&cps));
    }
}

/* widths: wcwidth */

/// Compares the widths of the assigned scalars with this system's `wcwidth`.
#[cfg(target_os = "linux")]
fn compare_wcwidth(rules: &[Rule], gc: &[&str]) -> Result<()> {
    use std::ffi::{CString, c_char, c_int};
    unsafe extern "C" {
        fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
        fn wcwidth(c: i32) -> c_int; // wchar_t is i32 on Linux
    }
    const LC_CTYPE: c_int = 0; // on Linux
    let locale = ["C.UTF-8", "C.utf8", "en_US.UTF-8"].into_iter().find(|name| {
        let name = CString::new(*name).unwrap();
        // SAFETY: a valid C string, set before any other thread runs.
        !unsafe { setlocale(LC_CTYPE, name.as_ptr()) }.is_null()
    });
    let locale = locale.ok_or("no UTF-8 locale to run wcwidth in")?;
    let (mut assigned, mut diffs) = (0, BTreeMap::<(i32, u8, Rule), Vec<u32>>::new());
    for cp in scalars().filter(|&cp| gc[cp as usize] != "Cn") {
        assigned += 1;
        let rule = rules[cp as usize];
        // SAFETY: wcwidth only reads the locale's tables.
        let (theirs, ours) = (unsafe { wcwidth(cp as i32) }, rule.cells() & 0xF);
        if theirs != i32::from(ours) {
            diffs.entry((theirs, ours, rule)).or_default().push(cp);
        }
    }
    let total: usize = diffs.values().map(Vec::len).sum();
    println!("wcwidth ({locale}): {total} of {assigned} assigned scalars differ:");
    for ((theirs, ours, rule), cps) in diffs {
        println!("  {theirs:>2} → {ours}  {:<9} {}", rule.name(), counted(&cps));
    }
    Ok(())
}
#[cfg(not(target_os = "linux"))]
fn compare_wcwidth(_: &[Rule], _: &[&str]) -> Result<()> {
    Err("--wcwidth needs Linux".into())
}

/* helpers */

/// Yields every Unicode scalar value.
fn scalars() -> impl Iterator<Item = u32> {
    (0..SCALARS as u32).filter(|&cp| char::from_u32(cp).is_some())
}

fn is_version(s: &str) -> bool {
    let parts: Vec<_> = s.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u8>().is_ok())
}

fn lookup_name(table: &[(&str, u8)], name: &str) -> Option<u8> {
    table.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

/// Formats sorted code points as `0300..036F` ranges.
fn ranges(cps: &[u32]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < cps.len() {
        let mut j = i;
        while j + 1 < cps.len() && cps[j + 1] == cps[j] + 1 {
            j += 1;
        }
        out.push(if i == j {
            format!("{:04X}", cps[i])
        } else {
            format!("{:04X}..{:04X}", cps[i], cps[j])
        });
        i = j + 1;
    }
    out
}

/// Formats sorted code points as their count and first ranges, like `76 (0300..036F, …)`.
fn counted(cps: &[u32]) -> String {
    let ranges = ranges(cps);
    let more = if ranges.len() > 6 { ", …" } else { "" };
    format!("{} ({}{more})", cps.len(), ranges[..ranges.len().min(6)].join(", "))
}

/// A Rust byte string literal, escaped like Python's `repr` of bytes.
fn byte_str(s: &str) -> String {
    let mut out = String::from("b\"");
    for b in s.bytes() {
        match b {
            b'\t' => out.push_str("\\t"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\\' => out.push_str("\\\\"),
            b'"' => out.push_str("\\\""),
            0x20..=0x7E => out.push(b as char),
            _ => {
                let _ = write!(out, "\\x{b:02x}");
            }
        }
    }
    out.push('"');
    out
}

/// The text of a comment, escaped like Python's `repr` of a string.
fn escape_comment(s: &str, printable: &[bool]) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let _ = match c {
            '\t' => write!(out, "\\t"),
            '\n' => write!(out, "\\n"),
            '\r' => write!(out, "\\r"),
            '\\' => write!(out, "\\\\"),
            _ if printable[c as usize] => write!(out, "{c}"),
            _ if (c as u32) < 0x100 => write!(out, "\\x{:02x}", c as u32),
            _ if (c as u32) < 0x1_0000 => write!(out, "\\u{:04x}", c as u32),
            _ => write!(out, "\\U{:08x}", c as u32),
        };
    }
    out
}

fn escape_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
