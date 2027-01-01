//
//! Body of [`__build_parts!`][crate::__build_parts].
//!
//! It emits `(built, commit)`, as expected by `devela::BuildInfo::__new`:
//! - `built`: `(unix_seconds, utc)`
//! - `commit`: `Option<(hash, Option<(unix_seconds, utc)>, Option<modified>)>`
//

use crate::Build;
use proc_macro::TokenStream as TS;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

// The environment variables that can change the result.
const VARS: [&str; 4] = [
    "SOURCE_DATE_EPOCH",
    "DEVELA_BUILD_COMMIT",
    "DEVELA_BUILD_COMMIT_EPOCH",
    "DEVELA_BUILD_MODIFIED",
];

struct Commit {
    hash: String,
    epoch: Option<u64>,
    modified: Option<bool>,
}

pub(crate) fn body_build_parts(_: TS) -> TS {
    build_parts()
        .unwrap_or_else(|error| {
            let message = format!("build_info!: {error}");
            quote! { ::core::compile_error!(#message) }
        })
        .into()
}

fn build_parts() -> Result<TokenStream, String> {
    let dir = env::var("CARGO_MANIFEST_DIR").map_err(|e| format!("CARGO_MANIFEST_DIR: {e}"))?;
    let dir = Path::new(&dir);
    let built = stamp(Build::timestamp_seconds().map_err(|e| format!("SOURCE_DATE_EPOCH: {e}"))?)?;

    // The first source that applies wins: provided, packaged, repository.
    let mut tracked = Vec::new();
    let commit = match provided()? {
        Some(commit) => Some(commit),
        None => match fs::read_to_string(dir.join(".cargo_vcs_info.json")) {
            Ok(record) => packaged(&record),
            Err(_) => repository(dir, &mut tracked),
        },
    };
    let commit = match commit {
        Some(Commit { hash, epoch, modified }) => {
            let time = option(epoch.map(stamp).transpose()?);
            let modified = option(modified);
            option(Some(quote! { (#hash, #time, #modified) }))
        }
        None => option(None::<TokenStream>),
    };

    // Lets Cargo know what should make the calling crate recompile.
    let files = tracked.iter().filter_map(|path| path.to_str());
    let vars = VARS;
    Ok(quote! {{
        #( const _: &[u8] = ::core::include_bytes!(#files); )*
        #( const _: ::core::option::Option<&str> = ::core::option_env!(#vars); )*
        (#built, #commit)
    }})
}

fn stamp(seconds: u64) -> Result<TokenStream, String> {
    let utc = Build::format_timestamp(seconds).ok_or("timestamp exceeds year 9999")?;
    Ok(quote! { (#seconds, #utc) })
}

fn option<T: ToTokens>(value: Option<T>) -> TokenStream {
    value.map_or_else(
        || quote! { ::core::option::Option::None },
        |value| quote! { ::core::option::Option::Some(#value) },
    )
}

// A commit passed through environment variables. Empty variables count as unset.
fn provided() -> Result<Option<Commit>, String> {
    let var = |name: &str| match env::var(name) {
        Ok(value) => Ok((!value.is_empty()).then_some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(format!("{name}: {error}")),
    };
    let hash = var("DEVELA_BUILD_COMMIT")?;
    let epoch = var("DEVELA_BUILD_COMMIT_EPOCH")?;
    let modified = var("DEVELA_BUILD_MODIFIED")?;
    let Some(hash) = hash else {
        return match (epoch, modified) {
            (None, None) => Ok(None),
            _ => Err("DEVELA_BUILD_COMMIT is not set".into()),
        };
    };
    if !(7..=64).contains(&hash.len()) || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("DEVELA_BUILD_COMMIT is not a commit hash".into());
    }
    let epoch = epoch
        .map(|value| value.parse::<u64>())
        .transpose()
        .map_err(|e| format!("DEVELA_BUILD_COMMIT_EPOCH: {e}"))?;
    let modified = match modified.as_deref() {
        None => None,
        Some("true" | "1") => Some(true),
        Some("false" | "0") => Some(false),
        Some(_) => return Err("DEVELA_BUILD_MODIFIED must be true, false, 1 or 0".into()),
    };
    Ok(Some(Commit { hash, epoch, modified }))
}

// The record `cargo package` includes, which has no commit date.
fn packaged(record: &str) -> Option<Commit> {
    let record: String = record.split_whitespace().collect();
    let hash = record.split_once("\"sha1\":\"")?.1.split('"').next()?.to_string();
    let modified = Some(record.contains("\"dirty\":true"));
    Some(Commit { hash, epoch: None, modified })
}

// The repository tracking the crate's manifest, if there is one.
fn repository(dir: &Path, tracked: &mut Vec<PathBuf>) -> Option<Commit> {
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(dir)
            .arg("--no-optional-locks")
            .args(args)
            // these would override `-C`, e.g. when building from a git hook
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .stderr(Stdio::null())
            .output()
            .ok()?;
        output.status.success().then(|| String::from_utf8(output.stdout).ok())?
    };
    // An unrelated repository higher up (e.g. in the home directory) doesn't count.
    git(&["ls-files", "--error-unmatch", "Cargo.toml"])?;

    let log = git(&["log", "-1", "--no-show-signature", "--format=%H %ct"])?;
    let (hash, epoch) = log.trim().split_once(' ')?;

    // `cargo install --git` leaves its own untracked `.cargo-ok` in the checkout.
    let modified = git(&["status", "--porcelain", "--untracked-files=normal"])
        .map(|status| status.lines().any(|line| line != "?? .cargo-ok"));

    // The reflog changes on every commit and checkout.
    for name in ["logs/HEAD", "HEAD"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            let path = dir.join(path.trim_end());
            if path.is_file() {
                tracked.push(path);
                break;
            }
        }
    }
    Some(Commit {
        hash: hash.into(),
        epoch: epoch.parse().ok(),
        modified,
    })
}
