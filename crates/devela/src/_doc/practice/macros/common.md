
Macros sit at one of Rust's more interesting boundaries:
code can help shape the code that the compiler will later understand.

They operate during compilation, transforming Rust syntax into more Rust syntax.
This makes them useful for much more than textual shorthand: a macro can describe
families of items, encode small domain-specific grammars, adapt one syntactic form
into another, or generate a structure specialized to the needs of its caller.

For macros that a library can define, Rust provides two main families:
[declarative macros][crate::_doc::practice::macros::declarative] and
[procedural macros][crate::_doc::practice::macros::procedural].

Declarative macros, defined with `macro_rules!`, describe transformations by
matching token patterns and transcribing their captures. They are especially well
suited to finite, structural grammars where the possible forms are known in advance.

Procedural macros are Rust functions that receive and produce token streams.
They can inspect and construct syntax more freely, and may appear as
function-like macros, attributes, or derives.

Compiler-provided built-in macros form another practical category at the call site.
They participate in expansion too, but are not defined by crates
through either of the mechanisms above.

## Choosing the mechanism

devela generally prefers the smallest mechanism
that can express the transformation clearly.

A declarative macro is usually preferred when the transformation can be stated
as a grammar over known Rust syntax. Generator macros such as `arena!`, `pool!`,
or `mods_out!` can therefore expose a small semantic language
and materialize a much larger user-shaped implementation.

A procedural macro becomes useful when the transformation needs capabilities
that `macro_rules!` cannot directly express. [`paste!`][crate::paste], for
example, can construct new identifiers. [`mods_in!`][crate::mods_in] is
procedural because `mod_ name;` must become a path attribute containing a newly
constructed string literal such as `#[path = "name/_.rs"]`.

The two forms can also complement each other. [`macro_apply`][crate::macro_apply]
is a thin procedural adapter that lets an ordinary declarative macro operate in
attribute position. In such cases the procedural layer opens a syntactic door,
while the declarative macro can continue to own the transformation itself.

The choice is therefore less about which kind of macro is "more powerful" and
more about where the required transformation naturally lives.

When a macro misbehaves, the reason is often in
[how expansion proceeds][crate::_doc::practice::macros::expansion].

## Language evolution

Some macro techniques work around limitations of Rust's current macro system.

Rust continues to evolve macro hygiene, the positions in which procedural attributes
may operate, declarative metavariable capabilities, identifier construction,
and related parts of expansion and name resolution.
