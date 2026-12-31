This page tracks unstable Rust features relevant to devela and the `nightly_*`
configuration flags used to enable them before stabilization.

Stable Rust remains the baseline. Nightly support is opt-in and is used to try
upcoming language and library facilities early, and to ease their adoption
once they become stable.

Entries are grouped by expected stable release when one is known.

---

Legend:
- ` ` = not enabled / can't be enabled
- `i` = not enabled (incomplete_features).
- `c` = enabled by non-specific cfg flag (`nightly_stable_[1_XX|later]`)
- `a` = enabled by non-specific cfg flag (and depends on `alloc`)
- `s` = enabled by non-specific cfg flag (and depends on `std`)
- `F` = enabled by some specific cfg flag, shown afterwards.
- `A` = enabled by some cfg target_arch, shown afterwards.
- `D` = disabled, feature previously enabled as `F`
- `✓` = enabled already

Usage example:
```sh
RUSTFLAGS="--cfg nightly_coro --cfg nightly_stable_later" cargo +nightly b
```

See also
- <https://github.com/rust-lang/rust/blob/main/RELEASES.md>
- <https://doc.rust-lang.org/nightly/unstable-book/the-unstable-book.html>
- <https://github.com/rust-lang/rust/blob/master/library/core/src/lib.rs>
- <https://github.com/rust-lang/rust/blob/master/library/alloc/src/lib.rs>
- <https://github.com/rust-lang/rust/blob/master/library/std/src/lib.rs>


# 1.101 is stable since [2026-12-24](https://releases.rs/docs/1.101.0/) `nightly_stable_1_101`
> - <https://github.com/rust-lang/rust/milestone/151>
> - <https://blog.rust-lang.org/2026/12/24/Rust-1.101.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.101.0>

- 1.101: ` `[align(8) for RawWakerVTable](https://github.com/rust-lang/rust/pull/158186)
- 1.101: `c`[debug_closure_helpers](https://github.com/rust-lang/rust/pull/146099)
- 1.101: `c`[exclusive_wrapper](https://github.com/rust-lang/rust/pull/163366)
- 1.101: `c`[funnel_shifts](https://github.com/rust-lang/rust/pull/161015)
- 1.101: `c`[optimize_attribute](https://github.com/rust-lang/rust/pull/157273)
- 1.101: `c`[ptr_cast_slice](https://github.com/rust-lang/rust/pull/162927)
- 1.101: `c`[slice_split_once](https://github.com/rust-lang/rust/pull/164641)
- 1.101: `a`[string_into_chars](https://github.com/rust-lang/rust/pull/163816)
- 1.101: ` `[update LLVM to 22](https://github.com/rust-lang/rust/pull/163572)
- 1.101: `a`[vec_try_remove](https://github.com/rust-lang/rust/pull/163459)
- 1.101: ` `[-Zembed-metadata](https://github.com/rust-lang/rust/pull/163436)


# 1.102 will be stable on [2027-02-04](https://releases.rs/docs/1.102.0/) `nightly_stable_1_102`
> - <https://github.com/rust-lang/rust/milestone/153>
<!-- > - <https://blog.rust-lang.org/2027/02/04/Rust-1.102.0> -->
<!-- > - <https://github.com/rust-lang/rust/releases/tag/1.102.0> -->

- 1.102: `c`[alignment_type](https://github.com/rust-lang/rust/pull/153261)
- 1.102: `c`[case_ignorable, cased, titlecase](https://github.com/rust-lang/rust/pull/165434)
- 1.102: ` `[const generic transmute min support](https://github.com/rust-lang/rust/pull/166064)
- 1.102: ` `[Drop array elements in order after a partial move](https://github.com/rust-lang/rust/pull/165037)
- 1.102: `c`[float_bits_const](https://github.com/rust-lang/rust/pull/166421)
- 1.102: `c`[int_from_ascii](https://github.com/rust-lang/rust/pull/163696)
- 1.102: ` `[Lower `#[no_mangle]` to `#[symbol_name]`/`#[link_name]`](https://github.com/rust-lang/rust/pull/159374)
- 1.102: `c`[nonzero_ops](https://github.com/rust-lang/rust/pull/164485)
- 1.102: ` `[riscv +relax](https://github.com/rust-lang/rust/pull/164378)
- 1.102: ` `[rustdoc:remap-path-scope](https://github.com/rust-lang/rust/pull/163895)
- 1.102: `c`[unwrap_infallible](https://github.com/rust-lang/rust/pull/161712) (reverted on 1.101)
- 1.102: ` `[-Znext-solver=globally](https://github.com/rust-lang/rust/pull/164209)


# 1.103 will be stable on [2027-03-18](https://releases.rs/docs/1.103.0/) `nightly_stable_1_103`
> - <https://github.com/rust-lang/rust/milestone/156>
<!-- > - <https://blog.rust-lang.org/2027/03/18/Rust-1.103.0> -->
<!-- > - <https://github.com/rust-lang/rust/releases/tag/1.103.0> -->

- 1.103: `a`[box_new_uninit_zeroed_in](https://github.com/rust-lang/rust/pull/166148) allocator_ext


# … will be stable later ([`nightly_stable_later`](https://releases.rs/#ongoing-stabilization-prs))

- 1.??: `F`[doc_cfg](https://github.com/rust-lang/rust/pull/150055)
        = `nightly_doc` flag
- 1.??: `a`[allocator_ext](https://github.com/rust-lang/rust/issues/163177) from:allocator_api
- 1.??: `a`[arc_is_unique](https://github.com/rust-lang/rust/issues/138938) (reverted on 1.101)
- 1.??: ` `[attributes on closure & method call expr](https://github.com/rust-lang/rust/pull/159581)
- 1.??: `c`[abort_immediate](https://github.com/rust-lang/rust/pull/160766)
- 1.??: `c`[bool_to_result](https://github.com/rust-lang/rust/issues/142748)
- 1.??: `a`[box_pin_in](https://github.com/rust-lang/rust/pull/166218) allocator_ext
- 1.??: `c`[breakpoint](https://github.com/rust-lang/rust/pull/142325)
- 1.??: `c`[cfg_version](https://github.com/rust-lang/rust/pull/141766)
- 1.??: `c`[char_case](https://github.com/rust-lang/rust/pull/166360)
- 1.??: `c`[const_char_classify](https://github.com/rust-lang/rust/pull/138129)
        `c` `const_sockaddr_setters`
- 1.??: `c`[core_io](https://github.com/rust-lang/rust/pull/160951) NOTE core_io_fundamentals
- 1.??: `c`[cstr_display](https://github.com/rust-lang/rust/pull/163711)
- 1.??: `c`[derive_coerce_pointee](https://github.com/rust-lang/rust/pull/133820)
- 1.??: ` `[diagnostic::on_unknown](https://github.com/rust-lang/rust/pull/163636)
- 1.??: `c`[disjoint_bitor](https://github.com/rust-lang/rust/pull/165009)
- 1.??: `c`[duration_millis_float](https://github.com/rust-lang/rust/pull/165566)
- 1.??: `s`[exitcode_exit_method](https://github.com/rust-lang/rust/issues/161908)
- 1.??: `s`[feature_detection_boolean_syntax](https://github.com/rust-lang/rust/issues/164651)
- 1.??: ` `[flags for doctest cross compilation](https://github.com/rust-lang/rust/pull/137096)
- 1.??: `c`[fn_align](https://github.com/rust-lang/rust/pull/140261)
- 1.??: `c`[frontmatter](https://github.com/rust-lang/rust/pull/148051)
- 1.??: `s`[gethostname](https://github.com/rust-lang/rust/pull/168130)
- 1.??: `c`[impl_trait_in_assoc_type](https://github.com/rust-lang/rust/pull/120700)
- 1.??: `c`[integer_sign_cast](https://github.com/rust-lang/rust/pull/137026)
- 1.??: `c`[isqrt](https://github.com/rust-lang/rust/pull/131391)
- 1.??: `c`[iter_advance_by](https://github.com/rust-lang/rust/pull/163328)
- 1.??: `c`[likely_unlikely](https://github.com/rust-lang/rust/issues/151619)
- 1.??: `c`[macro_metavar_expr](https://github.com/rust-lang/rust/pull/122808) closed
  - [decide about macro_metavar_expr](https://github.com/rust-lang/rust/issues/137581)
  - [RFC Named macro capture groups](https://github.com/rust-lang/rfcs/pull/3649) <
- 1.??: `c`[macro_metavar_expr_concat](https://github.com/rust-lang/rust/issues/124225)
- 1.??: ` `[Mergeable rustdoc cross-crate info](https://github.com/rust-lang/rust/pull/152902)
- 1.??: `c`[more_qualified_paths](https://github.com/rust-lang/rust/pull/141922)
- 1.??: `a`[new_zeroed_alloc](https://github.com/rust-lang/rust/issues/129396)
- 1.??: `c`[offset_of_enum](https://github.com/rust-lang/rust/issues/143954)
- 1.??: `c`[offset_of_slice](https://github.com/rust-lang/rust/pull/139673)
- 1.??: `c`[once_cell_get_mut](https://github.com/rust-lang/rust/pull/167851)
- 1.??: `s`[once_wait](https://github.com/rust-lang/rust/pull/136360)
- 1.??: `s`[path_is_empty](https://github.com/rust-lang/rust/pull/157065)
- 1.??: `c`[proc_macro_diagnostics](https://github.com/rust-lang/rust/issues/54140) in `devela_macros`
- 1.??: `c`[proc_macro_value](https://github.com/rust-lang/rust/pull/151973) in `devela_macros`
- 1.??: `s`[process_chroot](https://github.com/rust-lang/rust/pull/163067) NOTE: not(miri)
- 1.??: `c`[random](https://github.com/rust-lang/rust/pull/157168) (random_source)
- 1.??: ` `[Return Type Notation](https://github.com/rust-lang/rust/pull/138424)
- 1.??: `c`[refcell_try_map](https://github.com/rust-lang/rust/pull/152092)
- 1.??: `a`[smart_pointer_map](https://github.com/rust-lang/rust/pull/160534)
- 1.??: ` `[stabilize inner tool attributes](https://github.com/rust-lang/rust/pull/154770)
  - related: [custom inner attributes](https://github.com/rust-lang/rust/issues/54726)
- 1.??: ` `[stabilize Polonius alpha](https://github.com/rust-lang/rust/pull/167995)
- 1.??: ` `[stabilize stack-protector](https://github.com/rust-lang/rust/pull/165704)
- 1.??: `c`[str_as_str](https://github.com/rust-lang/rust/pull/152971)
- 1.??: `c`[supertrait_item_shadowing](https://github.com/rust-lang/rust/pull/148605)
- 1.??: `s`[tcp_deferaccept](https://github.com/rust-lang/rust/pull/154834) NOTE: not(miri)
- 1.??: `s`[tcp_keepalive](https://github.com/rust-lang/rust/pull/167601)
- 1.??: ` `[unix_kill_process_group](https://github.com/rust-lang/rust/pull/166442)
- 1.??: `c`[unsafe_cell_from_mut](https://github.com/rust-lang/rust/pull/131261)
- 1.??: `a`[vec_from_fn](https://github.com/rust-lang/rust/pull/162685)
- 1.??: `a`[vec_repeat](https://github.com/rust-lang/rust/pull/166120)
- 1.??: `a`[word_to_titlecase](https://github.com/rust-lang/rust/pull/166361)
- 1.??: `c`[write_filled](https://github.com/rust-lang/rust/pull/167929) PARTOF: maybe_uninit_filled
- 1.??: ` `[-Zinstrument-mcount](https://github.com/rust-lang/rust/pull/152122)

# … may be stable even later

- 1.??: `F`[coroutines](https://github.com/rust-lang/rust/issues/43122)
        = `nightly_coro` flag
- 1.??: `F`[doc_notable_trait](https://github.com/rust-lang/rust/issues/45040)
        = `nightly_doc` flag
- 1.??: `F`[f16|f128](https://github.com/rust-lang/rust/issues/116909)
        = `nightly_float` flag
- 1.??: `F`[portable_simd](https://github.com/rust-lang/rust/issues/86656)
        = `nightly_simd` flag
- 1.??: `A`[asm_experimental_arch](https://github.com/rust-lang/rust/issues/93335)
        = `avr` target_arch

- 1.??: `D`[autodiff](https://github.com/rust-lang/rust/issues/124509)
          `nightly_autodiff` flag

- 1.??: ` `[cargo-script](https://github.com/rust-lang/cargo/pull/16569)

- 1.??: ` `[signed_bigint_helpers](https://github.com/rust-lang/rust/issues/151989)
- 1.??: ` `[const bigint_helper_methods](https://github.com/rust-lang/rust/issues/152015)
- 1.??: ` `[widening bigint_helper_methods](https://github.com/rust-lang/rust/issues/152016)

- 1.??: ` `[box_into_inner](https://github.com/rust-lang/rust/issues/80437)
- 1.??: ` `[cfg(accessible(::path::to::thing))](https://github.com/rust-lang/rust/issues/64797)
- 1.??: ` `[cfg(version(..))](https://github.com/rust-lang/rust/issues/64796)
- 1.??: ` `[concat_bytes](https://github.com/rust-lang/rust/issues/87555)
- 1.??: ` `[concat_idents](https://github.com/rust-lang/rust/issues/29599)
- 1.??: ` `[const_async_blocks](https://github.com/rust-lang/rust/issues/85368)
- 1.??: ` `[const_closures](https://github.com/rust-lang/rust/issues/106003)
- 1.??: ` `[const_convert](https://github.com/rust-lang/rust/issues/143773)
- 1.??: ` `[const_for](https://github.com/rust-lang/rust/issues/87575)
          (depends on const_trait_impl)
- 1.??: ` `[const_str_from_utf8](https://github.com/rust-lang/rust/issues/91006)
- 1.??: ` `[const_trait_impl](https://github.com/rust-lang/rust/issues/143874)
- 1.??: ` `[core_float_math](https://github.com/rust-lang/rust/issues/137578)
- 1.??: ` `[custom inner attributes](https://github.com/rust-lang/rust/issues/54726)
- 1.??: ` `[float_algebraic](https://github.com/rust-lang/rust/issues/136469)
- 1.??: ` `[generic_atomic](https://github.com/rust-lang/rust/issues/130539)
- 1.??: ` `[integer_atomics](https://github.com/rust-lang/rust/issues/99069)
- 1.??: ` `[mpmc_channel](https://github.com/rust-lang/rust/issues/126840)
- 1.??: ` `[passing unstable flags only on nightly](https://github.com/rust-lang/cargo/issues/14733)
- 1.??: ` `[thread_local](https://github.com/rust-lang/rust/issues/29594)

# Experimental features:
- [local_waker](https://github.com/rust-lang/rust/issues/118959)
- [proc_macro_hygiene](https://github.com/rust-lang/rust/issues/54727) from:proc_macro_hygiene
- [ptr_metadata](https://github.com/rust-lang/rust/issues/81513)
 ` `- <https://rust-lang.github.io/rfcs/2580-ptr-meta.html>
    - [related issues](https://github.com/rust-lang/rust/issues?q=state%3Aopen%20label%3A%22F-ptr_metadata%22)
- [stmt_expr_attributes](https://github.com/rust-lang/rust/issues/15701)
- [type_alias_impl_trait|impl_trait_in_assoc_type](https://github.com/rust-lang/rust/issues/63063)

# Projects
- on track:
  - [Associated Const Equality (ACE)](https://github.com/orgs/rust-lang/projects/60/views/1)
  - [Generic Const Items (GCI)](https://github.com/orgs/rust-lang/projects/62/)
  - [Inherent Associated Types (IAT)](https://github.com/orgs/rust-lang/projects/64)
  - [Lazy Type Aliases (LTA)](https://github.com/orgs/rust-lang/projects/59/)
- other
  - [type alias impl trait (TAIT) stabilization](https://github.com/orgs/rust-lang/projects/22/)
  - [safer transmute](https://github.com/rust-lang/rfcs/pull/2981) (closed)
    - <https://github.com/rust-lang/project-safe-transmute>
      - <https://github.com/jswrenn/project-safe-transmute/blob/rfc/rfcs/0000-safe-transmute.md#safe-transmute-rfc>
    - <https://jswrenn.github.io/safer-transmute-rustdoc/rfc/core/convert/transmute/index.html>
    - <https://jswrenn.github.io/transmutation-foundation/>
    - [Lang Item for Transmutability](https://github.com/rust-lang/compiler-team/issues/411)

# Rfcs
- [Procedural macros in same package as app](https://github.com/rust-lang/rfcs/pull/3826)

# Pitfalls
- [const_evaluatable_unchecked](https://github.com/rust-lang/rust/issues/76200)

# Meta tracking issues:
- [alloc::io and core::io](https://github.com/rust-lang/rust/issues/154046)
- [arbitrary_self_types](https://github.com/rust-lang/rust/issues/44874)
  - [stabilize arbitrary self types v2](https://github.com/rust-lang/rust/pull/135881)
- [branch hints](https://github.com/rust-lang/rust/issues/26179)
- [cargo config search](https://github.com/rust-lang/cargo/issues/9769)
- [const fn](https://github.com/rust-lang/rust/issues/57563)
- [feature-metadata](https://github.com/rust-lang/cargo/issues/14157)
- [impl Trait](https://github.com/rust-lang/rust/issues/63066)
- [int_roundings](https://github.com/rust-lang/rust/issues/88581)
- [min-publish-age](https://github.com/rust-lang/cargo/issues/17009#issuecomment-4801017878)
- [MaybeUninit methods for arrays](https://github.com/rust-lang/rust/issues/96097)
- [Reproducible Build bugs](https://github.com/rust-lang/rust/issues/129080)
- [User control over cargo warnings](https://github.com/rust-lang/cargo/issues/12235)
- [doc_cfg](https://github.com/rust-lang/rust/issues?q=state%3Aopen%20label%3A%22F-doc_cfg%22)

# Rust project Goals:
- <https://goals.rust-lang.org/>
  - <https://goals.rust-lang.org/2026/goals.html>
    - <https://goals.rust-lang.org/2026/highlights.html>
    - <https://goals.rust-lang.org/2026/const-generics.html>
    - <https://goals.rust-lang.org/2026/macro-improvements.html>
    - <https://goals.rust-lang.org/2026/move-trait.html>
    - <https://goals.rust-lang.org/2026/open-enums.html>
    - <https://goals.rust-lang.org/2026/open-namespaces.html>
    - <https://goals.rust-lang.org/2026/reflection-and-comptime.html>
    - <https://goals.rust-lang.org/2026/unsafe-fields.html>
    - <https://goals.rust-lang.org/2026/wasm-components.html>
    - <https://goals.rust-lang.org/2026/roadmap-rust-for-linux.html>
- [2026 milestone](https://github.com/rust-lang/goals/milestone/7)
  - [const traits](https://github.com/rust-lang/rust-project-goals/issues/106)
  - [full const generics](https://github.com/rust-lang/rust-project-goals/issues/100)
  - [next generation trait solver](https://github.com/rust-lang/rust-project-goals/issues/113)
  - [reborrow traits](https://github.com/rust-lang/rust-project-goals/issues/106)
  - [reflection and comptime](https://github.com/rust-lang/rust-project-goals/issues/406)
  - [stabilize cargo-script](https://github.com/rust-lang/rust-project-goals/issues/119)
