//
//! What the emulator needs from the system, besides showing the picture.
//!
//! With the feature `std` it comes from there, and without it from devela, on Linux.
//! In `target_os = "none"` it's the same Linux, for an executable without any library.
//!
//! The paths are text. The very few that aren't UTF-8 can't be used.
//

use self::prelude::*;

#[cfg(target_os = "none")]
mod free;
#[cfg_attr(
    any(feature = "std", not(any(target_os = "linux", target_os = "none"))),
    path = "host/std.rs"
)]
#[cfg_attr(
    not(any(feature = "std", not(any(target_os = "linux", target_os = "none")))),
    path = "host/linux.rs"
)]
mod system;

pub(super) use system::*;

/// What `std` has in scope by default, that isn't there without it.
pub(super) mod prelude {
    #[allow(unused_imports, reason = "not every module needs everything")]
    pub(crate) use alloc::{
        borrow::ToOwned,
        boxed::Box,
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };
}

/// Tells something in the standard error, in its own line.
pub(super) fn tell(text: &str) {
    write_error(&format!("{text}\n"));
}

/// Returns the last part of a path.
pub(super) fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
/// Returns the extension of the file, without the dot.
pub(super) fn extension(path: &str) -> Option<&str> {
    let (stem, extension) = file_name(path).rsplit_once('.')?;
    (!stem.is_empty()).then_some(extension)
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela::Duration;

    #[test]
    fn names() {
        for (path, name, ext) in [
            ("a.tap", "a.tap", Some("tap")),
            ("/b.c/a", "a", None),
            ("b/.tap", ".tap", None),
            ("b/a.b.scr", "a.b.scr", Some("scr")),
            ("", "", None),
        ] {
            assert_eq!((file_name(path), extension(path)), (name, ext), "{path}");
        }
    }

    #[test]
    fn files() {
        let dir = std::env::temp_dir().join(format!("devela-host-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let dir = dir.to_str().unwrap().to_owned();
        let path = |name: &str| format!("{dir}/{name}");

        let data: Vec<_> = (0..200_000_u32).map(|i| (i / 7) as u8).collect();
        write(&path("a"), &data).unwrap();
        assert!(read(&path("a")).unwrap() == data);
        write(&path("a"), b"less").unwrap();
        assert_eq!(read(&path("a")).unwrap(), b"less");
        write(&path("empty"), b"").unwrap();
        assert_eq!(read(&path("empty")).unwrap(), b"");

        assert!(is_same_file(&path("a"), &path("sub/../a")));
        assert!(!is_same_file(&path("a"), &path("empty")));
        assert!(!is_same_file(&path("a"), &path("none")) && !is_same_file("none", "none"));

        let mut found = vec![];
        visit_directory(&dir, |name, is_dir| found.push((name, is_dir))).unwrap();
        found.sort();
        assert_eq!(found, [("a".into(), false), ("empty".into(), false), ("sub".into(), true)]);

        for error in [
            read(&path("none")).unwrap_err(),
            read(&path("a/b")).unwrap_err(),
            read(&dir).unwrap_err(),
            write(&path("none/a"), b"").unwrap_err(),
            visit_directory(&path("none"), |_, _| {}).unwrap_err(),
        ] {
            assert!(error.contains("directory"), "{error}");
        }
        assert!(read("a\0b").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn surroundings() {
        assert!(!args().unwrap().contains(&std::env::args().next().unwrap()));
        assert_eq!(variable("PATH"), std::env::var("PATH").ok());
        assert_eq!(variable("DEVELA_NOT_THERE"), None);
        let before = now();
        std::thread::sleep(Duration::from_millis(5));
        let elapsed = now() - before;
        assert!(elapsed >= Duration::from_millis(5) && elapsed < Duration::from_secs(5));
    }
}
