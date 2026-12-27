//
//! The options of the command line, described in tables that also give the help.
//

use devela::is;
use std::path::{Path, PathBuf};

/// The column where the descriptions start.
const COLUMN: usize = 22;

/// An option of the command line.
pub(super) struct Opt {
    short: Option<char>,
    /// With its two hyphens.
    pub(super) name: &'static str,
    /// What its value is called, or nothing if it doesn't have one.
    value: &'static str,
    /// Each line has to fit in the help.
    about: &'static str,
}
impl Opt {
    pub(super) const fn flag(name: &'static str, about: &'static str) -> Self {
        Self { short: None, name, value: "", about }
    }
    pub(super) const fn value(
        name: &'static str,
        value: &'static str,
        about: &'static str,
    ) -> Self {
        Self { short: None, name, value, about }
    }
    pub(super) const fn short(mut self, short: char) -> Self {
        self.short = Some(short);
        self
    }
}

/// Some options with a title.
pub(super) type Group = (&'static str, &'static [Opt]);

/// Reads the arguments, giving to `each` the name of every option with its value.
///
/// Returns the other arguments. Options can go before or after them, until `--`.
/// It stops when `each` returns `false`.
pub(super) fn parse<'a>(
    args: &'a [PathBuf],
    groups: &[Group],
    mut each: impl FnMut(&'static str, &'a Path) -> Result<bool, String>,
) -> Result<Vec<&'a Path>, String> {
    let (mut others, mut args) = (vec![], args.iter().map(PathBuf::as_path));
    let find = |is: &dyn Fn(&Opt) -> bool, text: &str| {
        let mut opts = groups.iter().flat_map(|(_, opts)| *opts);
        opts.find(|opt| is(opt)).ok_or_else(|| format!("unknown option {text}"))
    };
    let missing = |opt: &Opt| format!("expected {} {}", opt.name, opt.value);
    let none = Path::new("");
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--") => {
                others.extend(args);
                break;
            }
            Some(text) if text.starts_with("--") => {
                let (name, inline) =
                    text.split_once('=').map_or((text, None), |(n, v)| (n, Some(Path::new(v))));
                let opt = find(&|opt| opt.name == name, name)?;
                let value = match (opt.value.is_empty(), inline) {
                    (true, None) => none,
                    (true, Some(_)) => return Err(format!("{name} doesn't have a value")),
                    (false, inline) => {
                        inline.or_else(|| args.next()).ok_or_else(|| missing(opt))?
                    }
                };
                is! { !each(opt.name, value)?, break }
            }
            // Several can go together, and the value of the last one too.
            Some(text) if text.starts_with('-') && text.len() > 1 => {
                let mut rest = &text[1..];
                while let Some(short) = rest.chars().next() {
                    rest = &rest[short.len_utf8()..];
                    let opt = find(&|opt| opt.short == Some(short), &format!("-{short}"))?;
                    let mut value = none;
                    if !opt.value.is_empty() {
                        let inline = (!rest.is_empty()).then(|| Path::new(rest));
                        value = inline.or_else(|| args.next()).ok_or_else(|| missing(opt))?;
                        rest = "";
                    }
                    is! { !each(opt.name, value)?, return Ok(others) }
                }
            }
            _ => others.push(arg),
        }
    }
    Ok(others)
}

/// Describes the options, with the titles between `bold` and `normal`.
pub(super) fn describe(groups: &[Group], [bold, normal]: [&str; 2]) -> String {
    let mut text = String::new();
    for (title, opts) in groups {
        text += &format!("\n{bold}{title}{normal}\n");
        for opt in *opts {
            let short = opt.short.map_or("   ".into(), |short| format!("-{short},"));
            let mut left = format!("{short} {} {}", opt.name, opt.value);
            for line in opt.about.lines() {
                text += &format!("  {left:<COLUMN$} {line}\n");
                left.clear();
            }
        }
    }
    text
}

#[cfg(test)]
mod _test {
    use super::*;

    const GROUPS: &[Group] = &[
        ("One", &[Opt::value("--rom", "FILE", "a ROM").short('r')]),
        ("Two", &[Opt::flag("--turbo", "fast\nas possible").short('T'), Opt::flag("--auto", "")]),
    ];

    /// Returns the options and the other arguments, as text.
    fn read(args: &str) -> Result<String, String> {
        let args: Vec<_> = args.split_whitespace().map(PathBuf::from).collect();
        let mut text = String::new();
        let others = parse(&args, GROUPS, |name, value| {
            text += &format!("{name}[{}] ", value.display());
            Ok(name != "--auto")
        })?;
        others.iter().for_each(|other| text += &format!("{} ", other.display()));
        Ok(text.trim_end().into())
    }

    #[test]
    fn parsed_options() {
        for (args, expected) in [
            ("", ""),
            ("a.tap --turbo", "--turbo[] a.tap"),
            ("--rom a b", "--rom[a] b"),
            ("--rom=a=b c", "--rom[a=b] c"),
            ("-r a -T", "--rom[a] --turbo[]"),
            ("-Tra b", "--turbo[] --rom[a] b"),
            ("-Tr a", "--turbo[] --rom[a]"),
            ("-T -- -T --rom", "--turbo[] -T --rom"),
            ("- b", "- b"),
            ("b --auto --other", "--auto[] b"),
        ] {
            assert_eq!(read(args).as_deref(), Ok(expected), "{args}");
        }
        for (args, expected) in [
            ("--other", "unknown option --other"),
            ("--other=3", "unknown option --other"),
            ("-Tx", "unknown option -x"),
            ("-ñ", "unknown option -ñ"),
            ("--turbo=1", "--turbo doesn't have a value"),
            ("--rom", "expected --rom FILE"),
            ("-r", "expected --rom FILE"),
        ] {
            assert_eq!(read(args).unwrap_err(), expected, "{args}");
        }
    }
    #[test]
    fn described_options() {
        let expected = "\n\
            <One>\n  \
            -r, --rom FILE         a ROM\n\
            \n\
            <Two>\n  \
            -T, --turbo            fast\n                         as possible\n";
        assert_eq!(describe(GROUPS, ["<", ">"]), expected);
    }
}
