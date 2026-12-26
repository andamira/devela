# Spectrum emulator

From the workspace root, with the original 48K ROM embedded:

```sh
cargo run --release --bin spectrum -p devela_micros --features spectrum_x11,spectrum_roms
# alternatively:
./x rrb spectrum -p devela_micros -F spectrum_x11,spectrum_roms
```

It boots into BASIC. Give it a tape to load and run it: `-- --turbo-tape program.tap`.
The same as `--boot --autoload --turbo-tape --tape program.tap`.

Another 16 KiB ROM can be used with `--rom 48.rom`, which is
needed when there isn't any embedded.

Append `--tape program.tap` to mount a tape. It starts automatically when
the guest polls EAR like a loader, and pauses when polling ceases.
The CLI reports the total nominal tape duration, including pilots, data and gaps.
Actual loading time may differ because of pauses, guest code or turbo mode.
Enter `LOAD ""` yourself, or add `--autoload` to enter it on startup.
Add `--turbo-tape` to accelerate only while the tape is playing.
`--fast-load` combines autoload and turbo in a live window.

```sh
cargo run -p devela_micros --release --features spectrum_x11 --bin spectrum -- \
    --boot --rom 48.rom --tape program.tap --turbo-tape
```

For manual transport, add `--manual-tape`. Headless `--frames` with
`--fast-load` still consumes the complete tape before counting output frames.

## Keyboard and tape

| Host | Spectrum |
| --- | --- |
| Shift / Ctrl | Caps Shift / Symbol Shift |
| Backspace / Delete | DELETE (Caps Shift + 0) |
| Arrows | Cursor movement (Caps Shift + 5/6/7/8) |
| Escape / Caps Lock | EDIT / CAPS LOCK |
| Tab / Pause | Extended mode / BREAK |
| Keypad | Digits and arithmetic |
| F5 / F6 | Play or pause / rewind tape |
| F10 | Close live X11 window |

Letters and top-row digits retain their physical mapping, including Shift
combinations. Other punctuation keys use the character reported by the host;
the two Spectrum shifts remain available for entering native key chords.

Automatic transport detects sustained reads of ULA input ports, not a
particular ROM address. It may miss unusual loaders or mistake other dense
port polling for a loader; use F5/F6 for manual control and F7 to re-enable
automatic detection. Enabling auto pauses at the current position; disabling
auto leaves playback unchanged. The final tape gap plays to completion.

Turbo runs full guest CPU instructions and EAR pulses without wall-clock
pacing, then resumes normal speed. It is not a ROM trap.
Autoload enters `LOAD` as a keyword, like in the original ROM, or by letters in
the ROMs that expect them, like OpenSE BASIC.

The live X11 display captures border changes across the raster, including
the original tape loading stripes. Screen memory is still rendered as a
snapshot, and border writes are timed at instruction boundaries rather
than individual ULA bus cycles. The ULA delays the accesses to its port and
to the memory between `0x4000` and `0x7FFF`, as in the real machine, except
in programs run directly, without `--frames` or `--live`.

## ROMs

The opt-in feature `spectrum_roms` embeds the known ROMs that it finds in
`assets/spectrum/`, and compiles without the missing ones. The repository
has the original 48K ROM. The package in crates.io doesn't. See its [notice](../../../assets/spectrum/README.md).
Amstrad has kindly given permission to redistribute its copyrighted material,
but retains that copyright.

Pass any other ROM file with `--rom`.
ROMs have their own licensing terms, independent of devela's source code.

| ROM | Sources | Licensing and compatibility |
| --- | --- | --- |
| Sinclair 16K/48K | [Archive][sinclair], [checksums][images] | Original ROM; historical [Amstrad permission][amstrad] permits redistribution subject to conditions. Tested in 48K mode. |
| OpenSE BASIC 3.2.1 | [Upstream][opense], [Debian package][deb] | GPL-2.0-or-later **or** CC-BY-SA-3.0; see [copyright][copyright]. Cold boot tested; not a full compatibility claim. |
| J.G. Harston's BASIC | [Author][jgh], [archive][custom] | Modified Sinclair ROM; independent redistribution terms not verified. |
| GOSH Wonderful | [Archive][custom] | Modified Sinclair ROM; independent redistribution terms not verified. |
| Sinclair 128K, +2, +2A/+2B, +3 | [Archive][sinclair], [checksums][images] | Original banked ROMs; see historical permission. Not currently supported. |

Amstrad's permission retains copyright, requires preservation of original
notices and an acknowledgement, and prohibits charging for the ROM itself.
Check the precise terms before redistribution. It is not a general open-source
license. Third-party modifications may have additional rights holders.

On Debian-based systems that package OpenSE BASIC:

```sh
sudo apt install opense-basic
# ROM: /usr/share/spectrum-roms/opense.rom
```

SE Basic IV targets the Chloe 280SE and is not the same drop-in ROM as
OpenSE BASIC 3.x.

### Machine variants

| Machine | RAM | ROM |
| --- | ---: | ---: |
| ZX Spectrum 16K | 16 KiB | 16 KiB (same firmware as 48K) |
| ZX Spectrum 48K | 48 KiB | 16 KiB |
| ZX Spectrum 128K and original +2 | 128 KiB | 2 × 16 KiB |
| ZX Spectrum +2A/+2B and +3 | 128 KiB | 4 × 16 KiB |

Only the 48K memory map is implemented. A separate 16K configuration needs
the smaller RAM map; 128K needs RAM/ROM paging, screen selection and other
machine-specific hardware, including AY sound. Extra ROM files alone do not
provide support for these machines.

Any other bundled ROM should also be a separately licensed asset, with its
source, version, notices and checksum. The allocation-free machine should continue
to accept borrowed ROM bytes so that desktop, browser and embedded hosts
can select or supply firmware independently.

[sinclair]: https://speccy4ever.speccy.org/_SIN.htm
[images]: https://sinclair.wiki.zxnet.co.uk/wiki/ROM_images
[amstrad]: https://github.com/z00m128/zxs-rom/blob/master/LICENSE.md
[opense]: https://zxdesign.itch.io/opense
[deb]: https://packages.debian.org/opense-basic
[copyright]: https://metadata.ftp-master.debian.org/changelogs/main/o/opense-basic/opense-basic_3.2.1-1_copyright
[jgh]: http://mdfs.net/Software/Spectrum/Harston/
[custom]: https://speccy4ever.speccy.org/_CMS.htm
