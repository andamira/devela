
Procedural macros are functions that receive a token stream and return another one,
which the compiler then treats as code written at the place of the invocation.

They take three forms: function-like (`name!()`), attribute (`#[name]`),
and derive (`#[derive(Name)]`).

Rust requires them to live in a `proc-macro` crate, which can export nothing else.
devela's is `devela_macros`, and devela re-exports its macros,
so depending on devela is enough to use them.

## What devela has

- Conditional compilation, with [predicates][crate::_doc::practice::macros::procedural::conditional]:
  [`cif!`][crate::cif], [`#[compile]`][crate::compile],
  [`#[compile_attr]`][crate::compile_attr].
- Identifiers:
  [`paste!`][crate::paste], [`ident_total!`][crate::ident_total],
  [`ident_unique!`][crate::ident_unique],
  [`ident_total_unique!`][crate::ident_total_unique].
- Adapters for declarative macros:
  [`#[macro_apply]`][crate::macro_apply], [`#[macro_derive]`][crate::macro_derive],
  [`#[macro_derive_with]`][crate::macro_derive_with].
- Code synthesis:
  [`coalesce!`][crate::coalesce], [`enumint!`][crate::enumint],
  [`field_of!`][crate::field_of], [`mods_in!`][crate::mods_in],
  [`repeat!`][crate::repeat].

## Working together with devela

A procedural macro can do what ordinary code can't while compiling, like reading
files or running programs, but its crate can't define the types for the results.
devela splits such a feature in two, as [`build_info!`][crate::build_info] does:

1. A hidden procedural macro does the work and emits only literals,
   in plain tuples and options.
2. A declarative macro in devela is the public entry point. It passes those
   literals to a constructor of a type defined in devela.

Neither half has to name the items of the other crate. What joins them is the shape
of the emitted values, and these rules keep the two from drifting apart:

- The constructor's parameter types state the shape,
  so a mismatch fails to compile where the macro is called.
- A test in devela calls the public macro, so that it fails there first.
- devela depends on the exact same version of `devela_macros`.
- Anything the caller's crate can evaluate, like `env!("CARGO_PKG_VERSION")`,
  stays in the declarative half.

## Writing the emitted code

Emitted code is compiled in the caller's crate, which may have renamed or shadowed
any name. Refer to the standard library through full paths, like
`::core::option::Option`.

Cargo doesn't know what a procedural macro read. An emitted `include_bytes!`
or `option_env!` makes it recompile the caller when that file or variable changes.
