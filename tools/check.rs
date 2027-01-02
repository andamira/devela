#!/usr/bin/env -S cargo +nightly -Zscript
---cargo
[package]
edition = "2024"
[dependencies]
devela = { version = "0.30.0", features = ["std"] }
itertools = "0.15"
lexopt = "0.3"
serde_json = "1"
toml_edit = "0.25"
---
//
//!
//
// TOC
// - config:
//   - const dep_all
//   - const dep_no_cross_compile_std
//   - const dep_no_cross_compile_ever
//   - const std_arches_no_cross_compile
//   - const std_arches
//   - const no_std_arches
//   - const linux_arches
//   - const size_arches
//   - const size_features
//   - const size_arches_16
//   - const size_features_16
//   - const no_test_crate
//
// - fn main:
//   - tests
//   - docs
//   - arches
//   - sizes
//   - miri
//   - modules
//
// - helpers:
//   - struct Args
//   - fn get_args
//   - fn print_help
//   - struct FeatureGraph
//   - fn get_msrv
//   - fn run_cargo
//   - fn rust_install_arch_targets
//   - fn rust_install_arches
//   - fn rust_install_nightly
//   - fn headline
//   - fn is_current_host_compatible
//   - fn filter_deps
//   - fn check_sizes
//   - fn size_assertions
//
// IMPROVE:
// - filter-out cross-compiling only for no_std platforms.
// - auto-install nightly/miri prerequisites when needed.
// - allow to associate a platform with features to be enabled.

#![allow(clippy::useless_format)]

use devela::all::{FsPath, is, sf};
use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet},
    env,
    fs::File,
    io::{BufRead, BufReader, Read},
    process::{Command, Stdio, exit},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};
use toml_edit::Document;

/* config */

const NIGHTLY: &str = "nightly"; // NOTE: specific version can be set like: nightly-2025-08-14

//* dependencies *//

#[rustfmt::skip]
/// All the optional external dependencies.
const DEP_ALL: &[&str] = &include!["../crates/devela/build/dep_all"];

#[rustfmt::skip]
/// Dependencies to not cross compile in arches in STD_ARCHES_NO_CROSS_COMPILE.
const DEP_NO_CROSS_COMPILE_STD: &[&str] = &[
];

/// Dependencies to not cross compile, ever.
const DEP_NO_CROSS_COMPILE_EVER: &[&str] = &[
    // DONE:CHECK: [x86_64-pc-windows-msvc](https://github.com/ashvardanian/StringZilla/pull/169)
    "dep_stringzilla",
];

#[rustfmt::skip]
/// Dependencies to not include in minimal-versions test.
// - https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#minimal-versions
// - https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#direct-minimal-versions
// - [minimal-versions](https://github.com/rust-lang/cargo/issues/5657)
const DEP_NO_MINIMAL_VERSIONS: &[&str] = &[
];

//* cross-compilation targets *//

const STD_ARCHES: &[&str] = &[
    // Linux 64-bit
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-1-with-host-tools
    "x86_64-unknown-linux-gnu",
    //
    // Windows Cygwin 64-bit
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-1-with-host-tools
    "x86_64-pc-windows-gnu",
];
const STD_ARCHES_NO_CROSS_COMPILE: &[&str] = &[
    // Linux i686, 32-bit, std, little-endian, (kernel 3.2+, glibc 2.17+)
    // may need to install `libc6-dev-amd64-i386-cross` for testing
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-1-with-host-tools
    "i686-unknown-linux-gnu",
    //
    // MacOs 64-bit
    // https://doc.rust-lang.org/rustc/platform-support/x86_64h-apple-darwin.html
    // NOTE: Build fails cross-compiling the coreaudio-sys transitive dependency.
    "x86_64-apple-darwin",
    //
    // https://doc.rust-lang.org/nightly/rustc/platform-support/riscv64gc-unknown-linux-gnu.html
    "riscv64gc-unknown-linux-gnu",
];
/// The targets, packages and features of the executables of the emulators.
const EMU_ARCHES: &[(&str, &str, &str)] = &[
    // a static executable for Linux, without any library
    ("x86_64-unknown-none", "devela_micros", "spectrum,emu_app,emu_pulse_wire"),
    ("x86_64-unknown-linux-gnu", "devela_micros", "spectrum,emu_x11,emu_pulse_wire"),
    ("x86_64-unknown-linux-gnu", "devela_extend", "emu_crossterm"),
    ("x86_64-unknown-linux-gnu", "devela_extend", "emu_sdl3"),
];
const NO_STD_ARCHES: &[&str] = &[
    // Bare x86_64, softfloat, 64-bit, no_std
    // https://doc.rust-lang.org/nightly/rustc/platform-support/x86_64-unknown-none.html
    "x86_64-unknown-none",
    //
    // Bare ARM64, hardfloat, 64-bit, no_std, little-endian, A64 set, (M1, M2 processors)
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-2-without-host-tools
    "aarch64-unknown-none",
    //
    // Bare ARMv7-M, 32-bit, no_std, little-endian, Thumb set, (Cortex-M processors)
    // https://doc.rust-lang.org/rustc/platform-support/thumbv7m-none-eabi.html
    "thumbv7m-none-eabi",
    //
    // https://doc.rust-lang.org/rustc/platform-support/wasm32-wasip1.html
    "wasm32-wasip1",
    //
    // https://doc.rust-lang.org/rustc/platform-support/wasm32-wasip1-threads.html
    // "wasm32-wasip1-threads",
    //
    // https://doc.rust-lang.org/rustc/platform-support/wasm32-wasip2.html
    // "wasm32-wasip2",
    //
    // https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html
    "wasm32-unknown-unknown",
];
// For testing sys::linux
const LINUX_ARCHES: &[&str] = &[
    //* Tier 1 (+ tier 2 for musl) *
    //------------------------------
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-1-with-host-tools
    //
    // Linux 64-bit
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-1-with-host-tools
    "x86_64-unknown-linux-gnu",
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-2-with-host-tools
    "x86_64-unknown-linux-musl",
    //
    // Linux i686, 32-bit, std, little-endian, (kernel 3.2+, glibc 2.17+)
    // may need to install `libc6-dev-amd64-i386-cross` for testing
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-1-with-host-tools
    "i686-unknown-linux-gnu",
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-2-without-host-tools
    "i686-unknown-linux-musl",
    //
    // ARM64 Linux (kernel 4.1, glibc 2.17+)
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-1-with-host-tools
    "aarch64-unknown-linux-gnu",
    // https://doc.rust-lang.org/rustc/platform-support.html#tier-2-with-host-tools
    "aarch64-unknown-linux-musl",
    //
    //* Tier 2 with host tools *
    //--------------------------
    // https://doc.rust-lang.org/nightly/rustc/platform-support.html#tier-2-with-host-tools
    //
    // https://doc.rust-lang.org/nightly/rustc/platform-support/riscv64gc-unknown-linux-gnu.html
    "riscv64gc-unknown-linux-gnu",
    //
    "arm-unknown-linux-gnueabihf",
    //
    "armv7-unknown-linux-gnueabihf",
    //
    //* Tier 3 *
    //--------------------------
    // https://doc.rust-lang.org/nightly/rustc/platform-support.html#tier-3
    //
    // WAIT?: https://github.com/rust-lang/rust/issues/88995
    // "riscv32gc-unknown-linux-gnu", // not available
];

/// Targets whose sizes are only checked at compile time.
const SIZE_ARCHES: &[&str] = &[
    // 32-bit, aligns `u64` to 8 bytes
    "armv7-unknown-linux-gnueabihf",
    "wasm32-unknown-unknown",
    // Windows
    "x86_64-pc-windows-gnu",
    "i686-pc-windows-gnu",
    // 32-bit, aligns `u64` to 4 bytes
    "i686-unknown-linux-gnu",
    // MacOs
    "aarch64-apple-darwin",
];
/// The feature sets of the size checks.
// `_docs_examples` adds the example types, which have their own claims.
const SIZE_FEATURES: &[&str] = &["allest,_docs_examples", "allest,_docs_examples,std,unsafe"];

/// 16-bit targets, which need `core` to be built from its sources,
/// and what rustdoc needs to be told about each one.
// Only their `test_size_of2!` claims are checked, until the old macro is removed.
const SIZE_ARCHES_16: &[(&str, &str)] = &[
    // the same cpu as in `.cargo/config.toml`, or rustdoc refuses to mix them
    ("avr-none", "-Ctarget-cpu=atmega328p"),
    ("msp430-none-elf", ""),
];
/// `allest` without the devices, the operating systems, `alloc` and GIF,
/// which don't build for 16-bit targets.
const SIZE_FEATURES_16: &[&str] = &["code_all,data_all,error_all,geom_all,lang_all,audio_all,\
    font_all,color,draw,image,png,pnm,qoi,num_all,phys_all,run_all,hw,io,mem_all,text_all,ui_all,\
    work_all,_docs_examples"];
/// What lets a test file compile where there's no `test` crate.
const NO_TEST_CRATE: &str = r"#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(no_tests)]
fn no_tests(_: &[&dyn Fn()]) {}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
";

type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;

/// Main logic.
fn main() -> Result<()> {
    let args = get_args()?;
    // an interrupted `--sizes` run leaves its test behind, which doesn't build on the host
    drop(GeneratedSizeTest::new()?);
    let msrv = is![args.no_msrv, "".into(), get_msrv().unwrap_or("".into())];
    println!("resolved MSRV from Cargo.toml: {msrv}");

    let features = FeatureGraph::load()?;
    let root_modules = features.root_modules()?;
    features.validate(&root_modules)?;
    let module_capabilities = features.module_capabilities(&root_modules)?;

    let cmd = "check";

    is! { args.install_arches, rust_install_arches(&msrv)? }
    is! { args.install_nightly, rust_install_nightly()? }

    /* tests */

    if let Some(group) = args.tests {
        let start = Instant::now();
        for (kind, flags) in [
            ("nightly", "_docs_nodep"),
            ("std", "all,std,unsafe,_docs_min,_max"),
            ("nightly", "_docs"),
            ("std", "all,std,safe,dep_all"),
            ("std", "all,std,unsafe,dep_all"),
            ("alloc", "all,alloc,safe"),
            ("alloc", "all,alloc,unsafe"),
            ("alloc", "all,alloc,safe,dep_all"),
            ("alloc", "all,alloc,unsafe,dep_all"),
        ] {
            is! { group != "all" && group != kind, continue }
            let mut run = TestTimes::default();
            let now = Instant::now();
            let nightly = kind == "nightly";
            let mut args = vec!["-F", flags, "--workspace", "--", "--color=always"];
            is! { nightly, args.extend(["-Z", "unstable-options", "--report-time"]) }
            let envs = [("RUSTFLAGS", "--cfg nightly")];
            let result = run_cargo_inner(
                if nightly { NIGHTLY } else { &msrv },
                "test",
                &args,
                if nightly { &envs } else { &[] },
                Some(&mut run),
                None,
            );
            run.wall = now.elapsed();
            headline(1, &format!("Test timings · {kind} · {flags}"));
            run.phases();
            result?;
        }
        if matches!(group, "all" | "std") {
            headline(1, "Tests · devela_tool");
            run_cargo(&msrv, "test", &["-p", "devela_tool"])?;
        }
        println!("Tests ({group}) · {:.3}s elapsed", start.elapsed().as_secs_f64());
    }

    /* docs */

    if args.docs {
        headline(0, &format!["`all` docs compilation:"]);
        sf! { run_cargo_with_env(NIGHTLY, "doc", &["--no-deps", "--workspace", "-F _docs"],
        &[("RUSTFLAGS", "--cfg nightly")])?; }
    }

    /* arches */

    if args.arches {
        let cmd = "clippy";

        rust_install_arch_targets(&msrv)?;

        let atotal: usize = LINUX_ARCHES.len()
            + NO_STD_ARCHES.len()
            + STD_ARCHES.len() * 2
            + STD_ARCHES_NO_CROSS_COMPILE.len() * 2
            + EMU_ARCHES.len()
            + 1;
        let mut a = 1_usize;

        sf! { headline(0, &format!["`all` checking in each architecture ({atotal}):"]); }

        // linux
        for arch in LINUX_ARCHES {
            sf! { headline(1, &format!("all,linux: arch {a}/{atotal}")); }
            sf! { run_cargo(&msrv, cmd,
            &["--target", arch, "--workspace", "-F all,linux"])?; }
            a += 1;
        }

        // no_std
        for arch in NO_STD_ARCHES {
            sf! { headline(1, &format!("no_std,unsafe: arch {a}/{atotal}")); }
            sf! { run_cargo( &msrv, cmd, &["--target", arch,
            "--workspace", "-F all,no_std,unsafe"])?; }
            a += 1;
        }

        // the executables of the emulators, that need features outside of `all`
        for (arch, package, flags) in EMU_ARCHES {
            sf! { headline(1, &format!("{package}, {flags}: arch {a}/{atotal}")); }
            run_cargo(&msrv, cmd, &["--target", arch, "-p", package, "--bins", "-F", flags])?;
            a += 1;
        }

        // the terminal one without `std`, over the library of C
        sf! { headline(1, &format!("devela_micros, emu_libc: arch {a}/{atotal}")); }
        let args = ["--target", "x86_64-unknown-linux-gnu", "-p", "devela_micros", "--bins"];
        let envs = [("RUSTFLAGS", "--cfg emu_libc"), ("CARGO_PROFILE_DEV_PANIC", "abort")];
        let sounds = ["", ",emu_pulse", ",emu_pulse_wire"];
        for features in sounds.map(|sound| format!("spectrum,emu_app{sound}")) {
            let flags = ["-F", &features];
            run_cargo_with_env(&msrv, cmd, &[&args[..], &flags[..]].concat(), &envs)?;
        }
        a += 1;

        // std, no dependencies
        for arch in STD_ARCHES {
            sf! { headline(1, &format!("std,unsafe: arch {a}/{atotal}")); }
            run_cargo(&msrv, cmd, &["--target", arch, "--workspace", "-F all,std,unsafe"])?;
            a += 1;
        }
        for arch in STD_ARCHES_NO_CROSS_COMPILE {
            sf! { headline(1, &format!("std,unsafe: arch {a}/{atotal}")); }
            run_cargo(&msrv, cmd, &["--target", arch, "--workspace", "-F all,std,unsafe"])?;
            a += 1;
        }

        // std, all dependencies (except DEP_NO_CROSS_COMPILE_EVER)
        for arch in STD_ARCHES {
            let deps = filter_deps(DEP_ALL, &[DEP_NO_CROSS_COMPILE_EVER]);
            let feature_flags = format!("all,std,unsafe,{}", deps.join(","));
            sf! { headline(1, &format!("std,unsafe,dep_all(filtered:_ever): arch {a}/{atotal}")); }
            run_cargo(&msrv, cmd, &["--target", arch, "--workspace", "-F", &feature_flags])?;

            a += 1;
        }

        // std, all dependencies (except DEP_NO_CROSS_COMPILE_[EVER|STD])
        for arch in STD_ARCHES_NO_CROSS_COMPILE {
            if is_current_host_compatible(arch) {
                sf! { headline(1, &format!("std,unsafe,dep_all: arch {a}/{atotal}")); }
                sf! { run_cargo(&msrv, cmd,
                &["--target", arch, "--workspace", "-F all,std,unsafe,dep_all"])?; }
                a += 1;
            } else {
                let deps =
                    filter_deps(DEP_ALL, &[DEP_NO_CROSS_COMPILE_EVER, DEP_NO_CROSS_COMPILE_STD]);
                let feature_flags = format!("all,std,unsafe,{}", deps.join(","));
                sf! { headline(1,
                &format!("std,unsafe,dep_all(filtered:_ever,_std): arch {a}/{atotal}")); }
                run_cargo(&msrv, cmd, &["--target", arch, "--workspace", "-F", &feature_flags])?;
                a += 1;
            }
        }
    }

    /* sizes */

    if args.sizes {
        check_sizes()?;
    }

    /* miri */

    if let Some(group) = args.miri {
        let deps = filter_deps(DEP_ALL, &[DEP_NO_CROSS_COMPILE_EVER]);
        let with_deps = format!("_docs_min,std,unsafe,{}", deps.join(","));
        let std = "-Zmiri-disable-isolation";
        let configs = [
            ("std", "std,unsafe", "_docs_min,std,unsafe", std),
            ("deps", "std,unsafe,dep_all(filtered:_ever)", with_deps.as_str(), std),
            ("no_std", "no_std,unsafe", "_docs_min,no_std,unsafe", "-Zmiri-env-forward=TERM"),
        ];
        let mut times = TestTimes::default();
        let selected = configs.iter().filter(|(key, ..)| group == "all" || group == *key);
        let atotal = selected.clone().count() * STD_ARCHES.len();
        let mut a = 1_usize;
        sf! { headline(0, &format!("miri testing ({atotal} runs):")); }

        // the sysroots are shared, so they are built one at a time
        if args.parallel {
            for arch in STD_ARCHES {
                run_cargo_inner(NIGHTLY, "miri", &["setup", "--target", arch], &[], None, None)?;
            }
        }
        let miri_start = Instant::now();

        for &(_, label, features, flags) in selected {
            let envs = [("RUSTFLAGS", "--cfg nightly"), ("MIRIFLAGS", flags)];
            let test = |arch: &str, log: Option<&Mutex<Log>>| {
                // Windows libtest uses SetConsoleTextAttribute, unsupported by Miri.
                let color = is![arch.contains("-windows-"), "--color=never", "--color=always"];
                let mut run = TestTimes::default();
                let start = Instant::now();
                let result = run_cargo_inner(
                    NIGHTLY,
                    "miri",
                    &[
                        "test",
                        "--color=always",
                        "--target",
                        arch,
                        "--workspace",
                        "-F",
                        features,
                        "--",
                        "-Z",
                        "unstable-options",
                        "--report-time",
                        color,
                    ],
                    &envs,
                    Some(&mut run),
                    log,
                )
                .map_err(|e| e.to_string());
                run.wall = start.elapsed();
                (run, result)
            };

            // in parallel the first target prints as it goes, and the others at the end
            let logs: Vec<_> = STD_ARCHES.iter().map(|_| Mutex::new(Vec::new())).collect();
            let mut done = Vec::new();
            if args.parallel {
                done = thread::scope(|scope| {
                    let test = &test;
                    let handles: Vec<_> = STD_ARCHES
                        .iter()
                        .zip(&logs)
                        .enumerate()
                        .map(|(i, (arch, log))| {
                            scope.spawn(move || test(arch, is![i == 0, None, Some(log)]))
                        })
                        .collect();
                    handles.into_iter().map(|h| h.join().unwrap()).collect()
                });
            }
            let mut done = done.into_iter();
            let mut failed = None;

            for (arch, log) in STD_ARCHES.iter().zip(&logs) {
                sf! { headline(1, &format!("{label}: {arch} ({a}/{atotal})")); }
                let (run, result) = done.next().unwrap_or_else(|| test(arch, None));
                log.lock().unwrap().iter().for_each(|(is_error, line)| print_line(*is_error, line));
                let state = is![result.is_ok(), "run", "partial run"];
                run.report(&format!("{state} {a}/{atotal} · {arch} · {label}"));
                times.merge(run);
                if let Err(error) = result {
                    failed = Some(error);
                    // the other parallel runs have already finished
                    is! { !args.parallel, break }
                }
                a += 1;
            }
            if let Some(error) = failed {
                times.report("cumulative, incomplete");
                return Err(error.into());
            }
        }
        times.real = args.parallel.then(|| miri_start.elapsed());
        times.report("cumulative");
        // WAITING for FIX: https://github.com/rust-lang/wg-cargo-std-aware/issues/69
        // for arch in NO_STD_ARCHES {}
    }

    /* minimal-versions */

    if args.minimal_versions {
        headline(0, &format!["minimal versions:"]);

        run_cargo(NIGHTLY, "update", &["-Z", "minimal-versions"])?; // set min versions

        let deps = filter_deps(DEP_ALL, &[DEP_NO_MINIMAL_VERSIONS]);
        let feature_flags = format!("_docs_nodep,{}", deps.join(","));
        sf! { run_cargo_with_env(NIGHTLY, "build", &["--workspace", "-F", &feature_flags],
        &[("RUSTFLAGS", "--cfg nightly")])?; }

        run_cargo(NIGHTLY, "update", &[])?; // set default max versions
    }

    /* modules */

    // check individual root modules and public module capabilities
    if args.single_modules {
        let mod_total: usize = root_modules.len() * 2 + module_capabilities.len();
        let mut mod_count = 1_usize;

        sf! { headline(0,
        &format!["Checking individual module features and root absence ({mod_total}):"]); }

        for module in &root_modules {
            headline(1, &format!("root-module `{module}` {mod_count}/{mod_total}"));
            // Only devela, since other workspace members would unify more roots in.
            let feature_flags = features.root_selection(module);
            run_cargo(&msrv, cmd, &["-p", "devela", "-F", &feature_flags])?;
            mod_count += 1;
        }

        for feature in &module_capabilities {
            let closure = features.closure(feature)?;
            let selective = root_modules.iter().any(|root| closure.contains(root));
            let scope = if selective { "selective" } else { "default roots" };
            headline(
                1,
                &format!("module capability `{feature}` [{scope}] {mod_count}/{mod_total}"),
            );

            let feature_flags =
                if selective { format!("__select_modules,{feature}") } else { feature.clone() };
            run_cargo(&msrv, cmd, &["--workspace", "-F", &feature_flags])?;
            mod_count += 1;
        }

        for module_to_filter in &root_modules {
            sf! { headline(1,
            &format!("all root modules except `{module_to_filter}` {mod_count}/{mod_total}")); }

            let modules = root_modules
                .iter()
                .filter(|module| *module != module_to_filter)
                .cloned()
                .collect::<Vec<_>>()
                .join(",");
            let feature_flags = format!("__select_modules,{modules}");
            run_cargo(&msrv, cmd, &["--workspace", "-F", &feature_flags])?;
            mod_count += 1;
        }
    }

    // check all root modules except the given list of exceptions
    if let Some(exceptions) = args.all_modules_except {
        sf! { headline(0,
        &format!["Checking all root modules except `{exceptions}`:"]); }

        let exceptions: HashSet<&str> = exceptions.split(',').collect();
        for exception in &exceptions {
            if !root_modules.iter().any(|module| module.as_str() == *exception) {
                return Err(format!("unknown root module `{exception}`").into());
            }
        }

        let modules = root_modules
            .iter()
            .filter(|module| !exceptions.contains(module.as_str()))
            .cloned()
            .collect::<Vec<_>>()
            .join(",");
        let feature_flags = format!("__select_modules,{modules}");
        run_cargo(&msrv, cmd, &["--workspace", "-F", &feature_flags])?;
    }

    // check all combinations of root modules
    if args.all_modules_combinations {
        // (exclude 0 modules from the count)
        let mod_comb_total: usize = 2_usize.pow(root_modules.len() as u32) - 1;
        let mut comb_count = 1_usize;

        sf! { headline(0, "Checking all root-module combinations ({mod_comb_total}):"); }

        for i in 1..=root_modules.len() {
            for combination in root_modules.iter().combinations(i) {
                sf! { headline(1,
                &format!("modules combination {comb_count}/{mod_comb_total}")); }
                let combined = combination.into_iter().map(String::as_str).join(",");
                let feature_flags = format!("__select_modules,{combined}");
                run_cargo(&msrv, cmd, &["--workspace", "-F", &feature_flags])?;
                comb_count += 1;
            }
        }
    }

    Ok(())
}

/* helpers */

/// CLI arguments state.
#[derive(Debug, Default, Clone, Eq, PartialEq)]
struct Args {
    no_msrv: bool,
    tests: Option<&'static str>,
    docs: bool,
    arches: bool,
    sizes: bool,
    single_modules: bool,
    all_modules_combinations: bool,
    all_modules_except: Option<String>,
    minimal_versions: bool,
    miri: Option<&'static str>,
    parallel: bool,
    install_arches: bool,
    install_nightly: bool,
}

/// A bare flag runs every group. Only an attached value selects a subset.
fn test_group(parser: &mut lexopt::Parser, groups: &[&'static str]) -> Result<&'static str> {
    let Some(value) = parser.optional_value() else { return Ok("all") };
    for &group in groups {
        is! { value == group, return Ok(group) }
    }
    Err(format!("invalid test group {value:?}, expected {}", groups.join(", ")).into())
}

/// CLI arguments parser.
fn get_args() -> Result<Args> {
    use lexopt::prelude::*;

    let mut no_msrv = false;
    let mut tests = None;
    let mut docs = false;
    let mut arches = false;
    let mut sizes = false;
    let mut single_modules = false;
    let mut all_modules_combinations = false;
    let mut all_modules_except = None;
    let mut minimal_versions = false;
    let mut miri = None;
    let mut parallel = false;
    let mut install_arches = false;
    let mut install_nightly = false;

    let mut parser = lexopt::Parser::from_env();

    // if there are no arguments, print help and exit
    is![env::args_os().len() == 1, {
        print_help(&parser);
        exit(0);
    }];

    sf! { while let Some(arg) = parser.next()? {
        match arg {
            Short('h') | Long("help") => { print_help(&parser); exit(0); }
            Short('t') => { tests = Some("all"); }
            Long("tests") => {
                tests = Some(test_group(&mut parser, &["nightly", "std", "alloc"])?);
            }
            Short('d') | Long("docs") => { docs = true; }
            Short('a') | Long("arches") => { arches = true; }
            // Short('s') | Long("show-arches") => { show_arches = true; }
            Short('m') | Long("single-modules") => { single_modules = true; }
            Long("all-modules-except") => {
                let exceptions: String = parser.value()?.parse()?;
                all_modules_except = Some(exceptions);
            }
            Long("all-modules-combinations") => { all_modules_combinations = true; }
            Long("sizes") => { sizes = true; }
            Long("miri") => {
                miri = Some(test_group(&mut parser, &["std", "deps", "no_std"])?);
            }
            Long("parallel") => { parallel = true; }
            Long("minimal-versions") => { minimal_versions = true; }
            Long("no-msrv") => { no_msrv = true; }
            Short('A') | Long("install-arches") => { install_arches = true; }
            Short('N') | Long("install-nightly") => { install_nightly = true; }
            _ => { let err = arg.unexpected(); print_help(&parser); return Err(Box::new(err)); }
        }
    }}

    Ok(Args {
        no_msrv,
        tests,
        docs,
        arches,
        sizes,
        single_modules,
        all_modules_combinations,
        all_modules_except,
        minimal_versions,
        miri,
        parallel,
        install_arches,
        install_nightly,
        // ..Default::default()
    })
}

/// Prints the help.
fn print_help(parser: &lexopt::Parser) {
    let msrv = get_msrv().unwrap_or("".into());
    let arches: usize = STD_ARCHES.len()
        + NO_STD_ARCHES.len()
        + STD_ARCHES_NO_CROSS_COMPILE.len()
        + LINUX_ARCHES.len();

    println!(
        "Usage: {name} [OPTIONS]

  -t, --tests[=GROUP]              run all tests or select nightly, std, alloc
  -d, --docs                       compile the documentation
  -a, --arches                     check {arches} architectures; install missing MSRV targets
      --sizes                      check the documented sizes on other targets (nightly)
      --miri[=GROUP]               run both targets for all groups or select std, deps, no_std
      --parallel                   with --miri, run both targets at the same time
  -m, --single-modules             check roots/capabilities individually,
                                   using selective roots where supported;
                                   then omit each root once
      --all-modules-combinations   check all root-module combinations
      --all-modules-except m1,…    check all roots except the given list
      --no-msrv                    do not enforce using the configured MSRV ({msrv})
  -A, --install-arches             preinstall architecture targets/components for MSRV + nightly
  -N, --install-nightly            install the nightly toolchain
  -h, --help                       display this help and exit

Architectures:
  std: {STD_ARCHES:?}
  no_std: {NO_STD_ARCHES:?}
  no cross-compile: {STD_ARCHES_NO_CROSS_COMPILE:?}
  linux: {LINUX_ARCHES:?}
",
        name = parser.bin_name().unwrap_or("check.rs")
    );
}

/// The local feature graph from `crates/devela/Cargo.toml`.
#[derive(Debug)]
struct FeatureGraph {
    order: Vec<String>,
    edges: HashMap<String, Vec<String>>,
}

impl FeatureGraph {
    /// Loads the devela feature table, preserving manifest order.
    fn load() -> Result<Self> {
        let cargo = FsPath::from_crate_root("crates/devela/Cargo.toml")?.into_inner();
        let mut contents = String::new();
        File::open(cargo)?.read_to_string(&mut contents)?;

        let cargo_toml: Document<_> = contents.parse()?;
        let features = cargo_toml
            .as_table()
            .get("features")
            .and_then(|item| item.as_table())
            .ok_or("missing [features] in crates/devela/Cargo.toml")?;

        let mut order = Vec::with_capacity(features.len());
        let mut edges = HashMap::with_capacity(features.len());

        for (name, item) in features.iter() {
            let values =
                item.as_array().ok_or_else(|| format!("feature `{name}` is not an array"))?;
            let children =
                values.iter().filter_map(|value| value.as_str()).map(str::to_owned).collect();

            order.push(name.to_owned());
            edges.insert(name.to_owned(), children);
        }
        Ok(Self { order, edges })
    }

    /// Returns the direct local feature dependencies of `feature`.
    fn direct(&self, feature: &str) -> Result<Vec<String>> {
        self.edges
            .get(feature)
            .cloned()
            .ok_or_else(|| format!("missing feature `{feature}`").into())
    }

    /// Returns the recursive closure of local features reachable from `feature`.
    fn closure(&self, feature: &str) -> Result<HashSet<String>> {
        if !self.edges.contains_key(feature) {
            return Err(format!("missing feature `{feature}`").into());
        }

        let mut seen = HashSet::new();
        let mut pending = vec![feature.to_owned()];

        while let Some(current) = pending.pop() {
            is! { !seen.insert(current.clone()), continue }
            if let Some(children) = self.edges.get(&current) {
                pending.extend(
                    children.iter().filter(|child| self.edges.contains_key(*child)).cloned(),
                );
            }
        }
        Ok(seen)
    }

    /// Root modules are defined canonically by the direct children of `all`.
    fn root_modules(&self) -> Result<Vec<String>> {
        let roots = self.direct("all")?;
        if let Some(root) = roots.iter().find(|root| !self.edges.contains_key(*root)) {
            return Err(format!("`all` references unknown root feature `{root}`").into());
        }
        Ok(roots)
    }

    /// Returns the features that select `root`, which also selects the roots it needs.
    fn root_selection(&self, root: &str) -> String {
        format!("__select_modules,{root}")
    }

    /// Concrete public module capabilities reachable from `allest`.
    fn module_capabilities(&self, roots: &[String]) -> Result<Vec<String>> {
        let allest = self.closure("allest")?;
        let roots: HashSet<&str> = roots.iter().map(String::as_str).collect();

        Ok(self
            .order
            .iter()
            .filter(|name| allest.contains(name.as_str()))
            .filter(|name| !roots.contains(name.as_str()))
            .filter(|name| !name.ends_with("_all"))
            .filter(|name| !name.starts_with('_') && !name.starts_with("dep_"))
            .filter(|name| !matches!(name.as_str(), "all" | "aller" | "allest"))
            .filter(|name| !matches!(name.as_str(), "alloc" | "std" | "no_std"))
            .filter(|name| !matches!(name.as_str(), "safe" | "safest" | "unsafe"))
            .filter(|name| !name.starts_with("safe_") && !name.starts_with("unsafe_"))
            .cloned()
            .collect())
    }

    /// Checks the aggregate feature contracts introduced by the module feature hierarchy.
    fn validate(&self, roots: &[String]) -> Result<()> {
        let aller = self.closure("aller")?;
        let allest = self.closure("allest")?;

        for root in roots {
            if !aller.contains(root) {
                return Err(format!("`aller` does not reach root feature `{root}`").into());
            }
            if !allest.contains(root) {
                return Err(format!("`allest` does not reach root feature `{root}`").into());
            }
        }

        for feature in self.order.iter().filter(|name| {
            name.ends_with("_all") && !name.starts_with('_') && !name.starts_with("dep_")
        }) {
            if !allest.contains(feature) {
                return Err(format!("`allest` does not reach aggregate feature `{feature}`").into());
            }
        }

        if let Some(feature) = aller.iter().find(|feature| {
            matches!(feature.as_str(), "alloc" | "std" | "unsafe") || feature.starts_with("unsafe_")
        }) {
            return Err(format!("`aller` unexpectedly enables `{feature}`").into());
        }

        Ok(())
    }
}

/// Returns the `rust-version` field from Cargo.toml
fn get_msrv() -> Result<String> {
    // read the Cargo.toml file
    let cargo = FsPath::from_crate_root("Cargo.toml")?.into_inner();
    let mut file = File::open(cargo)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    // Parse the contents as TOML and return the `rust`-version field
    let cargo_toml: Document<_> = contents.parse()?;
    cargo_toml
        .as_table()
        .get("workspace")
        .and_then(|ws| ws.as_table())
        .and_then(|ws| ws.get("package"))
        .and_then(|pkg| pkg.as_table())
        .and_then(|pkg| pkg.get("rust-version"))
        .map(|msrv| msrv.as_str().unwrap().to_owned())
        .ok_or("error".into())
}

/// Runs the given cargo `command` with `arguments`, using the `msrv` rust version.
///
/// If `msrv` is empty then it will be ignored.
fn run_cargo(msrv: &str, command: &str, arguments: &[&str]) -> Result<()> {
    run_cargo_inner(msrv, command, arguments, &[], None, None)
}

/// Runs the given cargo `command` with `arguments`, using the `msrv` rust version,
/// and applies the provided environment variables.
fn run_cargo_with_env(
    msrv: &str,
    command: &str,
    arguments: &[&str],
    envs: &[(&str, &str)],
) -> Result<()> {
    run_cargo_inner(msrv, command, arguments, envs, None, None)
}

/// The lines kept from a run, each with whether it came from the error output.
type Log = Vec<(bool, String)>;

/// Prints a line to the standard output or to the error output.
fn print_line(is_error: bool, line: &str) {
    is![is_error, eprintln!("{line}"), println!("{line}")];
}

/// Shared internal function to execute cargo with optional environment variables.
fn run_cargo_inner(
    msrv: &str,
    command: &str,
    arguments: &[&str],
    envs: &[(&str, &str)],
    mut times: Option<&mut TestTimes>,
    log: Option<&Mutex<Log>>,
) -> Result<()> {
    // The programs need `std`, which would reach the other members through their shared devela.
    let mut arguments = arguments.to_vec();
    if let Some(i) = arguments.iter().position(|a| *a == "--workspace") {
        arguments.splice(i + 1..i + 1, ["--exclude", "devela_tool"]);
    }
    // prints a line to its own stream, or keeps it for later
    let emit = |is_error: bool, line: String| match log {
        Some(log) => log.lock().unwrap().push((is_error, line)),
        None => print_line(is_error, &line),
    };
    let mut cmd = if msrv.is_empty() {
        println!("$ cargo {command} {}", arguments.join(" "));

        let mut c = Command::new("cargo");
        c.arg(command).args(["--color", "always"]).args(&arguments);
        c
    } else {
        println!("$ cargo +{msrv} {command} {}", arguments.join(" "));
        // println!("$ RUSTUP_TOOLCHAIN={msrv} cargo {command} {}", arguments.join(" "));

        let mut c = Command::new("cargo");
        if command == "miri" {
            c.arg(&format!("+{msrv}")).arg(command).args(&arguments);
        } else {
            c.arg(&format!("+{msrv}")).arg(command).args(["--color", "always"]).args(&arguments);
        }
        // c.arg(command).args(arguments).args(["--color", "always"]).env("RUSTUP_TOOLCHAIN", msrv);
        c
    };

    // Set environment variables if provided
    for &(key, value) in envs {
        cmd.env(key, value);
    }

    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();

    thread::scope(|scope| -> Result<()> {
        scope.spawn(|| {
            for line in BufReader::new(stderr).lines() {
                emit(true, line.unwrap());
            }
        });
        for line in BufReader::new(stdout).lines() {
            let line = line?;
            is! { let Some(times) = times.as_deref_mut(), times.record(&line) }
            emit(false, line);
        }
        Ok(())
    })?;

    let status = child.wait()?;

    if !status.success() {
        return Err("ERROR".into());
    }
    Ok(())
}

/// Cumulative libtest times across Miri targets and feature sets.
#[derive(Default)]
struct TestTimes {
    wall: Duration,
    /// The time that has passed, when the runs overlapped and `wall` adds them up.
    real: Option<Duration>,
    unit: Duration,
    docs: Duration,
    suite: Option<(Instant, bool)>,
    tests: HashMap<String, (Duration, usize)>,
}

impl TestTimes {
    fn record(&mut self, line: &str) {
        // Measure suite boundaries on the host, independent of the interpreted clock.
        if line.starts_with("running ") && (line.ends_with(" tests") || line.ends_with(" test")) {
            self.suite = Some((Instant::now(), false));
        } else if line.starts_with("test result:") {
            if let Some((start, docs)) = self.suite.take() {
                if docs {
                    self.docs += start.elapsed();
                } else {
                    self.unit += start.elapsed();
                }
            }
        }
        let Some(test) = line.strip_prefix("test ") else { return };
        let Some((name, result)) = test.rsplit_once(" ... ") else { return };
        if let Some((_, docs)) = &mut self.suite {
            *docs |= name.contains(" (line ");
        }
        // Color escapes can surround the status and the entire <0.123s> field.
        let Some((_, time)) = result.rsplit_once('<') else { return };
        let Some((secs, _)) = time.split_once("s>") else { return };
        let Ok(secs) = secs.parse::<f64>() else { return };
        let Ok(elapsed) = Duration::try_from_secs_f64(secs) else { return };
        let (total, count) = self.tests.entry(name.to_owned()).or_default();
        *total += elapsed;
        *count += 1;
    }

    fn merge(&mut self, run: Self) {
        self.wall += run.wall;
        self.unit += run.unit;
        self.docs += run.docs;
        for (name, (elapsed, samples)) in run.tests {
            let (total, count) = self.tests.entry(name).or_default();
            *total += elapsed;
            *count += samples;
        }
    }

    fn phases(&self) {
        let other = self.wall.saturating_sub(self.unit + self.docs);
        if let Some(real) = self.real {
            println!("Elapsed with parallel targets: {:.3}s", real.as_secs_f64());
            println!("Added up over the runs: {:.3}s", self.wall.as_secs_f64());
        } else {
            println!("Elapsed (including Cargo): {:.3}s", self.wall.as_secs_f64());
        }
        println!("  Unit/integration suites: {:.3}s", self.unit.as_secs_f64());
        println!("  Doctest suites:          {:.3}s", self.docs.as_secs_f64());
        println!("  Outside complete suites: {:.3}s", other.as_secs_f64());
    }

    fn report(&self, scope: &str) {
        headline(1, &format!("Miri timings · {scope}"));
        self.phases();
        // Rustdoc names include the source location. Doctests may overlap in time.
        for (label, docs) in [("Unit tests", false), ("Doctests", true)] {
            let mut rows: Vec<_> = self
                .tests
                .iter()
                .filter(|(name, _)| name.contains(" (line ") == docs)
                .map(|(name, &(time, count))| (name, time, count))
                .collect();
            is! { rows.is_empty(), continue }
            rows.sort_unstable_by_key(|&(name, time, _)| (std::cmp::Reverse(time), name));
            let sum = |n| rows.iter().take(n).map(|row| row.1).sum::<Duration>().as_secs_f64();
            let total = sum(rows.len());
            println!("{label} · {total:.3}s summed test time");
            is! { total == 0.0, continue }
            let percent = |secs: f64| 100.0 * secs / total;
            let n = rows.len().min(10);
            let top = sum(n);
            println!("Top {n} · {top:.3}s ({:.1}% of summed time)", percent(top));
            if !docs && !self.wall.is_zero() {
                println!("Top {n} vs elapsed: {:.1}%", 100.0 * top / self.wall.as_secs_f64());
            }
            for (name, time, count) in rows.iter().take(n) {
                let secs = time.as_secs_f64();
                println!("{secs:>10.3}s  {:>5.1}%  {count:>2}×  {name}", percent(secs));
            }
        }
    }
}

/// Ensures the architecture-check targets are installed for `toolchain`.
/// An empty toolchain uses rustup's current default.
fn rust_install_arch_targets(toolchain: &str) -> Result<()> {
    let mut seen = HashSet::new();

    for arch in STD_ARCHES
        .iter()
        .chain(STD_ARCHES_NO_CROSS_COMPILE)
        .chain(NO_STD_ARCHES)
        .chain(LINUX_ARCHES)
    {
        is! { !seen.insert(*arch), continue }

        let mut command = Command::new("rustup");
        command.args(["target", "add", arch]);
        if toolchain.is_empty() {
            println!("$ rustup target add {arch}");
        } else {
            println!("$ rustup target add {arch} --toolchain {toolchain}");
            command.args(["--toolchain", toolchain]);
        }

        if !command.status()?.success() {
            let toolchain = is![toolchain.is_empty(), "current", toolchain];
            return Err(
                format!("failed to install target `{arch}` for toolchain `{toolchain}`").into()
            );
        }
    }
    Ok(())
}

/// Installs the architecture targets for the current MSRV/default toolchain and nightly.
fn rust_install_arches(msrv: &str) -> Result<()> {
    println!("> rust_install_arches() // for MSRV and nightly\n");

    if !msrv.is_empty() {
        for component in ["clippy", "rustfmt"] {
            println!("$ rustup component add {component} --toolchain {msrv}");
            let status = Command::new("rustup")
                .args(["component", "add", component, "--toolchain", msrv])
                .status()?;
            if !status.success() {
                return Err(format!(
                    "failed to install component `{component}` for toolchain `{msrv}`"
                )
                .into());
            }
        }
        println!();
    }

    rust_install_arch_targets(msrv)?;
    rust_install_arch_targets(NIGHTLY)?;
    Ok(())
}

/// Setups nightly, and adds the miri component.
fn rust_install_nightly() -> Result<()> {
    println!("rustup toolchain install {NIGHTLY}");
    sf! { let _ = Command::new("rustup").args(["toolchain", "install", NIGHTLY]).status()?; }
    println!("rustup component add miri --toolchain {NIGHTLY}");
    let _ = Command::new("rustup")
        .args(["component", "add", "miri", "--toolchain", NIGHTLY])
        .status()?;
    Ok(())
}

/// Prints a headline
fn headline(level: usize, text: &str) {
    match level {
        0 => println!("\n{text}\n{}", "=".repeat(80)),
        1 => println!("\n> {text}\n{}", "-".repeat(60)),
        _ => println!("\nUNKNOWN HEADLINE LEVEL\n{text}\n"),
    }
}

/// Checks if the current host is compatible with the provided target architecture.
fn is_current_host_compatible(target_arch: &str) -> bool {
    let is_arch_compatible = {
        #[cfg(target_arch = "x86_64")]
        {
            target_arch.contains("x86_64")
        }
        #[cfg(target_arch = "aarch64")]
        {
            target_arch.contains("aarch64")
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            false
        }
    };

    let is_os_compatible = {
        #[cfg(target_os = "macos")]
        {
            target_arch.contains("apple-darwin")
        }
        #[cfg(target_os = "linux")]
        {
            target_arch.contains("linux")
        }
        #[cfg(target_os = "windows")]
        {
            target_arch.contains("windows")
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            false
        }
    };

    is_arch_compatible && is_os_compatible
}

/// The name of the test generated by [`check_sizes`].
const SIZE_TEST: &str = "_size_assertions";

/// The test generated by [`check_sizes`], removed when dropped.
struct GeneratedSizeTest(std::path::PathBuf);
impl GeneratedSizeTest {
    fn new() -> Result<Self> {
        let dir = FsPath::from_crate_root("crates/devela/tests")?.into_inner();
        Ok(Self(dir.join(format!("{SIZE_TEST}.rs"))))
    }
}
impl Drop for GeneratedSizeTest {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        // only succeeds if there are no other tests
        if let Some(dir) = self.0.parent() {
            let _ = std::fs::remove_dir(dir);
        }
    }
}

/// Checks the `test_size_of` lines of the docs on other targets, without running anything.
///
/// Each size doctest becomes a `const` assertion, that `cargo check` evaluates for the target.
/// The doctests are listed with an unstable output format of the nightly `rustdoc`.
fn check_sizes() -> Result<()> {
    let file = GeneratedSizeTest::new()?;
    std::fs::create_dir_all(file.0.parent().expect("inside the tests directory"))?;

    // the target, the features, and for 16-bit ones what rustdoc needs
    let mut runs: Vec<(&str, &str, Option<&str>)> = Vec::new();
    for arch in SIZE_ARCHES {
        runs.extend(SIZE_FEATURES.iter().map(|features| (*arch, *features, None)));
    }
    for (arch, rustdoc) in SIZE_ARCHES_16 {
        runs.extend(SIZE_FEATURES_16.iter().map(|features| (*arch, *features, Some(*rustdoc))));
    }
    let total = runs.len();
    let mut failed = Vec::new();
    headline(0, &format!("size checking ({total} runs):"));

    for (i, (arch, features, rustdoc_16)) in runs.into_iter().enumerate() {
        let is_16 = rustdoc_16.is_some();
        headline(1, &format!("{features}: {arch} ({}/{total})", i + 1));
        // 16-bit targets have no prebuilt libraries to install, only the sources
        let install =
            if is_16 { ["component", "add", "rust-src"] } else { ["target", "add", arch] };
        let status =
            Command::new("rustup").args(install).args(["--toolchain", NIGHTLY]).status()?;
        is! { !status.success(), return Err(format!("failed to prepare target `{arch}`").into()) }

        // their flags; the panic ones are for the test file, which can't unwind
        let flags = format!("target.{arch}.rustflags=[\"-Cpanic=abort\",\"-Zpanic_abort_tests\"]");
        let build: &[&str] = if is_16 {
            &["-Zbuild-std=core", "--config", "profile.dev.opt-level=1", "--config", &flags]
        } else {
            &[]
        };
        let (source, count) = size_assertions(arch, features, build, rustdoc_16)?;
        println!("{count} size assertions");
        std::fs::write(&file.0, source)?;
        let mut args = vec!["-p", "devela", "--test", SIZE_TEST, "--target", arch, "-F", features];
        args.extend_from_slice(build);
        if run_cargo(NIGHTLY, "check", &args).is_err() {
            failed.push(format!("{arch} ({features})"));
        }
    }
    is! { failed.is_empty(), return Ok(()) }
    Err(format!("size checks failed: {}", failed.join(", ")).into())
}

/// Returns the source of the size assertions for a target, and how many there are.
fn size_assertions(
    arch: &str,
    features: &str,
    build: &[&str],
    rustdoc_16: Option<&str>,
) -> Result<(String, usize)> {
    const MACROS: &[&str] = &["devela::test_size_of!(", "devela::test_size_of2!("];
    let is_16 = rustdoc_16.is_some();
    let macros = if is_16 { &MACROS[1..] } else { MACROS };
    let rustdoc = rustdoc_16.unwrap_or("");

    let output = Command::new("cargo")
        .arg(format!("+{NIGHTLY}"))
        .args(["test", "-q", "-p", "devela", "--doc", "--target", arch, "-F", features])
        .args(build)
        .env("RUSTDOCFLAGS", format!("{rustdoc} -Zunstable-options --output-format=doctest"))
        .stderr(Stdio::inherit())
        .output()?;
    is! { !output.status.success(), return Err("failed to list the doctests".into()) }

    let stdout = String::from_utf8(output.stdout)?;
    let json = stdout.lines().find(|line| line.starts_with('{')).ok_or("no list of doctests")?;
    let list: serde_json::Value = serde_json::from_str(json)?;
    let doctests = list["doctests"].as_array().ok_or("unknown format of the list of doctests")?;

    let mut source =
        String::from("// Generated by tools/check.rs --sizes\n#![allow(missing_docs)]\n");
    is! { is_16, source.push_str(NO_TEST_CRATE) }
    let mut count = 0;
    for code in doctests.iter().filter_map(|test| test["original_code"].as_str()) {
        let Some((cfgs, name, assertion)) = macros.iter().find_map(|name| {
            let (cfgs, assertion) = code.trim().split_once(&format!("{name}assert "))?;
            Some((cfgs, name, assertion))
        }) else {
            continue;
        };
        // only the generated doctests: attributes followed by a single assertion
        is! { !(cfgs.is_empty() || cfgs.starts_with("#[")) || assertion.contains('\n'), continue }
        source.push_str(&format!("{cfgs}{name}const {assertion}\n"));
        count += 1;
    }
    is! { count == 0, return Err("found no size doctests".into()) }
    Ok((source, count))
}

/// Filters a list of dependencies by excluding those found in any of the provided exclusion lists.
fn filter_deps<'a>(all_deps: &'a [&'a str], exclude_lists: &[&[&'a str]]) -> Vec<&'a str> {
    all_deps
        .iter()
        .filter(|&&dep| exclude_lists.iter().all(|exclude| !exclude.contains(&dep)))
        .copied()
        .collect()
}
