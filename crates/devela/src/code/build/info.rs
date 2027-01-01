//
//! Defines [`build_info!`], [`BuildInfo`], [`BuildCommit`] and [`BuildStamp`].
//
// NOTE: The build-time values come from `devela_macros::__build_parts!`,
// which only emits literals shaped as the arguments of `BuildInfo::__new`.

use ::core::fmt::{self, Display, Formatter};

#[doc = crate::_tags!(code)]
/// Returns the [`BuildInfo`] of the crate being compiled.
#[doc = crate::_doc_meta!{
    location("code/build", macro build_info),
}]
/// # What it gathers
/// - The package, binary and version of the calling crate.
/// - The build time, from `SOURCE_DATE_EPOCH` or else the system clock.
/// - The target triple, if a build script emits it as `DEVELA_BUILD_TARGET`.
/// - The commit, from the first of these that applies:
///   1. The variables `DEVELA_BUILD_COMMIT`, and optionally
///      `DEVELA_BUILD_COMMIT_EPOCH` and `DEVELA_BUILD_MODIFIED`.
///   2. The record in a packaged crate, which has no commit date.
///   3. The git repository tracking the crate's manifest.
///
/// Missing information is left out, and only a malformed variable fails the build.
///
/// The values describe the moment the calling crate was compiled. It recompiles
/// after a new commit or checkout, so prefer calling this from a binary.
///
/// # Example
/// ```
/// # use devela::{BuildInfo, build_info};
/// const BUILD: BuildInfo = build_info!();
/// println!("{BUILD}");
/// ```
/// A build script can provide the target triple with:
/// ```ignore
/// Build::emit_target("DEVELA_BUILD_TARGET")?;
/// ```
#[macro_export]
#[cfg_attr(cargo_primary_package, doc(hidden))]
macro_rules! build_info· {
    () => {
        $crate::BuildInfo::__new(
            ::core::env!("CARGO_PKG_NAME"),
            ::core::option_env!("CARGO_BIN_NAME"),
            ::core::env!("CARGO_PKG_VERSION"),
            ::core::option_env!("DEVELA_BUILD_TARGET"),
            $crate::__build_parts!(),
        )
    };
}
#[doc(inline)]
pub use build_info· as build_info;

// The shape of what `__build_parts!` emits.
type StampParts = (u64, &'static str);
type CommitParts = (&'static str, Option<StampParts>, Option<bool>);

#[doc = crate::_tags!(code)]
/// What was built, from which source, and when.
#[doc = crate::_doc_meta!{
    location("code/build", struct BuildInfo),
    #[cfg(all(target_arch = "x86", not(target_os = "windows")))] // 4-byte aligned u64
    test_size_of(BuildInfo = 76|608; niche Option),
    #[cfg(all(target_pointer_width = "32", not(all(target_arch = "x86", not(target_os = "windows")))))]
    test_size_of(BuildInfo = 80|640; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(BuildInfo = 136|1088; niche Option),
}]
/// Constructed by [`build_info!`].
///
/// Its [`Display`] writes the program and version, followed by the [`stamps`][Self::stamps].
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuildInfo {
    /// The package name.
    pub package: &'static str,
    /// The binary name, when compiled as part of a binary.
    pub bin: Option<&'static str>,
    /// The package version.
    pub version: &'static str,
    /// When it was compiled.
    pub built: BuildStamp,
    /// The target triple, when known.
    pub target: Option<&'static str>,
    /// The source commit, when known.
    pub commit: Option<BuildCommit>,
}

impl BuildInfo {
    #[doc(hidden)]
    pub const fn __new(
        package: &'static str,
        bin: Option<&'static str>,
        version: &'static str,
        target: Option<&'static str>,
        parts: (StampParts, Option<CommitParts>),
    ) -> Self {
        let (built, commit) = parts;
        let commit = match commit {
            Some((hash, time, modified)) => {
                let time = match time {
                    Some(time) => Some(BuildStamp::from_parts(time)),
                    None => None,
                };
                Some(BuildCommit { hash, time, modified })
            }
            None => None,
        };
        Self {
            package,
            bin,
            version,
            built: BuildStamp::from_parts(built),
            target,
            commit,
        }
    }

    /// Returns the binary name, or else the package name.
    #[must_use]
    pub const fn program(&self) -> &'static str {
        match self.bin {
            Some(bin) => bin,
            None => self.package,
        }
    }

    /// Returns the `Commit` and `Built` lines, to show under a custom heading.
    ///
    /// The `Commit` line is left out when the commit is unknown.
    pub fn stamps(&self) -> impl Display + '_ {
        fmt::from_fn(|f| {
            if let Some(commit) = &self.commit {
                writeln!(f, "Commit {commit}")?;
            }
            write!(f, "Built {}", self.built)?;
            if let Some(target) = self.target {
                write!(f, " for {target}")?;
            }
            Ok(())
        })
    }
}

impl Display for BuildInfo {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} {}", self.program(), self.version)?;
        Display::fmt(&self.stamps(), f)
    }
}

#[doc = crate::_tags!(code)]
/// The source commit of a build.
#[doc = crate::_doc_meta!{
    location("code/build", struct BuildCommit),
    #[cfg(all(target_arch = "x86", not(target_os = "windows")))] // 4-byte aligned u64
    test_size_of(BuildCommit = 28|224; niche Option),
    #[cfg(all(target_pointer_width = "32", not(all(target_arch = "x86", not(target_os = "windows")))))]
    test_size_of(BuildCommit = 32|256; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(BuildCommit = 48|384; niche Option),
}]
/// Its [`Display`] writes the short hash, the date if known,
/// and `(modified)` when there were uncommitted changes.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuildCommit {
    /// The commit hash.
    pub hash: &'static str,
    /// When it was committed, if known.
    pub time: Option<BuildStamp>,
    /// Whether there were uncommitted changes, or `None` if that can't be told.
    pub modified: Option<bool>,
}

impl BuildCommit {
    /// Returns the first 12 characters of the hash.
    #[must_use]
    pub const fn short_hash(&self) -> &'static str {
        if self.hash.len() > 12 { self.hash.split_at(12).0 } else { self.hash }
    }
}

impl Display for BuildCommit {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.short_hash())?;
        if let Some(time) = self.time {
            write!(f, " {time}")?;
        }
        if self.modified == Some(true) {
            f.write_str(" (modified)")?;
        }
        Ok(())
    }
}

#[doc = crate::_tags!(code)]
/// A moment recorded during compilation.
#[doc = crate::_doc_meta!{
    location("code/build", struct BuildStamp),
    #[cfg(target_pointer_width = "32")]
    test_size_of(BuildStamp = 16|128; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(BuildStamp = 24|192; niche Option),
}]
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuildStamp {
    /// Seconds since the Unix epoch.
    pub unix: u64,
    /// The same moment in UTC, e.g. `2023-11-14T22:13:20Z`.
    pub utc: &'static str,
}

impl BuildStamp {
    const fn from_parts((unix, utc): StampParts) -> Self {
        Self { unix, utc }
    }

    /// Returns the date part, e.g. `2023-11-14`.
    #[must_use]
    pub const fn date(&self) -> &'static str {
        self.utc.split_at(10).0
    }
    /// Returns the time part, e.g. `22:13:20Z`.
    #[must_use]
    pub const fn time(&self) -> &'static str {
        self.utc.split_at(11).1
    }
}

impl Display for BuildStamp {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.utc)
    }
}

#[cfg(test)]
mod _test {
    use super::{BuildInfo, build_info};

    // Fails to compile if the proc macro and `__new` ever drift apart.
    const BUILD: BuildInfo = build_info!();

    #[test]
    fn gathers_this_build() {
        assert_eq!(BUILD.package, "devela");
        assert_eq!(BUILD.version, env!("CARGO_PKG_VERSION"));
        assert!(BUILD.built.utc.ends_with('Z'));
    }

    #[test]
    #[cfg(feature = "std")]
    fn display() {
        use crate::_dep::_std::format;
        const HASH: &str = "b1b9bf712345abcdef0123456789abcdef012345";
        let built = (1_700_000_000, "2023-11-14T22:13:20Z");
        let commit = (HASH, Some(built), Some(true));
        let full =
            BuildInfo::__new("pkg", Some("bin"), "1.0.0", Some("triple"), (built, Some(commit)));
        assert_eq!(
            format!("{full}"),
            "bin 1.0.0\n\
             Commit b1b9bf712345 2023-11-14T22:13:20Z (modified)\n\
             Built 2023-11-14T22:13:20Z for triple"
        );
        assert_eq!(full.built.date(), "2023-11-14");
        assert_eq!(full.built.time(), "22:13:20Z");
        let bare = BuildInfo::__new("pkg", None, "1.0.0", None, (built, None));
        assert_eq!(format!("{bare}"), "pkg 1.0.0\nBuilt 2023-11-14T22:13:20Z");
    }
}
