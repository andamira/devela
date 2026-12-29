# devela_sentry

Downstream validation of **devela**'s public API, behavior, portability, and generated code.

`devela_sentry` exercises devela from outside the repository's main Cargo workspace,
so it can validate assumptions that cannot be tested faithfully from inside the main crate.

It defines its own small workspace for validation and probe packages
and is not intended for publication.


## Structure

- `src/` and `tests/` validate public API and behavioral contracts as an external consumer.
- `examples/` contain manually runnable downstream cases and compiler diagnostics.
- `probes/` contain focused compiler, target, layout, and code-generation experiments.

Probe packages represent shared compilation environments
rather than individual experiments. A package may contain multiple
modules or binaries with the same dependency and feature requirements.

Current probe environments:

- `probes/arch` — architecture-specific instruction experiments.
- `probes/boot` — public paths and macros without any domain modules.
- `probes/linux` — Linux syscall ABI, wrappers, and pseudoterminals.
- `probes/log` — cross-platform diagnostic-output portability.
- `probes/num` — numeric code-generation experiments.


## Checking boot in isolation

From `crates/sentry`, run the boot probe on its own so other packages
cannot enable additional devela features through Cargo feature unification.

```sh
cargo test -p sentry-boot
```

## Inspecting probes

Run the shared inspector from a probe package:

```sh
cd probes/num

../inspect.sh host
../inspect.sh avr
../inspect.sh host avr
../inspect.sh mcu
../inspect.sh all
```

The inspector accepts individual targets and target groups,
and can inspect either a library or a binary target. See:

```sh
../inspect.sh --help
```

Generated assembly is written under `probes/out/`;
Cargo build artifacts are kept under `probes/target/`.
Both are ignored by Git.

Individual probe environments may add specialized reports
without duplicating the compilation machinery. For example:

```sh
cd probes/arch
./check-asm.sh avr
./check-asm.sh mcu
```

The generic inspector owns compilation and generated artifacts;
probe-local tools interpret those artifacts for a particular experiment.


## Linux syscalls

`probes/linux` checks devela's raw syscall entry (`Linux::syscall0..6`)
on every architecture devela supports for Linux, by running it.

```sh
cd probes/linux

./run.sh              # every Linux target
./run.sh linux64      # x86_64, aarch64, riscv64
./run.sh a32l t32l    # arm, in ARM and in Thumb mode
./check-asm.sh linux  # generated code for each arity
```

The `syscalls` binary is freestanding: no libc and no startup files, linked
statically by `rust-lld`. A target only needs its rustup component, plus
`qemu-user` to run anything the host can't run itself:

```sh
rustup target add i686-unknown-linux-gnu armv7-unknown-linux-gnueabihf \
  thumbv7neon-unknown-linux-gnueabihf aarch64-unknown-linux-gnu \
  riscv64gc-unknown-linux-gnu riscv32imac-unknown-none-elf
sudo apt install qemu-user    # or your distribution's equivalent
```

The pseudoterminal checks need `/dev/ptmx`, `/dev/pts`, and `/bin/sh`.
They run a child process and feed its output through `TermOutputParser`
into a `TermScreen`.

Targets missing a component or an emulator are skipped and listed as such.

Each check calls a syscall whose kernel implementation validates the argument
under test, once with a valid value that must succeed and once with an invalid
value that must fail with a known errno. Passing both proves that the argument
reaches the kernel in the right register for that arity. Another check keeps
values live across syscalls, to catch registers overwritten without being
declared. See `probes/linux/src/suite.rs`.

`probes/linux/src/wrappers.rs` checks the `Linux::sys_*` wrappers the same way.
Known issues are listed at its top, each as a `cfg!` of the targets it affects:
there a failing check reports `xfail` and doesn't fail the run, and a passing one
reports `XPASS`, meaning the issue may be fixed and its targets can be removed.
