#!/usr/bin/env bash
#
# Build Spectrum packages locally or on one runner per package.
#
## usage:
# tools/emu-dist.sh --plan all
# tools/emu-dist.sh all
# tools/emu-dist.sh linux
# tools/emu-dist.sh windows
# tools/emu-dist.sh macos
#
## individual selections:
# tools/emu-dist.sh tui-linux-x86_64
# tools/emu-dist.sh sdl3
# tools/emu-dist.sh crossterm-windows-x86_64

set -euo pipefail
cd "$(dirname "$0")/.."

# Package suffix, Rust target, frontends. Release groups are disjoint.
packages() {
	local windows=${EMU_WINDOWS_TARGET:-x86_64-pc-windows-gnu}
	cat <<END
tui-linux-x86_64 x86_64-unknown-none tui
tui-linux-aarch64 aarch64-unknown-none tui
tui-linux-armv7 armv7a-none-eabihf tui
tui-linux-riscv64 riscv64gc-unknown-none-elf tui
desktop-linux-x86_64 x86_64-unknown-linux-gnu x11 sdl3
windows-x86_64 $windows crossterm sdl3
macos-aarch64 aarch64-apple-darwin crossterm sdl3
macos-x86_64 x86_64-apple-darwin crossterm sdl3
END
}

# One authoritative selection for local builds and the Actions matrix.
plan() {
	local name target fronts front found=0
	while read -r name target fronts; do
		case $1 in
			all|"$name") ;;
			linux|windows|macos|tui) [[ -$name- == *-"$1"-* ]] || continue ;;
			*) continue ;;
		esac
		echo "$name $target $fronts"
		found=1
	done < <(packages)
	if (( found )); then return; fi
	while read -r name target fronts; do
		for front in $fronts; do
			[[ $1 == "$front" || $1 == "$front-$name" ]] || continue
			echo "$front-$name $target $front"
			found=1
		done
	done < <(packages | sed 's/^desktop-//; /^tui-/d')
	if [[ $1 == crossterm || $1 == crossterm-linux-x86_64 ]]; then
		echo 'crossterm-linux-x86_64 x86_64-unknown-linux-musl crossterm'
		found=1
	fi
	if (( !found )); then echo "Unknown selection: $1" >&2; return 2; fi
}

case ${1:-help} in
	help|-h|--help)
		echo "Usage: $0 [--plan] all|linux|windows|macos|tui|x11|crossterm|sdl3|NAME"
		packages
		exit ;;
	--plan) plan "${2:?missing selection}"; exit ;;
esac
[[ $# == 1 ]] || { echo "Expected one selection" >&2; exit 2; }
selection=$(plan "$1")
version=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)
: "${version:?missing workspace version}"
rom=crates/micros/assets/spectrum
[[ -f $rom/48.rom && $(wc -c < "$rom/48.rom") -eq 16384 ]] ||
	{ echo "Missing or invalid $rom/48.rom" >&2; exit 1; }
dist=${EMU_DIST_DIR:-dist/spectrum}
mkdir -p "$dist"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
host=$(rustc -vV | sed -n 's/^host: //p')
python=python3
if [[ $host == *windows* ]]; then python=python; fi
target_dir=$(cargo metadata --format-version 1 --no-deps | "$python" -c 'import json,sys; sys.stdout.write(json.load(sys.stdin)["target_directory"])')
if [[ $host == *windows* ]]; then target_dir=$(cygpath -u "$target_dir"); fi
unset CARGO_ENCODED_RUSTFLAGS
export RUSTFLAGS=''
mac_host=${EMU_MAC_HOST:-${SUDOKA_MAC_HOST:-}}

# The same commit for every package, also where the sources travel without git.
if [[ -z ${DEVELA_BUILD_COMMIT:-} ]] && commit=$(git rev-parse --verify -q HEAD); then
	export DEVELA_BUILD_COMMIT=$commit
	export DEVELA_BUILD_COMMIT_EPOCH=$(git log -1 --no-show-signature --format=%ct)
	export DEVELA_BUILD_MODIFIED=false
	[[ -z $(git status --porcelain) ]] || DEVELA_BUILD_MODIFIED=true
fi

# Send the working tree, including local edits. Only the archives come back.
remote_mac() {
	local sources=(Cargo.toml .cargo/config.toml crates tools/emu-dist.sh LICENSE-APACHE LICENSE-MIT)
	[[ ! -f Cargo.lock ]] || sources+=(Cargo.lock)
	[[ -n $mac_host ]] || { echo "Set EMU_MAC_HOST or run on macOS" >&2; exit 1; }
	tar -cf - --exclude=target --exclude=_wip --exclude=crates/sentry --exclude=crates/micros/examples \
		"${sources[@]}" |
		ssh -T -o BatchMode=yes -- "$mac_host" "sh -c '
			set -eu
			export PATH=\"\$HOME/.cargo/bin:\$PATH:/opt/homebrew/bin:/usr/local/bin\"
			work=\$(mktemp -d)
			trap \"rm -rf \\\"\$work\\\"\" EXIT
			cd \"\$work\"
			tar -xf -
			DEVELA_BUILD_COMMIT=${DEVELA_BUILD_COMMIT:-} \
			DEVELA_BUILD_COMMIT_EPOCH=${DEVELA_BUILD_COMMIT_EPOCH:-} \
			DEVELA_BUILD_MODIFIED=${DEVELA_BUILD_MODIFIED:-} \
			bash tools/emu-dist.sh $1 </dev/null >&2
			cd dist/spectrum
			tar -cf - *.tar.gz
		'" | tar -xf - -C "$work"
}

build() {
	local front=$1 bin=devela-spectrum-$1 crate=devela_extend features built output
	local args=(--profile release-small --target "$target")
	case $front in
		tui) crate=devela_micros; features=spectrum,emu_app,emu_pulse_wire,emu_roms ;;
		x11) crate=devela_micros; features=spectrum,emu_x11,emu_pulse_wire,emu_roms ;;
		crossterm)
			args+=(--config 'profile.release-small.panic="unwind"')
			features=emu_crossterm,cpal,emu_roms
			if [[ $target == *linux* ]]; then
				features=emu_crossterm,devela_micros/emu_pulse_wire,emu_roms
			fi ;;
		sdl3)
			features=emu_sdl3,sdl3_build,emu_roms
			if [[ $target == *apple* ]]; then args+=(--config profile.release-small.lto=false); fi ;;
	esac
	cargo build "${args[@]}" -p "$crate" --bin "$bin" --features "$features"
	built=$target_dir/$target/release-small/$bin$exe
	# The separate Windows job tests both executables after unpacking the ZIP.
	if [[ $host == "$target" && $target != *windows* || ($host == x86_64-unknown-linux-* && $target == x86_64-unknown-*) ]]; then
		output=$("$built" -V)
		echo "$output"
		[[ $output == "$bin $version"$'\n'*'Built '*"Z for $target" ]] ||
			{ echo "Unexpected version for $bin" >&2; exit 1; }
	fi
	cp "$built" "$dir/$bin$exe"
	echo "  $bin$exe --help" >> "$dir/README.txt"
	if [[ $target == *linux-gnu ]]; then
		local glibc
		glibc=$(objdump -T "$built" | grep -v '^[0-9a-f]* *w ' | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1)
		echo "    Requires X11 and glibc ${glibc#GLIBC_} or newer." >> "$dir/README.txt"
	fi
}

files=()
while read -r name target fronts; do
	base=devela-spectrum-$version-$name
	dir=$work/$base
	exe= archive=$base.tar.gz
	case $target in
		*apple*)
			if [[ $host != *apple* ]]; then
				remote_mac "$name"
				files+=("$archive")
				continue
			fi
			export MACOSX_DEPLOYMENT_TARGET=11.0
			needs="macOS 11 or later. These executables are not notarized." ;;
		*windows*) exe=.exe; archive=$base.zip; needs="Windows 10 or later." ;;
		*linux-gnu) needs="Linux with X11. SDL3 supports gamepads." ;;
		*) needs="Linux terminal. No shared libraries required." ;;
	esac
	mkdir "$dir"
	cp LICENSE-APACHE LICENSE-MIT "$rom/AMSTRAD.txt" "$dir/"
	cat > "$dir/README.txt" <<END
ZX Spectrum 48K emulator $version
$needs

Run from a terminal in this directory (prefix with ./ on Unix).
END
	for front in $fronts; do build "$front"; done
	cat >> "$dir/README.txt" <<END

Pass a .tap or .z80 file to start it. Press F1 for the menu.
Linux TUI and X11 sound uses PulseAudio or the PipeWire PulseAudio server.

The included ROM is separate from the software licenses.
Amstrad have kindly given their permission for the redistribution of their
copyrighted material but retain that copyright. See AMSTRAD.txt.
END
	if [[ $exe ]]; then
		(cd "$work" && "$python" -m zipfile -c "$archive" "$base")
	else
		tar -C "$work" -czf "$work/$archive" "$base"
	fi
	files+=("$archive")
done <<< "$selection"

# Only index this selection. Never pick up old versions or partial builds.
(
	cd "$work"
	if command -v sha256sum >/dev/null; then sha256sum -- "${files[@]}"
	else shasum -a 256 "${files[@]}"; fi
) > "$work/SHA256SUMS"
for file in "${files[@]}" SHA256SUMS; do mv "$work/$file" "$dist/"; done
cat "$dist/SHA256SUMS"
