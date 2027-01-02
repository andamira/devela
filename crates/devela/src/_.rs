//
//! *A development substrate of coherence.*
//!
//! devela is a general-purpose Rust library
//! built from small, reusable abstractions.
//!
//! The modules below organize the library
//! by the kinds of problems they address. <br/>
//! Starting at the crate root, each module
//! highlights a selection from those below.
//

/* crate configuration */
//
// lints
//
// (Most lints are defined in Cargo.toml::lints)
// https://doc.rust-lang.org/rustdoc/write-documentation/the-doc-attribute.html
//
// WAIT: [Per-crate-type lint configuration](https://github.com/rust-lang/cargo/issues/15046)
#![cfg_attr(
    not(all(doc, feature = "_docs")), // if features are incomplete…
    // not(all(doc, feature = "_docs", feature = "std")),
    allow(rustdoc::broken_intra_doc_links) // …allow broken intra-doc links
)]
// environment
#![cfg_attr(not(feature = "std"), no_std)]
// #![no_implicit_prelude] //?
//
// safety
#![cfg_attr(feature = "safe", forbid(unsafe_code))]
//
// nightly (flags)
// ```
// RUSTFLAGS="--cfg nightly_stable" cargo +nightly build
// RUSTDOCFLAGS="--cfg nightly_stable" cargo +nightly doc
// ```
// (In sync with ../Cargo.toml::[workpace.lints.rust.unexpected_cfgs]
//  && ../build/main/features.rs::FLAGS_NIGHTLY)
#![cfg_attr(nightly_doc, doc(test(attr(feature(doc_cfg)))))] // enable for all doctests
#![cfg_attr(nightly_doc, feature(doc_cfg, doc_notable_trait))] // configured below
#![cfg_attr(all(nightly_doc, miri), allow(unused_attributes))]
#![cfg_attr(all(nightly_doc, not(doc)), allow(unused_attributes))]
//
// #![cfg_attr(nightly_autodiff, feature(autodiff))] // FLAG_DISABLED:nightly_autodiff
// #![cfg_attr(nightly_become, feature(explicit_tail_calls))] // WARN:incomplete_features
#![cfg_attr(
    all(
        feature = "unsafe_hint",
        any(
            target_arch = "avr",
            target_arch = "msp430",
            target_arch = "xtensa",
            target_arch = "z80",
            all(target_arch = "wasm32", nightly),
        )
    ),
    feature(asm_experimental_arch)
)]
#![cfg_attr(nightly_coro, feature(coroutines, coroutine_trait, iter_from_coroutine))]
#![cfg_attr(nightly_float, feature(f16, f128))]
#![cfg_attr(nightly_simd, feature(portable_simd))]
//
// `nightly_stable` includes:
//
// `nightly_stable_1_101`: core, alloc, std:
#![cfg_attr(
    nightly_stable_1_101,
    feature(
        debug_closure_helpers,
        exclusive_wrapper,
        funnel_shifts,
        optimize_attribute,
        ptr_cast_slice,
        slice_split_once,
    )
)]
#![cfg_attr(
    all(nightly_stable_1_101, feature = "alloc"),
    feature(string_into_chars, vec_try_remove,)
)]
// #![cfg_attr(all(nightly_stable_1_101, feature = "std"), feature())]
//
// `nightly_stable_1_102`: core, alloc, std:
#![cfg_attr(
    nightly_stable_1_102,
    feature(
        alignment_type,
        case_ignorable,
        float_bits_const,
        int_from_ascii,
        nonzero_ops,
        titlecase,
        unwrap_infallible,
    )
)]
// #![cfg_attr(all(nightly_stable_1_102, feature = "alloc"), feature())]
// #![cfg_attr(all(nightly_stable_1_102, feature = "std"), feature())]
//
// `nightly_stable_1_103`: core, alloc, std:
// #![cfg_attr(nightly_stable_1_103, feature())]
#![cfg_attr(all(nightly_stable_1_103, feature = "alloc"), feature(
    // box_new_uninit_zeroed_in, // WAIT
))]
// #![cfg_attr(all(nightly_stable_1_103, feature = "std"), feature())]
//
// `nightly_stable_1_104`: core, alloc, std:
// #![cfg_attr(nightly_stable_1_104, feature())]
// #![cfg_attr(all(nightly_stable_1_104, feature = "alloc"), feature())]
// #![cfg_attr(all(nightly_stable_1_104, feature = "std"), feature())]
//
// `nightly_stable_later`: 1.?? core, alloc, std, not(miri):
#![cfg_attr(
    nightly_stable_later,
    feature(
        abort_immediate,
        bool_to_result,
        breakpoint,
        cfg_version,
        char_case,
        const_array_from_ref,
        const_char_classify,
        const_slice_from_ref,
        const_sockaddr_setters,
        const_str_split_at,
        core_io, // core_io_fundamentals,
        cstr_display,
        derive_coerce_pointee,
        disjoint_bitor,
        duration_millis_float,
        fn_align,
        frontmatter,
        impl_trait_in_assoc_type,
        isqrt,
        iter_advance_by,
        likely_unlikely,
        macro_metavar_expr,
        macro_metavar_expr_concat,
        more_qualified_paths,
        once_cell_get_mut,
        offset_of_enum,
        offset_of_slice,
        random, // random_source,
        refcell_try_map,
        str_as_str,
        slice_partition_dedup,
        supertrait_item_shadowing,
        unsafe_cell_from_mut,
        maybe_uninit_fill, // WAIT: write_filled,
    )
)]
#![cfg_attr(
    all(nightly_stable_later, feature = "alloc"),
    feature(
        allocator_ext, // box_new_uninit_zeroed_in,
        arc_is_unique,
        btree_extract_if,
        new_zeroed_alloc,
        smart_pointer_map,
        vec_from_fn,
        vec_repeat,
        word_to_titlecase,
    )
)]
#![cfg_attr(
    all(nightly_stable_later, feature = "std"),
    feature(
        exitcode_exit_method,
        feature_detection_boolean_syntax,
        gethostname,
        once_wait,
        path_is_empty,
        tcp_keepalive,
    )
)]
#![cfg_attr(
    all(
        nightly_stable_later,
        not(miri),
        feature = "std",
        any(target_os = "linux", target_os = "android")
    ),
    feature(tcp_deferaccept)
)]
#![cfg_attr(all(nightly_stable_later, not(miri), feature = "std", unix), feature(process_chroot))]
//
// documentation
//
// #![cfg_attr(nightly_doc, doc(auto_cfg = false))]
// NOTE: that doc attribute hiding only works in nightly
#![cfg_attr(nightly_doc, doc(auto_cfg(
    // rustc flags:
    hide(
        miri, ffi··, ffi_alsa··, ffi_pulse··, ffi_xcb_shm··, linux_syscall_target, args_os_argv,
        root_code, root_data, root_error, root_geom, root_lang,
        root_media, root_num, root_phys, root_run, root_sys,
        root_text, root_ui, root_work, root_yard,
    ),
    // features:
    hide(feature, values(
        // development
        "__dbg", "__std", "__publish", "__select_modules",
        // scope
        "_docs_examples", "_linux_abi",
        // positive safety
        "safe", "safe_build", "safe_code", "safe_data",
        "safe_geom", "safe_lang", "safe_media", "safe_audio",
        "safe_color", "safe_draw", "safe_font", "safe_image",
        "safe_num", "safe_org", "safe_phys", "safe_time",
        "safe_run", "safe_sys", "safe_io", "safe_mem",
        "safe_text", "safe_ui", "safe_work",
    )),
)))]

/* crate safeguards */

// environment
#[cfg(all(feature = "std", feature = "no_std"))]
compile_error!("You can't enable the `std` and `no_std` features at the same time.");
// safety
#[cfg(all(feature = "safe", unsafe··))]
compile_error! {
    concat!("`safe` cannot be combined with `unsafe` or any `unsafe_*` feature.\n",
    "Use individual `safe_*` features to restrict unsafe code in selected modules.")
}

// https://doc.rust-lang.org/nightly/reference/names/preludes.html#extern-prelude
#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

extern crate self as devela;

/* root modules */

// - `boot` provides the root-independent semantic and metaprogramming substrate.
// - `code` provides semantic code utilities.
// - `__select_modules` makes other root modules require their own root feature.
// - `yard` provides shared internal infrastructure and documentation support.

#[path = "boot/_.rs"]
pub mod boot; // Bootstrap vocabulary.

#[allow(unused_imports)]
pub(crate) use boot::_crate_internals::*;
#[doc(hidden)]
#[cfg(not(root_code))]
#[allow(unused_imports)]
pub use boot::_strap::*;
#[doc(hidden)]
pub use boot::deps as _dep;

boot::mods_in! {
    #[cfg(all(doc, not(doctest), root_yard))]
    #[cfg_attr(nightly_doc, doc(cfg(doc)))]
    pub mod_ _doc; // Extra documentation about the library

    #[cfg(root_code)]
    pub mod_ code; // Code structure, semantics, and foundational utilities

    #[cfg(root_data)]
    pub mod_ data; // Structural abstractions for organizing and manipulating data

    #[cfg(root_error)]
    pub mod_ error; // Failure types, result aliases, and recovery semantics

    #[cfg(root_geom)]
    pub mod_ geom; // Geometric types, operations, and spatial constructs

    #[cfg(root_lang)]
    pub mod_ lang; // Language structure and meaning across domains

    #[cfg(root_media)]
    pub mod_ media; // Media formats, representation, and synthesis

    #[cfg(root_num)]
    pub mod_ num; // Numeric abstractions and formal computation

    #[cfg(root_phys)]
    pub mod_ phys; // Physical quantities, units, and models of the natural world

    #[cfg(feature = "run")]
    pub mod_ run; // Temporal coordination and staging of a running system

    #[cfg(root_ui)]
    pub mod_ ui; // Interactive surfaces, input semantics, and presentation state

    #[cfg(root_sys)]
    pub mod_ sys; // System interfaces and hardware abstractions

    #[cfg(root_text)]
    pub mod_ text; // Symbolic sequences, encodings, and text processing

    #[cfg(root_work)]
    pub mod_ work; // Computational work, its coordination, and its execution

    // internal
    #[cfg(root_yard)]
    pub mod_ yard; // Scaffolding, taxonomy, and documentation support
}

/* manual mods_out!: */

#[rustfmt::skip]
#[doc = crate::boot::_DOC_ALL_!()]
#[doc = "<br/><hr/>"] // gives way to the first root module
#[doc = crate::boot::_DOC_ALL_PLUS_!()]
pub mod all_ {
    macro_rules! _COMMON_DOC { ($mod:literal) => { concat!(" ",
        crate::_doc!(root:$mod), "\n\nAll `", $mod,"` module's items flat re-exported.") }; }

    #[doc = concat![crate::boot::_DOC_BOOT!(), crate::boot::_DOC_BOOT_MODULES!(),
    " [▽](mod@crate::boot)", "\n\nAll `boot` module's items flat re-exported."]]
    pub mod _boot { #[allow(unused)] pub use super::super::boot::_all::*; }

    #[cfg(root_code)]
    #[doc = concat![crate::_DOC_CODE!(), crate::_DOC_CODE_MODULES!(), _COMMON_DOC!("code")]]
    pub mod _code { #[allow(unused)] pub use super::super::code::_all::*; }

    #[cfg(root_data)]
    #[doc = concat![crate::_DOC_DATA!(), crate::_DOC_DATA_MODULES!(), _COMMON_DOC!("data")]]
    pub mod _data { #[allow(unused)] pub use super::super::data::_all::*; }

    #[cfg(root_error)]
    #[doc = concat![crate::_DOC_ERROR!(), crate::_DOC_ERROR_MODULES!(), _COMMON_DOC!("error")]]
    pub mod _error { #[allow(unused)] pub use super::super::error::_all::*; }

    #[cfg(root_geom)]
    #[doc = concat![crate::_DOC_GEOM!(), crate::_DOC_GEOM_MODULES!(), _COMMON_DOC!("geom")]]
    pub mod _geom { #[allow(unused)] pub use super::super::geom::_all::*; }

    #[cfg(root_lang)]
    #[doc = concat![crate::_DOC_LANG!(), crate::_DOC_LANG_MODULES!(), _COMMON_DOC!("lang")]]
    pub mod _lang { #[allow(unused)] pub use super::super::lang::_all::*; }

    #[cfg(root_media)]
    #[doc = concat![crate::_DOC_MEDIA!(), crate::_DOC_MEDIA_MODULES!(), _COMMON_DOC!("media")]]
    pub mod _media { #[allow(unused)] pub use super::super::media::_all::*; }

    #[cfg(root_num)]
    #[doc = concat![crate::_DOC_NUM!(), crate::_DOC_NUM_MODULES!(), _COMMON_DOC!("num")]]
    pub mod _num { #[allow(unused)] pub use super::super::num::_all::*; }

    #[cfg(root_phys)]
    #[doc = concat![crate::_DOC_PHYS!(), crate::_DOC_PHYS_MODULES!(), _COMMON_DOC!("phys")]]
    pub mod _phys { #[allow(unused)] pub use super::super::phys::_all::*; }

    #[cfg(feature = "run")]
    #[doc = concat![crate::_DOC_RUN!(), crate::_DOC_RUN_MODULES!(), _COMMON_DOC!("run")]]
    pub mod _run { #[allow(unused)] pub use super::super::run::_all::*; }

    #[cfg(root_sys)]
    #[doc = concat![crate::_DOC_SYS!(), crate::_DOC_SYS_MODULES!(), _COMMON_DOC!("sys")]]
    pub mod _sys { #[allow(unused)] pub use super::super::sys::_all::*; }

    #[cfg(root_text)]
    #[doc = concat![crate::_DOC_TEXT!(), crate::_DOC_TEXT_MODULES!(), _COMMON_DOC!("text")]]
    pub mod _text { #[allow(unused)] pub use super::super::text::_all::*; }

    #[cfg(root_ui)]
    #[doc = concat![crate::_DOC_UI!(), crate::_DOC_UI_MODULES!(), _COMMON_DOC!("ui")]]
    pub mod _ui { #[allow(unused)] pub use super::super::ui::_all::*; }

    #[cfg(root_work)]
    #[doc = concat![crate::_DOC_WORK!(), crate::_DOC_WORK_MODULES!(), _COMMON_DOC!("work")]]
    /// <br/><hr>
    pub mod _work { #[allow(unused)] pub use super::super::work::_all::*; }
}

// public items, feature-gated, visible at their origin and in `all`:
// WAIT: [doc(canonical)](https://github.com/rust-lang/rfcs/issues/3011)
#[doc(hidden)]
#[allow(unused_imports)]
pub use all::*;
#[doc = crate::boot::_DOC_ALL!()]
pub mod all {
    #![allow(unused_imports)]

    #[doc(inline)]
    pub use super::boot::rust::_fallback::*;

    // Prefer semantic homes when their roots are present; otherwise expose
    // the same identities and operations from their root-independent base.
    #[doc(inline)]
    #[cfg(not(root_code))]
    pub use super::boot::base::code::{
        ConstInit, Mismatch, OptRes, ReprMode, impl_trait, is, lets, punroll, sf, unwrap, whilst,
    };
    #[doc(inline)]
    #[cfg(not(root_data))]
    pub use super::boot::base::data::{read_at, set, write_at};

    #[doc(inline)]
    #[cfg(not(root_geom))]
    pub use super::boot::base::geom::Boundary1d;

    #[doc(inline)]
    #[cfg(not(root_num))]
    pub use super::boot::base::num::{Sign, bitwise};

    #[doc(inline)]
    #[cfg(all(not(root_sys), feature = "unsafe_hint"))]
    pub use super::boot::base::sys::arch_kernel;
    #[doc(inline)]
    #[cfg(not(root_sys))]
    pub use super::boot::base::sys::{BitSized, ByteSized, Slice, cswap, slice};
    #[doc(inline)]
    #[cfg(all(not(root_sys), feature = "unsafe_hint"))]
    #[cfg(all(target_feature = "sse2", any(target_arch = "x86", target_arch = "x86_64")))]
    pub use super::boot::base::sys::{
        arch_load_128, arch_load_256, arch_store_128, arch_store_256,
    };

    #[doc(inline)]
    #[cfg(not(root_text))]
    pub use super::boot::base::text::{DebugExt, DebugWith, Str};

    // ---------------------------------------------------------

    #[doc(inline)]
    #[cfg(root_code)]
    pub use super::code::_all::*;

    #[doc(inline)]
    #[cfg(root_data)]
    pub use super::data::_all::*;

    #[doc(inline)]
    #[cfg(root_error)]
    pub use super::error::_all::*;

    #[doc(inline)]
    #[cfg(root_geom)]
    pub use super::geom::_all::*;

    #[doc(inline)]
    #[cfg(root_lang)]
    pub use super::lang::_all::*;

    #[doc(inline)]
    #[cfg(root_media)]
    pub use super::media::_all::*;

    #[doc(inline)]
    #[cfg(root_num)]
    pub use super::num::_all::*;

    #[doc(inline)]
    #[cfg(root_phys)]
    pub use super::phys::_all::*;

    #[doc(inline)]
    #[cfg(feature = "run")]
    pub use super::run::_all::*;

    #[doc(inline)]
    #[cfg(root_sys)]
    pub use super::sys::_all::*;

    #[doc(inline)]
    #[cfg(root_text)]
    pub use super::text::_all::*;

    #[doc(inline)]
    #[cfg(root_ui)]
    pub use super::ui::_all::*;

    #[doc(inline)]
    #[cfg(root_work)]
    pub use super::work::_all::*;
}

#[allow(unused_imports)]
pub(crate) use _crate_internals::*;
// NOTE: module-level `#[rustfmt::skip]` breaks macro import resolution here.
mod _crate_internals {
    //! Crate-internal, hidden items.
    #![allow(unused_imports)]

    pub(crate) use super::boot::_crate_internals::*;

    #[cfg(root_code)]
    pub(crate) use super::code::_crate_internals::*;

    #[cfg(root_data)]
    pub(crate) use super::data::_crate_internals::*;

    #[cfg(root_error)]
    pub(crate) use super::error::_crate_internals::*;

    #[cfg(root_geom)]
    pub(crate) use super::geom::_crate_internals::*;

    #[cfg(root_lang)]
    pub(crate) use super::lang::_crate_internals::*;

    #[cfg(root_media)]
    pub(crate) use super::media::_crate_internals::*;

    #[cfg(root_num)]
    pub(crate) use super::num::_crate_internals::*;

    #[cfg(root_phys)]
    pub(crate) use super::phys::_crate_internals::*;

    #[cfg(feature = "run")]
    pub(crate) use super::run::_crate_internals::*;

    #[cfg(root_sys)]
    pub(crate) use super::sys::_crate_internals::*;

    #[cfg(root_text)]
    pub(crate) use super::text::_crate_internals::*;

    #[cfg(root_ui)]
    pub(crate) use super::ui::_crate_internals::*;

    #[cfg(root_work)]
    pub(crate) use super::work::_crate_internals::*;

    #[cfg(root_yard)]
    pub(crate) use super::yard::_crate_internals::*;
}

#[doc(hidden)]
#[allow(unused_imports)]
pub use __hidden::*;
#[doc(hidden)]
pub mod __hidden {
    //! Workspace-public, hidden items.
    #![allow(unused_imports)]

    #[doc(hidden)]
    pub use super::boot::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_code)]
    pub use super::code::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_data)]
    pub use super::data::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_geom)]
    pub use super::geom::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_lang)]
    pub use super::lang::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_media)]
    pub use super::media::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_num)]
    pub use super::num::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_sys)]
    pub use super::sys::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_text)]
    pub use super::text::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_work)]
    pub use super::work::_hidden::*;

    #[doc(hidden)]
    #[cfg(root_yard)]
    pub use super::yard::_hidden::*;
}

// highlights
#[doc(inline)]
#[allow(unused_imports)]
pub use _reexports::*;
#[rustfmt::skip]
mod _reexports { // 39
    #![allow(unused_imports)]

    // code: 3
    #[doc(inline)]
    #[cfg(root_code)]
    pub use super::code::const_assert;
    #[doc(inline)]
    pub use super::boot::{ConstInit, unwrap};

    // data: 5
    #[doc(inline)] #[cfg(root_data)]
    pub use super::data::{WordTry, arena, handle, pool};
    #[doc(inline)] #[cfg(root_data)]
    #[cfg(feature = "byte")]
    pub use super::data::ByteCursor;

    // error: 0
    // pub use super::error::{};

    // geom: 4
    #[doc(inline)] #[cfg(root_geom)]
    pub use super::geom::{Angle, Extent, Point, Region};

    // lang: 1
    #[doc(inline)] #[cfg(root_lang)]
    #[cfg(feature = "script")]
    pub use super::lang::ScriptMachine;

    // media: 2
    #[doc(inline)] #[cfg(root_media)]
    #[cfg(feature = "draw")]
    pub use super::media::Canvas;
    #[doc(inline)] #[cfg(root_media)]
    #[cfg(feature = "pcm")]
    pub use super::media::PcmBuf;

    // num: 5
    #[doc(inline)] #[cfg(root_num)]
    pub use super::num::{Cast, Cmp, Interval, RandTry, Ratio};

    // phys: 2
    #[doc(inline)] #[cfg(root_phys)]
    #[cfg(feature = "time")]
    pub use super::phys::{TimeDelta, TimeSource};

    // run: 2
    #[doc(inline)]
    #[cfg(feature = "run")]
    pub use super::run::{RunApp, RunDriver};

    // sys: 5
    #[doc(inline)] #[cfg(root_sys)]
    pub use super::sys::{Slice, TextOut};
    #[doc(inline)] #[cfg(root_sys)]
    #[cfg(all(feature = "_linux_abi", not(target_pointer_width = "16")))]
    pub use super::sys::Linux;
    #[doc(inline)] #[cfg(root_sys)]
    #[cfg(feature = "term")]
    pub use super::sys::TermGrid;
    #[doc(inline)] #[cfg(root_sys)]
    #[cfg(all(feature = "web", not(windows), not(feature = "safe_sys")))]
    pub use super::sys::Web;

    // text: 6
    #[doc(inline)] #[cfg(root_text)]
    pub use super::text::{CharIter, Str, StringU8, format_buf};
    #[doc(inline)] #[cfg(root_text)]
    #[cfg(feature = "grapheme")]
    pub use super::text::GraphemeMachine;
    #[doc(inline)] #[cfg(root_text)]
    #[cfg(feature = "parse")]
    pub use super::text::TextScanner;

    // ui: 2
    #[doc(inline)] #[cfg(root_ui)]
    #[cfg(feature = "event")]
    pub use super::ui::Event;
    #[doc(inline)] #[cfg(root_ui)]
    #[cfg(feature = "ui")]
    pub use super::ui::TextInput;

    // work: 2
    #[doc(inline)] #[cfg(root_work)]
    #[cfg(all(feature = "process", feature = "std"))]
    pub use super::work::{CommandFlow, cmd};
}
