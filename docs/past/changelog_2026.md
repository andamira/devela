# Changelogs from 2026

[0.31.0] 2026-12-31
===================

> We may say most aptly, that the Analytical Engine
> weaves algebraical patterns just as the Jacquard-loom
> weaves flowers and leaves.
> — Ada Lovelace: Notes on the Analytical Engine (1843)

```
This release brings more of devela's abstractions to life through
interactive applications, sound, graphics, and computer emulation,
while making its foundations lighter and more independently usable.
```

## Highlights

- msrv bump: minimum supported Rust version increased to 1.100.0.
- modularity: introduce `boot`, untangle module dependencies, and refine feature granularity.
- compile times: without features, devela now compiles in about 60% less time than in 0.30.
- mathematics: add fixed-point arithmetic, mathematical sequences, and compact integer representations.
- graphics: extend raster drawing and support GLSL-style shaders over scalar and vectorized arithmetic.
- codecs: add allocation-free, const DEFLATE, gzip, zlib, PNG, GIF and QOI codecs.
- audio and MIDI: add MIDI messages and files, PulseAudio, and improve ALSA support.
- terminals: add pseudoterminals, virtual screens, output parsing, and capability detection.
- text: update to Unicode 18.0, improve grapheme segmentation, character widths, and text layout.
- applications: expand Android integration, shared software rendering, gamepad input, and runtime timing.
- extensions: integrate SDL3, Crossterm, CPAL, Symphonia, cosmic-text, and other optional backends.
- emulation: introduce a ZX Spectrum 48K emulator with graphical and terminal frontends.

------------------------------------------------------------------------------

# Repository

## workspace
- add crate maturity and coverage ratings, with rationale in `docs/assessment.md`.

## build
- add `Build::{timestamp_utc, emit_build_stamp, emit_target}` with `SOURCE_DATE_EPOCH` support.
- show `CARGO_CFG_TARGET_FEATURE` in `__dbg` info.

## dependencies
- bump `jiff` to `1.0`.
- remove `safe_arch`, superseded by `arch_kernel!`.

## tooling
- package the Spectrum emulators for Linux, Windows and macOS with `tools/emu-dist.sh`,
  on release or on demand with `emu-spectrum.yml`.
- update `check.rs` to derive module checks from the Cargo feature graph,
  validate aggregate feature contracts, use selective root compilation
  where supported, and provision architecture targets.
- report nightly test timings in `check.rs` and rank slow Miri tests per target and
  feature set and across all runs, with elapsed time and separate doctest totals.
- reduce exhaustive workloads under Miri while keeping full native coverage,
  and avoid unsupported Windows console calls when printing test results.
- add `--parallel` to `check.rs`, to run the Miri targets at the same time, and use it in CI.
- add compilation benchmarking and LLVM IR analysis tools under `tools/perf/`,
  with feature-matrix measurements, module-level attribution, and report comparison.
- add nightly rustc self-profiling with phase and query timings, multi-run summaries,
  saved-report comparison, automatic profile-data repair, and optional verbose diagnostics.
- add `gen_unicode.rs` to generate devela's Unicode tables from the UCD files of any version:
  the grapheme property trie and its conformance cases, and the terminal widths of scalars.
- fix `tools/rustfmt` ignoring staged files: `changed` now compares with the last commit.
  Add `staged`, used by the pre-commit hook, and `untracked`, and cover `build` and `tools`.
- test macOS only on version tags and manual runs, and check it from Linux on every push.
- fix the `c16` and `cl16` cargo aliases on recent nightlies by optimizing the AVR build.
- check in `check.rs` the executables of the emulators, that need features outside of `all`.
- add the `release-small` profile, for smaller executables.
- restore the terminal after a panic in `devela-spectrum-tui` built with `panic = "abort"`.
- allow building `devela-spectrum-tui` without `std` over the library of C, with `--cfg emu_libc`,
  keeping its sound.


---

# devela

## Crate

### features & flags
- refactor module features for selective capabilities and recursive `_all` aggregations.
- add features: `aller`, `allest`.
- add code-related features: `build`, `call`, `init`, `source`.
- add data-related features: `access_all`, `codec_all`, `integrity_all`, `layout_all`, `pack_all`,
  `radix_all`, `symbol_all`, `value_all`, `adler`, `base32`, `base64`, `braille`, `buffer`, `byte`,
  `crc`, `crc_tables`, `crypto`, `deflate`, `ean`, `gzip`, `riff`, `sort`, `strided`, `table`, `unitile`, `uuid`, `value`, `yijing`, `zlib`.
- add error-related features: `error_all`.
- add geom-related features: `angle`, `measure`, `turn`.
- add lang-related features: `ffi_all`.
- add media-related features: `audio_all`, `font_all`, `image_all`, `bdf`, `bitfont`, `dvbf`,
  `gif`, `png`, `pnm`, `qoi`, `pcm`, `smf`, `wav`.
- add num-related features: `bitten`, `bitwise`, `cast`, `float`, `niche`, `prob`, `ratio`,
  `scale`, `signal`.
- add run-related features: `cap`, `control`.
- add sys-related features: `device`, `device_all`, `mem_all`, `os_all`, `midi`, `pulse`,
  `pulse_wire`, `replica`, `slice_eq`.
- add text-related features: `parse`, `text_layout`.
- add work-related features: `coro`, `future`.
- remove features: `net`, `service`, `windows`.
- rename features: `visual` to `visual_all`.
- generate `root_*` cfg aliases for selective root-module compilation.
- add `__select_modules` for opt-in root-module selection during development.
- make the root features enable the other roots they need.
- make the module capabilities enable the roots they need.
- let `event` enable the `ui` root without the rest of its content.
- hide internal root-selection conditions from public rustdoc availability annotations.
- show `alloc` in the availability annotations of the allocating example types.
- show `niche` without parentheses in the availability annotation of `BoundI8Example`.
- add missing size assertions to the documentation metadata of public types.
- fix size assertions of the app paths, `IterArgsOsRef` and `TermLinuxRestore` on Windows,
  32-bit x86 and other platforms.
- fix size assertions on the 32-bit targets that align `u64` to 8 bytes, like ARM, wasm and
  Windows, with the new `target_u64_align4` cfg alias.
- fix size assertions of `MemHedgeCtrl` on ARM, `LinuxStat` on 32-bit x86 Windows
  and `ExitStatusError` on `wasm32`.
- fix size assertions of `PulseCallbackHandle` and `IterArgsOsRef` under Miri.
- fix two DST examples that didn't fit their buffer on 32-bit targets.
- add `--sizes` to `check.rs`, to check the documented sizes on other targets.
- check `allest` for Windows and macOS, run the i686 doctests and the size checks in CI.
- skip the native libraries under Miri, to keep it out of the documented size conditions.
- fix compilation of `sleep4!` without `std` on targets without Linux syscalls.
- name the `_docs_examples` feature in the title of the example tag.
- fix compilation of `work` on targets without 8-bit atomics, like AVR and MSP430.
- exclude the Linux definitions on 16-bit targets, so that `aller` compiles there.
- rename feature `rand` to `prng`.

### structure
- move crate-root aggregation documentation out of yard, removing its dependency on `CONST!`.
- introduce public `boot` as the always-available root-independent substrate:
  - `boot::base`: devela-defined semantic vocabulary organized by canonical root domain.
  - `boot::deps`: centralized re-exports of Rust libraries and enabled external dependencies.
  - `boot::meta`: structural metaprogramming and procedural macros.
  - `boot::rust`: curated Rust library re-exports.
- preserve the semantic paths of boot abstractions in their respective domain modules.
- consolidate bootstrap documentation and dependency infrastructure,
  removing redundant synthesis macro documentation facades.
- provide a flat view of boot through `all_::_boot`.
- decouple the UTF-8 writing primitive from `Char`.
- move workspace compilation and invariant policy into `boot`, preserving its behavior
  and documenting the unchecked invariant contract.
- untangle foundational `code` from higher-level modules by localizing `ConstInit`
  and `BitSized` implementations and separating buffered size diagnostics.
- move `Version` and `VersionFull` buffered text encoding into `text::fmt`;
  keep the types and their core operations in `code::source`.
- lower `impl_trait!`, `set!`, `cswap!`, `ReprMode`, `BitSized`, `ByteSized`, `DebugExt` and `DebugWith`
  into `boot::base`.
- break the dependency cycle between the `data`, `num`, `sys` and `text` roots.
- lighten the base of `data`, so that `data` and `geom` only need `error`.
- fix a misspelled lint name in `CONST!` that slowed down compiling any root module.
- lower `slice!` and the `Slice` and `Str` methods it calls into `boot::base`, along with `OptRes`.
- skip `paste!` in the re-exports of Rust items, except for documentation.
- skip `paste!` in the documentation constants of the modules, and stop exporting them.
- make `mods_out!` write the items of `_mods` and `_pub_mods` directly inside `_all`,
  except for documentation, so that names are resolved faster.
- move the private arms of `bitfield!`, `buffer_linear!`, `buffer_ring!`, `cdbg!`,
  `const_assert!`, `const_warn!`, `g_swz!`, `is!`, `iter_strided!`, `lane!`, `macro_apply_alias!`,
  `macro_derive_alias!`, `punroll!`, `rand_pcg!`, `read_at!`, `scalar_offset!`, `set!`
  and `write_at!` into hidden macros, prefixed with `__`.
- mark the private macro arms with `%` instead of `@`, leaving `@` to the public syntax.

### examples
- add `sys/os/android/activity`: build, sign and run a Rust NativeActivity APK with
  a touch-controlled Sudoku board and selection restoration across activity recreation.
- add toolchain and device diagnostics to `sys/os/android/raw`.
- add `draw_shader`: GLSL-style fragment shaders painted on the CPU and saved as a PPM image.
- add `draw_shader_x11`: a plasma animated in an X11 window, painted by every thread,
  per pixel or 8 pixels at a time.
- add `midi_compose`: generates a MIDI composition in compile time.
- add `term_clusters`.
- add `term_pet`: runs a shell in a pseudoterminal, with a pet walking over it.
- make `alsa` require the `io`, `wav` and `work` features it uses.

## Modules

- move `org` and `vita` modules to the `revela` crate.

### code::any
- remove `AnyExt::type_hash` while preserving the hasher-parametric `type_hash_with`.

### code::build
- add `Build::emit_link_arg_bin`.

### code::init
- keep the extended `ConstInit` implementations behind the `init` feature.
- change `Option`'s `ConstInit` impl to `None`.

### code::ops
- gate `CallSemantics` and its call-site dimensions with the `call` feature.
- remove vendored `ScopeGuard`.

### code::panic
- add strategy `linux_exit` to `set_panic_handler!`.

### code::result
- remove unused `Mismatch<Interval<…>, H>` convenience constructors.
- remove `Infallible`, replace with `!`.

### code::source
- gate `CodeLocation`, `CodeSpan`, `include_from!`, `mod_from!`, `mod_path!`,
  and the text encoding of `Version` and `VersionFull`, with the `source` feature.

### data::access
- add `search` with caller-buffered breadth-first search (`Search`, `SearchNode`).
- gate `StridedIter` and `StridedIterMut` with the `strided` feature.

### data::codec
- update `Radix`: gate Base32 and Base64 codecs.
- gate the `crypto` module with the `crypto` feature.

#### data::codec::integrity
- add the `crc_tables` feature, for `Crc<u32>` to process 8 bytes at a time.
- add `*_accel` methods to `Adler32` and `Crc<u32>`, using CPU specific instructions
  with the `unsafe_hint` feature.
- speed up `Adler32` on inputs under 22 KiB.

#### data::codec::pack
- add `ByteRuns` to iterate over consecutive bytes, also in const contexts.
- add `BytePair` to pack blocks with a shared dictionary, expand them at compile time
  or stream their contents without allocation.
- add `Deflate`, `Gzip` and `Zlib`, allocation-free and const codecs,
  with the `deflate`, `gzip` and `zlib` features.
  Their encoders compress repetitions found at caller-chosen distances,
  and their decoders accept any valid stream,
  reporting `DeflateError`, `GzipError` and `ZlibError`.
  Decoding looks up the codes in tables, except on 16-bit targets.
  `Gzip` and `Zlib` also have `*_accel` methods, with faster checksums.

#### data::codec::crypto
- new namespace: `ShareVisual`, for Naor–Shamir visual secret sharing.

### data::layout
- gate `BufferRingU8`, `Sort` and `Table` with the `buffer`, `sort` and `table` features.

##### lang::prog::ffi::glsl
- new namespace: `Glsl`, for scalar built-in functions with exact GLSL semantics.
- new trait: `GlslFloat`, for shader math with any float-like scalar.
- new types: `GlslVec2`, `GlslVec3`, `GlslVec4`, generic over their scalar;
  the GLSL vector types become their aliases.
- new macro: `g_swz!`.
- implement operators, conversions and GLSL built-in functions for vectors of `GlslFloat` scalars,
  accepting scalars where GLSL overloads do.
- add float vector methods `extend`, `truncate` and `cross`.
- remove `PartialOrd` from `g_vec4`.
- fix `g_uvec*` docs and clarify the dimensions of non-square matrices.
- add `g_vec2::frag_coord`, and `to_unorm8` to `g_vec3` and `g_vec4`, to run shaders on rasters.
- implement `GlslFloat` for lanes, through the `glsl(..)` section of `lane!`.

#### lang::prog::script
- replace the generic `ScriptValue<R>` enum with `Value64` as the canonical scripting word.
- remove `R` from `ScriptOp`, `ScriptOutcome`, `ScriptMachine` and `ScriptHost`.
- add the `script` and `script_all` capability features, gating scripting and its value dependency.
- check arithmetic against the compact signed integer range and support opaque reference-token equality.
- reduce `ScriptMachine<4>` from 80 to 48 bytes on 64-bit targets.

#### media::audio::format
- add `MidiFile`, `MidiDivision` and `MidiTrack`, `MidiTracks`, `MidiTrackEvent`, `MidiTrackKind`.
- add `MidiFileWriter` for const SMF encoding into caller-provided storage.
- require `io` for `PcmRaw` and `PcmWav` methods `from_file` and `to_file`.

#### media::audio::pcm
- add const conversions `PcmSample::i16_to_f32` and `PcmSample::f32_to_i16`.
- add `PcmBuf::render_linear` for interleaved mono and stereo f32 clips.

### media::font
- new trait `FontBitmap`.

#### media::visual::color
- new type: `Palette`.
- new aliases: `RgbBytes`, `RgbaBytes`.
- add conversion methods to `Rgb8` and `Rgba8`.
- add sRGB hex parsing and decoding.

#### media::visual::draw
- add `CanvasRasterExt` methods `canvas_fill_triangle` and `canvas_fill_fan`.
- add `CanvasRasterExt` methods `canvas_paint`, `canvas_paint_region` and `canvas_paint_triangle`,
  coloring each cell from its coordinates.

#### media::visual::image
- add `Gif`, an allocation-free and const GIF codec, with the `gif` feature.
  `GifFrames` composes animations into RGBA, and `GifWriter` writes them from
  palette indices. Errors are reported as `GifError`, through `ImageError::Gif`.
- add `Png`, an allocation-free and const PNG codec, with the `png` feature,
  reporting `PngError` through the new `ImageError::Png` variant.
  It decodes every color type and bit depth, also interlaced, and encodes
  gray, RGB, RGBA and indexed images of 8-bit samples or less.
- add `Qoi`, an allocation-free and const QOI codec, with the `qoi` feature,
  reporting `QoiError` through the new `ImageError::Qoi` variant.
- add `decode_rgba8` to `Png`, `Qoi` and `Pnm`, to decode any of their images into
  RGBA with 8-bit samples.
- fix `Pnm::decode_u8` rejecting a buffer longer than the image.
- rename module `sixel` to `term`, which also holds `KittyImage`.
- new type `KittyImage`: sends, places and removes images with the Kitty graphics protocol.
  - `encode_zlib` sends them compressed, such as with `Zlib`.
- add method `SixelEncoder::encode_indexed`, using the palette of a `RasterIndexed8`,
  with transparency.
- fix `SixelEncoder` leaving empty the color values of zero, which `tmux` rejects.

##### media::visual::image::raster
- new types: `RasterIndexed8`, `RasterIndexed8Error`.
- add `RasterFormat::GRAYA16`, `RGBA16`, `RGB_LIN8` and `RGBA_LIN8`.
- new type `RasterTriangleIter`: filled triangles under the top-left rule, as cells or row runs.
- impl `Canvas` and `CanvasRaster` for `RasterSlice`, with its sample type as the color.

### num::dom
- remove traits: `Num`, `NumRef`, `NumInt`, and `NumRefInt`.
- replace `dom::real::float` with public `dom::float` and expose `dom::frac`.
- introduce public `dom::fixed` and `dom::complex` modules as placeholders.

#### num::dom::fixed
- new macro `fixed!`, for fixed-point types over integer carriers,
  with the operation families `base`, `fmt`, `trig` and `glsl`.
  - choose the default overflow policy per type: `native`, `wrapping`, `saturating`
    or `strict`; every policy is also available through its own method suffix.
  - round products down, or to the nearest with `mul_round`.
  - write the exact or rounded decimal value with the `fmt` family, in const and with `Display`,
    and usable as a carrier of `fmt_num!`.
  - build the `trig` tables at compile time, read with linear interpolation.
  - implement `GlslFloat` with the `glsl` family.
  - avoid wide products and quotients on small CPUs: divide by bytes on 16-bit targets,
    calculate square roots digit by digit, normalize logarithms with shifts,
    and calculate the sine without products for 16-bit carriers with up to 8 fraction bits.
- add example type `FixedExample`.

#### num::dom::float
- fix `Float::const_floor` and `const_ceil`, also used by `floor` and `ceil` without `std`,
  for values whose fractional part is smaller than `EPSILON`.
- fix the wrong results of `Float::log2_series` and `log10_series`,
  also used by `FloatExt::log2` and `log10` without `std`.
- gate `Float` and `FloatExt` with the `float` feature.

#### num::dom::int
- add macro `int!`.
- add example type `IntExample`.
- gate `prime_number_theorem` with the `int` feature.
- correct digit counts and digital roots for signed minima; define radices below 2 as zero.
- extract carrier-level digit and digital-root algorithms from `Int` for reuse by generated integer types.
- share division algorithms with `Int` and correct overflow-prone nearest rounding.

### num::fin
- add `bitwise!` macro.
- feature gate `Bitwise` and `BitOps` behind `bitwise`.
- migrate `set!`, `bitfield!`, `BitSpan`, and X11 bit-mask checks to `bitwise!`.

#### num::fin::seq
- add macro `seq!` for selective generation of const, indexed mathematical sequences over unsigned primitive carriers.
  - support concrete, generic and deferred implementations, with individual or all operations.
  - implement Thue-Morse, generalized Prouhet, Gray code, Fibonacci and Van der Corput sequences.
  - represent radical inverses as exact, unreduced ratios with nonzero denominators.
- add example type `SeqExample`.

### num::grain
- feature gate `Cast` implementations.
- simplify the casting methods of `Cast`, and allow inlining them from other crates.
- feature gate `PrimCast`, `PrimJoin` and `PrimSplit` traits.
- add `ReprInt::VALUE_BITS` to expose numeric value-bit capacity across integer representations.
- impl `ReprInt` for `NonValue*` and `NonZero*`.

#### num::grain::niche
- add `BittenU16<B>` for all 17 capacities and `BittenU32<B>` for all 33 capacities, 
  using compact byte-composed representations that preserve niches across byte boundaries.
- expand niche module documentation from the byte-specific type to the supported `BittenU*` family.
- refactor shared `BittenU*` representation selection and integrate `BittenU16` and `BittenU32`
  with `MaybeNiche`, `ReprInt`, `ReprIndex`, and `handle!`.
- make `BittenU*::BITTEN` and `BittenU*::BITS` available generically for every supported capacity.
- gate `NonNiche` and `NonZero` impls from `MaybeNiche`.
- gate the `NonValue*` types over `u128`, `usize` and the signed integers with the `niche` feature,
  along with the less common `MaybeNiche` impls.

#### num::grain::simd
- rename the module from `wide`.
- rename the `lane!` method suffixes `_wide` to `_dep_wide`, and `_simd` to `_core_simd`.
- add `lane!` float methods `abs`, `floor`, `sin`, `cos`, `exp` and `tanh`,
  with branch-free plain versions that vectorize, and `wide` versions.
- implement the `+`, `-` and `*` operators for lanes, with lanes and scalars on either side,
  and `/` and unary `-` for float lanes.
- add a `glsl(..)` section to `lane!`, implementing `GlslFloat` for the lanes.
- fix `mul_assign_wide` adding instead of multiplying.
- fix `rem_assign` and `%=` multiplying instead of taking the remainder.
- fix `sum` discarding its result, which it now returns.
- emit the `doc(cfg)` attributes of `lane!` only inside devela, so other crates
  can use it with `nightly_doc`.

### num::quant
- feature gate `Ratio*` and `Scale` implementations.
- new type `Decibel`: a ratio between amplitudes or between powers, in hundredths of a decibel.

### num::signal
- gate the `signal` module with the `signal` feature.

### phys::time
- add the `Gregorian` namespace for proleptic Gregorian calendar operations,
  replacing `is_leap_year` with `Gregorian::is_leap_year` and widening its year to `i64`.
- replace iterative Unix timestamp decomposition with constant-time Gregorian calendar arithmetic.
- correct negative timestamp and leap-year boundary handling.
- widen the year returned by `TimeUnixI64::split` to `i64`,
  supporting the entire representable Unix timestamp range.
- share the decomposition kernel between both Unix timestamp types.

### phys::unit
- rename `UnitSi` to `PrefixSi`, `UnitBi` to `PrefixBi`, the trait `Unit` to `UnitPrefix`,
  and the variant `None` of both enums to `One`.
- remove the `reduce_chain*` methods.
- `factor_i64` returns an `Option`, without negative factors for fractions,
  as does `factor_i128` in `PrefixSi` and in the trait. Conversions to integers
  are now `TryFrom`, except from `PrefixBi` to `i128`.
- `reduce*` no longer choose `Hecto`, `Deca`, `Deci` or `Centi`.
- add `PrefixAmount`, to show a quantity with a prefix, made with `PrefixBi::amount`
  or `PrefixSi::amount`.
- the `unit` feature no longer enables `float`.
- fix integer conversions from and to fractional SI prefixes, which now work from the exponents.
  The remainder of `convert_i64` and `convert_i128` is now in units of `from`.
- fix `reduce` losing the sign, and `reduce_i64` and `reduce_i128` not reducing negative values.
- fix `PrefixSi::reduce_i128` truncating values between `Exa` and `Zetta`.
- fix the symbols of `Hecto` and `Deca`, and the names of `Atto`, `Tebi` and `Mebi`.

### run
- feature-gate the `run` module.

### run::app
- rename `AppConfig` to `AppInfo` and expose it as application identity metadata.

### run::time
- new type `RunClock`: fixed simulation steps apart from presentation,
  with exact speed ratios, pause, requested steps, a catch-up limit and an interpolation fraction.
- new trait `RunWait`: let a host wait for an event or an absolute deadline.

#### sys::device::audio
- make `audio::alsa` and `audio::pulse` public modules, leaving in `audio` what they share
  and the main items of each: `Alsa`, `AlsaPcmHandle`, `Pulse`, `PulsePcmHandle`,
  `PulseWire`, `PulseWireStream` and `PulseWireCapture`.
- add ALSA latency control and query: `AlsaConfig`, `Alsa::open_pcm_with`
  and `AlsaPcmHandle::latency_micros`.
- add native PulseAudio playback and capture: `Pulse`, `PulsePcmHandle`, `PulseConfig`
  and `PulseError`, also usable with PipeWire through `pipewire-pulse`.
- add PulseAudio playback that speaks the protocol of the server, linking no library:
  `PulseWire`, `PulseWireStream` and `PulseWireError`, with the `pulse_wire` feature.
- add `PulseWireStream` methods `write`, `write_planar`, `write_all_planar`, `latency_micros`,
  `set_latency_ms`, `set_paused`, `set_volume_percent` and `discard`, implement `PcmSink`,
  `PcmSinkPlanar` and `PcmDrain` for it, and give up when the server stops answering.
  They open with the volume that the server remembers for the application.
- list the devices with `PulseWire::{pcm_devices, for_each_pcm_device}`,
  and play on any sink with `open_playback_on`.
- add recording to `PulseWire`: `PulseWireCapture`, opened with
  `open_default_capture`, `open_capture_with` or `open_capture_on`,
  reading with or without waiting, and implementing `PcmSource` and `PcmSourcePlanar`.
- add planar PulseAudio playback and capture, implementing `PcmSinkPlanar`
  and `PcmSourcePlanar` for `PulsePcmHandle`.
- add PulseAudio playback that asks for its samples through callbacks, without `std`:
  `Pulse::open_playback_callback` and `PulseCallbackHandle`.
- add PulseAudio sink and source listing: `Pulse::{pcm_devices, for_each_pcm_device}`.
- fix compiling `alsa` together with `safe_sys`.
- move the ALSA conversions of the shared audio types into the `alsa` module.
- fix ALSA `write_all` and `read_all` failing with `NoProgress` after an underrun or overrun,
  by retrying each transfer after recovering the stream.
- fix the ALSA channel order of multichannel audio, which now follows
  `AudioChannels::channels_expanded`, reordered to the device's channel map.
- fix ALSA samples being sent as little-endian on big-endian targets.
- fix `Alsa::pcm_devices` missing when the native library is unavailable.
- fix leaking the ALSA hardware parameters when they can't be initialized.
- fix a stray parenthesis in the message of `AlsaError::Unavailable`.
- fix ALSA transfers failing after `drain` or `discard` without calling `prepare`.

##### sys::device::display::android
- add `AndroidSurfaceUi` to render UI draw lists with the software renderer shared with X11.
- add `AndroidWindow`, `AndroidSurfaceFrame` and `AndroidWindowError` for software rendering
  into borrowed native window buffers.
- impl `Canvas` and `CanvasRaster` for `AndroidSurfaceFrame`, with RGB8 colors.

##### sys::device::display::x11
- forward focus changes as `EventWindow::FocusGained` and `EventWindow::FocusLost`.
- add `XFrontend::set_title` for the current X11 window.
- `XSurfaceUi` takes a text face and font instead of text_scale.
- impl `Canvas` and `CanvasRaster` for `XSurfaceFrame`, with RGB8 colors.

#### sys::device::midi
- add `MidiMessage` for const decoding and encoding of short MIDI 1.0 messages.
- add `MidiDecoder` for incremental MIDI 1.0 input with running status and real-time messages.
- stream System Exclusive boundaries and data through `MidiDecoder::push_stream` and `MidiSysEx`.
- add `MidiSysExRef` and `MidiSysExId` for inspecting borrowed System Exclusive packets.

### sys::arch
- add the `arch_kernel!` macro, for functions that run only when the CPU has the features
  they name, with no `unsafe` in their bodies, under the `unsafe_hint` feature.
  An optional `else` block is the fallback, and then they return the value itself.
  Its documentation includes a cheat sheet of the x86 intrinsics.
- add `arch_load_128`, `arch_load_256`, `arch_store_128` and `arch_store_256`,
  safe unaligned moves between arrays and x86 vector registers.
- remove the `Arch` methods that depended on `dep_safe_arch`, the `m128` to `m256i` types,
  and the `arch_cmp!` and `arch_round!` macros.

### sys::fs
- move application-specific directory resolution from `sys::env` into `sys::fs::app`.
- rename `AppEnv` to `AppPaths` and the platform implementations to `AppPathsXdg`,
  `AppPathsUnix`, `AppPathsApple`, and `AppPathsWindows`.
- new type alias `AppPathsNative`, selecting the usual implementation for the target.
- make `AppPathsWindows` honor `%APPDATA%` and `%LOCALAPPDATA%`.
- fix inverted validation in `AppInfo::new` and add regression tests.

### sys::mem
- require `prng` for `Alloc` methods `random_weak_u64` and `random_weak_bytes`,
  and for its `RandTry` implementation.
- enable `AllocLinuxMmap` on freestanding Linux syscall targets without libc.
- add `Mem` methods: `conjure_zst`, `transmute`.
- add `MemExt` method: `transmute`.
- remove standalone fn `transmute` re-export.
- re-export `DropGuard`, use it to replace the old `ScopeGuard`.
- re-export `Allocator`, `AllocError`, `GlobalAlloc`, `MemLayout`, and
  `MemLayoutError` from `core::alloc`, without requiring `alloc`.
- re-export `Global` as `AllocGlobal` and rename `SystemAlloc` to `AllocSystem`.
- rename `BumpAlloc` to AllocBump, `LinuxMmapAlloc` to `AllocLinuxMmap` and
  `WasmAlloc` to `AllocWasm`.

### sys::hw
- correct 16-bit I²C size assertions to account for AVR and MSP430 alignment differences.

### sys::io
- re-export `IsTerminal` as `IoIsTerminal`.

#### sys::os::android
- add `AndroidActivity`, `AndroidActivityContext`, and `Android::create_activity`
  for NativeActivity lifecycle callbacks,
  software drawing, touch input and state restoration.
- add `AndroidInputQueue` and `AndroidTouch` for looper registration, touch input
  and gesture cancellation, with individual contacts reported as `EventPointer`.

#### sys::os::linux
- fix `Linux::exit` and `linux_entry!` ending only the calling thread, instead of the process.
- add `Linux` methods `exit_thread` and `sys_exit_group`.
- add `Linux` methods `initial_env`, `make_dir`, `visit_dir`, `rename_path` and `unlink_file`.
- add `Linux` methods `is_terminal_fd` and `terminal_size_fd`, and `LinuxTermios` methods
  `read_state_fd`, `is_terminal_fd` and `read_window_size_fd`, for any file descriptor.
- fix `Linux::is_terminal` counting a closed standard input as a terminal:
  like `isatty`, a descriptor is a terminal when its termios state can be read.
- correct the Linux open flags for `LinuxOpenOptions::nofollow` and `directory`.
  - use the ARM and AArch64 values for these flags, direct I/O and large files.
- fix the link count, mode and owner offsets of `LinuxStat` on x86-64.
  - check the field offsets only on the Linux x86-64 LP64 target.
- implement every `Linux::sys_*` method once over the raw `syscall0..6`, replacing the
  assembly repeated for each architecture.
  - fix wrong results of `read`, `write`, `ioctl`, `getpid`, `getrandom`, `nanosleep` and
    `rt_sigaction` on aarch64 and riscv, undeclared registers on arm and riscv,
    and `rt_sigaction` on x86.
  - fix 64-bit offsets in `sys_lseek` on 32-bit targets, through `_llseek`.
- fix `linux_entry!` not assembling on aarch64, and its mode in Thumb builds.
- fix `LinuxSigset` on 32-bit targets, giving it the kernel's 64-bit size,
  which made `Linux::sig_handler*` fail there.
- remove `sa_restorer` from `LinuxSigaction` on riscv, whose kernel has no such field
  and read the restorer as the signal mask.
- fix `Linux::sys_dup2` with the same descriptor twice on aarch64 and riscv.
- use `getdents64` in `Linux::sys_getdents` on x86 too, giving the same records everywhere.
- fix `LinuxStat` on every architecture but x86-64, giving it the kernel's layout for each.
  - use `stat64` and `fstat64` on x86 and ARM, with 64-bit sizes and inode numbers.
  - emulate `Linux::sys_stat` and `sys_fstat` through `statx` on RISC-V RV32.
  - use fixed-width field types, and make `size` return `i64`, `block_size` `u32`
    and `blocks` `u64`.
  - add methods `dev`, `ino`, `nlink`, `uid`, `gid` and `rdev`.
- make `LinuxTimespec` 64-bit on every target, using the `*_time64` syscalls on 32-bit targets,
  which fixes the time syscalls on RISC-V RV32 and represents times past 2038 on x86 and ARM.
  - `LinuxTimespec` fields and `new` take `i64` instead of `isize`.
  - emulate `Linux::sys_nanosleep` on 32-bit targets with a relative `clock_nanosleep_time64`.
  - use `ppoll_time64` in the terminal event wait on 32-bit targets.
  - fall back to the 32-bit syscalls on x86 and ARM before Linux 5.1.
- add the `*_TIME64` syscall numbers to `LINUX_SYS` on x86 and RISC-V RV32,
  and remove the 32-bit time syscalls, `fstat`, `newfstatat` and `wait4` from RISC-V RV32.
- add `Linux` methods for Unix sockets: `connect_unix`, `send_socket_all` and `recv_socket`,
  and `sys_socket`, `sys_connect`, `sys_sendto` and `sys_recvfrom`.
- add `Linux` methods `sys_fork`, `sys_execve`, `sys_wait4`, `sys_kill`,
  `sys_setsid` and `sys_ppoll`.
- new type `LinuxPollFd`.
- add method `Linux::poll_fds`.
- new type `LinuxPty`, to run programs in a pseudoterminal.
- new types `LinuxArgs`, `LinuxProcess` and `LinuxProcessStatus`, with the `process` feature.
  - `LinuxArgs` is not available with `safe_sys`.
- add `LinuxTermios` methods `write_state_fd` and `write_window_size_fd`.
- add method `LinuxOpenOptions::noctty`.
- fix the value of `LINUX_F_CMD::DUPFD_CLOEXEC`.
- make `LinuxError::Sys` always hold a positive code, fixing `to_io` and `to_exit_code`,
  which didn't recognize the errors of system calls.
  - add method `LinuxError::from_syscall`.
  - describe the most usual codes when displayed.

#### sys::os::term
- new type `TermStatusLine`: a live status line under ordinary output lines,
  redrawn in place on terminals and written once as a final line elsewhere.
- add `TermBackend::{listen_resize, wait_event}`.
- fix `Ansi::CURSOR_PREV_LINE*` moving to the next line.
- new traits `TermelText` (a cell's text: any scalar type, `GraphemeU8` or `GraphemeNonNul`)
  and `TermelSpan` (the columns a cell starts).
- add `TermGrid` methods `write_clusters_at` and `write_clusters_xy`, writing grapheme clusters
  at their widths, with continuation cells, into grids of `Termel<T, S, C, TermelMeta>`.
- render grids of any `TermelText` and `TermelSpan` with `TermRenderer::try_render_grid*`,
  skipping continuation cells and placing the cursor again after wide cells.
- place the cursor again after cells of several scalars too.
- new type `TermOutputParser`: parses the output of terminal programs into `TermOutput` items.
- new types `TermScreen` and `TermScreenCell`: the virtual screen of a terminal program,
  over a `TermGrid`, following the common behavior of xterm.
- new type `TermScreenMode`, and method `TermRenderer::try_screen_modes`.
- add `TermGrid` methods `resize_with` and `view_rows`.
- add const `Termel::BLANK` and variant `TermGridError::EmptyExtent`.
- fix `Ansi::COLORS8` and `Ansi::GRAY` joining both colors in a single code,
  and make `GRAY` use the grayscale of the palette.
- new type `TermTile`, and method `TermGrid::draw_indexed`, drawing a `RasterIndexed8` over
  the cells with half blocks, quadrants, sextants, octants or braille.
- add method `TermLinux::probe_image_capabilities`, detecting sixel and Kitty images,
  and use it in `probe_term_capabilities`.
- add `Ansi` codes `QUERY_DEVICE_ATTRS` and `QUERY_KITTY_IMAGE`.
- new type `TermProbe`: detects terminal capabilities from the reply bytes, without doing I/O,
  and gives back the bytes typed meanwhile.
  - use it in `TermLinux`, which now keeps typed arrows and the ANSI baseline capabilities,
    and no longer waits for silent terminals.
- add `TermBackend::probe_image_capabilities`.
- `TermLinux::probe_term_capabilities` no longer needs the `event` feature.
- stop counting permanently reset modes as supported.
- add `TermInputParser` methods `is_pending` and `flush`, and make `is_pending_escape` public.
  - `TermLinux` uses them to stop incomplete sequences from swallowing later input.
- fix `TermInputParser` dropping keys pressed with Alt, and a second Escape.
- fix `TermInputParser` dropping navigation and function keys pressed with modifiers,
  other than Control with the arrows.
- fix `TermInputParser` to start a new sequence on an `ESC` inside an incomplete one.
- support the Kitty keyboard protocol, with key releases, repetitions, modifiers pressed on their own
  and physical keys.
  - add `TermMode` flags `KITTY_KEYBOARD` and `KITTY_KEYBOARD_ALL`,
    and methods `kitty_keyboard` and `kitty_keyboard_all`.
  - add `TermCap::KittyKeyboard`, detected by `TermProbe`.
  - add `Ansi` codes `ENABLE_KITTY_KEYBOARD`, `ENABLE_KITTY_KEYBOARD_ALL`,
    `DISABLE_KITTY_KEYBOARD` and `QUERY_KITTY_KEYBOARD`.
- fix `TermInputParser` giving as typed input the end of the sequences that are too long.

### text::draw
- new module `text::draw`.
- new type `TextBar`: a run of cells filled in proportion to `done / total`,
  with presets `EIGHTHS`, `DIGITS`, `ARROW`, `SHADE` and `LEVELS`.

### text::fmt
- new macro: `fmt_num!`, for primitive numbers and for custom carriers that write their magnitude.
- remove `FmtNum`.
- fix float formatting misplacing the leading zeros of the fraction, which wrote `1.05` as `1.50`.
- fix float digit groups of the fraction to count from the radix,
  writing `0.062_5` instead of `0.0_625`.
- round floats to the nearest by default, with exact digits and without needing the `float` feature.
  - new type `FmtNumRound`, to truncate them instead.
- update `fmtcat!`:
  - Use `Digits` for const decimal formatting of primitive integers.
  - Support explicit custom number formatters via `with Formatter`.
- default `FmtResult`'s type parameter to `()` and simplify formatting signatures.

### text::layout
- add `TextSegment` field `cost` and method `with_cost`.
- add `TextelWidthMode` methods `char_width` and `unit_width`, the latter giving
  emoji presentation sequences and flags two cells, as terminals that cluster draw them.
- update `TextWrapIter`:
  - end each line at its cheapest glue, the latest among equals,
    with negative costs counting as zero.
  - never end a line at glue of cost `TextCost::MAX`, unless nothing else fits.
  - count glue units from their span instead of one per glue.
  - keep adjacent boxes together, ending a line between them only when nothing else fits.

### text::metric
- new type alias `TextCost`.

### text::parse
- add `TextScanner::restore`, to move back to a mark and retry.
- add `TextScanner::take_ascii_decimal`, to delimit decimal literals without converting them.

### text::str
- impl `From` `&str`, `char` and `String` for `StringSmallAlloc`.

### text::translit
- add `Translit` methods `superscript` and `subscript`.

### text::unicode
- generate the grapheme property trie and its conformance cases with `tools/gen_unicode.rs`.
- update grapheme segmentation to Unicode 18.0.0: GB9c no longer needs a consonant before the linker.
- new const `GraphemeMachine::UNICODE_VERSION`.
- track regional indicators, emoji sequences and Indic conjuncts independently in `GraphemeMachine`,
  fixing regional indicator pairs after emoji and Indic consonants.
- fix `GraphemeScanner` and `GraphemeIter` grapheme methods feeding the first scalar
  of each cluster to the machine twice, which split consecutive flags.
- make `GraphemeU8::from_str` and `GraphemeNonNul::from_str` return `MismatchedCapacity`
  for `CAP > 255`, as documented, instead of panicking.
- base `Char::width` and `Char::is_fullwidth` on terminal widths generated from the UCD
  with `tools/gen_unicode.rs`, following `wcwidth`, fixing emoji and other wide characters
  counted as one cell, halfwidth forms as two, marks of most scripts as one,
  and musical symbols and Siyaq numbers as zero.
- new const `Char::WIDTH_UNICODE_VERSION`.
- fix `Char::is_fullwidth_common` counting halfwidth forms.
- fix `char16::try_from_charu` rejecting scalars above U+00FF.
- derive `Copy` for `GraphemeNonNul`.

### ui::event
- add `EventGamepad`, `GamepadButton` and `GamepadAxis` for mapped gamepad input.
- add `GamepadState` to accumulate held buttons, pressure and stick axes.
- add `ButtonChanges` for digital transitions across gamepad, mouse, pointer and key events.
- include `EventTag::Gamepad` in `EventTagSet::INPUT`.

### ui::layout
- new trait `UiTextMeasure`.
- new types `UiTextBox`, `UiTextCell`, `UiTextFont`.
- add `Lunit` methods `to_px_floor`, `to_px_ceil` and `to_px_round`.

### ui::route
- add `HitRegion::from_receipt` and impl `From<LayoutReceipt>` for `HitRegion`.
- new type `RouteList`: moves the focus between the rows of a list by their identities,
  and scrolls it to keep the focused one in view.

### ui::view
- new method `UiCellMetric::from_text_cell`.
- add `UiDraw` methods `text_run` and `set_rect`.
- new type `RasterUi`: draws UI draw lists on borrowed raster bytes,
  with the software renderer previously private to X11 and Android.

### ui::widget
- new type `UiChoice`: a control to choose one of some options, skipping the disabled ones.

### yard
- add the `android` documentation tag.
- reduce compilation overhead by skipping documentation-only
  `_tags!` and `_doc_meta!` expansions outside rustdoc.

---

# devela_bridge

## Crate

- rename the `bridge_bindgen` binary to `bridge-bindgen`.

---

# devela_extend

## Crate

- add optional dependencies: `arboard`, `cosmic-text`, `cpal`, `crossterm`, `gilrs`, `image`, `midir`,
  `sdl3`, `symphonia` and `symphonia-adapter-libopus`.
- add `term_linux` feature, for devela's own terminal backend.
- add size assertions to the documentation metadata of public types.

### binaries

- add `devela-spectrum-crossterm`, the emulator of `devela_micros` in any terminal,
  with the `emu_crossterm` feature, and with sound if `cpal` is enabled.
- add `devela-spectrum-sdl3`, the same emulator in a window with sound and gamepads,
  with the `emu_sdl3` feature.

### examples

- add `audio_tone`, `audio_decode` and `audio_preview`.
- add `clipboard_arboard`.
- add `display_sdl3`, `gamepad_gilrs`.
- add `font_cosmic`.
- add `midi_monitor`.
- add `image_png`, `term_backends_*` and `term_crossterm`.

## Modules

#### media::audio

- add `PcmSymphonia` implementing `PcmSource<f32>` for MP3, FLAC, Ogg Vorbis,
  Ogg Opus and M4A (AAC and ALAC).

#### media::font

- add `FontCosmic` and `TextCosmic` for shaping and drawing text into RGB8 rasters.

##### media::visual::image

- add types: `ImagePng`, `ImageJpeg` and `ImageCodecError`.

##### sys::device::audio

- add `CpalHost` and `CpalStream` for callback-driven PCM output,
  with optional PulseAudio and PipeWire hosts on Linux.
- add `CpalHost::output_with`, to choose the latency.

##### sys::device::display

- add `Sdl3Backend` implementing `RunBackend` and `RunWait` with RGB8 presentation.
- return addressed `Event`s from `Sdl3Backend` and add opt-in gamepad input.
- accept `RGBX8` and `BGRX8` rasters in `Sdl3Backend::present`.
- give the position of the keys in `Sdl3Backend`, the modifiers pressed on their own,
  and the characters as they are typed. Add `Sdl3Backend::set_title`.

##### sys::device::gamepad
- add `GilrsBackend` for standalone gamepad input.

##### sys::device::midi

- add `MidirInput` and `MidirOutput` for timestamped MIDI input and short message output.

##### sys::os::clipboard

- add `ClipboardArboard` and `ClipboardArboardError` for desktop text transfer.

##### sys::os::term

- add types: `TermCrossterm` and `TermCrosstermRestore`.
  - probes terminal capabilities on Unix with `TermProbe`.
  - knows the size in pixels, on Unix.
  - supports the Kitty keyboard modes, and the lock, modifier and media keys.

---

# devela_micros

## Crate

### features
- use a single feature for each family of computers: `atari800xl` and `spectrum`.
- add the features `emu`, `emu_app`, `emu_pulse`, `emu_pulse_wire`, `emu_roms` and `emu_x11`,
  shared by every computer that can be emulated.

### binaries
- show the UTC build stamp and Rust target with `-V` in all four Spectrum frontends.
- add a ZX Spectrum 48K emulator, as `devela-spectrum-x11` and `devela-spectrum-tui`.
- both of them:
  - boot into BASIC with the original ROM, embedded with `emu_roms`, or use another with `--rom`.
  - load and run tapes, show `.scr` screens, and run machine code at `0x8000`.
  - change the tape while running, and load it at its pace or in turbo.
  - open `.z80` and `.sna` snapshots, and save the game as `.z80`, to restore it later.
  - move a Kempston, Sinclair or cursor joystick with the arrows, and fire with `Tab`.
  - show the border as it changes, with its size and the scale as options.
  - play sound with PulseAudio or PipeWire, through libpulse with `emu_pulse`,
    or without it with `emu_pulse_wire`. It comes back when the server restarts.
  - set the volume in decibels, in steps of 2.
  - save the screen as `.png`, `.ppm` or `.scr`, or the sound as `.wav`.
  - pause the machine, and save the picture as `.png`, while running.
  - change the settings, reset the machine and show the keys in a menu, with `F1`.
  - show the options with `--help`.
- `devela-spectrum-x11`: runs in a Linux X11 window. Needs `std`.
  - writes with Termivela, as big as the window allows.
- `devela-spectrum-tui`: runs in a Linux terminal.
  - draws with Kitty images, sixels, octants, sextants, quadrants or half blocks.
  - holds several keys at once in terminals with the Kitty keyboard protocol.
  - doesn't need `std`, and can be a static executable without any library.

### examples
- add an Atari 800XL DOS `.xex` example built with Rust-MOS and LLVM-MOS.
- add a shared Atari runner and document rustup-linked MOS and Z80 toolchains.
- add precompiled demos for the ZX Spectrum 48K and the Atari 800 XL,
  with README links to run them online and view their Rust sources.
- move the Spectrum TAP packager to the shared example tools and document its purpose.
- consolidate MSP-EXP430G2 LaunchPad examples into one board project
  with selectable MSP430G2231, G2452 and G2553 memory layouts.
- verify target MCU identity before flashing and isolate build artifacts by chip.
- add MSP430G2553 bare-metal blink example.
- add incremental Rust-MOS and Rust-Z80 toolchain build helpers.
- update Atari 800XL setup for Rust-MOS-Sync and
  remove the compiler version bypass from its runner.
- refresh ESP32-S3 Xtensa toolchain installation and upgrade instructions.
- add the Spectrum 48K `gradient` example, painting the attribute cells through a canvas.
- add the Spectrum 48K `bench` example, measuring ways of painting them in T-states per cell.
- add the Spectrum 48K `plasma` example, from a shader over `GlslFloat` with Q8.8 numbers.
- add the Spectrum 48K `plasma_pixels` example, dithered pixel by pixel and animated by its colors.
- place the stack of the Spectrum 48K examples at the end of the memory, out of contended RAM,
  and check at link time that at least 512 bytes are left for it.

## Modules

### computer
- add `ComputerSpectrum48::screen_line_rgb8` to decode a scanline from display memory.
- add `Spectrum48Bus` for borrowed ROM, RAM and ULA output.
- add `Spectrum48Machine` for frame timing and keyboard matrix reads.
- delay the accesses to the ULA port and to the RAM it shares in `Spectrum48Machine`,
  at each machine cycle, as the ULA does while it draws the bitmap.
- add allocation-free `Spectrum48Machine::boot` for cold ROM boot across frontends.
- add borrowed `SpectrumTape` and `SpectrumTapError` for standard TAP pulse playback through EAR.
- make TAP playback shared across Spectrum models.
- add standard pulse constants and `SpectrumTape` methods for bit rate and tape duration;
  display the nominal duration when mounting a TAP image.
- add `SpectrumTape` methods `position`, `position_tstates`, `image` and `block_count`.
- add `SpectrumSound`, turning the level of the speaker into samples at any rate,
  with `Spectrum48Bus::sound_level`
  and `Spectrum48Machine` methods `step_with_sound` and `frame_with_sound`.
- add `Spectrum48Host` field `sound`, and `SpectrumSound::stretch` to follow another clock.
- add methods `Spectrum48Machine::reset` and `Spectrum48Host::{reset, load_tape}`.
- add documentation metadata to the Spectrum and Z80 emulator types.
- add missing size assertions to the documentation metadata of public types.
- add automatic Spectrum tape transport based on sustained EAR port polling,
  that goes on during the second when the ROM waits, also to skip a block.
- add optional allocation-free `Spectrum48Border` and `Spectrum48BorderFrame` capture.
- add the `emu` feature, with what the frontends of the emulator share:
  - new type `Spectrum48Host`: runs a machine at its pace, or accelerated while it loads a tape.
  - new type `Spectrum48Picture`: the screen and its border, in the 16 colors.
  - new type `SpectrumKeyboard`: maps key events, also from hosts that don't report releases.
    Its method `set_symbols` types the symbols of the digits in the host keyboard.
  - new type `SpectrumJoystick`: Kempston, Sinclair or cursor, moved with the arrows
    after `SpectrumKeyboard::set_joystick`. The first is read in `Spectrum48Bus::kempston`.
    `SpectrumKeyboard::set_gamepad` moves it with a gamepad.
  - add methods `Spectrum48Machine::{type_keys, type_load}`.
  - new types `SpectrumSnapshot` and `SpectrumSnapshotError`, to restore the state of a machine
    from a `.z80` or a `.sna`, with `load_snapshot` in `Spectrum48Machine` and `Spectrum48Host`,
    and to save it with `Spectrum48Machine::save_z80`.
- add the `emu_app` feature, with the emulator as a program for any frontend:
  - new type `Spectrum48App` and trait `Spectrum48Frontend`, with the options
    of its command line in `Spectrum48Option`.
  - new types `Spectrum48Session` and `Spectrum48Change`: what happens until it's closed.
    With `Spectrum48Session::gamepad`, the menus and the joystick are moved with a gamepad.
  - new type `SpectrumSoundQueue`, for any output of sound.
  - new type `Spectrum48Term`, for any `TermBackend`.
  - new type `Spectrum48Window`, for any window that implements the trait `Spectrum48WindowHost`.
- move the types that only the emulator needs to the public module `sinclair::spectrum::emu`.
- add const `SpectrumColor::PALETTE_RGB8`.
- add `ComputerAtari800XL`.
- add methods: `SpectrumColor::{to_rgb8, nearest_rgb8}`, `SpectrumAttribute::nearest_rgb8`
  and `SpectrumKeys::{just_pressed_ascii, with}`.
- add `ComputerSpectrum48` methods: `any_key_pressed`, `rom_font`, `rom_frames`, `screen_mut`
  and `write_screen`.
- the `spectrum48.sh` example tool accepts `CARGO_ARGS`, and warns about early compilers.
- the `spectrum48.sh` example tool accepts any emulator in `RUNNER`, with its arguments.
- add `SpectrumAttrCanvas`, a devela `Canvas` over the 32×24 attribute cells,
  with methods `paint` and `paint_rows` for the Z80, over byte coordinates.
- add `SpectrumAttribute::solid` and `solid_rgb8`, the latter through a 512-byte const table.
- add `SpectrumPixelCanvas`, a devela `Canvas` over the 256×192 pixels, joined with the canvas
  of their attributes, with methods `paint_cells`, and `paint_levels` for smooth dithered colors
  interpolated from the corners of the cells.
- add `ComputerSpectrum48::attributes_mut`.

### processor
- begin Z80 instruction emulation with `Z80Cpu`, `Z80Bus` and `Z80Unsupported`.
- implement `core::fmt::Display` and `core::error::Error` for `Z80Unsupported`.
- add alternate registers, refresh, decimal adjustment, block transfers, and more indexed instructions.
- support maskable interrupts, port reads, CB operations and selected indexed instructions.
- emulate undocumented IX/IY byte operations and the OUT (C),r family.
- emulate `NEG`, and the block instructions that search and use ports.
- add `Z80Bus` methods `fetch` and `idle`, so that a bus can time every machine cycle
  and insert wait states.
- add `ProcessorMos6502`.

---

# devela_sentry

## Crate

### probes
- add `boot` to check public paths and macros without selecting any domain modules.
- add `linux` to check the syscall ABI and `Linux::sys_*` wrappers on native and emulated targets.
  - inspect the generated assembly for calls with zero to six arguments.
  - run programs in a pseudoterminal and check their output on a virtual terminal screen.

[0.31.0]: https://github.com/andamira/devela/releases/tag/v0.31.0

[0.30.0] 2026-10-12
===================

> The machine does not isolate man
> from the great problems of nature
> but plunges him more deeply into them.
> — Antoine de Saint-Exupéry: Wind, Sand and Stars (1939)

```
This release expands devela into a family of crates, bringing its
portable foundations to embedded hardware and foreign-language interfaces,
while refining platform support, graphics, and the workspace architecture.
```

## Highlights

- msrv bump: minimum supported Rust version increased to 1.99.0.
- crate family: introduce `devela_micros`, `devela_extend`, `devela_bridge`.
- embedded hardware: add support for AVR, ESP32-C3/C6/S3, nRF52840, and SAM3X8E.
- microcomputers: introduce Z80 and ZX Spectrum 48K support, with basic I/O access.
- boards and devices: add board definitions, peripherals, startup and linker support.
- foreign interfaces: prototype C and Odin bindings from a minimal test ABI in `devela_bridge`.
- graphics and fonts: add raster canvas traits, bitmap pixel iteration, and compact bitmap storage.
- platform support: add native Android support and improve freestanding Linux and cross-target compatibility.
- structure and tooling: reorganize the workspace, refine safety features, and expand validation infrastructure.

------------------------------------------------------------------------------

# Repository

## workspace
- bump MSRV to 1.99.0.
- add new member crates: `devela_micros`, `devela_extend`.
- relocate `devela` crate under `crates/devela`.
- nest `devela_macros` under `crates/devela/macros`.
- rename `devela_ffi` to `devela_bridge`.
- rename `devela_sentinel` to `devela_sentry`.
- restore conventional locations for `src/bin` and `tests`.
- split crate-specific documentation from workspace-level documentation.
- establish `progs` and `games` as separate workspace-level incubator trees.
- recognize the experimental `z80` target architecture in cfg checking.
- use ATmega328P as the representative 16-bit-pointer target.
- new cargo alias `c16`.

## build
- extend `__dbg` diagnostics with configured and effective compiler flags.

## dependencies
- remove dependency: `log`.

## tooling
- document Cargo rustflag precedence and configuration guidelines.
- add Android cross-target Cargo aliases for AArch64 and x86-64.

### rustfmt
- make formatting checks reproducible across local and CI environments.
- restrict formatting to tracked Rust files and pin the rustfmt toolchain version.

## CI
- add `actionlint.yml` script.

## documentation
- split repository-level and crate-specific READMEs, with stable latest and WIP documentation links.

---

# devela

## Crate

### features & flags
- new features: `android`, `hw`, `oneof`, `unsafe_mmio`.
- use nightly feature: `asm_experimental_arch`.
- update nightly feature: `nightly_allocator`.
- use the reflected unsafe cfg to reject `safe` with any `unsafe_*` capability.

### structure
- rename `src/index.rs` to `src/_.rs`.
- remove file paths from all file headers.

### documentation
- add tags: `actuation`, `comm`, `display`, `hw`, `power`, `sensor`, `storage`.
- rename tag: `uid` to `id`.
- rename "EGC" abbreviation to "extended grapheme cluster".

### examples
- add minimal no_std `sys/env` examples.
- add native Android setup documentation and a raw executable example runnable through adb.

## Modules

### code
- add `Build` methods: `emit_link_search`, `rerun_if_changed`.

#### code::util
- update `doclink!` to require a local `__DOCLINK_CUSTOM_DOMAIN!` for custom form.

##### code::util::assert
- update `test_size_of!` with compile-time assertion.
- move `compile_error!` from `error`.

##### code::util::debug
- move `Backtrace` and `BacktraceStatus` from `error`.

##### code::util::synth
- update `use_as!`:
  - replace the source-prefix form `+Prefix` with `Prefix+`.
  - add local-suffix form `+Suffix` and combined form `Prefix+Suffix`.
  - support absolute source paths.
  - prettify the public api.

##### data::codec::hash
- use 32-bit state for default Fx and FNV hashing on 16-bit targets.

#### data::value
- update `OneOf`:
  - feature-gate with `oneof`.
  - replace `()` sentinel values with `Infallible`.
  - update init impls to exclude the empty case.

#### error::kind
- make module public.
- new struct: `AttemptLimitReached`.
- move `Timeout` from `phys::time`.

#### error::text
- new error type: `InteriorNul`.
- update `InvalidText:` add `InteriorNul` variant.

#### media::font
- new types: `FontBitmapPixel`, `FontBitmapPixelIter`.
- update `FontBitmapWord`:
  - new method `text_pixels` for bitmap text pixel iteration.
  - new method `draw_canvas` for drawing directly onto a `CanvasRaster`.
  - change `draw_rgba_with` to receive a `FontBitmapPixel` in its color callback.
  - update drawing methods to share the pixel iterator and use signed raster positions.

##### media::visual::draw
- new trait `CanvasRaster`, `CanvasRasterExt`.

##### media::visual::image
- gate with the `image` feature.

###### media::visual::image::raster
- new struct: `BitmapPage8`.

##### num::grain::niche
- new type `BittenU8`.

### phys::time::source
- new `TimeSource` and `TimeSourceCfg` methods: `time_value_<seconds|millis|micros|nanos>`.

### sys
- restrict Linux syscall-backed APIs to compatible Linux/freestanding targets.
- avoid detecting host native libraries as available when cross-compiling.

#### sys::arch
- update `Arch`:
  - add AVR instructions.
  - add portable methods: `nop` and `relax`.
  - support Z80.

###### sys::device::display::x11
- gate `XRasterRenderer` and `XSurfaceFrame::raster_layout` with the `image` feature.

#### sys::hw
- make module public.
- new trait: `CmdDataWrite`.

###### sys::hw::pin
- new traits: `I2cBusRead`, `I2cBusWrite`, `I2cControl`, `SpiBusWrite`, `SpiControl`.
- new types: `I2cAddr7`, `I2cController`, `I2cError`, `I2cTarget`, `SpiController`.

#### sys::log
- remove items: `LogConfig`, `LoggerExt`, `Log`.
- update `DiagLevel`:
  - add `Critical` variant.
  - add `as_str` method.
  - derive `ConstInit`.
- update `DiagOut`: add `critical` method.
- impl `DiagOut` for `AndroidLog`, `Stderr`, `StderrLock`.

#### sys::mem
- make `Ptr` provenance-related methods const:

##### sys::os::android
- new types: `Android`, `AndroidLog`.

##### work::sync::atomic
- gate the core `AtomicBool` re-export on 8-bit atomic support.

## yard
- fix `_doc_location!` and `_doc_test_size_of!` to not hardcode the crate name.
- replace uses of `__crate_name!` macro with `env!("CARGO_PKG_NAME")`.
- gate unchecked unreachable policy on `unsafe_hint` instead of any unsafe capability.
- update `_doc_meta!`:
  - update style, remove horizontal bars, adjust background, margins and padding.
  - add support for vendor information.

---

# devela_bridge

## Crate

### structure
- establish the foreign-language interoperability crate, renamed from `devela_ffi`.
- keep the Rust library `no_std`-capable, with explicit native-library builds.

### bindings
- add a small experimental C ABI with versioning and status codes.
- generate C headers and Odin bindings from a shared ABI specification.
- support static linking and runtime symbol loading.
- add C and Odin examples and native-library build tooling.

---

# devela_extend

## Crate

### structure
- establish the experimental ecosystem extension crate.
- provide an initial integration point for future external adapters.
- add optional `image` dependency features for future image integrations.

---

# devela_micros

## Crate

### features & flags
- add feature groups for microcontrollers, processors, microcomputers, boards, devices, media, and unsafe hardware capabilities.
- expose devela features: `draw`, `font`, `image`, `time`, `unsafe_hint`, `unsafe_mmio`.

### structure
- add root modules: `board`, `computer`, `device`, `mcu`, `processor`.
- add embedded target linker support and a hidden integrated `devela` namespace.

### examples
- add Arduino Due examples: `blink`.
- add nice!nano nRF52840 example: `blink`, with UF2 packing and S140 v6 application layout.
- add Arduino Diecimila examples: `blink`, `usart_chat`.
- add Arduino Mega2560 examples: `blink`, `usart_chat`.
- add Arduino Nano examples: `adc_noise`, `blink`, `timer0_ctc`, `timer0_interrupt`, `timer1_capture`, `timer1_clock`, `timer1_ctc`, `timer2_ctc`, `timer1_pwm`, `tm1638`, `usart_chat`.
- add Solinius Sparrow examples: `blink`.
- add ESP32-C3 SuperMini OLED examples: `blink`, `oled`, `uart_echo`, `usb_serial_chat`.
- add ESP32-C6 Waveshare LED examples: `blink`, `touch_lcd147`.
- add LILYGO T-Deck examples: `blink`.
- add LILYGO T-Display-S3 examples: `blink`.
- add ZX Spectrum 48K examples: `paint`, `screen`.
- add bare-MCU compile/inspection examples for ATtiny4, CH32V003 and MSP430G2231.
- add centralized example tooling under examples/tools/.
- add `examples/tools/build-xtensa-rust.sh` helper for building Espressif Xtensa Rust toolchains.

## Modules

### board
- new AVR boards: `BoardArduinoDiecimila`, `BoardArduinoMega2560`, `BoardArduinoNano`, `BoardSoliniusSparrow`.
- new ESP32 boards: `BoardLilygoTDeckS3`, `BoardLilygoTDisplayS3`, `BoardLilygoTWatchS3`, `BoardSuperMiniOled042`, `BoardWaveshareC6TouchLcd147`.
- new Nordic boards: `BoardNiceNano`.
- new SAM boards: `BoardArduinoDue`.

### computer::zx::spectrum
- new macro: `spectrum_main!`.
- new types: `ComputerSpectrum48`, `SpectrumAttribute`, `SpectrumColor`, `SpectrumKey`, `SpectrumKeys`, `SpectrumUlaOut`.

#### device::display
- new trait: `Tm1638Bus`.
- new types: `Jd9853`, `Tm1638`, `Tm1638Frame`, `Tm1638Brightness`, `Tm1638LedKey8`, `Tm1638AvrBus`, `Ssd13xx`.

#### mcu::avr
- new types: `Atmega328pTimer1Clock`, `Atmega328pTimer1ClockCfg`.
- new types: `AvrAdc`, `AvrAdcInput`, `AvrAdcNoise`, `AvrPin`, `AvrPort`, `AvrReg8`, `AvrUsart`, `AvrUsartTx`.
- new types: `McuAtmega1284`, `McuAtmega168`, `McuAtmega2560`, `McuAtmega328p`.

##### mcu::avr::timer
- new types: `AvrTimer0`, `AvrTimer1`, `AvrTimer2`.

#### mcu::esp32
- new types: `EspI2c`, `EspReg32`, `EspSpi`, `EspUsbSerialJtag`.
- add blocking I²C reads and repeated-start write→read transfers.

##### mcu::esp32::c3
- new macro: `esp32_c3_direct_boot!`.
- new types: `Esp32C3Pin`, `Esp32C3Rng`, `Esp32C3SystemTimer`, `Esp32C3Uart`, `McuEsp32C3`.
- add ESP32-C3 direct-boot startup and linker support, including boot-watchdog handoff.

##### mcu::esp32::c6
- new macro:  `esp32_c6_direct_boot!`.
- new types: `Esp32C6Pin`, `Esp32C6SpiCmdData`, `McuEsp32C6`.
- add ESP32-C6 direct-boot startup and linker support, including boot-watchdog handoff and GPIO pad routing.

##### mcu::esp32::s3
- new macro: `esp32_s3_startup!`.
- new types: `Esp32S3Pin`, `McuEsp32S3`.
- add ESP32-S3 linker support and low-level GPIO, I²C0, and USB Serial/JTAG access.

#### mcu::nrf
- new types: `McuNrf52840`, `NrfPin`, `NrfPort`, `NrfReg32`.
- add standalone and Adafruit UF2/S140 v6 startup and linker support.

#### mcu::sam
- new types: `McuSam3x8e`, `SamPin`, `SamPort`, `SamReg32`.
- add SAM3X8E startup and linker support.

### processor::z80
- new type: `ProcessorZ80`.

---

# devela_sentry

## Crate

### structure
- establish `devela_sentry` as an independent workspace for downstream validation.
- add shared cross-target assembly inspection tooling with target aliases and groups.
- add probe packages: `num`, `arch`.

### probes
- add architecture-specific assembly inspection built on the shared tooling.
- add cross-platform logging probe with portable `DiagOut` exercise.
- add numeric and architecture code-generation probes.

### examples
- add a `const_warn!` diagnostic example.

[0.30.0]: https://github.com/andamira/devela/releases/tag/v0.30.0

[0.29.0] 2026-09-09
===================

> What I cannot create, I do not understand.
> — Richard Feynman

```
This release expands storage, computation, and UI foundations,
while refining the module structure, feature boundaries, and documentation.
```

## Highlights

- msrv bump: minimum supported Rust version increased to 1.98.1.
- storage and identity: add arenas, pools, string interning, handles, and UUIDs.
- data structures: add graphs, ring buffers, arrays, tables, and sequence links.
- values and scripting: add compact values and a script machine with host calls.
- UI foundations: add frames, layout, routing, semantics, text input, and widgets.
- text and media: expand text layout, graphemes, bitmap fonts, rasters, and PNM.
- mathematics: refine algebra and ratios; add probability, statistics, and signals.
- system interfaces: improve Linux I/O, terminal controls, browser events, and X11.
- structure and docs: adopt `mods_in!`/`mods_out!`; clarify features and design.

------------------------------------------------------------------------------

# Project

## infra
### cargo
- bump MSRV to 1.98.1

## worskspace
- add cargo aliases: `c_<x|a|r><32|64>l`.

## features & flags
- new features: `code_all`, `data_all`, `ffi`, `geom_all`, `lang_all`, `media_all`, `num_all`, `org_all`, `phys_all`, `run_all`, `sys_all`, `text_all`, `ui_all`, `vita_all`, `widget`, `work_all`.
- remove features: `layout`, `safe_color`, `safe_draw`, `safe_image`, `_destaque*`, `_stack*`, `_graph_*`, `_node_*`.
- rename features: `lin` to `alg`.
- add more feature gates for: `time`, `ui`.
- remove the `unsafe··` flag requirement for re-exported unsafe std methods.
  - update namespaces: `Alloc`, `Mem`, `Ptr`, `Slice`, `Str`.

## documentation
- make `all` and `all_` root modules public.
- remove `zall` and `zall_` public root modules.
- remove `_doc/examples` module.
- new tags: `_TAG_<REWORK|STATE|TOPOL>`.
- refactor doc examples: unhide imports.
- add `init` tag to default enum variants.
- clarify public module and hidden scope features.
- refactor public macros to hide their private API.
- document project constitution.
- update katex to v0.18.5.

## examples
- refactor examples directory tree.
- new examples: `alsa`, `ui_term`, `ui_web`, `ui_x11`.
- remove examples: `enumint`, `enumset`, `num/niche.rs`.
- update example: `term_linux`:
  - showcase signal handling.
- update examples: `web_api`, `web_workers`:
  - add optional JS bundling and wasm-opt paths for web builds.
  - move inside examples/sys/os/browser/web.
- update example: `web_api`:
  - leverage `WebEventIngress` and `request_animation_frame` to poll events.
  - showcase web permission querying.
  - decouple from the `time` feature.
  - show keyboard events.

---

# Modules

## code
- new modules: `any`, `convert`, `hint`, `init`, `source`.
- move the root `build` module here.

### code::marker
- update `PrimFitPtr` pointer-width coverage.

### code::ops
- new modules: `call`, `overload`, `range`.

### code::result
- remove struct: `Own`.
- remove trait method: `OptResExt::transpose_result`.
- update `unwrap!`:
  - add new arms: `some_or?`, `=some_or`, `=ok_or`, `err_or?`, `=err_or`, `=sok_or`, `serr_or?`, `=serr_or`, `=some_map`, `=some_map_into`, `=ok_map`, `=ok_map_into`, `=err_map`.
  - add match-supporting arms for: `<some|ok|err|sok|serr>[_expect|_or|_or?]`.
  - support patterns in mapping arms.

### code::util
- new modules: `assert`, `cfg`, `debug`, `synth`, `token`.
- update `whilst!`:
  - add indexed slice iteration.
  - add forward range continuation with `i in ..end` and `i in ..=end`.
- update `doclink!` and `_reexport!`: support linking to the item directly.
- update `test_size_of!`: support negative niche `Option` testing.

#### code::util::synth
- new macro: `mods_in!`.
- update `structural_mods!`:
  - remove the `_workspace_internals` branch.
  - rename to `mods_out!`.

### data::access
- new type `StridedBlocks`.
- move macros from `code::util`: `read_at`, `write_at`.
- rename `ByteCursor` methods: `skip_exact` to `advance_exact`.

#### data::access::iter
- update `StridedIterMut`:
  - make the canonical index `usize`.
  - make all safe constructors establish bounds invariants.

#### data::access::route
- new types: `Route`, `RouteAnchor`, `RouteName`, `RouteSeg`.

### data::codec
- new types: `Crc`, `Radix`.
- make modules public: `integrity`, `pack`, `symbol`.
- remove type: `Base`.
- remove type aliases: `Base16`, `Base32`, `Base32Padded`, `Base32Crockford`, `Base32Hex`, `Base64`, `Base64Padded`.

#### data::codec::bin
- make module public: `bit`.
- move `enumset!` from `code::util`.
- update `enumset!`: impl methods for the associated set:
  - `<contains|has|with|without|with_toggled|insert|remove|toggle|>_variant`, `for_each_set[_while]`.
  - unit-only methods: `iter`, `for_each[_while]`.
  - impl for the associated enum, unit-only constant: `ALL`.
  - impl `From<enum>` for the associated set.

#### data::codec::hash
- update `HasherFx`: replace vendored version from `fxhash` to `rustc-hash`.

#### data::codec::symbol
- new types: `BrailleByte`, `Ean`, `Octant`, `Quadrant`, `Sextant`, `YijingHexagram`.

### data::history
- new module.
- new types: `DerivedFrom`, `RevisionOf`.

### data::id
- new module: `local`.
- make `handle` and `uuid` modules public.

#### data::id::handle
- new macros: `handle!`, `handle_gen!`.
- rename old `handle!` to `handle_span!`.

#### data::id::local
- update `id_seq!`:
  - make relaxed ordering default.
  - expose explicit ordering variants.
  - fix exhaustion and ID-count semantics.
  - restrict `id_seq!` to unsigned primitives.

#### data::id::uuid
- new types: `Uuid`, `UuidV7Generator`, `UuidNonNil`, `UuidVariant`, `UuidVersion`.

### data::layout
- remove trait: `DataDesta`.
- remove types: `Destaque`, `Stack`.
- remove vendored item: `VecChunk`.

#### data::layout::array
- new types: `Array`, `ArrayCoordIter`, `ArrayShape`, `ArrayLayout`.
- remove types: `Array`, `Array2d`, `ArrayUninit`.

#### data::layout::buffer
- new types: `BufferRingU8`, `BufferRingStaticExample`.
- new macro: `buffer_ring!`.
- update `buffer_linear!`:
  - new impl `array` methods: `pop_back`, `pop_back_with`.
  - make impl array methods const: `from_array_clamped[_prim]`.
  - new impl `option` methods: `swap_remove_prim`, `swap_remove_copy_prim`.
  - fix impl `option` methods: `truncate`, `swap_remove`, `from_array_unchecked`.
- rename: `BufferStaticExample` to `BufferLinearStaticExample`, `BufferViewExample` to `BufferLinearViewExample`, `BufferAllocExample` to `BufferLinearAllocExample`.

#### data::layout::linked
- make module public.

#### data::layout::table
- make module public.
- new types: `Table`, `TableCoord`, `TableCoordIter`, `TableLayout`, `TableShape`.

### data::store
- make `pool` and `arena` modules public.

#### data::store::arena
- rename old `arena!` to `arena_bytes!`.
- new macros: `arena!`, `arena_string!`.
- new example types: `ArenaExample`, `ArenaHandleExample`, `ArenaMarkExample`, `ArenaAllocExample`, `ArenaAllocHandleExample`, `ArenaAllocMarkExample`, `ArenaStringExample`, `ArenaStringHandleExample`, `ArenaStringMarkExample`, `ArenaStringAllocExample`, `ArenaStringAllocHandleExample`, `ArenaStringAllocMarkExample`.
- update `arena_bytes!`:
  - separate cursor primitives from handle representations.
  - add initialized `push_filled` and `push_zeroed` spans.
  - harden span, primitive and string validation.
  - add static and allocating storage backends.
  - remove prefixed UTF-8 span operations.
  - add raw UTF-8 span operations.
  - make rollback marks optional.

#### data::store::intern
- new module.
- new macro: `intern_string!`.

#### data::store::key::map
- make module public.
- rename `StaticMapEntry` to `MapFixedEntry`.
- rename example types: `MapStatic*` to `MapFixed`.
- update `map!`:
  - use `HasherFx` fast path.
  - preserve custom hasher expressions.
  - normalize tombstone probing and reuse.
  - make collision tests hasher-independent.

#### data::store::key::set
- make module public.
- update `SparseSet`: make most methods const.

#### data::store::pool
- new macros: `pool!`, `pool_seq!`.
- new type: `PoolIter`.
- new example types: `PoolExample`, `PoolHandleExample`, `PoolAllocExample`, `PoolAllocHandleExample`, `PoolSeqExample`, `PoolSeqHandleExample`.

### data::topol
- remove old type sketches: `Graph*`, `Node*`.
- move `linked` module to `data::layout`.

#### data::topol::graph
- new macros: `graph_adj!`, `graph_csr!`.
- new example types: `GraphAdjExample`, `GraphAdjVertexExample`, `GraphAdjEdgeExample`, `GraphAdjAllocExample`, `GraphAdjAllocVertexExample`, `GraphAdjAllocEdgeExample`, `GraphCsrExample`, `GraphCsrVertexExample`, `GraphCsrEdgeExample`, `GraphCsrAllocExample`, `GraphCsrAllocVertexExample`, `GraphCsrAllocEdgeExample`.

#### data::topol::link
- new macro `link!`.
- new example type: `LinkExample`.

#### data::topol::ord
- new types: `Concat`, `SeqNext`, `SeqNode`, `SeqPrevNext`.

### data::value
- new types: `Value[8|16|32|64|128]`.

### data::word
- make module public.
- new trait `WordTry`.
- refactor `Word` to be auto-implemented for `WordTry::Error = Infallible`.
- refactor `word!` to support fallible representations.

## error
- new root module.
- update `define_error!`:
  - make error tags explicit rather than automatic.
  - generate exact struct and enum locations through `_doc_meta!`.
  - support repeatable, cfg-qualified `+test_size_of` metadata.
- move `<data|num|text>::error` to `error::<data|num|text>`.
- move `code::error` contents here.

### error::num
- new type: `DistError`.

### geom::affine
- new types: `Simplex`, `SimplexFacetView`, `SimplexFacetIter`.
- update `Point`:
  - add robust planar turn and point-segment predicates
  - remove methods for explicit conversion to vectors.
  - implement affine operations with vectors.
  - remove `PartialOrd` and `Ord` impls.
- remove `Points`, `Points2d`, `VecPoints`.
- rename `Point2d` to `Point2` and `Point3d` to `Point3`.
- impl conversions between `Point` and `Position`.

### geom::dir
- fix `Angle` left-hand rule direction.

### geom::space
- make module public.
- new types: `PointSegmentRelation`, `Turn`.

### lang::sem
- make module public.
- new types: `Cue`, `Relation`.

##### lang::prog::ffi::js
- update `Js`:
  - improve safety of string-related methods.
- update `JsInstant:`
  - add const `ZERO`.
  - remove the `time` feature-gate.
  - impl `ConstInit`.

#### lang::prog::script
- new trait: `ScriptHost`.
- new types: `ScriptCall`, `ScriptCallId`, `ScriptError`, `ScriptOp`, `ScriptOutcome`, `ScriptMachine`, `ScriptValue`.

### media::font
- new types: `Bdf`, `Dvbf`, `Fonts`, `FontBitmapView`, `GlyphBitmapView`.
- new font: `termivela`, vendored from Terminus Font.
- rename `FontBitmap` to `FontBitmapWord`.
- move standalone font constants to associated `Fonts` constants without `FONT_` prefix.
- make fonts methods const: `text_<advance|width>`.

#### media::visual::image
- new types: `Coverage8`, `ImageInfo`, `ImageFrameInfo`, `ImageFrameSpan`.
- udpate `ImageError`; add new variant: `InsufficientBuffer`.
- update `Pnm`:
  - implement all classic PNM variants P1..P6.
  - remove the `alloc` feature-gate.
  - make all methods const.

##### media::visual::image::raster
- new types: `Adam7Pass`, `Adam7Row`, `Adam7Rows`, `Interlace`, `InterlaceSet`, `RasterElement`, `RasterGrid`, `RasterLineIter`, `RasterSlice`, `RasterByteSlice`.
- remove types: `RasterBytesMut`, `RasterBytesRef`, `RasterMut`, `RasterRef`.
- update `RasterBuf`: add method `raster_get_mut`.
- update `RasterLayout`:
  - add methods: `is_valid`, `row_offset_bytes`, `pixel_offset_bytes`.
  - support machine-addressable byte lengths beyond `u32`.
  - change `bytes_per_line` field to u32.
- update `RasterView`: add method `raster_get`.
- update `RasterViewBytes`:
  - add methods: `raster_bytes_per_pixel_bytes`, `raster_get_bytes`, `raster_row_start_bytes`.
- update `RasterBufBytes`:
  - add method: `raster_get_bytes_mut`.

##### media::visual::image::sixel
- refactor and harden sixel image geometry.

## num
- rename `num::lin` to `num::alg`.
- new module `signal`.

#### num::alg
- update `Vector`:
  - simplify the fixed-array implementation and module layout.
  - add const primitive operations and checked integer variants.
  - improve floating-point magnitude and normalization.
- update `Matrix`:
  - simplify the static owning representation, removing storage-order and algorithm-scratch parameters.
  - add common traits, shape and access utilities, transposition, and const primitive operations.
  - add identity, trace, checked integer variants, and vector and matrix products.
- rename `Vector2d` and `Vector3d` to `Vector2` and `Vector3`, respectively.

#### num::dom::real
- update `Float`:
  - rename `mul_add_fallback` to `mul_add_unfused`.
  - add `mul_add` no_std fallback version.

#### num::fin::ord
- fix `cmp!` clamp arm.

### num::grain
- new macro `bound_int!`.
- make `prim` module public.

#### num::grain::niche
- move `enumint!` and `EnumintI8Example` from `code::util`.

#### num::grain::prim
- new traits: `ReprInt`, `ReprSint`, `ReprUint`.
- move here `PrimScalar`, `PrimInt`, `PrimSint`, `PrimUint`, `PrimFloat`, `PrimIndex`.
- rename `IndexRepr` to `ReprIndex`.

#### num::prob
- new type: `Probability`.

#### num::prob::dist
- make module public.
- new types: `DistBernoulli`, `DistBinomial`, `DistCategorical`.

#### num::prob::markov
- new module.
- new type `MarkovKernel`.

#### num::prob::rand
- rename `own_next_*` methods from `rand_pcg!` generated PRNGS to `step_*`.
- remove `own_next_*` methods from the rest of the PRNGs.
- update `rand_pcg!`:
  - add method `next_bounded_u64`.
  - make explicit the `next_bounded` zero-bound contract

#### num::prob::stats
- make module public.
- new type: `StatsMoment`.

### num::quant
- new type: `Scale`.
- add nonzero-denominator primitive aliases: `Ratio<I|U><8|16|32|64|128|size>`.
- overhaul `Ratio` with new functionalty for primitive aliases.

### num::signal
- new traits: `SignalAt`, `SignalNext`.
- new types: `CurveRamp`, `Phase[Step|Accum]`, `Signal<Clamp|Const|Fn|Map|Scale|Zip>`.

### phys::time
- remove the `time` feature-gate from `[Maybe]Timed`.

## run
- new types `Permission<Error|Query|State>`.

### sys::io
- re-export missing `IoSeekFrom` from std.

##### sys::device::audio::alsa
- new `Alsa` method: `require_available`.
- add `AlsaError` error variant `Unavailable`.
- keep ALSA handle methods and PCM trait impls visible without `asound`.

##### sys::device::display::x11
- new type `XSurfaceUi`.
- update `XDisplay`:
  - retain image byte order and root visual format.
  - update `wait_event` to skip internal empty events.
- update `XSurfaceFrame`:
  - remove field: `bytes_per_line`.
  - add fields: `image_format`, `visual_format`.
  - add methods: `raster_layout`, `supports_rgb8`, `encode_rgb8`, `write_rgb8`, `supports_native_pixels`, `write_native_pixel`.
- fix `XPresent`, `XSurfaceFrame` and `XCpuBuffer`'s raster stride and row-orientation handling.

#### sys::mem::alloc
- move `arena` module to `data::store::arena::bytes`.

##### sys::os::browser::web
- new types: `WebCanvasUi`, `WebEventIngress`, `WebEventKey`, `WebPermissionSet`, `WebPermissionSnapshot`.
- remove `WebPermissionState`.
- update `WebEvent*` types:
  - add methods: `<from|to>_event_<key|mouse|pointer|wheel>`, `to_event_kind`.
  - rename the timed variants to `<from|to>_event_kind_timed`.
- update `Web`:
  - new methods `set_fill_rgb[a]`, `set_stroke_rgb[a]`, `set_text_baseline_top`.
  - remove methods `fill_style`, `stroke_style`.
  - take `JsInstant` as an argument for `request_animation_frame`.
  - change `permissions_query` to return `PermissionQuery`.
- move `<from|to>_web_*` conversions from `KeyFfi` to `Key`.
- decouple events from the `time` feature.
- modularize browser JS bindings.

#### sys::os::linux
- new types: `LinuxFd`, `LinuxFileType`, `LinuxOpenOptions`, `LinuxPipe`, `LinuxPipeFlags`, `LinuxSeekFrom`.
- add private types: `LINUX_AT`.
- delete private types: `AT_FDCWD`.
- make crate-private: `LINUX_FILENO`, `LINUX_O_FLAGS`, `LINUX_S_IFMT`, `LINUX_SEEK`.
- update `Linux`:
  - new methods: `open_fd`, `open_fd_at`, `close_fd`, `read_fd`, `write_fd`, `write_fd_all`, `syscall_openat`.
  - re-implement stdio read and write methods.

#### sys::os::term
- new trait: `TermBackend`.
- new types: `TermCellUi`, `TermLinuxRestore`.
- make `ansi` module public.
- update `Termel` to adapt to the new `Textel`.
- reimplement `TermLinuxInputBuf` using `BufferRingU8`.
- update `TermLinux`
  - route polling through `EventQueue`.
  - remove the `event` feature gate when possible.
  - add methods: `listen_signals`, `listen_app_controls`, `listen_resize`.

##### sys::os::term::grid
- update `TermColor`, `TermColors`:
  - add ANSI color conversion constructors.

### sys::service
- new module.
- move `sys::net::http` here.

### text::ascii
- rename `AsciiLut` to `Ascii`.
  - new constant: `DIGITS_BASE36_LOWER`.
  - move constant to `Digits`: `POWERS10`.
  - new methods: `[hex_]digit_value`, `digit_lower[_checked]`, `digit_upper[_checked]`.
- update `AsciiSet`:
  - move constants to `Ascii`: `LEN`, `MIN_BYTE`, `MAX_BYTE`.
- update `Digits`:
  - add methods `write_digits16[_nonzero]` for all bit-sizes.

### text::layout
- new types: `TextBreakKind`, `TextBreakMode`, `TextLine`, `TextLineIter`, `TextElideMode`, `TextSegment`, `TextSegmentKind`, `TextSymbolConfig`, `TextWrapIter`, `TextelWidth`, `TextelWidthMode`.
- update `Textel` with a new `meta` field and methods.

### text::parse
- update `TextParseErrorKind`: add `TrailingInput` variant.
- update `TextScanner`:
  - add methods: `bytes`, `<take|expect>_ascii_u64_radix`, `<take|expect>_ascii_i64[_radix]`, `<take|expect>_ascii_usize`.


### text::str
- update `Str`:
  - add methods: `eq`, `from_utf8_complete_prefix`, `starts_with[_char]`, `ends_with[_char]`, `strip_<prefix|suffix>[_char]`, `strip_circumfix[_chars]`, `translit_ascii_into[_or]`, `graphemes[_charu][_in]`, `grapheme_count`.
- rename `StringNonul` to `StringNonNul`.

### text::unicode
- new macro: `scalar_offset!`.
- new type `GraphemeIter`.
- update `CharIter`:
  - add methods: `byte_pos`, `as_bytes`, `as_str`, `remaining_bytes`, `is_empty`, `peek_char`, `peek_charu`, `peek_scalar`.
- fix `next_charu*` methods over byte slice impl.
- rename `GraphemeNonul` to `GraphemeNonNul`.
- rename `GraphemeKind::Nonul` variant to `NonNul`.

## ui
- new submodules: `frame`, `route`, `semantic`, `text`, `view`, `widget`.

### ui::event
- reimplement `EventQueue` using `BufferRingU8`.
- remove the `time` feature-gate from `EventKindTimed`.
- remove non_exhaustive from `KeyFfi`.

### ui::frame
- new types: `UiId`, `UiKey`, `UiFrame`, `UiOutput`, `UiOutputView`, `UiPhase`, `UiScope`.

### ui::layout
- new types: `Layout1d`, `LayoutReceipt`, `Lunit`, `UiStack`.
- new aliases: `UiExt`, `UiPos`, `UiRect`, `UiStride`.

### ui::route
- new types: `HitRegion`, `RouteActive`, `RouteCapture`, `RouteFocus`, `RouteHot`.

### ui::semantic
- new types: `UiRole`, `UiAction`, `UiActions`, `UiFlags`, `UiEntry`, `UiText`.

### ui::text
- new types: `TextInput[Action|Config|Outcome|Reject|View]`, `TextInputKeymap[Preset]`.

### ui::view
- new types: `UiCellMetric`, `UiDensity`, `UiDraw`, `UiDrawKind`, `UiDrawList`, `UiDrawListView`, `UiLayer`, `UiRound`, `UiView`, `UiViewFlags`, `UiViewForm`.

### ui::widget
- new types: `UiButton`, `UiResponse`, `UiResponseFlags`.

## vita
- hide the module.

## yard
- update `use_or_shim!` macro to support `_doc_meta!`.

[0.29.0]: https://github.com/andamira/devela/releases/tag/v0.29.0

[0.28.0] 2026-06-12
===================

> One must still have chaos in oneself to give birth to a dancing star.
> — Friedrich Nietzsche

```
This release consolidates a wide platform-facing cycle of devela, expanding
terminal, web, X11, audio, raster, event, runtime, and system foundations,
while pruning older surfaces and tightening the crate toward a clearer 0.29.
```

## Highlights

- msrv bump: minimum supported rust version increased to 1.96.0.
- platform foundations: expand Linux, terminal, X11, web, and FFI support.
- media groundwork: expand audio, image, raster, font, and color abstractions.
- data/text cleanup: add cursors, packing, crypto, scanners, and string utilities.
- event unification: normalize keyboard, mouse, pointer, window, and timing events.
- terminal runtime: add sessions, input parsing, capabilities, grids, and rendering.
- macro refinement: improve generator macros, set utilities, diagnostics, and helpers.
- feature/build cleanup: clarify gates, target reflection, native detection, and tooling.

------------------------------------------------------------------------------

# Project

## infra
### cargo
- bump MSRV to 1.96.0.

### tools
- update `check.rs`: downgrade devela version to 0.26.0.
- update `x` workspace command wrapper: add support for flags with values.

## workspace
### examples
- new example scripts: `current_guard`, `otp`, `scope_guard`.
- update the examples: `term_linux`, `web_api`, `web_workers`.

### devela_ffi
- new experimental crate for ffi interop.

### devela_macros
- enable safety feature guards.
- remove `enumint` example.
- improve integration tests.
- new helper fns: `deny_tokens`, `error_tokens`, `warn_tokens`.
- update `compile_attr` to avoid reparsing input items.

## build
- new native section to detect native library availability.

## dependencies
- remove dependencies: `bytemuck`, `pastey`, `serde`.
- bump `hashbrown` to 0.17.
- bump `wide` to 1.5.

## docs
- new tags: `_TAG_<ABI|CRYPTO|GAME|LANG|MEMBER|ORD|PARSER|PROTOCOL|SET|SIGNAL|STRING>`.
- rename tag `_TAG_GEOM_DIR` to `_TAG_DIR`.
- make example-generated `*Example` items visible in the docs.
- enable `doc_cfg` for all doctest crates under `nightly_doc`.

## features & flags
- new features: `alsa`, `http`, `net`, `shell`, `web`, `_linux_abi`, `__disable_native_libs`.
- new flags: `devela_macros_warnings`, `devela_macros_errors`, `ffi_xcb_shm··`.
- remove features: `bit`, `mem`, `_value_*`.
- auto-enable feature `unsafe_ffi` via: `web`, `x11`.
- auto-enable feature `unsafe_syscall` via: `linux`.
- remove feature `term` from being enabled by `sys`.
- require the `term` feature for all term-related functionality.
- enable the nightly feature `proc_macro_diagnostic` with the `nightly_stable_later` flag.
- update the intended scope of the `_docs_examples` feature.

---

# Modules

## build
- update `Build`:
  - new methods: `emit_<check_cfg|checked_flag|env|env_marker|flag|flag_if|flag_if_lib>`, `has_lib`.

## code
- new types: `InfallibleResult`, `Version`, `VersionFull`.
- impl `ConstInit` for more types.
- fix and update `enumint!`
  - improve error diagnostics.
  - remove `new_unchecked` method.
  - remove automatic documentation.
  - support receiving custom attributes.
  - remove manual `Send` and `Sync` impls.
  - rename `ExampleEnumIntU8` to `EnumintI8Example`.
  - rename constants: `VALID_VALUES` to `VALUES` and `NICHE_VALUES` to `NICHES`.
  - change implementation to be safe by default.

### code::marker
- new trait `IndexRepr`.
- new type `ReprMode`.

### code::ops
- re-export the new range types.
- remove re-exports for legacy range types.

### code::result
- stop re-exporting: `<Option|Result><IntoIter|Iter|IterMut>`.

### code::util
- new attr-macros: `macro_apply`, `macro_derive`, `macro_derive_with`.
- new decl-macros: `macro_apply_alias!`, `macro_derive_alias!`, `macro_dollar!`, `maybe_slot!`, `paste!`, `read_at!`, `test_size_of!`, `use_as!`.
  - vendor `macro_rules_attribute` and `pastey`.
- remake `fn_name!` and `compile_warn!`.
  - rename `compile_warn!` to `const_warn!`.
- update `cdbg!` to add custom prefix syntax.
- update `enumset!`:
  - rename consts and methods by removing prefixes: `ENUM_*`, `enum_*`, `new_*`.
  - accept custom impl blocks for both the enum and the set.
  - remove support for deriving `Default` for the enum.
  - new enum methods: `to_set`, `is_in`.
  - replace `bitfield!` with `set!`.
- update `is!`:
  - support branch-local statement semicolons and empty then/else arms.
- update `impl_trait!` to support custom attributes.
- update `unwrap!`: add missing arms: `ok_or?`, `sok_or?`.
- update `write_at!`:
  - accept the buffer as an expresion.
  - make it return the offset.
  - add `#expr` syntax support for writing unicode scalar values as UTF-8 bytes.
  - add special support for fixed-width unrolled spread sequences.
- reexport `cfg_select!`, `cold_path()`, `[debug_]assert_matches!`.
- remove `cfg_if!`, replace with `cfg_select!`.

## data
- new macro: `word!`.
- new trait: `Word`.

### data::access
- new type: `ByteCursor`.

#### data::access::iter
- new `Iter` method: `from_coroutine`.
- stop re-exporting: `Iter<Chain|Cloned|Copied|Cycle|Empty|Enumerate|Filter|FilterMap|FlatMap|Flatten|FromFn|Fuse|Inspect|Map|MapWhile|Once|OnceWith|Peekable|Repeat|RepeatN|RepeatWith|Rev|Scan|Skip|SkipWhile|StepBy|Successors|Take|TakeWhile|Zip>`, `iter_from_coroutine`.

### data::codec
- new submodules: `bin`, `detect`, `pack`, `symbol`.
- move `hash::check` to `integrity`.
- move `bit` inside `bin`.
- move `schema` inside `data::value`.
- move `deser` inside `data::value::schema`

### data::codec::bin
- new macro: `set!`.
- new types: `BinTag4`.
- recreate `bitfield!` making it much more lean and improved.
- remove the `bitfield` example.

#### data::codec::crypto
- new macro: `digest!`.
- new types: `CryptoError`, `Digest`, `Otp`.
- new example/test `digest!` items: `Md5`, `Sha1`, `Sha256`, `Sha512`.

#### data::codec::pack
- new types `Riff`, `RiffChunk`, `RiffChunkIter`, `RiffError`.

#### data::codec::encode
- remove `encode` vendored items: `CodecBe`, `CodecLe`, `CodecIf`, `CodecFlags`, `CodecJoin`, `CodecLen`, `CodecLenValue`, `Decodable`, `Encodable`, `EncodableLen`.

### data::error
- new type: `UnexpectedEof`.

### data::id
- rename `define_handle!` to `handle!`

### data::layout
- update `buffer_linear!`:
  - add index type guards and optimize zero-index creation.
  - new methods for option and uninit impls: `clear_copy`, `truncate_copy`, `truncate_prim_copy`.
  - new method for option impl: `truncate_prim`.
  - made const fn all static `as_slice_mut` functions.
- rename `DstQueuePopHandle` to `DstQueuePopGuard`.
- stop re-exporting: `<Option|Result><IntoIter|Iter|IterMut>`.

### data::topol
- rename `ConstListIterator` to `ConstListIter`; add new const-fn `next` method.

#### data storage::key
new types `SparseSet[Array|Error]`, `LinuxSparseSet`.
- rename `define_static_map!` to `map!`

### data::value
- new types: `ValueKind`, `ValueKind4`.
- remove items: `DataValue*`, `DataType*`, `DataRaw*`.

### geom::metric
- new macros: `dis!`, `ext!`, `ori!`, `pos!`, `region!`.
- new methods for `geom::metric` *dim* types: `map`, `map_into`, `try_map`, `try_map_into`.
- new methods for `Region`: `map`, `map_ext`, `map_pos`, `try_map`, `try_map_ext`, `try_map_pos`.

### lang::hum
- new submodule: `code`.

### lang::prog
- new submodules: `calc`, `embed`, `kernel`, `phrase`.
- remove submodule: `dsl`.

##### lang::prog::ffi::c
- new type aliases: `c_bool`, `c_size_t`, `c_ssize_t`.

##### lang::prog::ffi::js
- rename `JsTextMetrics*` to `JsTextRenderMetrics*`.

#### lang::prog::script
- new submodule: `shell`.
- new types: `ShellLex`, `ShellQuote`, `ShellWordError`.

### media::audio
- new submodules: `acoustic`, `effect`, `format`, `instrument`, `music`, `rhythm`, `synth`.
- new `AudioChannels::MAX_COUNT` constant.

#### media::audio::format
- new types: `PcmRaw`, `PcmRawBuf`, `PcmRawError`, `PcmWav`, `PcmWavBuf`, `PcmWavError`, `PcmWavFmt`.

#### media::audio::pcm
- new traits: `PcmDrain`, `PcmSampleType`, `PcmSink`, `PcmSinkPlanar`, `PcmSource`, `PcmSourcePlanar`, `PcmStream`.
- new types: `PcmBuf`, `PcmLayout`, `PcmSample`, `PcmSampleType`, `PcmSpec`.

### media::font
- overhaul `FontBitmap`.

#### media::visual::color
- new type `ColorDepth`.
- make the `Color` trait not depend on the `color` feature.

#### media::visual::image
- new submodules: `format`, `raster`.
- remove `image` feature-gate from the module.
- update `ImageError`:
  - make `InvalidParsedInteger` variant contain `ParseIntErrorKind`.
  - derive `Hash`.

##### media::visual::image::raster
- new traits: `Raster`, `RasterBuf`,`RasterView`, `RasterBufBytes`, `RasterViewBytes`, `RasterSamplePacked`, `RasterViewPacked`.
- new types: `RasterBytesMut`, `RasterBytesRef`, `RasterFormat`, `RasterLayout`, `RasterMut`, `RasterRef`.
- new private types: `RasterAlpha`, `RasterChannels`, `RasterPackedChannels`, `RasterSampleFormat`, `RasterTransfer`.

#### num::dom::int
- rename `define_divisor!` to `divisor!`.

#### num::dom::real
- make `Float`'s std methods const: `ceil`, `floor`, `mul_add`, `round_ties_away`, `round_ties_even`.

#### num::fin::bit
- new type `BitSpan`.
- update `Bitwise`:
  - rename checked methods to have `_checked` suffix.
  - rename `set_checked_value_checked_range` to `set_value_range_checked_strict` and fix.

#### num::fin::bit
- update `Order` with row-col methods.

### num::grain
- rename `Primitive*` traits to `Prim*`.
- rename `define_lane!` to `lane!`

#### num::grain::niche
- new macro `niche!`.
- remove macros: `nm!`, `nv!`, `nz!`.
- rename `NonExtremeI*` to `NonMin*` and `NonExtremeU*` to `NonMax*`.
- add more comparsion methods to `MaybeNiche`: `ne`, `gt`, `ge`, `lt`, `le`.

#### num::grain::wide
- update `lane!`:
  - document methods in `Lane4_i32Example`.
  - rename `from_bytes` to `from_byte_values`.
  - fix `sub_assign_wide`.

### num::prob
- new module `phys::prob::markov`.

#### num::prob::rand
- new traits: `FromRand`, `FromRandTry`, `RandSeedable`, `RandTry`.
- new types: `RandFake`, `RandQualities`, `SplitMix64`, `StdRand`.
- change the `Rand` trait to depend on `RandTry`.
- remove the traits: `RandAlloc`, `RandStd`.
- rename `define_pcg!` to `rand_pcg!`
- rename `define_xorshift!` to `rand_xorshift!`.
- feature-gate `XorShift128p`.

## phys
- new module `phys::subs`.

#### phys::time
- new type: `Timed`.
- new alias: `MaybeTimed`.
- update `NoTime`:
  - implement `TimePoint`, `TimeSource` and `TimeSpan`.
- update `Timecode`:
  - new methods: `write_nanos_u64`, `write_secs_f64`.

#### phys::time::source
- update `TimePoint`:
  - make `Elapsed` require `TimeSpan`.
  - implement for `Duration`.
- new trait `TimeSpan`.

## run
- new types: `RunDriver`, `RunDriverError`, `RunDriverFrameError`.
- new submodule `run::app`.
- update `RunRender` and `RunPresent`:
  - support borrowed render artifacts with GATs.
  - make them use a borrowed `RunFrame`.
  - make `RunRender`'s `S: ?Sized`.

### run::app
- new type: `AppControl`.

### run::regime
- new type: `RunCapColor`, `RunCapText`.
- new trait `RunServiceProbe`.
- update `RunCap`:
  - new field: `color`.
  - make the system field not depend on `alloc`.
- update `RunCapImage`:
  - rename field `max_bitmap_size` to `max_bitmap_extent` with type `Option<Extent2<NonMaxU32>>`.
  - remove the `rgb` field.
- remake `RunCapSystem` from scratch as a set.
- make `RunCapInput` a set.
- update `RunService`:
  - rename methods with the `run_` prefix.
  - make `version` return `VersionFull`.
  - remove method `version_string`.

### run::time
- update `RunPacer`:
  - change requiring `Duration` for `T: TimeSpan`.
  - make the constructor fallible.
  - add new methods: `interval`, `accum`, `allow`, `allow_checked`, `cycles`, `cycles_checked`.

##### sys::device::audio
- new types `Alsa`, `AlsaError`, `AlsaPcmHandle`, `AudioDevice`, `AudioDeviceCow`, `AudioDeviceDir`, `AudioStreamDir`.
- gate alsa functionality on native `libasound` availability via `ffi_alsa··`.

##### sys::device::display::x11
- new types: `XCpuBuffer`, `XFrontend`, `XImageMode`, `XPresent`, `XRasterRender`, `XShmBuffer`, `XSurfaceFrame`.
- gate SHM functionality on native `xcb-shm` availability via `ffi_xcb_shm··`.
- update `XDisplay`:
  - add fields: `image_format`, `shm_caps`.
  - add methods: `bits_per_pixel`, `scanline_pad_bits`, `bytes_per_line`, `has_shm`.
  - correctly parse KeyMods for mouse and wheel events.
- fix `XkbState::key_mods` conversion.
- fix `XWindow::clear_redraw`.

### sys::env
- update `Env`:
  - make all environment constants available without `std`.
  - add `TARGET`, `FAMILIES`, `ENV`, `ABI`, `ENDIAN`, and `POINTER_WIDTH`.
  - derive `DLL_*` and `EXE_*` constants from target information.
  - align `ARCH`, `OS`, `FAMILY`, `VENDOR`, with Cargo/rustc target cfg values.
- stop re-exporting: `Iter<Args|ArgsOs|Vars|VarsOs>`.

#### sys::fs::path
- make module public.
- rename `PathPrefix` to `PathWindowsPrefix`, `PathPrefixComponent` to `PathWindowsPrefixComponent`.
- stop re-exporting: `Iter<SplitPaths|PathAncestors|PathComponents|Path>, PathDisplay`.

### sys::io
- new traits `TextIn`, `TextOut`.
- stop re-exporting: `Std<in|err|out>Lock`.

### sys::log
- new modules `sys::log::{bench, trace}`.
- new types: `DiagLevel`, `DiagOut`.

### sys::mem
- rename `define_arena!` to `arena!`.

#### sys::mem::alloc
- new type `LinuxMmapAlloc`.
- update `Alloc`:
  - add methods: `random_weak_u64`, `random_weak_bytes`.
  - impl `RandTry`.

#### sys::mem::cell
- new types: `MemHedgeCtrl`, `MemHedgeError`, `MemHedgeRead`, `MemHedgeState`.

#### sys::mem::view
- update `Slice`: add methods: `get`, `get_mut`:
- new types: `MemReplicaError`, `MemReplicaSlice`.

#### sys::mem::size
- refactor the `bit` submodule.

### sys::net
- stop re-exporting: `TcpIncoming`.

#### sys::net::http
- new module.
- new types: `Http`, `HttpError`, `HttpMethod`, `HttpRequestLine`, `HttpResponseHead`, `HttpStatus`, `HttpStatusClass`, `HttpVersion`.

### sys::os
- remove macros: `os_print!`, `os_println!`, `os_eprint!`, `os_eprintln!`.

##### sys::os::browser::web
- new type `WebEventWheel`.
- update `WebEventKind`:
  - add `Wheel` variant, update associated values.
- add new `mods` field to: `WebEventMouse`, `WebEventWheel` and `WebEventPointer`.
- add new `kind`, `button` and `buttons` fields to: `WebEventPointer`.
- bring here impls from `ui::event`.
- feature-gate with `event` the event-related impls.
- rename all methods `<from|to>_js*` to `<from|to>_web*`.
- replace `ui::event::KeyState` methods: `<from|to>_js` with `WebEventKind` methods: `<to|from>_key_state`.
- replace `ui::event::EventMouse` methods: `<from|to>_js` with `WebEventMouse` methods: `to_kind_timed`, `from_event_mouse_timed`.
- replace `impl From<WebEventMouse> for EventMouse` with one `for EventKindTimed`.
- replace `impl From<EventMouse> for WebEventMouse` with one `From<Timed<EventMouse, Option<EventTimestamp>>>`.
- impl `WebEventPointer` methods: from_event_pointer_timed and to_kind_timed.
- allow receiving duplicated mouse and pointer web events.

#### sys::os::linux
- new type `LinuxRandomMode`.
- update `LinuxError` conversion to `IoError`.
- feature-gate term-related functionality.
- refactor Linux signal handlers around RT sigaction.
- update `Linux`:
  - new methods: `random_*_with`, `scoped_event_mode`, `scoped_termios_update`.
  - rename method: `disable_raw_mode` to `reset_cooked_mode`.
  - make `scoped_raw_mode` method return crate-private `LinuxTermModeGuard`.
  - make the default random mode cryptographically secure.

#### sys::os::linux::io
- new types: `LinuxTermios<Input|Output|Control|Local>Flags`, `LinuxTermiosCC`, `LinuxTermiosCharSize`.
- update `Linux`:
  - change the signatures of the methods: `sig_handler`, `sig_handler_info` to improve ergonomics.
- update `LinuxTermios`:
  - new methods: `update_state`, `enable_event_mode`, `make_event`, `make_raw`, `make_cooked_reset`, `set_echo`, `set_canonical`, `set_signals`, `set_extensions`, `set_break_interrupt`, `set_input_cr_to_lf`, `set_software_flow`, `set_output_processing`, `set_read_min_timeout`.
  - rename methods: `get_state` to `read_state`, `save_state` to `write_state`, `get_winsize` to `read_window_size`, `disable_raw_mode` to `reset_cooked_mode`
- make `LINUX_TERMIOS_*` type namespaces private.

#### sys::os::linux::process
- new types: `LinuxSigactionFlags`, `LinuxSignal`, `LinuxSignalSet`.
- make `LINUX_SIG*` type namespaces private.
- fix signal restorer & `sys_getpid` in x86.

#### sys::os::term
- new types: `AnsiLink`, `AnsiOsc`, `TermCap`, `TermCaps`, `TermInputParser`, `TermLineMode`, `TermLinux`, `TermMode`, `TermPen`, `TermPollPolicy`, `TermRenderer`, `TermSession`.
- update `Ansi`:
  - add new functions: `title`, `title_icon`, `title_window`, `link`, `link_with_id`, `clipboard_base64`, `clipboard_query`, `clipboard_query_clipboard`, `QUERY_DEC_PRIVATE_MODE_N`, `DEFAULT_UNDERLINE_COLOR`, `UNDERLINE_<COLOR8|RGB>`, `default_<fg|bg>_<query|reset>`, `cursor_color_<query|reset>`.
  - add new constants: `ESC`, `BEL`, `OSC`, `SS3`, `ST`, `HYPERLINK_CLOSE`, `DISABLE_MOUSE[_<MOTION|SGR|SGR_PIXELS>]`, `<EN|DIS>ABLE_<ALTERNATE_SCREEN_ONLY|BRACKETED_PASTE|FOCUS_EVENTS|SYNC_UPDATE`, `QUERY_*`.
- new font-related constants: `FONT`, `HIDDEN[_OFF]`, `BLINK_FAST`, `FRAKTUR`, `FRAME`, `ENCIRCLE`, `FRAME_ENCIRCLE_OFF`, `OVERLINE[_OFF]`, `<SUPER|SUB>SCRIPT`, `BASELINE`, `UNDERLINE_<DOUBLE|CURLY|DOTTED|DASHED|DOUBLE_ECMA>`,.
  - remove `MOUSE_UTF8`.
  - rename `MOUSE_X10_<EN|DIS>ABLE` to `<EN|DIS>ABLE_MOUSE_X10`.
  - rename `MOUSE_SGR_PIXELS` to `ENABLE_MOUSE_SGR_PIXELS`.
  - rename `MOUSE_TRACKING` to `ENABLE_MOUSE_MOTION`.
  - rename `MOUSE_SGR` to `ENABLE_MOUSE_SGR`.
  - rename `MOUSE_NORMAL` to `ENABLE_MOUSE`.
  - fix `<SET|RESET>_PALETTE`.
- update `ansi!`:
  - add support to write to a renderer.
  - type-check the fallback backend print arms.

#### sys::os::term::grid
- new items: `TermColor`, `TermColors`, `TermColorKind`, `TermColorMode`, `TermGrid`, `TermGridError`, `TermOccupancy`, `TermStyle`, `TermStyleExt`, `Termel`, TermelMeta,

## text
- new submodules: `codec`, `draw`, `generate`, `measure`, `unicode`.
- move submodule `char::ascii` to `ascii` and make public.
- move submodule `char::digits` inside `ascii`
- move submodule `char` to `unicode::scalar`
- move submodule `grapheme` inside `unicode`.
- rename `TextLut` to `AsciiLut`, move it to `ascii`.
- move fn `scalar_as_ascii_translit` to `Translit::ascii_scalar`.

### text::ascii
- new type `AsciiSet`.
- update `Digits`:
  - rename methods `*_omit0`  to `*_nonzero`.
  - new method for u16: `digits10_2`.
  - new methods for u16 and smaller impls: `write_digits10_fast`, `write_digits10_fast_nonzero`.
  - new methods for u32 and larger impls: `write_digits10_nonzero`, `write_digits10_fast_nonzero`.
  - make `write_digits10` always an exact-space writer. Update behavior for u8 and u16.
  - make `write_digits_10_fast` methods *const*.
  - remove methods: `digits10_str`, `digits16_str`.

### text::fmt
- new type `DebugWith`.
- update `DebugExt`; add new method `debug_with`.
- make `Fmt::from_fn` const.

### text::parse
new type: `Textel`.

### text::parse
- update `TextScanner`
  - new methods:
    - `eat_ascii_set`,  `skip_ascii_set`, `skip_until_ascii_set`, `take_ascii_ident_tail`, `take_ascii_set`, `take_ascii_run`, `take_until_ascii_set`.
    - `peek_char[u]`, `next_char[u]`, `take_char`, `eat_char[u]`, `take_char[u]_if`, `skip_char[u]_while`, `take_char[u]_while`.
    - `next_line`, `next_line_trimmed`, `next_line_trimmed_before`.
    - `skip_byte`, `take_quoted_basic_or_rest`.

- simplify methods impls: `take_ascii_ident`, `take_ascii_ident_tail`.

### text::str
- new types: `StrBuf`, `StringSmallAlloc`.
- impl `AddAssign` for `StringNonul` & `StringU*`.
- make `StringU*` use `NonMax*` for the length.
- remove `StringU32`, `StringUSize`.

#### text::unicode::scalar
- update `Char`:
  - improve documentation.
  - add methods: `as_char`, `ceil_utf8_boundary`, `floor_utf8_boundary`, `is_utf8_continuation`, `random_from_seed`, `random_next`, `scalar_from_rank`, `scalar_rank`, `write_utf8_to`, `write_utf8_to_unchecked`.
  - add missing method for ref array: `to_char_unchecked`.
- rename `charu` methods:
  - `from_utf8_bytes` to `from_utf8`.
  - `from_utf8_bytes_unchecked`to `from_utf8_unchecked`.
  - `from_utf8_bytes_with_len` to `from_utf8_prefix`.
  - `from_utf8_bytes_with_len_unchecked` to `from_utf8_prefix_unchecked`.
  - `decode_utf8` to `_from_utf8_prefix_trusted`.

## ui
### ui::event
- new types: `EventButtons`, `EventTagSet`, `EventWheelUnit`.
- new alias `EventKindTimed`.
- update `Event`:
  - new method: `from_kind_timed_with`.
  - impl `From<EventKindTimed>.
- remove the `timestamp` field from: `EventKey`, `EventKeyFfi`, `EventMouse`, `EventPointer`, `EventWheel`.
- update `EventMouse`:
  - change the `buttons` field to use `EventButtons`.
  - add a `mods` field.
- update `EventButtonState`: make `Pressed` the default.
- update `EventButton`:
  - change `Other` repr to u8.
  - add variants: `X1`, `X2`, `X3`, `X4`, `X5`.
  - rename method `primary_from_mask` to `from_one_bit_mask`.
  - new method `to_mask`.
  - fix method `to_web`.
- update `Event`:
  - add methods: `has_tag`, `is_in`, `is_wheel`, `some_wheel`.
- update `EventTag`:
  - add variants: Control, `Wheel`.
  - add methods: `is_wheel`, `some_wheel`.
  - define with `enumset!`.
  - derive `Copy`.
- update `EventKind`:
  - add variants: `Control`, `Wheel`.
  - add methods: `has_tag`, `is_in`, `is_wheel`, `some_wheel`.
- update `EventKey`:
  - add methods: `new`, `press`, `modified_press`, `text`, `modified_text`, `with_state`, `with_mods`.
- update `KeyMods`:
  - add methods: `from_web`, `to_web`.
  - change implementation to use `set!`.
- update `EventPointer`:
  - add fields: `buttons`, `mods`.
- update `EventWheel`:
  - add fields: `unit`, `buttons`, `mods`.
  - add many convenience methods.
- update `EventWindow`: remove variants: `Continue`, `EndOfInput`.
- rename `EventPointerType` to `EventPointerKind`.

## work
- new `work` submodules: `exec`, `plan`, `task`.
- move `thread` and `process` inside `exec`.
- rename `Task*` items to `Async*`.

#### work::exec::process
- update `cmd!`:
  - support parsing single string literals as shell words.
  - require the @ prefix to split a single string literal.
- new `CommandFlow` and `ProcessExt` method: `command_shell`.

#### work::exec::thread
- update `sleep4!`:
  - support no_std sleeping in linux.
  - support receiving seconds as floating-point.

## yard
- new macros: `_doc_meta!`, `_doc_test_size_of!`.
- new hidden maintenance aliases for item attributes.
- update `_use_or_shim!` to add `_doc!` macro support.
- split a new `_doc_vendor!` macro out of `_doc!`
- rename `_doc_miri_warn!` to `_doc_warn_miri!`.
- update syntax of `_devela_policy`.

[0.28.0]: https://github.com/andamira/devela/releases/tag/v0.28.0

[0.27.0] 2026-04-10
===================

> The creation of a thousand forests is in one acorn.
> — Ralph Waldo Emerson

```
This release reunifies devela's split base layers back into the main crate,
simplifying the workspace while preserving what was learned from the split.
```

## Highlights

- workspace reunification: merge the split base library crates back into devela.
- structural simplification: remove duplicated scaffolding, and workspace indirection.
- maintenance reduction: simplify build, feature, and module organization across the project.

------------------------------------------------------------------------------

# Project

## workspace
- reduce the workspace to `devela` and `devela_macros`.
- reunify the split `devela_base_*` crates back into `devela`.

## build & docs
- simplify internal build and documentation plumbing after the workspace reunification.

## features & flags
- simplify feature wiring previously spread across the split base crates.

## metrics
- reduce packaged file count from 1385 to 1027 files (-25.84%).
- reduce workspace source totals from 158039 to 150513 lines (-4.76%).
- reduce workspace code totals from 101195 to 96506 lines (-4.63%).
- compile times: local cold-build measurements showed a modest regression in regular builds,
  roughly from +4% to +8%, while documentation builds improved by roughly 8% to 12%.

---

# Modules

## code
- merge `ConstInitCore` and `ConstInit` into `ConstInit`.

### data::layout
- remove `SortAlloc`; merge its methods in `Sort`.

#### media::visual::color
- merge `GammaConst` and `Gamma` into `Gamma`.

#### num::grain::niche
- impl `ConstInit` for `NonValue*` using `0` when allowed.

### num::int
- remove `IntAlloc`; merge its methods into `Int`.

#### num::real::float
- remove `FloatStd`; merge its methods into `Float`.

### sys::mem
- fix standalone `guard.rs` example.

## yard
- add the new workspace-internal `_use_or_shim!` macro.

[0.27.0]: https://github.com/andamira/devela/releases/tag/v0.27.0

[0.26.0] 2026-04-06
====================

> Everything must ripen before it is ready.
> — Rainer Maria Rilke

```
This release expands devela's foundational surface with new runtime, time,
parsing, storage, and drawing abstractions, while refining geometry, text,
and system interfaces toward clearer typed contracts and deeper coherence.
```

## Highlights

- runtime foundations: new runtime, cycle, pacing, and presentation abstractions.
- typed time overhaul: reworked time sources around clearer point and elapsed models.
- geometry refinement: clearer metric organization and a more expressive region model.
- text parsing groundwork: new scanner, range, and reusable parsing error infrastructure.
- storage and drawing expansion: new storage roots and canvas-oriented drawing traits.
- system cleanup: improved X11 handling, refined FFI gating, and Linux clock fixes.
- data layout improvements: expanded buffer utilities for alloc and non-alloc use.
- msrv bump: minimum supported rust version increased to 1.94.1.

------------------------------------------------------------------------------

# Project

## infra
### cargo
- bump MSRV to 1.94.1.

### CI
- bump `actions/checkout` to v6.
- bump `upload-artifact` to v7.
- bump `docker/setup-qemu-action` to v4.

## workspace
### examples
- fix examples: `web_api`, `web_worker`.

### tools
- update `tools/check.rs`:
  - bump `devela` to 0.25.0.
- update `x` command wrapper to apply cfg flags in rustdoc.

## dependencies
- bump dependencies:
  - `portable-atomic-util` to 0.2.6.
  - `wide` to 1.2.

## features & flags
- make `x11` feature auto-enable: `alloc` and `event`.

---

# Modules

### code::ops
- re-export `punroll!` from devela.

#### data::access::iter
- add `is_empty` methods to `iter_strided!` items.

### data::layout
- update `buffer_linear!`:
  - derive `Default` for impls: `option`, `uninit`.
  - new methods: `push_slice`, `remaining_capacity`, `remaining_capacity_prim`.
  - new methods for non-alloc backends: `push_slice_copy`, `push_slice_copy_exact`.
  - update `vec` backend methods:
    - update `is_full` semantics.
    - fix `len` implementation.

### data::store
- new module.
- move `data::id::key` to `data::store::key`.

## geom
- remove all `*_ref` and `*_mut` accessor methods for `dir` and `metric` types.

### geom::dir
- new aliases: `Orientation<1|2|3>`.

### geom::metric
- make the module public.
- fix re-export of `RegionStrided`.
- new aliases: `Distance<1|2|3>`, `Extent<1|2|3>`, `Position<1|2|3>`, `Region[S]<1|2|3>`.
- update `Extent`:
  - move the accesor methods from being macro implemented to generic for `T: Copy`.
  - add the doc-alias `Size`.
- update `Region`:
  - change the single `T` generic into two `P` and `E` generics.
  - remove methods: `extent`, `position`.
  - rename `size` field to `ext`.
  - add tuple constructors.

### lang::disc
- new submodules: `move`, `narr`.

#### media::visual::draw
- new traits: `Canvas`, `CanvasRead`, `CanvasTextel`.

#### num::dom::int
- update `Int`:
  - use rust's implementations in `midpoint` methods.
  - rename old signed `midpoint` method to `midpoint_floor`.

#### num::dom::real::float
- fix `Float::ln_series` algorithm.

#### phys::time::source
- new trait: `TimePoint`.
- update TimeSurce and TimeSourceCfg:
  - make them generic over `TimePoint`.
  - replace required `time_now_millis*` trait surface with: `time_now`, `time_point_value`, `time_elapsed_value`.
  - add shared default helpers for point/elapsed conversion and elapsed-since queries.
- rework source impls to typed point forms:
  - `SystemTime`: `SystemTime`, `u64`, `u32`.
  - `SystemInstant`: `SystemInstant`, `u64`, `u32`.
  - `JsInstant`: `u64`, `u32`.
  - `LinuxInstant`: `u64`, `u32`.
  - `LinuxTime`: `TimeSourceCfg<u64>`.
  - `TimeFakeRef`: `TimeSourceCfg<u64>`.

## run
- new traits: `RunApp`, `RunBackend`, `RunRender`, `RunPresent`.

### run::cycle
- new items: `RunControl`, `RunCycle`, `RunPhase`.

### run::time
- move `RuntimeTick` to [base].
- new items: `RunPacer`, `RunStep`, `Runtime`.

##### sys::device::display::x11
- change `unsafe_syscall` feature-gate to `unsafe_ffi`.
- update `XWindow`:
  - new methods: `destroy`, `extent`, `position`, `clear_redraw`, `needs_redraw`.
  - remove method `size`.
  - method `new` now requires an exclusive reference to `XDisplay`.
  - move the inner state to a new `XDisplay`'s window registry.
- update `XDisplay`:
  - only emit window move and resize events when they're actually different.
  - emit events with the right window target.
  - add a managed window registry.
- new raw fns: `xcb_free_gc`, `xcb_destroy_window`.

#### sys::os::c
- change `unsafe_syscall` feature-gate to `unsafe_ffi`.

#### sys::os::linux
- update `LinuxClock::is_monotonic` to include `ProcessCpuTimeId` and `ThreadCpuTimeId`.

## text
- new type `TextRange`.
- new private module `text::unit`.
- move `TextCursor`, `TextIndex` and `TextUnit` out of `text::layout`.

### text::layout
- rename `TextSpan` to `TextLayoutSpan`.
  - refactor to include `TextRange`.
  - new methods: `from_prim`, `with_range`, `start`, `end`.

### text::parse
- new items: `TextParseError`, `TextParseErrorKind`, `TextScanner`.

### ui::event
- update `EventWindow` variants:
  - `Resized` now contains `Extent`.
  - `Moved` now contains `Position`.
- update `Event`:
  - new methods: `from_window`, `from_device`.
- update `EventTarget`:
  - new methods: `some_window`, `some_device`.
- impl `From<u32>` for `WindowId` and `DeviceId`.

### vita::play::game
- new submodule.
- new structs: `GameAction`, `GameCycle`, `GameLegacy`, `GameOutcome`, `GamePhase`, `GameRole`, `GameSession`, `GameTurn`.

[0.26.0]: https://github.com/andamira/devela/releases/tag/v0.26.0

[0.25.0] 2026-03-11
===================

> A place for everything, and everything in its place.

```
This release changes the library's structure from a single crate to multiple crates,
in order to try to improve compile times while maintaining most of the cohesiveness.
Many feature gates have been removed in order to make the features always available.
```

## Highlights

- core extraction: separate foundational types, traits, and macros into base crates.
- feature consolidation: removed feature gates, make functionality always available.
- text system overhaul: major improvements to scalar, string, and grapheme handling.
- const evolution: many methods made const across numeric, text, and system modules.
- build system enhancements: improved build configuration and post-build processing
- memory & system improvements: enhanced slice operations and system arches support.
- error system refinement: updated error macros and type organization.
- msrv bump: minimum supported rust version increased to 1.93.0.

------------------------------------------------------------------------------

# Project

## infra
### build
- define `CRATE_NAME` constant.
- move `/meta/build` to `/build/main`.
- move build fn utils as `Build` methods.
- new `Build` namespace in `devela_base_std`.
- make `devela_base_std` optional for builds.
- add rerun instructions for changed env vars.
- new internal env vars `__DEVELA_MEMBER`, `__DEVELA_MEMBER_NAME`.
- make sure `CARGO_TARGET_DIR` and `CARGO_WORKSPACE_DIR` are always defined.
- add new `devela_postbuild` crate to `build/post`.
- add build config flag aliases: `any_target_arch_linux`, `any_target_arch_riscv`.
- add [base] symlinks to `devela/main/<alias|environment|features>.rs`.
- move `/config/dep_all.rs` to `/build/main/dep_all`.

### cargo
- bump MSRV to 1.93.0.
- add new cargo env var `CARGO_WORKSPACE_DIR`.
- fix updated syntax for unstable cargo-include in `.cargo/config.toml`.

#### config
- remove `./cargo/nightly.toml`.
- add cargo aliases: `L0r`, `w*` (workspace).

#### manifest
- add workspace hierarchy diagram.
- add *binaries* and *metrics* sections.
- add lints: `missing_debug_implementations`, `unused_features`.
- make keys parts of the workspace: edition, version, authors, license, documentation.
- simplify debugging info in `dev` profile.
- add `debugging` profile.

### tools
- new `x` workspace command wrapper.
- new files in `tools`: `x.fish`, `x.sh`, `x-env-common.sh`, `x-env-native.sh`, `x-env-nightly.sh`.
- remove `tools/cargo-native`.
- update `tools/check.rs`:
  - bump `devela` to 0.24.0.
  - test all workspace crates.
  - start testing without dependencies.
  - switch rust-script for cargo-script.
  - simplify and homogenize toolchain selection syntax.
  - configure the exact nightly version to install and use.

### CI
- bump `actions/checkout` to v5.
- add more `no_std` targets, retry downloads and disable fail-fast.

## workspace
- new `/crates/` directory.
- add `devela_sentinel` crate.
- remove the `game` root module.
- declare the `std` external crate.
- add `_reexports` structural modules.
- remove `_always` structural modules.
- add new root modules: `org`, `vita`.
- refactor all structural access modules.
- enable `_docsrs` for workspace dependencies.
- support having external optional dependencies.
- new workspace library crates: `devela_base_alloc`, `devela_base_core`, `devela_base_macros`, `devela_base_std`.
- prepare future workspace library crates related to root modules.
- use a single version, changelog and readme for all workspace libs.
  - move `devela_macros` changelog into `devela` archived changelog history.
  - replace `paste` dependency with `pastey` and move to [base].
- add flat re-exports of root modules to `zall_` & re-export hidden as `all_`.
- rename `all` to `zall` & re-export hidden as `all`.
- rename all `lib.rs` to `index.rs`.
- rename `_info` to `_doc`.
  - move `config/rustdoc-header.html` to `src/_doc/header.html`.
  - update `src/_doc/header.html` to support multiple crates with custom whitelists.

### [base]
- add `_workspace_internal` structural module (replacing `_internal`).

#### `devela_base_macros`
- move devela_macros macros: `devela_macros`: `cif!`, `compile!`, `compile_attr!`, `ident_total!`, `ident_total_unique!`, `ident_unique!`, `coalesce!`, `field_of!`.
- new macro: `repeat!`.
- new compiler predicates: `env`, `env_eq`, `env_ne`, `env_empty`, `env_nonempty`, `nota`.

### `devela_macros`
- use workspace's crate version.
- make it an optional dependency.
- add `devela_base_core` as a dependency.
- enable `doc_cfg` via `nightly_doc` flag.
- remove dependency `hashbrown`.
- remove features: `alloc`, `std`, `nightly`, `nightly_doc`.

## dependencies
- make all optional external optional dependencies part of the workspace.
- move `core`, `alloc` & `std` re-exports to `src/yard/_dep`.
- remove `_core` and `_dep` re-exports from public docs.
- move `_dep` to `yard/_dep` & re-export from the root.
- re-export hidden workspace dependencies from `_dep`.
- re-export `alloc` from devela and [base_alloc].
- bump dependencies:
  - `hashbrown` to 0.16.
  - `memchr` to 2.8.
  - `rand_core` to 0.10.
  - [macros]:
    - `proc-macro2` to 1.0.101.
    - `quote` to 1.0.45.
- remove dependencies:
  - `const-str`, and related `str!` macro.
  - `crossterm` and `miniquad`; move to revela.
  - `libm` and related `Float` and `ExtFloat` functionality.
  - itertools and related re-exports.
  - remove: `allocator-api2`, `bumpalo`, `fontdue`, `ffmpeg-the-third`, `flume`, `fontdue`,  `gilrs`, `image`, `kira`, `midir`, `rayon`, `regex-lite`, `rodio`, `sdl2`, `sdl3`, `stringzilla`, `symphonia`, `sysinfo`, `toml_edit`, `tokio`, `unicode-segmentation`, `unicode-width`, `ureq`, `winnow`.
- add optional dependencies to [base]: `memchr`, `rand_core`, `simdutf8`.

## features & flags
- new features: `__publish`, `__std`, `__docs_internal`, `_docs_examples`, `_docs_max`, `event`, `grapheme`, `int`, `org`, `safe_build`, `safe_org`, `safe_vita`, `translit`, `vita`, `x11`.
- remove features: `_bit*`, `_char*`, `_cmp*`, `_float_*`, `_int_*`, `_num?_all`, `_sort*`, `_str_*`, `_str_nonul`, `_str_u*`, `_text_all`, `ascii`, `cast`, `desk`, `error`, `fmt`, `join`, `metric`, `nightly_bigint`, `prim`, `safe_layout`, `split`, `str`.
- remove flags: `bit··`, `char··`, `cmp··`, `_float··`, `_int*··`, `_nums··`, `prim··`, `sort··`, `str··`, `str_u··`.
- add an additional `nightly_stable_1_??` flag for the 3rd next version.
- rename:
  - `_docs` to _`docs_min`.
  - `_docsrs` to `_docs`.
  - `_docsrs_nodep` to `_docs_nodep`.
  - `__no_test` to `__exclude_test`.
  - `linear` to `lin` and move from `geom` to `num`.
- add default feature `alloc` to [base_alloc].
- add default feature `std` to [base_std].

## metrics
- rename directory `/benches` to `/metrics`.

---

# Modules

## code
- rename `ExtAny` to `AnyExt`.
- new trait: `ConstInitCore`.
- new types: `CodeLocation`, `CodeSpan`.
  - implement for `NonZero*` and many other types.
- move to [base]:
  - all `ConstInit*` impls.
  - `impl_cdef!` workspace-internal macro.
    - modify it to receive the trait as an argument.
- move `ScopeGuard` to [base_core].

### code::error
- update `define_error!` macro.
  - move to `code::error`.
  - update docs, add example.
  - allow accepting multiple tags.
  - do not automatically derive `Default`.
  - make conversion method optional const.
- remove items: `AllError`, `AllResult`, `DataError`, `DataResult`, `ExtError`.
- update `ArrayFmt` to support the rest of the core formatting traits.

### code::marker
- make `TypeResource` and `type_marker!` constructors *const*.
- new traits: `Prim`, `PrimFitPtr`, `PrimIndex`.

### code::ops
- new macro: `punroll!`.
- new types: `CallSemantics`, `CallBindTime`, `CallContext`, `CallDispatch`, `CallOpenness`, `CallStorage`.

### code::panic
- move to [base]: `Panic`.

### code::result
- move to [base]:
  - functions: `serr`, `sok`.
  - macros: `unwrap!`.
  - traits: `Morph`, `Hook`, `OptionExt`, `OptResExt`, `ResultExt`.
  - types: `Mismatch`, `OptRes`, `OptionFmt`, `OptionFmtOr`, `OptionFmtOrElse`, `Own`.
- new macros: `hook!`, `morph!`.
- rename:
  - `Chain` to `Morph`.
  - `ExtOption` to `OptionExt`.
  - `ExtOptRes` to `OptResExt`.
  - `ExtResult` to `ResultExt`.
- update `unwrap!`:
  - add arms: `err?`, `err_map*`, `ok_err_map`, `ok_if*`, `ok_map*`, `ok_some_map`, `some_if*`, `some_map*`, `some_ok_map*`.
  - receive expect `$msg` args as `expr` instead of `literal`, to be compatible with `concat!`.
  - make *const* the arms that call `unreachable`.
  - rename arms:
    - `ok_map_err`? to `ok_err_map?`.
    - `ok_if_map_err`? to `ok_if_err_map?`.

### code::utils
- new macros: `compile_warn!`, `doc_location!`, `doclink!`, `fn_name!`, `lets!`, `mod_path!`, `repeat!`, `type_count!`, `whilst!`, `write_at!`.
- move to [base]:
  - public macros: `CONST!`, `assert_eq_all!`, `assert_approx_eq_all!`, `capture_first!`, `capture_last!`, `capture_tail_tuple!`, `cfg_if!`, `const_assert!`, `define_error!`, `deprecate!`, `enumset!`, `ident_const_index!`, `impl_trait!`, `include_from!`, `is!`, `items!`, `maybe!`, `methods_as_fns!`, `mod_from!`, `sf!`, , `structural_mods!`, `type_marker!`.
  - internal macros: `__crate_name!`, `__dbg!`, `__std!`, `_EMOJI_*`, `_TAG_*`, `_doc!`, `_doc_availability!`, `_doc_miri_warn!`,  `_reexport!`, `_tags!`, `_use!`.
- add tags: `_DOC_*`, `_TAG_<ALG|APPLE|ASSERT|AUDIO|BIT|CODE|CODEC|CODEGEN_BUILD|CONSTRUCTION|COLOR|CONCURRENCY|DATA|DEBUG|EVENT|EXAMPLE|EXEC|FS|GEOM_DIR|GUARD|HASH|ID|IMAGE|INIT|INTERACTION|INTERNAL|INTROSPECT|IO|LAYOUT|LIFETIME|LIN|LINUX|LIST|LOGIC|MAYBE|MEM|PLATFORM|PROC_MACRO|RUNTIME|SYMB|TERM|UNIX|VALUE|WAVE|WINDOWS|WIP>`.
- change the emoji for `_TAG_DATA_STRUCTURE`.
- new re-exports: `select_unpredictable`.
- new functions: `cold_path`, `likely`, `unlikely`.
- rename `reexport!` internal macro to `_reexport!`.
  - mark as `doc(no_inline)`.
  - allow accepting multiple tags.
  - fix rendering of std path links.
- prefix internal constants `TAG_*` & `EMOJI_*` with `_`.
- define `_std_core` separately and privately per crate.
- update `CONST!` macro with new arms: `hidden macro_export`, `inline macro_export`.
- update `impl_traits!` macro:
  - add new arms for: `Display+Error`, `FromStr`, `PartialEq`.
  - change syntax from a single <gen> group to a double [decl][args] group, to support const generics.
- update `const_assert!` macro:
  - add new arms: `ne_buf`, `ne_str`.
  - add support for comparing slices of primitives and slices of slices of primitives.
- update `is!` macro.
  - change expr separators from `;` to `,`, to reduce potential ambiguity.
  - remove temporary value binding functionality unnecessary after rust v1.89.
- remove vendored macro `cfor!`, replace with `whilst!`.
- remove deprecated `iif!` macro.

## data
- move to [base]:
  - macros: `bitfield!`, `init_array!`.
  - traits: `BitOps`.
  - types: `ArrayFrom`, `Bitwise`, `Oneof`, `Sort`.
- remove module `data::list`.
- new macro: `define_handle!`.
- new type: `HandleExample`.
- new `SortAlloc` wrapper for `Sort`.
- make `Sort` methods take `&mut self` instead of `self`.
- make `Sort` public `quick_*` methods take `&mut self` as well.

### data::access
- new module `data::access`.
- move here `address` & `iter`.

#### data::access::iter
- new traits: `IteratorLending`, `IteratorLendingDoubleEnded`, `IteratorLendingExactSize`, `IteratorLendingPeek`, `IteratorLendingPeekDoubleEnded`.
- new macro: `iter_strided!`.
- new types: `StridedIter`, `StridedIterMut`.

### data::codec
- move here: `bit/`.
- rename `serde/` to `deser/`.

#### data::codec::bit
- move `BitOps` & `Bitwise` to `num::bit`.
- make all `bitfield!` methods consts.
- make the module private.

#### data::codec::hash
  - move to [base]: `HasherFx`, `HasherBuildFx`.
  - new module `data::codec::hash::check`.
  - new type `Adler32`.

#### data::codec::radix
- move `Base` to [base].
- remove methods that allocate.

### data::error
- recreate the type `MismatchedCapacity`.
- remove type: `DataOverflow`.
- update `MismatchedBounds`.

### data::id
- new module `data::id`.
- move here `key/` and `uid/`.

#### data::id::key
- update `define_static_map!`:
  - support custom attributes and visibility.
  - add example items: `StaticMapConstU8Example`, `StaticMapTypeIdExample`, `StaticMapU16Example`.
  - improve docs.

#### data::id::uid
- move `IdPin` to [base].
- new type `IdRegistry`.

### data::layout
- new module `data::layout`.
- move here: `DataCollection`, `dst/`, `pool/`, `sort/`, `table/`.
- move here: `list/` submodules: `array/`, `buf/`→`buffer/`, `queue/`, `stack/`.

#### data::layout::array
- move to [base]:
  - traits: `ArrayExt`.
  - types: `ArrayFmt`, `ConstList`.
- rename:
  - `ExtArray` to `ArrayExt`.
  - `ExtVec` to `VecExt`.
- update `init_array!`:
  - rename `array_init!` to `init_array!`.
  - require `ConstInit` and `Vec` in scope if needed.
  - rename `const_init` arm related to traits to `INIT in`.
  - rename `const_init*` arms unrelated to traits to `const_fn*`.

#### data::layout::buffer
- new macros: `buffer_linear!`.
- new example types: `BufferExample`, `BuffeAllocExample`, `BufferViewExample`.

### data::topol
- new module `data::topol`.
- move here: `listlink/`→`linked/`.

### data::value
- move here: `NoData`, `of/`, `tuple/`.
- update `Oneof`:
  - new methods: `copy_*`.
  - remove methods: `variant_name`, `is_variant_name`, `first_non_unit`.
  - make methods const: `as_mut_*`, `as_ref_*`, `as_tuple_ref_options`.

## geom
- make `num::geom` a new `geom` root module.
- new modules: `affine/`, `rel/`, `space/`.
- rename `shape` to `fig`, as well as the related feature.

### geom::dir
- new module.
- move here `Orientation`, `Angle`, `AngleDirection` & `AngleKind`.
- new types: `Boundary1d`, `Boundary2d`, `Boundary3d`.

### geom::metric
- move to [base]:
  - internal macro `_impl_metric!`.
  - types: `Distance`, `Extent`, `Orientation`, `Position`, `Region`, `RegionStrided`, `Stride`.
- remove `metric` feature gate for `Orientation`, `Region` & `Stride`.
- update `_impl_metric!` helper macro.
  - implement 2d|3d common methods.
  - implement `ConstInit*`.
- update `Extent`:
  - add methods for 2|3d: `length[_ref|_mut]`, `width[_ref|_mut]`, `height[_ref|_mut]`, `depth[_ref|_mut]`, `breadth[_ref|_mut]`.
- remove `c_` prefix from int methods.

## lang
- rename `lang::ling` to `lang::hum`.
- rename `lang::ling::grammar` to `lang::hum::gram`.
- move `lang::i18n` to `lang::hum::i18n`.
- new modules: `disc`, `gram`, `prog`, `repr`, `sem`.
- move `ffi` to `prog::ffi`.

### lang::prog
- new module: `dsl`.

#### lang::prog::ffi
##### lang::prg::ffi::c
- new type aliases: `c_mode_t`, `c_off_t`.

##### lang::prg::ffi::js
- update `JsInstant`:
  - make method const: `delta_since`.
  - remove methods: `const_delta_since`.

## media
- new modules: `compo`, `doc`, `visual`.

### media::audio
- new types: `AudioChannel`, `AudioChannels`.

### media::font
- new type: `FontArt`.
- new const: `FONT_ART_3_4`.
- rename:
  - `BitmapFont` to `FontBitmap`.
  - `FONT_3_3` to `FONT_BIT_3_3`.
  - `FONT_3_5` to `FONT_BIT_3_5`.
  - `FONT_5_6` to `FONT_BIT_5_6`.

### media::visual
#### media::visual::color
- move to [base]:
  - types: `Gamma`, `Lum`, `Rgb`, `Rgba`.
  - aliases: `Lightness`, `LinearLightness`, `Luma`, `Luminance`, `Rgb8`, `Rgba8`, `RgbaPre8`, `Rgb16`, `Rgba16`, `RgbaPre16`, `RgbF32`, `RgbaF32`, `RgbaPreF32`, `RgbF64`, `RgbaF64`, `RgbaPreF64`, `RgbLinF32`, `RgbaLinF32`, `RgbaLinPreF32`, `RgbLinF64`, `RgbaLinF64`, `RgbaLinPreF64`.
- new type `GammaConst`.

#### media::visual::image
- add a new sixel implementation:
  - new types: `SixelChar`, `SixelColor`, `SixelEncoder`, `SixelPalette`, `SixelPaletteIter`.
- remove legacy vendored sixel implementation.

## num
- move to [base]:
  - all data, numeric, text & time error types.
  - types: `Cast`, `Int`, `True`.
  - traits: `NumConst`.
- make `Num*` traits depend on the `num` feature.
- move `num::unit` to `phys::unit`.
- make `num::error` public.

### num::dom
- new module `num::dom`.
- move here `num::float`, `num::frac`, `num::int`, `num::traits`.

#### num::dom::real
##### num::dom::real::float
- rename: `ExtFloat` to `FloatExt`.
- new types: `f32bits`, `f32bits_niche`, `f64bits`, `f64bits_niche`.
- update `Float`:
  - new methods: `poly_eval_const`, `sin_minimax`, `cos_minimax`, `sin_cos_minimax`.
  - remove deprecated methods: `const_signum`, `const_copysign`, `const_clamp`, `const_max`, `const_min`.
  - make std methods *const*: `fract`, `normalize`, `set_normalized`, `split`, `trunc`.
  - split out std-enabled implementation as internal `FloatStd`.
- Change `ExtFloat` to use `*_minimax` methods by default.
- move to [base]:
  - aliases: `fsize`.
  - traits: `FloatConst`.
  - types: `Float`.
  - float shared docs prefixed with `_FLOAT_`.

#### num::dom::int
- move to [base]: `Int`, `<i|u>size_*`.
- prefix int shared docs with `_INT_`.
- new macros: `define_divisor!`.
- new types: `DivisorExample`, `IntAlloc`, `IntError`, `IntResult`.
- remove type: `Divisor`.
- make all `Int` methods *const*.

### num::fin
- new module `num::fin`.
- move here `num::bit`, `num::logic` and `num::ord`.

#### num::fin::bit
- new module `num::bit`.
- update `BitOps` & `Bitwise`.
  - rearrange methods in thematic impl blocks.
  - new methods: `[is_][un]set[_checked][_range]`, `[un]set_all`, `flip[_checked]`, `flip[_checked]_range_if`, `[is_][un]set_mask`.
- separate documentations for `BitOps` and `Bitwise` as individual constants.

#### num::fin::logic
- move to [base]: `ConstBool`, `False`, `True`, `const_bool!`, `<i|u>size_*`.

#### num::fin::ord
- rename `Compare` to `Cmp`.
- new macro `cmp!`.
- update `Cmp`:
  - move to [base].
  - new impl for `Ordering`.
  - new methods: `minmax`, `pminmax`, `total_cmp`.
  - un-gate impls and many dependent const methods.

### num::grain
- new module `num::grain`.
- new macro `cast!`.
- new traits `PrimScalar`, `PrimInt`, `PrimSint`, `PrimUint`, `PrimFloat`.
- move inside: `num::cast`, `num::niche`, `num::wide`.
- fix `Cast` wrapping methods performance, and correctness for negative integers.

#### num::grain::niche
- new macros: `niche_prim!`, `nv!`.
- new types: `MaybeNiche`, `NonNiche`, `NicheValueError`.
- move to [base]: `NonExtreme*`, `NonValue*`, `ne!`, `nz!`.
- update macros: `ne`, `nv`, `nz`, adding lossy constructors.

#### num::grain::wide
- new module `num::grain::wide`.
- new macro: `define_lane!`.
- new internal helper macros.
- new example type `Lane4_i32Example`.
- support `nightly_simd` & `dep_wide` in [base_core].
- re-export some of `core::simd` types and traits.

### num::lin
- new module: `num::lin`.
- move here `geom::linear::{matrix, vector}`.

### num::prob
- new module `num::prob`.
- move here `num::rand`.

#### num::prob::rand
- move `num::prob::rand` to [base].
- rename `Lgc16` to `Lcg16`.
- rename `xorshift_custom!` to `define_xorshift!`.
- new macro: `define_pcg!`.
- new traits: `Rand`, `RandAlloc`, `RandStd`.
- new type: `Pcg32`.

### num::quant
- move to [base]: `Cycle`, `CycleCount`, `Interval`,  `Sign`.
- update `Interval`:
  - use individual `IncompatibleBounds` error.
  - add methods: `bound`, `bound_mut`, `bound_as_ref`.
- update `Sign`:
  - make part of `quant`.
  - rename variant `None` to `Zero`.
  - add methods: `eq`, `is_negative`, `is_positive`, `is_zero`, `is_nonzero`, `invert`, `same_direction`, `combine`, `pow`, `abs`, `neg_abs`, `fold`, `fold_slice`.
- move `ValueQuant` from `code::result` to `num::quant`.

### num::symb
- new module `num::symb`.

## org
- new `org` module.

## phys
- new modules: `phys::astro`

### phys::time
- new public module: `phys::time::source`.
- new types: `TimeFake`, `TimeFakeRef`.
- remove `TimeError` alias.
- remove `time` feature gate for `NoTime`, `Timecode`, `TimeDelta`, `TimeSplit`.
- rename `TimeGranularity` to `TimeScale`.
  - add `Ratio` variant.
  - add new variant aliases: `Mins`, `Secs`.
  - add new methods: `convert[_simulated]`, `is_fixed`, `new_ratio`, `some_ratio`, `to_ratio[_simulated]`.
- update `TimeSource`:
  - rename `granularity` method to `time_source` and return `TimeSource`.
  - change `MONOTONIC` from a const generic to the `time_is_monotonic` method.
  - new method: `time_is_absolute`.
  - rename methods: `now_*` to `time_now*`.
  - remove methods: `epoch_*`.
  - fix impl for `SystemInstant`.
- update `TimeDelta`:
  - make method const: `from_js`, `<div|mul>_f<32|64>`, `[try_]from_<millis|secs>_f<32|64>`.
  - remove methods: `const_from_js`, const_try_from_millis_f64.
- update `TimeSplitMilliNanoNorm`:
  - add method `from_duration`.
  - rename `from_duration` method to `from_duration_subsec`.
- update `WeekDay`: make all methods const.
- rename `UnixTimeI64` to `TimeUnixI64`, `UnixTimeU32` to `TimeUnixU32`.
  - make their `new` method const.

## run
- new `run` root module.

### run::regime
- renme `UiService` to `RunService` and move here.
- move capabilities from `ui::back::cap` to `run::setup::cap`.
  - rename `UiCap*` to `RunCap*`.

### run::time
- new items: `RunTick`.

## sys
### sys::arch
- new `Arch` methods: `cntvct`, `cycles`, `rdcycle`, `rdtsc`, `rdtscp`.
- new internal macro `ARCH!`.

### sys::device
- new module: `sys::device`.
- move `media::midi` to `sys::device::midi`.
- move `sys::sound` to `sys::device::audio`.

#### sys::device::display
- new module: `sys::device::display::x11`.
- new types: `XDisplay`, `XError`, `XEvent`, `XWindow`.

### sys::env
- vendor `argv` as `IterArgSOsRef` struct and `Env` method `args_os_ref`.

### sys::fs
- rename `ExtPath` to `PathExt`.

### sys::hw
- new module `sys::hw`.

### sys::io
- new `IoDuplex` trait.
- refactor the `sys::io` module.
- update `Io`: add `pipe` method.
- re-export `IoPipeReader`, `IoPipeWriter`.

### sys::log
- new type `LoggerStatic`.
- new macro `slog!`.
- rename `ExtLogger` to `LoggerExt`.

### sys::mem
- new alias: `MaybeByte`.
- new types: `ArenaExample`, `ArenaHandleExample`, `ArenaMarkExample`.
- new macros: `define_arena`.
- new submodules: `alloc`, `bound`, `layout`, `view`.
- move previous submodules:
  - `align`, `pin`, `ptr` inside `bound`.
  - `alloc`, `arena`, `storage` inside `alloc`.
  - `borrow`, `slice` inside `view`.
- move to [base]:
  - macros: `cswap!`.
  - traits: `MemAligned`.
  - types: `CacheAlign`, `Mem`, `Ptr`.
- rename `ExtMem` to `MemExt`.
- update `Mem`:
  - rename method `bytes_from_bits` to `bytes_from_bits_saturating`.
  - new method: `bytes_from_bits` with a faster impl.

#### sys::mem::cell
- rename `ExtCellOption` to `CellOptionExt`.

#### sys::mem::size
- move `ByteSized` and `size_of_expr!` to [base].

#### sys::mem::slice
- new macro `slice!`.
- new types: `SliceIter`, `SliceIterMut`.
- move to [base]:
  - macros: `const_join!`.
  - types: `Slice`.
- rename:
  - `join!` to `const_join!`.
  - `ExtSlice` to `SliceExt`.
- update `Slice`:
  - rename methods:
    - `copy_from_slice` to `copy`.
    - `trim_leading_bytes` to `trim_leading`.
    - `replace_leading_bytes` to `replace_leading`.
  - add new methods:
    - `range_to_inclusive*`.
    - `chunk[_mut]`, `chunks_exact[_mut]`.
    - `clone`, `copy_into`, `copy_str_into`, `copy_utf8_into`.
    - `trim_leading_keep`, `trim_leading_min_len`, `trim_trailing`, `trim_trailing_keep`, `trim_trailing_min_len`, `trim_edges_keep`, `trim_edges_min_len_left`, `trim_edges_min_len_right`.
  - add new `eq` methods for slices of slices of primitives and string slices.

### sys::os
- repurpose module to include operating supervisors.
- new `Libc` namespace.
- new modules: `sys::os::browser`, `sys::os::fd`.

#### sys::os::browser
- move `lang::ffi::js::web` to `sys::os::browser::web`.
- move `examples::lang::js_web*` to `examples::sys::web*`.

#### sys::os::linux
- new types `LinuxClock`, `LinuxTime`, `LinuxInstant`.
- new `Linux` methods: `clock_getres`, `clock_gettime`, `exit`.
- new `Linux` syscalls: `sys_clock_getres`, `sys_clock_gettime`.
- fix `Linux`-related warnings & avoid use of `transmute`.
- rename syscalls doc constants, prefix with `_DOC_`.
- update `LinuxError`:
  - new `Other` variant.
  - impl `Error`.
- improve `LinuxTimespec`.
  - impl `Display` and `ConstInit`.
  - rename method `with` to `try_with_duration` and make fallible.
  - add corresponding method `try_to_duration`.
  - add saturating methods to convert from/to `Duration`.
  - add corresponding conversions and methods from/to `TimeDelta`.

#### sys::os::term
- new module `sys::os::term`.
- feature-gate with `term`.
- rename `AnsiColor3b` to `AnsiColor3` and `AnsiColor8b` `AnsiColor8`.
- move to [base]:
  - types: `Ansi`, `AnsiColor3`, `AnsiColor8`, `TermSize`.
- change `Ansi::print*` methods to `ansi_print*` functions.
- new type: `AnsiColor`.
- update `Ansi`:
  - reverse the order of arguments in `CURSOR_MOVE*` to be columns first.
  - add methods: `COLOR_<BG|FG>_BRIGHT`, `CURSOR_MOVE`, `DEFAULT_<BG|FG>`, `MOUSE_X10_<ENABLE|DISABLE>`, `MOUSE_<NORMAL|TRACKING|UTF8>`, `MOUSE_SGR<_PIXELS>`, `strip_codes`.
  - rename current associated const items with a `_B` suffix.
  - add duplicated items with the old name returning a string slice or a `StringNonul`.
  - update digits formatting methods to use `Digits::write_digits10`.
  - modify `CURSOR_*` methods taking `u32` to take `u16`.
  - make all escape-sequence methods *const*.
  - fix codes related to alternate screen.
- update `ansi!`:
  - add new arms `p!` and `@p!` that auto-unwrap.
  - fix macro visibility.

## text
- new struct: `TextLut`.
- move to [base]:
  - traits: `NumToStr`.
  - types: `ByteSearch`, `Digits`, `GraphemeNonul`, `GraphemeU*`, `Str`, `StringNonul`, `StringU*`, `char7`, `char8`, `char16`.

### text::char
- new macro: `ch!`.
- new fn: `scalar_as_ascii_translit`.
- new types: `CharIter`, `charu`, `charu_niche`.
- new `char7` methods: `to_byte`, `to_str`, `try_from_u8_array`, `from_u8_array_unchecked`, `read_u8_slice`, `read_u8_slice_trunc`, `write_u8_slice`, `write_str`, `to_ascii_lowercase_array`, `eq_ignore_ascii_case`.
- new `char<7|8|16>` methods: `to_charu`, `try_from_charu`.
- new `TextLut` consts: `ASCII_BASE36_OFFSET`, `DIGITS_BASE36`, `DECIMAL_PAIRS`, `POWERS10`.
- mark `char<7|8|16>` as must_use.
- impl `ConstInit` for `char*`.
- rename `AsciiChar` to `CharAscii`.
- rename `char*` methods:
  - `to_u32` to `to_scalar`.
  - `*ascii_char*` to `*char_ascii*`.
- make `text::char` module public.
- move `text::ascii` to `text::char::ascii`.
- remove previously re-exported `IterChars`.
- update `Char`:
  - change `to_ascii_fold` to convert `Æ|Œ` to `E` & `æ|œ` to `e`.
  - remove deprecated methods: `len_to_utf8`, `utf8_?bytes_len`.
  - make it a tuple struct with a single a generic parameter.
  - add methods: `decode_surrogate_pair`, `has_overlong_encoding`, `has_valid_continuation`, `is_combining`, `is_combining_common`, `is_control`, `is_control_common`, `is_fullwidth`, `is_fullwidth_common`, `is_surrogate*`, `is_utf8_boundary`, `is_valid_code`, `to_char`, `to_char_lenient`, `to_char_unchecked`, `len_utf8_match`, `len_utf8_match_naive`.
  - rename methods:
    - `is_7bit` to `is_ascii`.
    - `is_valid` to `is_valid_scalar`.
    - `to_ascii_str` to `as_ascii`.
    - `to_ascii_str_unchecked` to `as_ascii_unchecked`.
    - `to_code*` to `to_scalar*`.
    - `utf8_len` to `len_utf8_unchecked`.
    - `utf8_len_checked` to `len_utf8`.
  - remove `utf8_bytes_` prefix from `Char<&[u8]>` methods.
  - add private consts: `CONT_MASK` `UTF8_CHAR_LEN`.
  - remove `code_` prefix from `Char<u32>` methods.
  - rename method `byte_len` to `len_bytes`.
  - modify all methods to take `self`.
  - return lengths as usize.
- update `UnicodeScalar`:
  - new methods: `as_ascii_translit`, `is_combining`, `is_combining_common`, `is_control`, `is_control_common`, `is_fullwidth`, `is_fullwidth_common`, `to_char`, `to_scalar`.
  - rename method `byte_len` to `len_bytes`.
  - reorder methods.

#### text::char::ascii
- rename `ASCII_TABLE` to `LUT_ASCII_CHARS` and make it a public *const*.
- rename `Ascii` to `Digits`.
- update `Digits`:
  - new const: `MAX_DIGITS_16`.
  - new methods: `count_digits16`, `digit_at_index10[_checked]`, `digit_at_index16[_checked]`, `digit_value_at_index10[_checked]`, `digit_value_at_index16[_checked]`, `digits16`, `write_digits10`, `write_digits10_fast`, `write_digits10_omit0`, `write_digits16`, `write_digits16_omit0`.
  - new private method: `digit_at_power16`.
  - rename const: `MAX_DIGITS` to `MAX_DIGITS_10` and make them of type `u8`.
  - rename methods:
    - `calc_digit` to `digit_at_power10` and make private.
    - `count_digits` to `count_digits10`.
    - `digits_*` to `digits10_*`.
    - `digits` to `digits10`.

### text::error
- re-export std's `FromUtf8Error`.

### text::fmt
- new macro: `fmtcat`.
- new trait: `DebugExt`.
- new types: `FmtNum`, `FmtNumConf`, `FmtNumGroup`, `FmtNumShape`, `FmtNumSign`, `FmtWriter`.
- re-export `FromFn` as `FmtFromFn`.
- move to [base]:
  - macros: `format_buf!`.
- remove vendored `numtoa` crate, `NumToStr` trait replaced with `Digits` struct.
- add method `Fmt::from_fn`.

### text::grapheme
- new types: `GraphemeKind`, `GraphemeScanner`.
- feature-bound all grapheme-related items.
- vendor `grapheme_machine` as items: `GraphemeBoundary`, `GraphemeMachine`, `GraphemePropCb`, `GraphemePropInCb`, `GraphemeProps`.
- impl `Grapheme` for scalar types.
- update the `Grapheme` trait:
  - add new methods: `grapheme_chars`, `grapheme_is_kind`, `grapheme_kind`, `grapheme_len_bytes`, `grapheme_len_chars`, `grapheme_len_utf8`.
- update `Grapheme<Nonul|U*>`:
  - remove methods: `to_cstring`.
  - make `new` method panic.
  - add new methods: `eq`, `<as|into>_string_<nonul|u8>`, `from_charu[_unchecked]`, `from_str`, `new_checked`.
  - make methods unsafe: `as_bytes_mut`, `as_str_mut`.
  - implement `PartialEq` and `Hash` manually.
  - implement `PartialEq` between string and grapheme types.
  - make all methods *const*.

### text::layout
- new module `text::layout`.
- new types: `TextCohesion`, `TextCursor`, `TextFit`,  `TextIndex`, `TextLayout`, `TextLayoutStep`, `TextSpan`, `TextSymbol`, `TextUnit`.

### text::str
- remove methods: `to_cstring`, from `String*`.
- make `chars` methods *const* when possible.
- add more impls of `PartialEq` against string slices.
- update `Str`:
  - add methods for returning substrings in compile time: `range*` `take*`, `*split*`.
  - remove method `from_boxed_utf8_unchecked`.
- common updates for `StringNonul` and `StringU`:
  - new methods: `eq`, `from_charu`, `from_charu_unchecked`, `from_str`, `from_str_truncate`, `from_str_unchecked`, `new_checked`.
  - impl `AsRef<&str>`, `Deref`, `Extend`, `FmtWrite`, `FromIterator`.
  - make methods unsafe: `as_bytes_mut`, `as_str_mut`.
  - make **all** methods *const*.
  - make `new` method panic.
  - rename methods `from_bytes*` to `from_array*`.
- update `StringNonul`:
  - new methods: `chars`, `char_count`.
  - rename methods `from_byte_array*` to `from_array*`.
  - impl `PartialEq`.
- update `StringU*`:
  - new methods: `pop_unchecked`, `push_charu`, `sanitize`.
  - modify methods:
  - `as_mut_str`: make safe.
  - `push_str`, make const, improve efficiency, update docs & examples.
  - `try_push_str*`, make const, return `Result<usize, usize>`, update docs & examples.
  - remove `AsMut` & `DerefMut` impls.
  - fix `TryFrom<&str>` impl.
  - impl `PartialEq`.
  - improve docs.
- add new method `repeat_into_slice` to `Str` & `StrExt`.
- improve method `repeat_into` for `Str` & `StrExt`.
- improve method `new_counter` for `Str`, `StrExt` & `StringExt`.

## ui
- remove modules: `ui::back`, `ui::front`.
- new modules: `ui::intent`, `ui::view`.

### ui::event
- new types: `DeviceId`, `Event`, `EventKind`, `EventQueue`, `EventTag`, `EventTarget`, `EventTimestampMode`, `EventWindow`, `KeyDead`, `WindowId`.
- change `EventPointer.pressure` field to be `f32bits_niche`.
- rename `time_stamp` fields to `timestamp`.
- derive `Eq` & `Hash` for all event types.
- implement `ConstInit` for all types.
- update Event:
  - new fields `count`, `processed`, `target`.
  - new methods: `mark_processed`, `mark_count`, `clear_count`, `finalize`, `count`, `tag`.
- update `Key` & `KeyFfi`:
  - rename `Period` variant to `Dot`.
  - add new `Dead` variant.
- update `KeyState`: add variant `Repeat`.
- update `EventTimestamp`:
  - manually impl `Debug` and `DebugExt`.
  - remove all inner unsafe.
  - make it support timestamps of 0 ms.
  - change inner representation to `f32bits_niche`.
  - add methods: `as_millis_f32_to_u32`, `as_millis_u32`, `from_millis_u32_as_f32`.
  - remove methods: `try_from_js`, `try_from_millis_f32`,  `try_from_millis_u32`, `try_from_secs_f32`.
- change `EventKeyFfi.timestamp` field to be `f32bits`.
- update `EventWindow`:
  - fix `Moved` variant to use `i32`.
  - new methods `is_<geometry|resize|move|focus|close|redraw|visibility|pointer_crossing|text_input|stream_signal>`, `<resize|move>_coords`.
  - new variants: `Entered`, `Left`, `Minimized`, `Maximized`, `Restored`, `FullscreenEntered`, `FullscreenExited`.

#### ui::event::key
- update `KeyPad`, add variant `Comma`.
- update `KeyMod`:
  - rename variant `IsoLevel3Shift` to `AltGr`.
  - remove variants: `LeftMeta`, `RightMeta`, `LeftHyper`, `RightHyper`.
- update `KeyMods`:
  - rename `ctrl` in methods to  `control`.
  - rename method `has_meta` to `has_super`.
  - add bits and methods for `IsoLevel5Shift`.
  - add getter and setter methods: `set_*`, `unset_*`.
  - remove old obsolete variants.
- remove `KeyAlpha`.
- update `Key` & `KeyFfi`:
  - rename `F(u8)` variant to `Fn(u8)`.
  - integrate `KeyAlpha`'s variants.
  - add new punctuation variants.
  - add new `Scancode(u16)` variant.

## vita
- new `vita` module.

## work
### work::future
- rename:
  - `ExtFuture` to `FutureExt`.
  - `ExtProcess` to `ProcessExt`.
    - `ProcessExt::id` to `self_pid`.

### work::process
- new macro: `cmd!`.
- new trait: `OutputExt`.
- new types: `CommandFlow`, `ExitStatusError`.
- rename re-exported types back by removing the `Process` prefix, except for `Child*`→`Process*` renames and `ProcessTermination`.

### work::sync
- move `portable-atomic-util` dependent re-exports to [base_alloc]: `Arc`, `ArkWeak`.

## yard
- new internal root module `yard`.
- new workspace-internal macro `_devela_policy!`.
- move here most private macros from `code::util`.

[0.25.0]: https://github.com/andamira/devela/releases/tag/v0.25.0

