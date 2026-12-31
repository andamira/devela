# Past releases

Legend:

- ` ` = not known to be explicitly used
- `✓` = known to be explicitly used
- `→` = intended to be used soon
- `…` = considered for later
- `u` = unstable feature


# 1.101 became stable on [2026-12-24](https://releases.rs/docs/1.101.0/) `nightly_stable_1_101`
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


# 1.100 became be stable on [2026-11-12](https://releases.rs/docs/1.100.0/)
> - <https://github.com/rust-lang/rust/milestone/149>
> - <https://blog.rust-lang.org/2026/11/12/Rust-1.100.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.100.0>

- 1.100: `…`[allocator_api](https://github.com/rust-lang/rust/pull/156882)
- 1.100: `…`[bool_toggle](https://github.com/rust-lang/rust/pull/160299)
- 1.100: `…`[Documentation of a re-export doesn't appear](https://github.com/rust-lang/rust/pull/162543)
- 1.100: ` `[box_take](https://github.com/rust-lang/rust/pull/160436)
- 1.100: `✓`[drop_guard](https://github.com/rust-lang/rust/pull/161520)
- 1.100: ` `['d' and 'f' target features](https://github.com/rust-lang/rust/pull/161385)
- 1.100: `✓`[fix circular module error](https://github.com/rust-lang/rust/pull/162363)
- 1.100: ` `[fix the capture behavior of if let in closures](https://github.com/rust-lang/rust/pull/154210)
- 1.100: ` `[mem_conjure_zst](https://github.com/rust-lang/rust/pull/161710)
- 1.100: ` `[smart_pointer_try_map](https://github.com/rust-lang/rust/pull/160534)
- 1.100: `✓`[stabilize never type](https://github.com/rust-lang/rust/pull/155499)
- 1.100: `✓`[stabilize cargo-lints](https://github.com/rust-lang/cargo/pull/17298)
- 1.100: ` `[unsafe_cell_access](https://github.com/rust-lang/rust/pull/162504)

# 1.99 became stable on [2026-10-01](https://releases.rs/docs/1.99.0/)
> - <https://github.com/rust-lang/rust/milestone/147>
> - <https://blog.rust-lang.org/2026/10/01/Rust-1.99.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.99.0>

- 1.99: ` `[abi_custom](https://github.com/rust-lang/rust/pull/158504)
- 1.99: ` `[add profile debug](https://github.com/rust-lang/cargo/pull/17214)
- 1.99: ` `[asm! pass 128-bit integers](https://github.com/rust-lang/rust/pull/159525)
- 1.99: ` `[box_vec_non_null](https://github.com/rust-lang/rust/pull/157226)
- 1.99: ` `[boxed_array_value_iter](https://github.com/rust-lang/rust/pull/134021)
- 1.99: `✓`[c_variadic](https://github.com/rust-lang/rust/pull/155697)
- 1.99: ` `[c_variadic_naked_functions](https://github.com/rust-lang/rust/pull/159746)
- 1.99: ` `[do not take `doc(cfg)` into account when filtering doctests](https://github.com/rust-lang/rust/pull/159014)
- 1.99: ` `[fully deprecate the legacy integral modules](https://github.com/rust-lang/rust/pull/146882)
- 1.99: ` `[fs_set_times](https://github.com/rust-lang/rust/pull/160820)
- 1.99: `→`[layout_for_ptr](https://github.com/rust-lang/rust/pull/157572)
- 1.99: ` `[local_key_cell_update](https://github.com/rust-lang/rust/pull/157734)
- 1.99: `✓`[my_macro mod foo](https://github.com/rust-lang/rust/pull/157857) from:proc_macro_hygiene
- 1.99: ` `[PinSafePointer trait](https://github.com/rust-lang/rust/pull/156935)
- 1.99: ` `[string_from_utf8_lossy_owned](https://github.com/rust-lang/rust/pull/159099)
- 1.99: ` `[rustfmt: Format cfg_select!](https://github.com/rust-lang/rust/pull/154202)
- 1.99: ` `[vec_deque_truncate_front](https://github.com/rust-lang/rust/pull/151379)

# 1.98 became stable on [2026-08-20](https://releases.rs/docs/1.98.0/)
> - <https://github.com/rust-lang/rust/milestone/145>
> - <https://blog.rust-lang.org/2026/08/20/Rust-1.98.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.98.0>

- 1.98: ` `[atomic_from_mut](https://github.com/rust-lang/rust/pull/158573)
- 1.98: ` `[box_as_ptr](https://github.com/rust-lang/rust/pull/157876)
- 1.98: `✓`[core::range::legacy](https://github.com/rust-lang/rust/issues/156629) from:new_range_api
- 1.98: ` `[float_algebraic](https://github.com/rust-lang/rust/pull/157029)
- 1.98: ` `[int_format_into](https://github.com/rust-lang/rust/pull/152544)
- 1.98: `✓`[Move std::io::Error into core](https://github.com/rust-lang/rust/pull/155625)
- 1.98: ` `[nonzero_from_str_radix](https://github.com/rust-lang/rust/pull/157877)
- 1.98: ` `[result_option_map_or_default](https://github.com/rust-lang/rust/pull/156222)
- 1.98: ` `[str_from_utf16_endian](https://github.com/rust-lang/rust/pull/157912)
- 1.98: `…`[strip_circumfix](https://github.com/rust-lang/rust/pull/158012)
- 1.98: `…`[substr_range](https://github.com/rust-lang/rust/pull/141266)

# 1.97 became stable on [2026-07-09](https://releases.rs/docs/1.97.0/)
> - <https://github.com/rust-lang/rust/milestone/144>
> - <https://blog.rust-lang.org/2026/07/09/Rust-1.97.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.97.0>

- 1.97: ` `[Stabilize build.warnings](https://github.com/rust-lang/cargo/pull/16796)
- 1.97: `…`[cfg_target_has_atomic_equal_alignment](https://github.com/rust-lang/rust/pull/155006)
- 1.97: `…`[int_lowest_highest_one](https://github.com/rust-lang/rust/pull/155147)
- 1.97: `…`[isolate_most_least_significant_one](https://github.com/rust-lang/rust/pull/155130)
- 1.97: ` `[pin_ergonomics](https://github.com/rust-lang/rust/pull/144537) (only the pin_drop part)
- 1.97: `…`[uint_bit_width](https://github.com/rust-lang/rust/pull/155131)
- 1.97: ` `[--remap-path-prefix](https://github.com/rust-lang/rust/pull/155307)

# 1.96 became stable on [2026-05-28](https://releases.rs/docs/1.96.0/)
> - <https://github.com/rust-lang/rust/milestone/142>
> - <https://blog.rust-lang.org/2026/05/28/Rust-1.96.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.96.0>

- 1.96: `✓`[Allow passing expr metavariable as cfg predicate](https://github.com/rust-lang/rust/pull/146961)
- 1.96: `✓`[assert_matches](https://github.com/rust-lang/rust/pull/137487) (de-stabilized in 1.95)
- 1.96: ` `[control_flow_ok](https://github.com/rust-lang/rust/pull/152911)
- 1.96: ` `[Lint unused_features](https://github.com/rust-lang/rust/pull/152164)
- 1.96: `✓`[new_range_api](https://github.com/rust-lang/rust/pull/154620) (new_range_api)
- 1.96: `✓`[new_range_from_api](https://github.com/rust-lang/rust/pull/153380) (new_range_api)
- 1.96: `✓`[new_range_to_inclusive_api](https://github.com/rust-lang/rust/pull/152304) (new_range_api)
- 1.96: ` `[step_nonzero_impl](https://github.com/rust-lang/rust/pull/127534)

# 1.95 became be stable on [2026-04-16](https://releases.rs/docs/1.95.0/)
> - <https://github.com/rust-lang/rust/milestone/140>
> - <https://blog.rust-lang.org/2026/04/16/Rust-1.95.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.95.0>

- 1.95: ` `[atomic_try_update](https://github.com/rust-lang/rust/issues/135894)
- 1.95: `✓`[cfg_select](https://github.com/rust-lang/rust/pull/149783)
- 1.95: `✓`[cold_path](https://github.com/rust-lang/rust/pull/151576)
- 1.95: `…`[if_let_guard](https://github.com/rust-lang/rust/pull/141295)
- 1.95: ` `[importing path-segment keyword with renaming](https://github.com/rust-lang/rust/pull/146972)
- 1.95: ` `[improve pattern matching semantics](https://github.com/rust-lang/rust/pull/150681)
- 1.96: ` `[min_const_control_flow](https://github.com/rust-lang/rust/pull/152253)
- 1.95: ` `[more_conversion_trait_impls](https://github.com/rust-lang/rust/pull/145504)
- 1.95: ` `[rustdoc: hide deprecated items](https://github.com/rust-lang/rust/pull/151091)
- 1.95: ` `[push_mut](https://github.com/rust-lang/rust/pull/151785)
- 1.95: `✓`[new_range_inclusive_api](https://github.com/rust-lang/rust/pull/150522) (new_range_api)
- 1.95: ` `[ptr_as_ref_unchecked](https://github.com/rust-lang/rust/pull/151995)
- 1.95: ` `[rustdoc: sort stable items first](https://github.com/rust-lang/rust/pull/149460)
- 1.95: ` `[`TryFrom<integer>` for bool](https://github.com/rust-lang/rust/pull/147400)

# 1.94 became stable on [2026-03-05](https://releases.rs/docs/1.94.0/)
> - <https://github.com/rust-lang/rust/milestone/139>
> - <https://blog.rust-lang.org/2026/03/05/Rust-1.94.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.94.0>

- 1.94: ` `[alloc_layout_extra](https://github.com/rust-lang/rust/pull/148769)
- 1.94: ` `[array_windows](https://github.com/rust-lang/rust/pull/148814)
- 1.94: `✓`[const_mul_add](https://github.com/rust-lang/rust/pull/148052)
- 1.94: ` `[euler_gamma_golden_ratio](https://github.com/rust-lang/rust/pull/151164)
- 1.94: ` `[lazy_get](https://github.com/rust-lang/rust/pull/150016)
- 1.94: ` `[peekable_next_if_map](https://github.com/rust-lang/rust/pull/148941)
- 1.94: ` `[slice::element_offset (substr_range)](https://github.com/rust-lang/rust/pull/150777)
- 1.94: ` `[-Zconfig-include](https://github.com/rust-lang/cargo/pull/16284)

# 1.93 became stable on [2026-01-22](https://releases.rs/docs/1.93.0/)
> - <https://github.com/rust-lang/rust/milestone/137>
> - <https://blog.rust-lang.org/2026/01/22/Rust-1.93.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.93.0>

- 1.93: `…`[asm_cfg](https://github.com/rust-lang/rust/pull/147736)
- 1.93: ` `[char_max_len](https://github.com/rust-lang/rust/pull/145610)
- 1.93: `→`[core_slice_as_array](https://github.com/rust-lang/rust/issues/133508) // as_array*
- 1.93: ` `[extern_system_varargs](https://github.com/rust-lang/rust/pull/145954)
- 1.93: ` `[duration_from_nanos_u128](https://github.com/rust-lang/rust/pull/148587)
- 1.93: `✓`[fmt_from_fn](https://github.com/rust-lang/rust/pull/145915)
- 1.93: `…`[maybe_uninit_slice](https://github.com/rust-lang/rust/issues/63569)
- 1.93: `…`[maybe_uninit_write_slice](https://github.com/rust-lang/rust/pull/148048)
- 1.93: ` `[-Zjump-tables=bool](https://github.com/rust-lang/rust/issues/116592)
- 1.93: ` `[vec_into_raw_parts](https://github.com/rust-lang/rust/pull/148827)
- 1.93: ` `[vec_deque_pop_if](https://github.com/rust-lang/rust/issues/135889)
- 1.93: ` `[stdarch_s390x_feature_detection](https://github.com/rust-lang/rust/pull/145656)
- 1.93: ` `[unchecked_neg](https://github.com/rust-lang/rust/pull/149087)
- 1.93: ` `[unchecked_shifts](https://github.com/rust-lang/rust/pull/149087)

# 1.92 became stable on [2025-12-11](https://releases.rs/docs/1.92.0/)
> - <https://github.com/rust-lang/rust/milestone/136>
> - <https://blog.rust-lang.org/2025/12/11/Rust-1.92.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.92.0>

- 1.92: ` `[btree_entry_insert](https://github.com/rust-lang/rust/pull/144871)
- 1.92: `→`[const_slice_rotate](https://github.com/rust-lang/rust/pull/146841)
- 1.92: ` `[file_with_nul](https://github.com/rust-lang/rust/pull/145664)
- 1.92: `…`[rwlock_downgrade](https://github.com/rust-lang/rust/pull/143191)
- 1.92: `✓`[unsigned_nonzero_div_ceil](https://github.com/rust-lang/rust/pull/147562)

# 1.91 became stable on [2025-10-30](https://releases.rs/docs/1.91.0/))
> - <https://github.com/rust-lang/rust/milestone/135>
> - <https://blog.rust-lang.org/2025/10/30/Rust-1.91.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.91.0>

- 1.91: `…`[array_repeat](https://github.com/rust-lang/rust/issues/126695)
- 1.91: ` `[as_array_of_cells](https://github.com/rust-lang/rust/pull/144054)
- 1.91: `a`[btree_extract_if](https://github.com/rust-lang/rust/pull/145471)
- 1.91: ` `[c-style varargs](https://github.com/rust-lang/rust/pull/144066)
- 1.91: `…`[const_array_each_ref](https://github.com/rust-lang/rust/pull/143383)
- 1.91: ` `[const_pathbuf_osstring_new](https://github.com/rust-lang/rust/pull/145464)
- 1.91: ` `[const_type_id](https://github.com/rust-lang/rust/pull/144133)
- 1.91: ` `[duration_constructors_lite](https://github.com/rust-lang/rust/pull/145135)
- 1.91: ` `[ip_from](https://github.com/rust-lang/rust/pull/141744)
- 1.91: ` `[iter_chain](https://github.com/rust-lang/rust/pull/144963)
- 1.91: ` `[loongarch32 inline asm](https://github.com/rust-lang/rust/pull/144402)
- 1.91: `…`[panic_payload_as_str](https://github.com/rust-lang/rust/issues/125175)
- 1.91: `…`[path_add_extension](https://github.com/rust-lang/rust/pull/145209)
- 1.91: `…`[path_file_prefix](https://github.com/rust-lang/rust/pull/144870) <!-- & 129114 -->
- 1.91: `✓`[round_char_boundary](https://github.com/rust-lang/rust/issues/93743)
- 1.91: ` `[strict_overflow_ops](https://github.com/rust-lang/rust/pull/144682)
- 1.91: ` `[strict_provenance_atomic_ptr](https://github.com/rust-lang/rust/issues/99108)
- 1.91: ` `[unsigned_signed_diff](https://github.com/rust-lang/rust/pull/144900)
- 1.91: ` `[unsigned_bigint_helpers](https://github.com/rust-lang/rust/pull/144494)

# 1.90 became stable on [2025-09-18](https://releases.rs/docs/1.90.0/)
> - <https://github.com/rust-lang/rust/milestone/134>
> - <https://blog.rust-lang.org/2025/09/18/Rust-1.90.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.90.0>

- 1.90: `✓`[const_float_round_methods](https://github.com/rust-lang/rust/pull/143604)
- 1.90: `…`[const_slice_reverse](https://github.com/rust-lang/rust/pull/143382)
- 1.90: `…`[mixed_integer_ops_unsigned_sub](https://github.com/rust-lang/rust/pull/143236)
- 1.90: `✓`[Derive Copy and Hash for IntErrorKind](https://github.com/rust-lang/rust/pull/131923)

# 1.89 became stable on [2025-08-07](https://releases.rs/docs/1.89.0/))
> - <https://github.com/rust-lang/rust/milestone/133>
> - <https://blog.rust-lang.org/2025/08/07/Rust-1.89.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.89.0>

- 1.89: ` `[±LoongArch features](https://github.com/rust-lang/rust/pull/135015)
- 1.89: ` `[Allow storing format_args! in variable](https://github.com/rust-lang/rust/pull/140748)
- 1.89: ` `[avx512_target_feature](https://github.com/rust-lang/rust/pull/138940)
- 1.89: `→`[const_array_as_mut_slice](https://github.com/rust-lang/rust/pull/140066)
- 1.89: `→`[file_lock](https://github.com/rust-lang/rust/pull/136794)
- 1.89: `…`[keylocker_x86](https://github.com/rust-lang/rust/pull/140766)
- 1.89: ` `[non_null_from_ref](https://github.com/rust-lang/rust/pull/140511)
- 1.89: ` `[os_string_pathbuf_leak](https://github.com/rust-lang/rust/pull/137992)
- 1.89: `✓`[remove wasm legacy abi](https://github.com/rust-lang/rust/pull/133952)
- 1.89: ` `[repr128](https://github.com/rust-lang/rust/pull/138285)
- 1.89: ` `[resolve_const_param_in_non_trivial_anon_const](https://github.com/rust-lang/rust/pull/142157)
- 1.89: `→`[result_flattening](https://github.com/rust-lang/rust/pull/141072)
- 1.89: ` `[sha512_sm_x86](https://github.com/rust-lang/rust/pull/140767)
- 1.89: ` `[stdarch_x86_avx512](https://github.com/rust-lang/rust/issues/138940)
- 1.89: ` `[unstable: iter_macro](https://github.com/rust-lang/stdarch/pull/1819)

# 1.88 became stable on [2025-06-26](https://releases.rs/docs/1.87.0/)
> - <https://github.com/rust-lang/rust/milestone/132>
> - <https://blog.rust-lang.org/2025/06/26/Rust-1.88.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.88.0>

- 1.88: `u`[async_drop](https://github.com/rust-lang/rust/pull/123948)
- 1.88: ` `[c_str_module](https://github.com/rust-lang/rust/pull/137439)
- 1.88: `→`[cfg_boolean_literals](https://github.com/rust-lang/rust/pull/138632)
- 1.88: `→`[cell_update](https://github.com/rust-lang/rust/pull/134446)
- 1.88: `→`[const_cell](https://github.com/rust-lang/rust/pull/137928)
- 1.88: `✓`[const_swap_nonoverlapping](https://github.com/rust-lang/rust/pull/137280)
- 1.88: `u`[exact_div](https://github.com/rust-lang/rust/pull/139163)
- 1.88: `✓`[let_chains](https://github.com/rust-lang/rust/pull/132833)
- 1.88: ` `[naked_functions](https://github.com/rust-lang/rust/pull/134213)
- 1.88: ` `[±proc_macro_span](https://github.com/rust-lang/rust/pull/139865)
- 1.88: `→`[slice_as_chunks](https://github.com/rust-lang/rust/pull/139656)

# 1.87 became stable on [2025-05-15](https://releases.rs/docs/1.87.0/)
> - <https://github.com/rust-lang/rust/milestone/130>
> - <https://blog.rust-lang.org/2025/05/15/Rust-1.87.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.87.0>

- 1.87: `→`[anonymous_pipe](https://github.com/rust-lang/rust/pull/135822)
- 1.87: ` `[asm_goto](https://github.com/rust-lang/rust/pull/133870)
- 1.87: ` `[box_uninit_write](https://github.com/rust-lang/rust/pull/137850)
- 1.87: `✓`[const_copy_from_slice](https://github.com/rust-lang/rust/pull/138098)
- 1.87: ` `[const_slice_flatten](https://github.com/rust-lang/rust/pull/134995)
- 1.87: `→`[const_str_from_utf8](https://github.com/rust-lang/rust/pull/136668)
- 1.87: ` `[const_vec_string_slice](https://github.com/rust-lang/rust/pull/137319)
- 1.87: ` `[extract_if](https://github.com/rust-lang/rust/pull/137109)
- 1.87: ` `[hash_extract_if](https://github.com/rust-lang/rust/pull/134655)
- 1.87: ` `[integer_sign_cast](https://github.com/rust-lang/rust/pull/137026)
- 1.87: `→`[num_midpoint_signed](https://github.com/rust-lang/rust/pull/134340)
- 1.87: ` `[os_str_display](https://github.com/rust-lang/rust/pull/137336)
- 1.87: ` `[precise_capturing_in_traits](https://github.com/rust-lang/rust/pull/138128)
- 1.87: ` `[ptr_sub_ptr](https://github.com/rust-lang/rust/pull/137121)
        ` ` `const_ptr_sub_ptr`
- 1.87: ` `[slice_take](https://github.com/rust-lang/rust/pull/137829)
        ` ` `split_off` (new name)
- 1.87: ` `[string_extend_from_within](https://github.com/rust-lang/rust/pull/137569)
- 1.87: ` `[unbounded_shifts](https://github.com/rust-lang/rust/pull/137393)
- 1.87: `✓`[unsigned_is_multiple_of](https://github.com/rust-lang/rust/pull/137383)
- 1.87: ` `[Allow `*const W<dyn A>` -> `*const dyn A` ptr cast](https://github.com/rust-lang/rust/pull/136127)
- 1.87: `✓`[IoErrorKind::InvalidFilename](https://github.com/rust-lang/rust/pull/134076)
- 1.87: ` `[Reduce fmt width & precision to 16 bits](https://github.com/rust-lang/rust/pull/136932)
- 1.87: `→`[Undeprecate env::home_dir](https://github.com/rust-lang/rust/pull/137327)
- 1.87: ` `[Update to LLVM 20](https://github.com/rust-lang/rust/pull/135763)
- 1.87: ` `[Update stdarch](https://github.com/rust-lang/rust/pull/136831) CHECK

# 1.86 became stable on [2025-04-03](https://releases.rs/docs/1.86.0/)
> - <https://blog.rust-lang.org/2025/04/03/Rust-1.86.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.86.0>
> - <https://github.com/rust-lang/rust/milestone/128>

- 1.86: `✓`[const_black_box](https://github.com/rust-lang/rust/pull/135414)
- 1.86: `✓`[const_is_char_boundary](https://github.com/rust-lang/rust/pull/134016)
        `✓` `const_str_split_at`
- 1.86: `→`[const_mut_cursor](https://github.com/rust-lang/rust/pull/136634)
- 1.86: ` `[float_next_up_down](https://github.com/rust-lang/rust/pull/135661)
- 1.86: ` `[get_disjoint_mut](https://github.com/rust-lang/rust/pull/134633)
- 1.86: ` `[map_many_mut](https://github.com/rust-lang/rust/pull/136152)
- 1.86: ` `[non_zero_count_ones](https://github.com/rust-lang/rust/pull/136663)
- 1.86: ` `[target_feature_11](https://github.com/rust-lang/rust/pull/134090)
- 1.86: `→`[trait_upcasting](https://github.com/rust-lang/rust/pull/134367)
- 1.86: ` `[vec_pop_if](https://github.com/rust-lang/rust/pull/135488)
- 1.86: `✓`[iter::FromCoroutine](https://github.com/rust-lang/rust/pull/135687)

# 1.85 became stable on [2025-02-20](https://releases.rs/docs/1.85.0/)
> - <https://blog.rust-lang.org/2025/02/20/Rust-1.85.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.85.0>
> - <https://github.com/rust-lang/rust/milestone/127>

- 1.85: `✓`[2024 edition](https://github.com/rust-lang/rust/issues/117258)
- 1.85: ` `[async_closure](https://github.com/rust-lang/rust/pull/132706)
- 1.85: `✓`[const_align_of_val](https://github.com/rust-lang/rust/pull/133762)
        `✓` `const_size_of_val`
- 1.85: ` `[const_collections_with_hasher](https://github.com/rust-lang/rust/pull/133696)
        ` ` `build_hasher_default_const_new`
- 1.85: `✓`[const_float_methods](https://github.com/rust-lang/rust/issues/130843)
- 1.85: ` `[const_maybe_uninit_write](https://github.com/rust-lang/rust/pull/131713)
- 1.85: ` `[const_nonnull_new](https://github.com/rust-lang/rust/pull/134116)
- 1.85: `✓`[const_swap](https://github.com/rust-lang/rust/pull/134757)
- 1.85: ` `[coverage_attribute](https://github.com/rust-lang/rust/pull/130766)
- 1.85: ` `[diagnostics::do_not_recommend](https://github.com/rust-lang/rust/pull/132056)
- 1.85: ` `[Extend impls for tuples 1-12](https://github.com/rust-lang/rust/pull/132187)
- 1.85: ` `[extended_varargs_abi_support](https://github.com/rust-lang/rust/pull/116161)
- 1.85: `✓`[home_dir:fix&undeprecate](https://github.com/rust-lang/rust/pull/132515)
- 1.85: `✓`[noop_waker](https://github.com/rust-lang/rust/issues/98286) work::async::waker
- 1.85: `→`[num_midpoint:unsigned,float](https://github.com/rust-lang/rust/pull/131784)
- 1.85: `✓`[ptr_fn_addr_eq](https://github.com/rust-lang/rust/pull/133678)

# 1.84 became stable on [2024-01-09](https://releases.rs/docs/1.84.0/)
> - <https://blog.rust-lang.org/2025/01/09/Rust-1.84.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.84.0>
> - <https://github.com/rust-lang/rust/milestone/126>

- 1.84: ` `[const_atomic_from_ptr](https://github.com/rust-lang/rust/pull/131717)
- 1.84: ` `[const_char_encode_utf16](https://github.com/rust-lang/rust/pull/132153)
- 1.84: `✓`[const_float_methods(unstable)](https://github.com/rust-lang/rust/pull/130568)
- 1.84: ` `[const_make_ascii](https://github.com/rust-lang/rust/pull/131496)
- 1.84: `→`[const_maybe_uninit_assume_init](https://github.com/rust-lang/rust/pull/131274)
- 1.84: ` `[const_option_ext](https://github.com/rust-lang/rust/pull/132966)
- 1.84: ` `[const_pin](https://github.com/rust-lang/rust/issues/76654)
- 1.84: ` `[const_ptr_is_null](https://github.com/rust-lang/rust/pull/133116)
- 1.84: ` `[const_unicode_case_lookup](https://github.com/rust-lang/rust/pull/132948)
- 1.84: ` `[Do not run lints that cannot emit](https://github.com/rust-lang/rust/pull/125116)
- 1.84: ` `[inline assembly s390x](https://github.com/rust-lang/rust/pull/131258)
- 1.84: ` `[inline assembly Arm64EC ](https://github.com/rust-lang/rust/pull/131781)
- 1.84: ` `[Ipv6Addr::is_(unicast_link|unique)_local](https://github.com/rust-lang/rust/pull/129238)
- 1.84: ` `[Provenance(Strict,Exposed)](https://github.com/rust-lang/rust/pull/130350)
- 1.84: ` `[pin_deref_mut](https://github.com/rust-lang/rust/pull/129424)
- 1.84: ` `[result_ffi_guarantees](https://github.com/rust-lang/rust/pull/130628)
- 1.84: ` `[wasm:multivalue,reference-types,tail-call](https://github.com/rust-lang/rust/pull/131080)

# 1.83 became stable on [2024-11-28](https://releases.rs/docs/1.83.0/)
> - <https://blog.rust-lang.org/2024/11/28/Rust-1.83.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.83.0>
> - <https://github.com/rust-lang/rust/milestone/125>

- 1.83: `✓`[char::MIN](https://github.com/rust-lang/rust/pull/130154)
- 1.83: ` `[const_array_from_ref](https://github.com/rust-lang/rust/issues/90206)
        ` ` `const_slice_from_ref`
- 1.83: ` `[const_cell_into_inner](https://github.com/rust-lang/rust/pull/130972)
- 1.83: `✓`[const_char_encode_utf8](https://github.com/rust-lang/rust/pull/131463)
- 1.83: ` `[const_extern_fn](https://github.com/rust-lang/rust/pull/129753)
- 1.83: `✓`[const_float_bits_conv](https://github.com/rust-lang/rust/pull/129555)
- 1.83: `✓`[const_float_classify](https://github.com/rust-lang/rust/pull/130157)
- 1.83: `✓`[const_intrinsic_copy](https://github.com/rust-lang/rust/pull/130762)
- 1.83: `✓`[const_maybe_uninit_as_mut_ptr](https://github.com/rust-lang/rust/pull/130542)
- 1.83: `✓`[const_mut_refs|const_refs_to_cell](https://github.com/rust-lang/rust/pull/129195)
- 1.83: ` `[const_refs_to_static](https://github.com/rust-lang/rust/pull/129759)
- 1.83: ` `[const_result](https://github.com/rust-lang/rust/pull/131287)
- 1.83: `✓`[const_slice_from_raw_parts_mut](https://github.com/rust-lang/rust/pull/130403)
- 1.83: `✓`[const_slice_split_at_mut](https://github.com/rust-lang/rust/pull/130428)
- 1.83: ` `[duration_consts_float](https://github.com/rust-lang/rust/pull/131289)
- 1.83: ` `[entry_insert](https://github.com/rust-lang/rust/pull/130290)
- 1.83: `✓`[io_error_more](https://github.com/rust-lang/rust/pull/128316)
- 1.83: `✓`[r#ident](https://github.com/rust-lang/rust/pull/126452)
- 1.83: `✓`[rustdoc: table of contents](https://github.com/rust-lang/rust/pull/120736)
- 1.83: `✓`[waker_getters](https://github.com/rust-lang/rust/pull/129919)

# 1.82 became stable on [2024-10-17](https://releases.rs/docs/1.82.0/)
> - <https://blog.rust-lang.org/2024/10/17/Rust-1.82.0>
> - <https://github.com/rust-lang/rust/releases/tag/1.82.0>
> - <https://github.com/rust-lang/rust/milestone/123>

- 1.82: ` `[asm_const](https://github.com/rust-lang/rust/pull/128570)
- 1.82: ` `[char_indices_offset](https://github.com/rust-lang/rust/pull/129276)
- 1.82: `✓`[const_fn_floating_point_arithmetic](https://github.com/rust-lang/rust/pull/128596)
- 1.82: `✓`[const_int_from_str](https://github.com/rust-lang/rust/pull/124941)
- 1.82: `✓`[const_waker](https://github.com/rust-lang/rust/pull/128228)
- 1.82: ` `[debug_more_non_exhaustive](https://github.com/rust-lang/rust/pull/131109)
- 1.82: ` `[iter::repeat_n](https://github.com/rust-lang/rust/pull/129294)
- 1.82: ` `[is_none_or](https://github.com/rust-lang/rust/pull/129086)
- 1.82: ` `[is_sorted](https://github.com/rust-lang/rust/pull/128279)
- 1.82: ` `[min_exhaustive_patterns](https://github.com/rust-lang/rust/pull/122792)
- 1.82: ` `[new_uninit](https://github.com/rust-lang/rust/pull/129401)
- 1.82: ` `[offset_of_nested](https://github.com/rust-lang/rust/pull/128284)
- 1.82: ` `[raw_ref_op](https://github.com/rust-lang/rust/pull/127679) (&raw const, &raw mut)
- 1.82: ` `[ready_into_inner](https://github.com/rust-lang/rust/pull/116528)
- 1.82: ` `[thread_spawn_unchecked](https://github.com/rust-lang/rust/pull/129161)
- 1.82: `✓`[unsafe_extern_blocks](https://github.com/rust-lang/rust/pull/127921)
- 1.82: `✓`[unsafe_attributes](https://github.com/rust-lang/rust/pull/128771)
