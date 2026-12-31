# devela changelog

[0.31.0-wip] unreleased
=======================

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
