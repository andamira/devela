#!/bin/sh
#
# Builds the `syscalls` binary for each selected Linux target and runs it,
# natively or under qemu-user. Exits non-zero if any target fails.
#
# usage: ./run.sh [TARGET|GROUP]...      (default: linux)
#
# The binary is freestanding and statically linked with rust-lld, so each
# target only needs its rustup component; no cross C toolchain or libc.
# Targets without an installed component or emulator are skipped.
#
# Emulators: qemu-user (Debian/Ubuntu: `apt install qemu-user`), found as
# qemu-<arch> or qemu-<arch>-static. On x86_64 hosts, i686 runs natively
# when the kernel has IA32 emulation, falling back to qemu-i386.

set -eu

DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
PROBES_DIR="$(dirname -- "$DIR")"
TARGET_DIR="$PROBES_DIR/target"

. "$PROBES_DIR/_shared/targets.sh"

PROFILE="${PROFILE:-release}"
RUN_TIMEOUT="${RUN_TIMEOUT:-60}"
case "$PROFILE" in
    dev) PROFILE_DIR=debug ;;
    *) PROFILE_DIR=$PROFILE ;;
esac

usage() {
    cat <<EOF
usage:
  ./run.sh [TARGET|GROUP]...

Builds and runs the raw syscall ABI suite on each selected Linux target.
Default: linux (every Linux target).

EOF
    target_usage
    cat <<EOF

environment:
  PROFILE=<name>   Cargo profile (default: release; needs panic = "abort")
  RUN_TIMEOUT=<s>  seconds before a run counts as hung (default: 60)
  QEMU_<ARCH>=…    emulator override, e.g. QEMU_AARCH64=/opt/qemu/bin/qemu-aarch64
EOF
}

SELECTORS=""
for arg in "$@"; do
    case "$arg" in
        -h|--help) usage; exit 0 ;;
        -*) echo "error: unknown option: $arg" >&2; exit 2 ;;
        *) SELECTORS="${SELECTORS}${SELECTORS:+ }$arg" ;;
    esac
done
[ -n "$SELECTORS" ] || SELECTORS="linux"

TARGETS=""
for selector in $SELECTORS; do
    select_target "$selector"
done

SYSROOT="$(rustc --print sysroot)"
PASSED=""
FAILED=""
SKIPPED=""

# A broken ABI can hang instead of failing, e.g. when an undeclared clobber
# corrupts a loop counter, so each run gets a time limit when possible.
run_limited() {
    if command -v timeout >/dev/null 2>&1; then
        timeout "$RUN_TIMEOUT" "$@"
    else
        "$@"
    fi
}

skip() {
    echo "  skip: $2"
    SKIPPED="${SKIPPED}${SKIPPED:+ }$1"
}

# Prints the command to run the binary under $TARGET_RUNNER, if available.
find_emulator() {
    var="QEMU_$(printf '%s' "${TARGET_RUNNER#qemu-}" | tr 'a-z0-9-' 'A-Z0-9_')"
    eval "override=\${$var-}"
    if [ -n "$override" ]; then
        printf '%s\n' "$override"
        return 0
    fi
    for name in "$TARGET_RUNNER" "$TARGET_RUNNER-static"; do
        if command -v "$name" >/dev/null 2>&1; then
            command -v "$name"
            return 0
        fi
    done
    return 1
}

run_target() {
    target=$1
    target_config "$target"
    echo
    echo "== linux/syscalls :: $target ($TARGET_TRIPLE) =="

    [ -n "$TARGET_RUNNER" ] || { skip "$target" "not a Linux target"; return 0; }

    if [ "$TARGET_BUILD_STD" -eq 0 ] && [ ! -d "$SYSROOT/lib/rustlib/$TARGET_TRIPLE" ]; then
        skip "$target" "rustup target add $TARGET_TRIPLE"
        return 0
    fi

    # Freestanding static executable, linked by rust-lld without startfiles.
    flags="${RUSTFLAGS-}"
    case "$TARGET_TRIPLE" in
        *-linux-*)
            flags="$flags -C linker=rust-lld -C linker-flavor=ld.lld"
            flags="$flags -C relocation-model=static -C target-feature=+crt-static"
            ;;
    esac
    [ -z "$TARGET_RUSTFLAGS" ] || flags="$flags $TARGET_RUSTFLAGS"

    set -- build --manifest-path "$DIR/Cargo.toml" --target-dir "$TARGET_DIR" \
        --profile "$PROFILE" --target "$TARGET_TRIPLE" --bin syscalls
    [ "$TARGET_BUILD_STD" -eq 0 ] || set -- "$@" -Zbuild-std=core
    [ -z "$TARGET_TOOLCHAIN" ] || set -- "+$TARGET_TOOLCHAIN" "$@"

    if ! RUSTFLAGS="$flags" cargo "$@"; then
        echo "  FAIL: build"
        FAILED="${FAILED}${FAILED:+ }$target"
        return 0
    fi
    exe="$TARGET_DIR/$TARGET_TRIPLE/$PROFILE_DIR/syscalls"

    status=0
    case "$TARGET_RUNNER" in
        native)
            run_limited "$exe" || status=$?
            ;;
        *)
            # Try direct execution first (native i686 on x86_64, or binfmt).
            # 126 means the kernel couldn't execute it.
            ran=0
            if [ "$TARGET_RUNNER" = qemu-i386 ] && [ "$(uname -m)" = x86_64 ]; then
                run_limited "$exe" 2>/dev/null || status=$?
                [ "$status" -eq 126 ] || ran=1
                [ "$ran" -eq 1 ] && echo "  (ran natively)"
            fi
            if [ "$ran" -eq 0 ]; then
                status=0
                if ! emulator="$(find_emulator)"; then
                    skip "$target" "$TARGET_RUNNER not found"
                    return 0
                fi
                run_limited "$emulator" "$exe" || status=$?
            fi
            ;;
    esac

    if [ "$status" -eq 0 ]; then
        PASSED="${PASSED}${PASSED:+ }$target"
    elif [ "$status" -eq 124 ]; then
        echo "  FAIL: timed out after ${RUN_TIMEOUT}s"
        FAILED="${FAILED}${FAILED:+ }$target"
    else
        echo "  FAIL: exit status $status"
        FAILED="${FAILED}${FAILED:+ }$target"
    fi
}

for target in $TARGETS; do
    run_target "$target"
done

echo
echo "== summary =="
echo "  passed:  ${PASSED:--}"
echo "  failed:  ${FAILED:--}"
echo "  skipped: ${SKIPPED:--}"

[ -z "$FAILED" ]
