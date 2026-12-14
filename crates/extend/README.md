# devela_extend

Ecosystem extensions and adapters for devela.

Adapters follow devela’s public module paths and are also available at the crate root.
Enable only the dependencies and formats you use.

| Feature | Module | Items |
|---|---|---|
| `crossterm` | `sys::os::term` | `TermCrossterm`, `TermCrosstermRestore` |
| `image` | `media::visual::image` | `ImageCodecError` and the shared image dependency |
| `image_png` | `media::visual::image` | `ImagePng` (includes `image`) |
| `image_jpeg` | `media::visual::image` | `ImageJpeg` (includes `image`) |
| `image_all` | `media::visual::image` | All supported image codecs |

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

### Audio output

On Debian or Ubuntu install pkg-config and libasound2-dev for ALSA.
For both optional Linux hosts add libpulse-dev, libpipewire-0.3-dev,
libspa-0.2-dev and libclang-dev.

```sh
cargo run -p devela_extend -F cpal_pipewire,cpal_pulseaudio --example audio_tone -- --list
```

This lists compiled hosts. Replace `--list` with `pipewire`, `pulseaudio` or
`alsa` to play one quiet second. With pipewire-pulse the first two paths
can reach the same server through different protocols.

### Audio files

Enable the desired formats with `symphonia_mp3`, `symphonia_flac`,
`symphonia_ogg` (Vorbis), `symphonia_m4a` (AAC and ALAC) or `symphonia_opus`
(Ogg Opus). The last one pulls in native libopus via symphonia-adapter-libopus.
Have CMake and a C compiler available for the bundled build.
`symphonia_all` enables all five features.

```sh
cargo run -p devela_extend -F symphonia_all --example audio_decode -- song.m4a
cargo run -p devela_extend -F symphonia_flac,cpal_pipewire --example audio_preview -- song.flac pipewire
```

The decoder reports frames including any untrimmed codec delay or padding
(especially AAC in M4A). The preview buffers at most five seconds and uses
linear interpolation to match the output rate. File I/O stays off the callback.
