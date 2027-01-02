# Spectrum emulator

[Downloads](https://github.com/andamira/devela/releases) ·
[Build on demand](https://github.com/andamira/devela/actions/workflows/emu-spectrum.yml)

Choose a package by the end of its name:

| Package | Programs |
| --- | --- |
| `tui-linux-{x86_64,aarch64,armv7,riscv64}` | Linux terminal without shared libraries |
| `desktop-linux-x86_64` | X11 and SDL3 |
| `windows-x86_64` | Crossterm and SDL3 |
| `macos-{aarch64,x86_64}` | Crossterm and SDL3, for Apple Silicon or Intel respectively |

Unpack the archive. Run a program with `-V` for its version, UTC build time and Rust target,
or `--help` for its options. The Linux TUI uses bare Rust targets, so its target says
`none` even though the program runs on Linux. The Mac binaries aren't notarized.

### Packaging

From the repository root, `tools/emu-dist.sh --plan all` lists each archive, Rust target
and frontend. Use `tools/emu-dist.sh linux` to build the Linux archives, or substitute
`windows`, `macos`, `all`, one package suffix, or a frontend such as `sdl3`.
For a single executable use e.g. `sdl3-windows-x86_64` or `crossterm-linux-x86_64`.
The same choices work in the manual workflow. Manual builds stay in Actions.
Publishing a GitHub release for the workspace version builds all eight packages
and attaches them with `SHA256SUMS`. Run the manual workflow first to test a release.

Local builds need Bash, Python 3, Rust with each selected target installed,
the repository ROM, and CMake for SDL3. Linux desktop builds need X11 development headers.
CI builds the Windows archive with MSVC and tests it on a separate Windows runner.
To build it locally in Git Bash with Visual Studio C++ tools and Python on PATH, run
`EMU_WINDOWS_TARGET=x86_64-pc-windows-msvc bash tools/emu-dist.sh windows`.
On Linux the Windows target defaults to MinGW-w64. Check both programs with
`-V` on Windows before distributing a cross-built archive.
Build Mac packages on macOS with Xcode command line tools, or set `EMU_MAC_HOST`
to an SSH host with these tools. A missing prerequisite fails the selection.
Output goes to `dist/spectrum/` or `EMU_DIST_DIR`. The checksums cover the latest
selection only. Set `SOURCE_DATE_EPOCH` to override the build time with Unix seconds.

### Executables

The same emulator in several executables:

| Executable | Feature | Where |
| --- | --- | --- |
| `devela-spectrum-tui` | `emu_app` | In a terminal, on Linux. It doesn't need any library, or [`std`](#without-std). |
| `devela-spectrum-x11` | `emu_x11` | In an X11 window, on Linux. |
| `devela-spectrum-crossterm` | `emu_crossterm`, in [`devela_extend`](../../../../extend/README.md#zx-spectrum-emulator) | In a terminal, also outside Linux. |
| `devela-spectrum-sdl3` | `emu_sdl3`, in [`devela_extend`](../../../../extend/README.md#zx-spectrum-emulator) | In a window, also outside Linux, and with gamepads. |

Those in `devela_micros` also need the feature `spectrum`, to choose the computer.
From the workspace root, with the original 48K ROM embedded:

```sh
./x rrb devela-spectrum-tui -p devela_micros -F spectrum,emu_app,emu_roms
./x rrb devela-spectrum-x11 -p devela_micros -F spectrum,emu_x11,emu_roms
# alternatively:
cargo run --release --bin devela-spectrum-tui -p devela_micros --features spectrum,emu_app,emu_roms
```

They boot into BASIC. Give them a tape to load and run it: `-- program.tap`.
Add `-T` or `--turbo-tape` to run at full speed while it plays.

`--help` shows all the options, that can go before or after the files.

Another 16 KiB ROM can be used with `-r 48.rom` or `--rom 48.rom`, which is
needed when there isn't any embedded.

Use `-t program.tap` or `--tape program.tap` to mount a tape without loading it.
It starts automatically when the guest polls EAR like a loader, and pauses when
polling ceases.
The status shows where it is and its duration, including pilots, data and gaps.
The actual loading time may differ because of pauses, guest code or turbo mode.
Enter `LOAD ""` yourself, or add `--autoload` to enter it on startup.
`--fast-load` combines autoload and turbo in a live machine.

```sh
cargo run -p devela_micros --release --features spectrum,emu_x11 --bin devela-spectrum-x11 -- \
    --rom 48.rom --tape program.tap --turbo-tape
```

For manual transport, add `--manual-tape`. Headless `--frames` with
`--fast-load` still consumes the complete tape before counting output frames.

Both can also export the display without showing it, with `--frames N OUTPUT.ppm`,
or the sound of those frames, with `--frames N OUTPUT.wav`.
The screen can also be a `.png`, or a `.scr` with the bytes of its memory.

## Sound

The feature `emu_pulse` plays the sound with PulseAudio, or with PipeWire if it has
its server for PulseAudio. It needs the library `libpulse-simple` and its headers:

```sh
./x rrb devela-spectrum-tui -p devela_micros -F spectrum,emu_roms,emu_pulse
```

`PageUp` and `PageDown` change the volume, and `End` mutes it.
It goes in steps of 2 decibels, which the ear hears as equal, from 0 (as loud as it can be) to -60,
and under it there's silence. It starts at -30, or at the one given with `--volume DB`.
It's also the volume of the `.wav` files.

It doesn't need `std`: libpulse asks for the samples from a thread of its own.
It sounds around 80 ms late. When the terminal is so slow that the sound is cut,
it waits for some more. There's no sound while a tape plays in turbo, or while the
machine is stopped.

If the server restarts, the sound comes back by itself. It's tried for around a minute.

### Without the library

The feature `emu_pulse_wire` speaks the protocol of the server itself, so it needs
neither libpulse nor its headers, and works in the static executable too:

```sh
./x rrb devela-spectrum-tui -p devela_micros -F spectrum,emu_roms,emu_pulse_wire
```

It has no threads: the loop of the emulator sends the sound, so a slow terminal can cut it.
The server starts with 30 ms of it, and each time that they aren't enough it keeps 30 more,
up to 150 ms.
When `emu_pulse` is also enabled, the library is used.

## Without `std`

The terminal version doesn't need `std`. By default it uses devela's functions for Linux,
and with the feature `std` the ones of the standard library. X11 always needs it.

It can also be a static executable without any library, not even the one of C,
in the targets that don't have an operating system, but running over Linux:

```sh
rustup target add x86_64-unknown-none
cargo build --release --bin devela-spectrum-tui -p devela_micros \
    --features spectrum,emu_roms,emu_pulse_wire --target x86_64-unknown-none
```

For a smaller one add `--profile release-small`, instead of `--release`, that also works
for `devela-spectrum-x11`.

It takes around 290 KB with that profile, and less memory.
It uses somewhat more CPU, because that target doesn't have vector instructions.
The sound is only 12 KB of it. Use `emu_app` instead of `emu_pulse_wire` to leave it out.

It has also been run, in an emulator, for other architectures:
`aarch64-unknown-none`, `armv7a-none-eabihf`, `riscv64gc-unknown-none-elf`
and `riscv32imac-unknown-none-elf`. There isn't a target like these for 32-bit x86.

### Over the library of C

With `--cfg emu_libc` it doesn't use `std` either, but it links the library of C.
It's for using libpulse, or the systems without a target like those, as 32-bit x86.
It takes around 300 KB:

```sh
RUSTFLAGS="--cfg emu_libc" cargo build --profile release-small --bin devela-spectrum-tui \
    -p devela_micros --features spectrum,emu_app,emu_pulse,emu_roms
```

It needs a profile with `panic = "abort"`, like that one.

## The configuration file

What doesn't need to be given every time can be kept in a TOML file,
at `$XDG_CONFIG_HOME/devela-spectrum/config.toml`, by default inside `~/.config`.
In Windows it's inside `%APPDATA%`. Every executable reads the same one.

```toml
rom = "~/roms/48.rom"
turbo-tape = true
volume = -20
joystick = "kempston"
border = "thin"
scale = "fill"
no-status = true

[terminal]
style = "octant"
```

Each setting has the name of its option, and the arguments are applied after the file.
`--config FILE` reads another one, and `--no-config` none.

- Paths can start with `~/`, and the relative ones start where the file is.
- `rom` and `turbo-tape` are only used when they can be, so they don't have to be
  removed to show a screen, or to boot without a tape.
- Unknown settings are warned about. Wrong values and text that isn't TOML stop the program.
- Not every part of TOML is [read yet](https://docs.rs/devela/latest/devela/lang/repr/data/toml/),
  like floats and multiline strings.

## While it runs

`F1` opens the menu, with the machine stopped until `Escape` closes it:

```text
> Style             octant                      F9
  Scale             integer                     F3
  Border            auto                        F4
  ...
  Reset the machine
  Quit                                         F10

sixel  [octant]  sextant  quadrant  half
Not here: kitty
```

- Up and down choose a row, and left and right change its value. `Enter` does it.
- Below it shows the possible values, and which ones the terminal doesn't support.
- If the sound is lost it tells why, and `Enter` tries it again.
- The keys at the right do the same without the menu. `Tab` shows all of them.

`F12` or `Insert` opens a menu to insert a tape, or to take it out. Write a part of the
name to find it, or move with the arrows: left goes to the directory above.
- `Enter` inserts it, without touching the machine. Useful when a program asks for another tape.
- `F5` also starts the machine again and loads it, as when it's given in the command line.

`Home` pauses the machine, and lets it go on.

The menu can also save the game, in a new snapshot like `game-001.z80`, and restore the last one.
Other snapshots can be opened with `F12`, or from the command line. They have all the machine,
but not the tape, so for the games that continue loading it has to be inserted too:

```sh
devela-spectrum-tui game-001.z80 --tape game.tap
```

It reads the `.z80` files of any version and the `.sna` ones, if they are for a 48K,
and other emulators can open the ones that it saves.

`F11` saves the picture in the current directory, with a new name each time, like `game-001.png`.
It has the border of a television, except with `--border none`.

`F2` or `--no-status` hides the status, which still appears for a while when something changes:
`game.tap · F1 menu · tape 0:12/4:38 playing turbo · 3x · 960×752`
- What is running, and where the tape is.
- How many dots there are for each pixel. Under 1 some pixels are lost.
- The size of the window. Terminals [tell more](#in-the-terminal).

It takes up to 3 rows in narrow places, if that doesn't make the screen smaller.

## The picture

`F4` or `--border` changes the border:

| `--border` | |
| --- | --- |
| `auto` | The screen is as big as possible, and the border takes the rest. |
| `full` | The border of a television, even if the screen has to be smaller. |
| `thin` | The least one that is well visible: 8 dots in a window. In a terminal, two cells at each side and one above and below. |
| `none` | |

`F3` or `--scale` changes how it's enlarged. With `integer` it's a whole number of times,
so that every pixel is equal, and with `fill` it uses all the space. In both cases
it's reduced if it doesn't fit.

## In the terminal

`F9`, or the menu, changes how the picture is drawn, among the ways that the terminal supports:

| `--style` | Size of the picture, in cells | |
| --- | --- | --- |
| `kitty` | Any | Images, with the Kitty graphics protocol. |
| `sixel` | Any | Images, enlarged a whole number of times. |
| `octant` | 128×48 | Exact. The font needs the octants of Unicode 16. |
| `sextant` | 128×48 | It loses some lines. |
| `quadrant` | 128×48 | It loses half of the lines. Exact in 256×96. |
| `half` | 256×96 | Exact. |

The border adds 4×2 cells to these sizes, or 32×12 if it's `full` (64×24 for 256×96).
With characters it's better to use a small font. Sextants never have equal pixels,
but with `--scale fill` they need fewer cells to show them all.

The status also tells how it's shown: `octant 0.56x · 100×30 < 132×51 · 8×16px`
- The style, before the scale.
- The size of the terminal, and the one needed to see every pixel, in cells.
  Images need the fewest, because every pixel of the cell counts.
- The size of a cell in pixels, if the terminal tells it.

By default it uses images if the terminal says that it has them, and otherwise quadrants,
which practically every font has.

Ctrl+\ is like F10, which some terminals use for their menu.

In terminals with the Kitty keyboard protocol, like kitty, Alacritty, foot, Ghostty or
WezTerm (which needs `enable_kitty_keyboard = true`), the keys work as in a window:
several can be held at once, also Shift and Ctrl on their own. BREAK is Shift+Space.

The others don't tell when a key is released, so each key is held for 8 frames, and for
as long as the terminal repeats it. Only one key can be held at a time, except for firing
while the joystick moves, and Ctrl+C is BREAK.

## The joystick

With `--joystick`, or in the menu, the arrows move a joystick and `Tab` fires:

| `--joystick` | Up, down, left, right, fire |
| --- | --- |
| `none` | The arrows move the cursor, and `Tab` is the extended mode. A gamepad is a Kempston joystick. |
| `kempston` | The interface of Kempston, that most games support. |
| `sinclair` | The keys 9, 8, 6, 7 and 0, like in the first port of the Interface 2. |
| `cursor` | The keys 7, 6, 5, 8 and 0, like the ones of Protek and AGF. |

With `devela-spectrum-sdl3` it can also be a gamepad, with its directional pad or its left stick,
and any of its main buttons to fire. `Start` pauses the machine, and `Back` opens the menu,
where the pad moves, the lower button is `Enter` and the right one `Escape`.

It has to be the same one that is chosen in the game. Some games look for the Kempston one
only when they start, so it's better to choose it before loading them.

## Keyboard and tape

| Host | Spectrum |
| --- | --- |
| Shift / Ctrl | Caps Shift / Symbol Shift |
| Backspace / Delete | DELETE (Caps Shift + 0) |
| Arrows | Cursor movement (Caps Shift + 5/6/7/8), or [the joystick](#the-joystick) |
| Escape / Caps Lock | EDIT / CAPS LOCK |
| Tab / Pause | Extended mode / BREAK |
| Keypad | Digits and arithmetic |
| F1 / F2 | Menu / show or hide the status |
| F3 / F4 | Scale / border |
| F5 / F6 | Play or pause / rewind tape |
| F7 / F8 | Automatic transport / turbo |
| F9 | Style, in the terminal |
| PageUp / PageDown | Louder / softer |
| End | Mute |
| Home | Pause, or go on |
| F11 | Save the picture |
| F12 / Insert | Open a tape or a snapshot, or take out the tape |
| F10 | Close a live machine, after asking |

Letters and digits are the ones of the Spectrum. The symbols are typed like in the
host, also those of Shift with a digit, like `"`. The rest of the native
combinations are entered with the two Spectrum shifts.

Automatic transport detects sustained reads of ULA input ports, not a
particular ROM address. It may miss unusual loaders or mistake other dense
port polling for a loader; use F5/F6 for manual control and F7 to re-enable
automatic detection. Enabling auto pauses at the current position; disabling
auto leaves playback unchanged. The final tape gap plays to completion.

Turbo runs full guest CPU instructions and EAR pulses without wall-clock
pacing, then resumes normal speed. It is not a ROM trap.
Autoload enters `LOAD` as a keyword, like in the original ROM, or by letters in
the ROMs that expect them, like OpenSE BASIC.

A live machine captures border changes across the raster, including
the original tape loading stripes. Screen memory is still rendered as a
snapshot, and border writes are timed at instruction boundaries rather
than individual ULA bus cycles. The ULA delays the accesses to its port and
to the memory between `0x4000` and `0x7FFF`, as in the real machine, except
in programs run directly, without `--frames` or `--live`.

## Other frontends

Everything is in `devela_micros`, except what depends on each platform:

| Feature | |
| --- | --- |
| `emu` | `Spectrum48Host` runs a machine at its pace, and gives its picture in 16 colors. It takes the events of devela for the keys, and doesn't need `std` or allocate. |
| `emu_app` | `Spectrum48App` is the whole program, with its command line, for any `Spectrum48Frontend`. |
| | `Spectrum48Term` is the frontend for terminals, over any `TermBackend`. |
| | `Spectrum48Window` draws what a window shows, in pixels. |

A frontend shows a `Spectrum48Session` and gives it the events. It can also play the samples
of a `SpectrumSoundQueue`, from a thread or from the callback of an audio library.
See how short [the one for X11](window.rs) is.

## ROMs

The opt-in feature `emu_roms` embeds the known ROMs that it finds in
`assets/spectrum/`, and compiles without the missing ones. The repository
has the original 48K ROM. The package in crates.io doesn't.
See its [notice](../../../assets/spectrum/README.md).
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
