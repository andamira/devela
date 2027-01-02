
Expansion is the part of compilation where macros run. Knowing how it proceeds
explains many errors that otherwise look unrelated, about what is visible,
what has run already, and where a name comes from.

## Expansion

It is tempting to imagine compilation as:
```text
source → expand every macro → compile the result
```

but Rust's expansion process is more intertwined than that.

A more useful approximation is:
```text
                           ┌─────────────────────────────┐
                           │                             │
source                     ▼                             │
  │                     resolve                          │
  ▼                 macros & imports                     │
parse                      │                             │
  │                        ▼                             │
  │                 choose an invocation                 │
  │                        │                             │
  │            ┌───────────┴────────────┐                │
  │            ▼                        ▼                │
  │      declarative macro       procedural macro        │
  │       match + expand         run TokenStream fn      │
  │            │                        │                │
  │            └───────────┬────────────┘                │
  │                        ▼                             │
  │                integrate new syntax ─────────────────┘
  │
  ▼
fully expanded crate
  │
  ▼
later resolution, type checking, MIR, code generation, …
```

The central part is a loop. Expansion can reveal new macro invocations,
imports, modules and other syntax, so the compiler repeatedly resolves what it can,
expands it, incorporates the result, and continues until the crate is fully expanded.

Name resolution therefore happens partly *during* expansion. The compiler does
not first discover the final meaning of every name and only then expand every macro;
each process supplies information needed by the other.

This is one reason macro problems can sometimes feel temporal: a definition may
exist in the crate that will eventually be produced, while still not being
available at the point where another expansion needs to resolve it.

## Outer and inner expansion

Nested syntax brings another useful distinction.

Given something shaped like:
```rust
outer!(inner!())
```

it should not generally be read as an ordinary function call
where `inner!` must finish before `outer!` begins.

Macro arguments are token trees. An outer macro can receive the tokens
representing `inner!()` and decide whether to reproduce, discard, rearrange or
otherwise transform them. The nested invocation may only become an invocation
for the compiler to expand after the outer expansion has emitted it again.

Some compiler built-ins perform eager expansion,
but this is the exception rather than the basic model.

Attributes and derives add their own ordering rules as well. An attribute
macro may transform an item before macros contained within that item's syntax
have expanded, and macros appearing inside attribute values have a defined
relationship to the other attributes on the item.

The useful rule is therefore not "macros expand from the inside out" or
"macros expand from the outside in". Expansion is contextual, iterative,
and interleaved with the name resolution needed to keep it moving.

## Phase boundaries

Several different activities are casually called "compile-time",
but keeping them separate makes macro behavior easier to reason about.

Cargo build scripts run before compilation of the crate they configure.
They can emit configuration flags and environment values, generate files,
inspect the build environment, and influence the compilation that follows.
They are code generation around the compilation process,
not macro expansion within the crate.

A procedural-macro crate is itself compiled before a crate that uses it.
The compiler can then invoke those compiled procedural macros
while expanding the dependent crate.

Declarative macros, procedural-macro invocations, built-in macros and the
syntax they generate all participate in the expansion of that crate.

So there are at least three related but distinct moments:
```text
Cargo/build preparation
        ↓
proc-macro dependencies available
        ↓
crate parsing ↔ resolution ↔ macro expansion
        ↓
later compilation
```

Confusing these boundaries can lead to assumptions
about what information or syntax should already exist at a particular point.

## Resolution and bootstrap macros

Because macro expansion and macro resolution depend on one another, an
indirectly introduced macro is not always interchangeable with a definition
that is directly available from the beginning.

This matters particularly for infrastructure used by other macro machinery
or by attributes involved early in compilation. devela therefore keeps a few
bootstrap facilities directly available rather than relying on the module
machinery that those facilities themselves help construct.

This can otherwise lead to errors such as "resolution is stuck":
the compiler knows that further expansion might eventually reveal a candidate,
but cannot make enough progress to establish what the current invocation means.

When a macro participates in bootstrapping another part of the macro or module system,
its *time of availability* can be as important as its final path in the expanded crate.

## Hygiene

Expansion also carries information about where tokens came from.

This is broadly known as *macro hygiene*. It determines, among other things,
which identifiers refer to names at the macro definition site and which refer
to names at the invocation site.

Declarative and procedural macros have different hygiene behavior and
different escape hatches. Declarative macros have special facilities such as
`$crate` for referring back to the crate that defined them. Procedural macros
operate on tokens and spans and currently require more deliberate care around
generated names and paths.

Hygiene explains several macro limitations that otherwise look unrelated.
