#!/usr/bin/env -S cargo +nightly -Zscript
---cargo
[package]
edition = "2024"
---
//
//! Generates the grapheme property trie and its conformance cases
//! from the Unicode Character Database.
//!
//! Usage: `tools/gen_grapheme.rs VERSION [--ucd DIR] [--out DIR]`
//!
//! - `VERSION`: a released Unicode version, like `18.0.0`.
//! - `--ucd DIR`: reads the UCD files from `DIR` (laid out as in the UCD).
//!   Otherwise they are cached in `target/ucd/VERSION/`,
//!   downloading the missing ones with `curl`.
//! - `--out DIR`: writes the generated files under `DIR`,
//!   instead of replacing them in the source tree.
//!
//! It regenerates, under `src/text/unicode/grapheme/scanner/`:
//! - `trie.rs`: the property lookup, its tables, and their Unicode version.
//! - `machine/_test/trie.rs`: the cases of `GraphemeBreakTest.txt`.
//!
//! Then `cargo test` runs the machine against the new cases. Failures there
//! mean the rules of UAX #29 changed, and `machine/state.rs` needs updating.
//!
//! # The trie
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
//
// TOC
// - config
// - main
// - ucd: fetch, read, parse
// - props: per scalar properties
// - trie: build, lookup, parse
// - tests: GraphemeBreakTest cases
// - emit: trie.rs, _test/trie.rs
// - report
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

/// Where the UCD files are published, and the ones read.
const UCD_URL: &str = "https://www.unicode.org/Public/{V}/ucd/";
const GCB_TXT: &str = "auxiliary/GraphemeBreakProperty.txt"; // Grapheme_Cluster_Break
const TEST_TXT: &str = "auxiliary/GraphemeBreakTest.txt"; // conformance cases
const EMOJI_TXT: &str = "emoji/emoji-data.txt"; // Extended_Pictographic
const CORE_TXT: &str = "DerivedCoreProperties.txt"; // Indic_Conjunct_Break
const GC_TXT: &str = "extracted/DerivedGeneralCategory.txt"; // only to escape test comments
const UCD_FILES: [&str; 5] = [GCB_TXT, TEST_TXT, EMOJI_TXT, CORE_TXT, GC_TXT];

/// The encoding of the properties. In sync with `scanner/properties.rs`.
#[rustfmt::skip]
const GCB: [(&str, u8); 13] = [
    ("CR", 0x01), ("Control", 0x02), ("Extend", 0x03), ("L", 0x05), ("LF", 0x06),
    ("LV", 0x07), ("LVT", 0x08), ("Prepend", 0x09), ("Regional_Indicator", 0x0a),
    ("SpacingMark", 0x0b), ("T", 0x0c), ("V", 0x0d), ("ZWJ", 0x0e),
];
const EXT_PICT: u8 = 0x04;
const INCB: [(&str, u8); 3] = [("Consonant", 0x10), ("Extend", 0x20), ("Linker", 0x30)];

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

    let props = properties(&read(GCB_TXT)?, &read(EMOJI_TXT)?, &read(CORE_TXT)?)?;
    let trie = Trie::build(&props)?;
    trie.verify(&props)?;
    let printable = printable(&read(GC_TXT)?)?;
    let tests = parse_tests(&read(TEST_TXT)?)?;

    let old = fs::read_to_string(krate.join(TRIE_RS)).ok().and_then(|s| Trie::parse(&s));
    report(v, &props, &trie, old.as_ref(), tests.len());

    let out = args.out.as_ref().map_or(krate.clone(), |o| o.clone());
    write(&out.join(TRIE_RS), &emit_trie(v, &trie))?;
    write(&out.join(TEST_RS), &emit_tests(v, &tests, &printable))?;
    Ok(())
}

struct Args {
    version: String,
    ucd: Option<PathBuf>,
    out: Option<PathBuf>,
}
impl Args {
    fn parse() -> Result<Self> {
        let (mut version, mut ucd, mut out) = (None, None, None);
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    println!("usage: gen_grapheme.rs VERSION [--ucd DIR] [--out DIR]");
                    std::process::exit(0);
                }
                "--ucd" => ucd = Some(args.next().ok_or("--ucd needs a directory")?.into()),
                "--out" => out = Some(args.next().ok_or("--out needs a directory")?.into()),
                _ if version.is_none() && is_version(&arg) => version = Some(arg),
                _ => return Err(format!("unexpected argument `{arg}` (try --help)")),
            }
        }
        let version = version.ok_or("missing the Unicode VERSION, like 18.0.0 (try --help)")?;
        Ok(Self { version, ucd, out })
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
    text.lines().filter_map(|line| {
        let data = line.split('#').next().unwrap().trim();
        if data.is_empty() {
            return None;
        }
        let mut fields = data.split(';').map(str::trim);
        let range = fields.next().unwrap();
        let (lo, hi) = range.split_once("..").unwrap_or((range, range));
        let parse = |s: &str| u32::from_str_radix(s, 16).map_err(|_| format!("bad line: {line}"));
        Some(parse(lo).and_then(|lo| Ok((lo, parse(hi)?, fields.collect()))))
    })
}

/* props */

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

/* trie */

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

/* tests */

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

/* emit */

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
         // Generated by `tools/gen_grapheme.rs {version}`. Do not edit by hand.\n\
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
         // Generated by `tools/gen_grapheme.rs {version}` from {TEST_TXT}.\n\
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

/* report */

fn report(version: &str, props: &[u8], trie: &Trie, old: Option<&Trie>, tests: usize) {
    let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
    let mut incb: BTreeMap<u8, usize> = BTreeMap::new();
    for c in (0..SCALARS as u32).filter_map(char::from_u32) {
        let p = props[c as usize];
        *counts.entry(p & 0xF).or_default() += 1;
        *incb.entry(p & 0x30).or_default() += 1;
    }
    println!("Unicode {version}:");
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
        println!("same properties as the current trie.rs");
        return;
    }
    println!("{total} scalars change properties from the current trie.rs:");
    for ((was, is), cps) in changes {
        let ranges = ranges(&cps);
        let shown: Vec<_> = ranges.iter().take(6).cloned().collect();
        let more = if ranges.len() > 6 { ", …" } else { "" };
        println!(
            "  {} → {}: {} ({}{more})",
            describe(was),
            describe(is),
            cps.len(),
            shown.join(", ")
        );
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

/* helpers */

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
