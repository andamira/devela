# devela changelog

[0.32.0-wip] unreleased
=======================

> …

```
```

## Highlights

- …

------------------------------------------------------------------------------

# Repository

## dependencies
- bump sdl3 to `0.24`.

## tools
- `check.rs --sizes`: add the i686 Linux, AVR and MSP430 targets.
- `check.rs --sizes`: also check the example types, with `_docs_examples`.

## programs
- add `progs/devela`, the start of the `devela` binary (package `devela_tool`),
  showing which goals declared in `.devela.toml` are ready, and the needs they miss,
  and with `msrv`, which toolchains are recent enough.


---

# devela

## Crate


## Modules

### code
- add `build_info!`, gathering `BuildInfo`, `BuildCommit` and `BuildStamp`.
- add `VersionFull::cmp_precedence`, comparing by Semantic Versioning precedence.
- add strict parsing: `Version::parse`, `VersionFull::parse`, `VersionParseError[Kind]`.
- add `VersionSpelled`, for versions as projects write them, and `VersionSuffix`.
- add `VersionReq`, `VersionComparator[s]` and `VersionOp`, for version requirements.
- change `test_size_of!`: check size and alignment per platform, with a new syntax,
  and remove its `check_into`, `line_into`, `probe`, batch and named test modes.
- name the platforms of each documented size in a tooltip, and add a reference page.
- fix the `Sha512` example size claim on 32-bit ARM.
- fix the `TomlError` size claim on 16-bit, and add it to the other TOML types.
- add size claims to re-exported Rust types, like `Duration`, `String` and `NonZero*`.
- change `define_error!`: `+test_size_of(..)` now takes `test_size_of!` syntax, without the name.

### geom
- add `Bezier`, with `BezierQuad` and `BezierCubic`.
- add `AffineMap` and `AffineMap2`.
- add `PathCommand` and `PathSink`.

### lang
- add the `toml` feature, with `TomlEvents`, reading TOML 1.1 as events,
  with decoding of its keys and strings, skipping of values,
  `TomlEvents::validate`, which also rejects what's defined twice,
  `TomlWriter`, writing documents into an `IoWrite` or a byte slice,
  and `TomlEvents::find` with `TomlWriter::replace`, to change a value
  keeping the comments and layout.

### media
- add `Rgb8::mix`.
- add `RasterBuf::raster_paint_elements`.
- add `RasterPathFill` and `RasterPathIter`, an anti-aliased filled path.
- add the `otf` feature, reading the characters, outlines and metrics
  of TrueType and OpenType fonts, with `glyf` or `CFF ` outlines.
- add `Otf`, `OtfCollection`, `OtfOutline`, `OtfOutlineKind`, `OtfTag`, `OtfError`
  and `FontGlyphId`.

### text
- add `TextLineColumn`, the line and column of a byte position.

---

# devela_extend

## Crate


## Modules


---

# devela_micros

## Crate


## Modules

### computer
- the Spectrum emulator reads its settings from `devela-spectrum/config.toml`,
  with the new `--config`, `--no-config` and `Spectrum48Frontend::TABLE`.


---

# devela_sentry

## Crate


[0.32.0]: https://github.com/andamira/devela/releases/tag/v0.32.0
