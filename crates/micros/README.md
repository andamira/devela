# devela_micros

Microcontrollers, boards, and microcomputers for devela.

Use devela to write programs for the hardware or to emulate it.
For the ZX Spectrum 48K, you can do both.

## Structure

- `board`: fixed board configurations and onboard hardware.
- `computer`: microcomputer systems and machine-specific hardware.
- `device`: independently addressable components and reusable drivers.
- `mcu`: microcontrollers and their integrated hardware foundations.
- `processor`: processor families and instruction-level facilities.

## Computer examples

- `ProcessorMos6502` + `ComputerAtari800XL`: Atari DOS `.xex` example
  with Rust-MOS and LLVM-MOS SDK at
  [`examples/computer/atari/atari800xl`](examples/computer/atari/atari800xl/).
- `ProcessorZ80` + `ComputerSpectrum48`: [bare-metal Spectrum examples](examples/computer/sinclair/spectrum48/).

## Binaries

The [Spectrum emulator](src/bin/spectrum/README.md) boots a 48K ROM,
loads TAP files, and plays sound. Run it in a Linux terminal
(`devela-spectrum-tui`) or an X11 window (`devela-spectrum-x11`).
A third frontend uses [Crossterm](../extend/README.md#zx-spectrum-emulator).

## Documentation

- [API documentation][api]: browse the library by module.
- [WIP documentation][wip]: current development API.

[api]: https://docs.rs/devela_micros/latest/devela_micros/
[wip]: https://andamira.github.io/devela_micros/wip/devela_micros/
