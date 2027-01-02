//
//! The minimum supported Rust version, and the toolchains that have it.
//

use crate::{
    config::{Config, Find},
    detect::rustup,
};
use devela::{Path, PathBuf, TomlEvent, TomlEvents, TomlScalar, VersionReq, VersionSpelled};
use std::{fmt::Write, fs};

/// Shows the version that the project needs, and the one of each of its toolchains.
pub fn show(root: &Path, config: &Config) -> Result<String, String> {
    let manifest = root.join("Cargo.toml");
    let text = fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let minimum = rust_version(&text)
        .ok_or_else(|| format!("there's no `rust-version` in {}", manifest.display()))?;
    let needed = VersionReq::parse(&minimum)
        .map_err(|e| format!("{}: `{minimum}`: {e}", manifest.display()))?;

    let installed = rustup(root, &["toolchain", "list"])?;
    let installed: Vec<&str> =
        installed.iter().filter_map(|line| line.split_whitespace().next()).collect();

    // the official ones, and the ones that the project names
    let mut wanted = vec!["stable", minimum.as_str()];
    for need in &config.needs {
        if let Some(Find::Toolchain(name)) = &need.find
            && !wanted.contains(&name.as_str())
        {
            wanted.push(name);
        }
    }
    let mut rows: Vec<[String; 3]> = Vec::new();
    let mut compilers: Vec<(PathBuf, String)> = Vec::new();
    for name in wanted {
        let found = matching(&installed, name);
        if found.is_empty() {
            rows.push([name.into(), "-".into(), "not installed".into()]);
        }
        for (full, short) in found {
            let (release, state) = match inspect(root, full) {
                Err(why) => ("-".into(), why),
                Ok((path, release)) => {
                    let state = if let Some((_, same)) = compilers.iter().find(|c| c.0 == path) {
                        format!("the same as {same}")
                    } else {
                        compilers.push((path, short.into()));
                        let enough = VersionSpelled::find(&release)
                            .is_some_and(|(_, found)| needed.matches_minimum(found));
                        if enough { "enough" } else { "too old" }.into()
                    };
                    (release, state)
                }
            };
            rows.push([short.into(), release, state]);
        }
    }

    let mut out = format!("This project needs Rust {minimum}\n\n");
    let width = |i: usize| rows.iter().map(|row| row[i].len()).max().unwrap_or(0);
    let (names, releases) = (width(0), width(1));
    for [name, release, state] in &rows {
        _ = writeln!(out, "  {name:names$}  {release:releases$}  {state}");
    }
    Ok(out)
}

/// Returns the compiler of a toolchain, and its release.
fn inspect(root: &Path, toolchain: &str) -> Result<(PathBuf, String), String> {
    let path = rustup(root, &["which", "--toolchain", toolchain, "rustc"])?;
    let path = PathBuf::from(path.first().ok_or("rustup doesn't say where its compiler is")?);
    let text = rustup(root, &["run", toolchain, "rustc", "-V"])?;
    // `rustc 1.100.1 (0123456789 2026-12-01)`
    let release = text.first().and_then(|line| line.split_whitespace().nth(1));
    let release = release.ok_or("its compiler doesn't say its version")?;
    Ok((path.canonicalize().unwrap_or(path), release.into()))
}

/// The installed toolchains for a name, with their names in full and without the host.
///
/// Others that start the same are its variants: `rust-z80` also gives `rust-z80-1.101.0`.
fn matching<'a>(installed: &[&'a str], name: &str) -> Vec<(&'a str, &'a str)> {
    let is =
        |full: &&&str| full.strip_prefix(name).is_some_and(|r| r.is_empty() || r.starts_with('-'));
    installed.iter().filter(is).map(|full| (*full, without_host(full))).collect()
}

/// Leaves out the host, like `-x86_64-unknown-linux-gnu`.
fn without_host(name: &str) -> &str {
    const ARCHES: [&str; 6] =
        ["-x86_64-", "-aarch64-", "-i686-", "-armv7-", "-arm-", "-riscv64gc-"];
    ARCHES.iter().find_map(|arch| name.find(arch)).map_or(name, |at| &name[..at])
}

/// Reads the `rust-version` of a manifest: the one of the workspace, or else of the package.
fn rust_version(text: &str) -> Option<String> {
    let mut events = TomlEvents::new(text);
    let (mut workspace, mut package) = (false, false);
    let mut found = None;
    while let Some(event) = events.next_event().ok()? {
        match event {
            TomlEvent::Table(key) => {
                workspace = key.decoded_eq(&["workspace", "package"]);
                package = key.decoded_eq(&["package"]);
            }
            TomlEvent::ArrayTable(_) => (workspace, package) = (false, false),
            TomlEvent::Key(key) if (workspace || package) && key.decoded_eq(&["rust-version"]) => {
                if let Some(TomlEvent::Value(TomlScalar::String(s))) = events.next_event().ok()? {
                    let version = s.to_cow().into_owned();
                    if workspace {
                        return Some(version);
                    }
                    found = Some(version);
                }
            }
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_versions() {
        let package = "[package]\nname = 'a'\nrust-version = '1.90'\n";
        let workspace = "[workspace.package]\nrust-version = \"1.100.0\"\n";
        let inherits = "[package]\nrust-version.workspace = true\n";
        assert_eq!(rust_version(package).as_deref(), Some("1.90"));
        assert_eq!(rust_version(&[package, workspace].concat()).as_deref(), Some("1.100.0"));
        assert_eq!(rust_version(&[inherits, workspace].concat()).as_deref(), Some("1.100.0"));
        assert_eq!(rust_version(inherits), None);
        assert_eq!(rust_version("[other]\nrust-version = '1'"), None);
    }
    #[test]
    fn toolchains() {
        let installed =
            ["stable-x86_64-unknown-linux-gnu", "rust-z80", "rust-z80-1.101.0", "esp32"];
        assert_eq!(matching(&installed, "stable"), [(installed[0], "stable")]);
        assert_eq!(matching(&installed, "rust-z80").len(), 2);
        assert!(matching(&installed, "esp").is_empty());
    }
}
