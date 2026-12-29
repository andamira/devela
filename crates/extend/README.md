# devela_extend

Ecosystem extensions and adapters for devela.

Adapters follow devela’s public module paths and are also available at the crate root.
Enable only the dependencies and formats you use.

| Feature | Module | Items |
|---|---|---|
| `arboard` | `sys::os::clipboard` | `ClipboardArboard`, `ClipboardArboardError` |
| `cosmic_text` | `media::font` | `FontCosmic`, `TextCosmic`, `TextCosmicAlign` |
| `cpal` | `sys::device::audio` | `CpalHost`, `CpalStream` |
| `crossterm` | `sys::os::term` | `TermCrossterm`, `TermCrosstermRestore` |
| `gilrs` | `sys::device::gamepad` | `GilrsBackend` |
| `image` | `media::visual::image` | `ImageCodecError` and the shared image dependency |
| `image_png` | `media::visual::image` | `ImagePng` (includes `image`) |
| `image_jpeg` | `media::visual::image` | `ImageJpeg` (includes `image`) |
| `image_all` | `media::visual::image` | All supported image codecs |
| `midir` | `sys::device::midi` | `MidirInput`, `MidirOutput` |
| `sdl3` | `sys::device::display` | `Sdl3Backend` |
| `symphonia` | `media::audio` | `PcmSymphonia` |

Run the examples from the workspace root.

```sh
cargo run -p devela_extend -F crossterm --example term_crossterm
cargo run -p devela_extend -F image_png --example image_png
```

The terminal example exits on Escape. The image example writes `xor.ppm` and
`xor.png` in the current directory and checks both decoders against the same RGB pixels.

<!--
## Documentation

- [API documentation][api]: browse the library by module.
- [WIP documentation][wip]: current development API.

[api]: https://docs.rs/devela_extend/latest/devela_extend/
[wip]: https://andamira.github.io/devela_extend/wip/devela_extend/
-->

### ZX Spectrum emulator

The [emulator](../micros/src/bin/spectrum/README.md) of `devela_micros` is here also
in other systems: in a window with SDL3, or in a terminal with Crossterm.

`devela-spectrum-sdl3` has the same menu, keys and options as `devela-spectrum-x11`,
the sound of the system, and gamepads:

```sh
cargo run --release -p devela_extend --bin devela-spectrum-sdl3 \
    -F emu_sdl3,emu_roms,sdl3_build -- game.tap
```

With `sdl3_build` it includes SDL3 in the executable, that needs CMake, and in Linux the headers
of the X11 and Wayland libraries that it has to support. Without it, it uses the one of the system.
It's tested on Linux with X11, and on Windows only with Wine.

`devela-spectrum-crossterm` runs in any terminal that Crossterm supports. With `cpal` it also has sound,
in the first of PipeWire, PulseAudio or the default device that works.

```sh
cargo run --release -p devela_extend --bin devela-spectrum-crossterm \
    -F emu_crossterm,emu_roms,cpal_pulseaudio -- game.tap
```

On Linux it can also use `devela_micros/emu_pulse_wire` instead of `cpal_pulseaudio`,
that speaks with PulseAudio or PipeWire without any library.

It has the same menu, keys, options and styles as `devela-spectrum-tui`. The differences are:

| | `devela-spectrum-tui` | `devela-spectrum-crossterm` |
| --- | --- | --- |
| Systems | Linux | Those of Crossterm. Tested on Linux, and on Windows only with Wine. |
| Needs `std` | No, and it can be a static executable. | Yes |
| Sound | PulseAudio | With `cpal`, that keeps asking for samples while the machine is stopped, using some CPU. |
| If a signal ends it | It leaves the terminal as it was. | It doesn't, and `reset` may be needed. |

On Windows it can't ask the terminal what it supports. This means that it doesn't choose
images by itself, or offers them in the menu, that has to be done with `--style`,
and that it supposes cells of 8×16 pixels for them. Crossterm doesn't support there the Kitty keyboard protocol.
It tells when the keys are released, but never Shift or Control on their own,
so the keys are handled like in the terminals without that protocol.

### Audio output

On Debian or Ubuntu install `pkg-config` and `libasound2-dev` for ALSA.
For PulseAudio or PipeWire running pipewire-pulse, try the PulseAudio client first.

```sh
cargo run -p devela_extend -F cpal_pulseaudio --example audio_tone -- --list
cargo run -p devela_extend -F cpal_pulseaudio --example audio_tone -- pulseaudio
```

`--list` shows compiled hosts. Pass a host name after `--` to play a quiet
one-second tone. Use `alsa` to try the default ALSA device.

For native PipeWire install matching `libpipewire-0.3-dev` and `libspa-0.2-dev`
packages plus `libclang-dev`. With libspa 0.10.1 the SPA video layout needs
PipeWire headers from at least 0.3.65, even for audio. Check the development
version before enabling the feature. On 0.3.48 use `cpal_pulseaudio` alone.

```sh
pkg-config --modversion libpipewire-0.3
cargo run -p devela_extend -F cpal_pipewire --example audio_tone -- pipewire
```

### Audio files

Enable the desired formats with `symphonia_mp3`, `symphonia_flac`,
`symphonia_ogg` (Vorbis), `symphonia_m4a` (AAC and ALAC) or `symphonia_opus`
(Ogg Opus). The last one pulls in native libopus via symphonia-adapter-libopus.
Have CMake and a C compiler available for the bundled build.
`symphonia_all` enables all five features.

```sh
cargo run -p devela_extend -F symphonia_all --example audio_decode -- song.m4a
cargo run -p devela_extend -F symphonia_flac,cpal_pulseaudio --example audio_preview -- song.flac pulseaudio
```

The decoder reports frames including any untrimmed codec delay or padding
(especially AAC in M4A). The preview buffers at most five seconds and uses
linear interpolation to match the output rate. File I/O stays off the callback.

### Font rendering

```sh
cargo run -p devela_extend -F cosmic_text --example font_cosmic
cargo run -p devela_extend -F cosmic_text --example font_cosmic -- path/to/font.otf
```

The example writes `font_cosmic.ppm` and reports missing glyphs. Without a path,
it uses installed fonts and fallback. Supplying TTF or OTF bytes isolates the
font database, so unsupported scripts may be missing. The example uses devela's
PNM encoder and needs no optional image codec.

### Clipboard

Keep one handle per application. On Linux the owner may need to serve paste
requests, so the writer waits for Enter. Try these in separate terminals.

```sh
cargo run -p devela_extend -F arboard --example clipboard_arboard -- write "¡Hola!"
cargo run -p devela_extend -F arboard --example clipboard_arboard -- read
```

On Linux add `--primary` before `read` or `write` for the middle-click selection.
The default Linux backend uses X11 or XWayland. Use `arboard_wayland` to prefer
Wayland data control on supporting compositors. Neither feature requests image data.

### SDL3 display

Use `sdl3` with an installed SDL3 development library, or `sdl3_build` to
compile and link SDL3 statically using CMake and a C compiler.
For an X11 source build on Debian or Ubuntu install the following first.

```sh
sudo apt install build-essential cmake pkg-config libx11-dev libxext-dev libxcursor-dev \
    libxi-dev libxfixes-dev libxrandr-dev libxrender-dev libxss-dev libxtst-dev
cargo run -p devela_extend -F sdl3_build --example display_sdl3
```

Move the mouse, resize the window or press Escape to exit. The example
stretches a fixed RGB8 raster to the window. Input uses window coordinates.
Keyboard events represent keys and modifiers. They do not provide IME text.
nPass `-- --gamepads` to print controller events. Call `host.enable_gamepads()?`
once before polling to open existing and newly connected controllers. Match
`event.kind` for input and `event.target` for the window or device.

To test without opening a visible window, run each command in its own process.

```sh
SDL_VIDEO_DRIVER=dummy cargo run -p devela_extend -F sdl3_build --example display_sdl3 -- --once
SDL_VIDEO_DRIVER=dummy cargo test -p devela_extend -F sdl3_build --lib sdl3_dummy -- --ignored
```

### Standalone gamepads

On Debian or Ubuntu install `pkg-config` and `libudev-dev`. Omit `-- --list`
to watch events. When using Gilrs with an SDL3 window, leave SDL3 gamepad
input disabled. Device IDs are local to each backend.

```sh
cargo run -p devela_extend -F gilrs --example gamepad_gilrs -- --list
```

### MIDI

On Debian or Ubuntu install `pkg-config` and `libasound2-dev`. Live input
uses the ALSA sequencer. Try the built-in sequence without a device,
then copy an input ID from the list to monitor that port until Enter.

```sh
cargo run -p devela_extend -F midir --example midi_monitor -- --demo
cargo run -p devela_extend -F midir --example midi_monitor -- --list
cargo run -p devela_extend -F midir --example midi_monitor -- 'PORT_ID'
```

The monitor displays the backend timestamp in microseconds.
It shows the System Exclusive identifier and remaining data for complete
packets, and prints unrecognized input as raw bytes.
