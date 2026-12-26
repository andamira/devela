#!/bin/sh
#
# Builds, packages, runs, inspects or dumps ZX Spectrum 48K examples.

set -eu

#* Config *#

TOOLS_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
. "$TOOLS_DIR/_common.sh"

DIR="${EXAMPLE_DIR:-}"
[ -n "$DIR" ] || {
    echo "error: EXAMPLE_DIR not configured" >&2
    exit 1
}

# Target
TARGET="z80-unknown-none-elf"
TARGET_DIR="$DIR/target"
TOOLCHAIN="${TOOLCHAIN:-rust-z80}"

# More options for `cargo build`, like the features of a program elsewhere
CARGO_ARGS="${CARGO_ARGS:-}"

# Invocation
ACTIONS="build|inspect|dump|run"
ACTION="${1:-}"
NAME="${2:-${DEFAULT_NAME:-}}"

# Artifacts
ELF="$TARGET_DIR/$TARGET/release/$NAME.elf"
IMAGE="$TARGET_DIR/$TARGET/release/$NAME.bin"
TAP="$TARGET_DIR/$TARGET/release/$NAME.tap"

# Inspection
INSPECT_SYMBOLS="${INSPECT_SYMBOLS:-12}"

# Image
# Applications opt into lower RAM by linking the supplied script.
ORIGIN_HEX="${SPECTRUM_ORIGIN:-0x8000}"

# Host tools
PYTHON="${PYTHON:-python3}"
# The emulator, with its arguments separated by spaces (none can contain them).
# The tape goes last, except in Fuse, which has its own option for it.
RUNNER="${RUNNER:-fuse}"

# These are resolved from the Rust-Z80 installation by setup_toolchain().
SIZE="${SIZE:-}"
NM="${NM:-}"
OBJDUMP="${OBJDUMP:-}"
OBJCOPY="${OBJCOPY:-}"
LD_LLD="${LD_LLD:-}"

TAP_TOOL="$TOOLS_DIR/mk-spectrum-tap.py"


#* Functions *#

require_executable() {
    [ -x "$1" ] || {
        echo "error: executable not found: $1" >&2
        exit 1
    }
}

require_file() {
    [ -f "$1" ] || {
        echo "error: file not found: $1" >&2
        exit 1
    }
}

setup_toolchain() {
    require rustc

    # A development version counts as its release for Cargo, but it can lack
    # what became stable after it was built.
    NEEDED="$(sed -n 's/^rust-version = "\(.*\)".*/\1/p' "$TOOLS_DIR/../../../../Cargo.toml")"
    VERSION="$(rustc "+$TOOLCHAIN" --version)"
    case "$VERSION" in
        "rustc $NEEDED-"*)
            echo "warning: $TOOLCHAIN is an early $VERSION and may be too old for devela" >&2
            echo "update it with: $TOOLS_DIR/build-z80-rust.sh BUILD_DIR" >&2
            ;;
    esac

    SYSROOT="$(rustc "+$TOOLCHAIN" --print sysroot)"
    HOST="$(rustc "+$TOOLCHAIN" -vV | sed -n 's/^host: //p')"

    # With `rustup toolchain link rust-z80 rust-z80/install`,
    # the checkout is normally the parent of the sysroot.
    RUST_Z80_ROOT="${RUST_Z80_ROOT:-$(dirname "$SYSROOT")}"

    # llvm-z80 currently builds its tools here.
    LLVM_Z80_BIN="${LLVM_Z80_BIN:-$RUST_Z80_ROOT/build/$HOST/llvm/bin}"

    LD_LLD="${LD_LLD:-$SYSROOT/lib/rustlib/$HOST/bin/gcc-ld/ld.lld}"
    OBJCOPY="${OBJCOPY:-$LLVM_Z80_BIN/llvm-objcopy}"
    OBJDUMP="${OBJDUMP:-$LLVM_Z80_BIN/llvm-objdump}"
    SIZE="${SIZE:-$LLVM_Z80_BIN/llvm-size}"
    NM="${NM:-$LLVM_Z80_BIN/llvm-nm}"

    require_executable "$LD_LLD"
    require_executable "$OBJCOPY"
    require_executable "$OBJDUMP"
    require_executable "$SIZE"
    require_executable "$NM"
}

build() {
    require cargo
    require readelf
    require "$PYTHON"
    require_file "$TAP_TOOL"

    setup_toolchain

    cd "$DIR"

    case "$ORIGIN_HEX" in
        0x8000) export SPECTRUM_LINKER=spectrum48.x ;;
        0x7400)
            SPECTRUM_LINKER="$TOOLS_DIR/../../src/computer/sinclair/spectrum/s48/spectrum48-cold.x"
            require_file "$SPECTRUM_LINKER"
            export SPECTRUM_LINKER
            ;;
        0x7800)
            template="$TOOLS_DIR/../../src/computer/sinclair/spectrum/s48/spectrum48.x"
            require_file "$template"
            mkdir -p "$TARGET_DIR/$TARGET"
            SPECTRUM_LINKER="$TARGET_DIR/$TARGET/spectrum48-7800.x"
            sed 's/ORIGIN = 0x8000, LENGTH = 0x8000/ORIGIN = 0x7800, LENGTH = 0x8800/' \
                "$template" > "$SPECTRUM_LINKER"
            export SPECTRUM_LINKER
            ;;
        *) echo "error: unsupported Spectrum origin: $ORIGIN_HEX" >&2; exit 1 ;;
    esac

    # shellcheck disable=SC2086
    CARGO_TARGET_Z80_UNKNOWN_NONE_ELF_LINKER="$LD_LLD" \
        cargo "+$TOOLCHAIN" build \
            --release \
            --bin "$NAME" \
            --target-dir "$TARGET_DIR" \
            $CARGO_ARGS

    require_file "$ELF"

    ENTRY="$(
        LC_ALL=C readelf -h "$ELF" |
            awk '/Entry point address:/ { print $4; exit }'
    )"

    if [ "$ENTRY" != "$ORIGIN_HEX" ]; then
        echo "error: unexpected ELF entry point: $ENTRY" >&2
        echo "expected: $ORIGIN_HEX" >&2
        exit 1
    fi

    "$OBJCOPY" \
        -O binary \
        "$ELF" \
        "$IMAGE"

    "$PYTHON" "$TAP_TOOL" \
        "$IMAGE" \
        "$TAP" \
        "$ORIGIN_HEX" \
        >/dev/null

    echo "entry:      $ENTRY"
    echo "elf:        $(display_path "$ELF")"
    echo "image:      $(display_path "$IMAGE")"
    echo "image size: $(wc -c < "$IMAGE") bytes"
    echo "tap:        $(display_path "$TAP")"
    echo "tap size:   $(wc -c < "$TAP") bytes"

    size
}

run_action() {
    set -f # split the words, without expanding patterns
    # shellcheck disable=SC2086
    set -- $RUNNER
    set +f
    require "$1"

    case "${1##*/}" in
        fuse*) set -- "$@" -m 48 -t "$TAP" ;;
        *) set -- "$@" "$TAP" ;;
    esac

    echo "running: $(display_path "$TAP")"

    "$@"
}

dump_disassembly() {
    "$OBJDUMP" \
        -d \
        --triple=z80 \
        "$ELF"
}

dispatch
