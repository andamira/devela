This is derived work from the
[`grapheme_machine`](https://crates.io/crates/grapheme_machine/0.2.0) crate,
including the following modifications:

- made all methods *const*.
- make all unsafe optional.
- remove all dependencies.
- replace `u8char` with own type `charu`.
- add higher-level type `GraphemeScanner`.
- rename types:
  - `ClusterAction` to `GraphemeBoundary`.
  - `CharProperties` to `GraphemeProps`.
  - `GCBProperty` to `GraphemePropCb`.
  - `InCBProperty` to `GraphemePropInCb`.
- replace the machine state enum with independent tracks for regional indicators,
  emoji sequences and Indic conjuncts, fixing regional indicator pairs after them.
- update the rules and property tables from Unicode 16.0.0 to 18.0.0,
  where GB9c no longer needs a consonant before the linker.
- generate the property trie and the conformance cases with [`tools/gen_grapheme.rs`],
  a recreation of the lost original generator.
- add const `GraphemeMachine::UNICODE_VERSION`.
- rename acronyms in identifiers to CamelCase.
- add const equality comparison for all items.
- derive additional utility traits.
- update docs & comments.
- misc. refactors.

[`tools/gen_grapheme.rs`]: https://github.com/andamira/devela/blob/main/tools/gen_grapheme.rs
