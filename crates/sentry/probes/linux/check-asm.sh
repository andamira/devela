#!/bin/sh
#
# Shows how each raw syscall arity compiles on the selected targets.
#
# usage: ./check-asm.sh [TARGET|GROUP]...   (default: linux)

set -eu

DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
LIST="$(mktemp)"

trap 'rm -f "$LIST"' EXIT HUP INT TERM

cd "$DIR"

[ "$#" -gt 0 ] || set -- linux

INSPECT_OUTPUT_LIST="$LIST" ../inspect.sh --lib "$@"

echo
echo "== raw syscall entry =="

while IFS= read -r asm; do
    [ -f "$asm" ] || continue

    echo
    echo "---- ${asm##*/} ----"

    # Print each probe_syscallN body, without assembler directives.
    awk '
        /^probe_syscall[0-6]:/ { show = 1 }
        show && /^[[:space:]]*\.(cfi_|p2align|file|loc|size|fnstart|fnend|save|setfp|pad)/ { next }
        show { print }
        show && /^\.Lfunc_end/ { show = 0; print "" }
    ' "$asm"
done < "$LIST"
