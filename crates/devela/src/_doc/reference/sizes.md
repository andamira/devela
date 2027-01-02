# Type sizes

Many types show their size in their documentation:

> 📦 `size_of::<Duration>()`\
> &emsp;`16 bytes / 128 bits` 64-bit (align 8) · 32-bit (align 8)\
> &emsp;`12 bytes /  96 bits` 32-bit (align 4) · 16-bit (align 1 or 2)

The size is the bytes a value occupies directly, without what it points to,
like the contents of a `Box`, `Vec`, or `String`.
A badge for `Option<T>` says whether it has the same size as `T`.
[`test_size_of!`][crate::test_size_of] checks both, in a hidden doctest.

## Platforms

A size depends on the pointer width, and sometimes on how `u64` is aligned.
These are the platforms the sizes are checked on:

| Pointer width | `u64` alignment | Key    | Platforms                           |
|---------------|-----------------|--------|-------------------------------------|
| 64-bit        | 8               | `64`   | x86_64 Linux and Windows, aarch64 macOS |
| 32-bit        | 8               | `32`   | armv7 Linux, wasm32, i686 Windows   |
| 32-bit        | 4               | `32a4` | i686 Linux                          |
| 16-bit        | 1               | `16a1` | AVR                                 |
| 16-bit        | 2               | `16a2` | MSP430                              |

Other platforms aren't checked. Their sizes likely match the row with the same
pointer width and `u64` alignment, but that's no guarantee:
the alignment of other types, like `u128`, and of caches can differ too.

## Checks

The doctests check the host. The other platforms are checked at compile time
with `tools/check.rs --sizes`.

Rust doesn't guarantee the layout of most types, so a size can change with
the compiler. They're recorded facts, not promises.
