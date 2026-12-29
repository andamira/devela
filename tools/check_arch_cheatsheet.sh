#!/usr/bin/env bash
#
# Checks that every name in the x86 cheat sheet of `arch_kernel!` exists in `core::arch`.
# Names are read from the code spans starting with `_`, expanding their braces.

set -euo pipefail

sheet="$(dirname "$0")/../crates/devela/src/boot/base/sys/arch/cheatsheet_x86.md"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

# the restricted characters make it safe to `eval` each pattern
# (leaving out the types, and the prefixes explained at the top)
patterns=$(grep -oE '`_[a-z0-9_{},]+`' "$sheet" | tr -d '`' | grep -vxE '_mm(256)?|__.*')
{
	echo '#![allow(unused_imports)]'
	for pattern in $patterns; do
		eval "printf '%s\n' $pattern"
	done | sort -u | sed 's/.*/use core::arch::x86_64::&;/'
} > "$out/names.rs"

rustc --edition 2024 --crate-type lib --target x86_64-unknown-linux-gnu \
	--emit=metadata -o "$out/names.rmeta" "$out/names.rs"

echo "ok: $(grep -c '^use ' "$out/names.rs") names"
