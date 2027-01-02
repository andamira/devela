use crate::{_reexport, _tags};

pub use {dom_float::*, fin_ord::*, grain_niche::*, grain_simd::*, quant_cont::*};

pub(crate) mod dom_float {
    use super::*;

    /* enums */

    _reexport! { rust: core::num,
        location: "num/dom/float" => enum FloatCategory,
        tag: _tags!(NUM),
        test_size_of2(FloatCategory = 1 align 1; niche Option),
        doc: "A classification of floating point numbers.",
        @FpCategory as FloatCategory
    }

    /* structs */

    // FIXME WAIT [f16|f128](https://github.com/rust-lang/rust/issues/116909#issuecomment-2595319840)
    // #[doc = crate::_tags!(primitive)]
    // /// <span class="stab portability" title="re-exported from rust's `core`">`core`</span>
    // /// A 16-bit floating-point type.
    // // NOTE: this reexport type is not recognized implicity by rustdoc, is it a BUG?
    // // TODO: minimal example and the search/make an ISSUE in rust-repo
    // #[allow(non_camel_case_types)]
    // #[cfg(feature = "nightly_float")]
    // #[cfg_attr(nightly_doc, doc(cfg(feature = "nightly_float")))]
    // pub type f16 = ::core::primitive::f16;
    // _reexport! { rust: core::primitives, extra_features: "nightly_float",
    //     tag: crate::_tags!(primitive),
    //     doc: "A 16-bit floating-point type.",
    //     f16
    // }
}

pub(crate) mod fin_ord {
    use super::*;

    /* structs */

    _reexport! { rust: core::cmp,
        location: "num/fin/ord" => struct Reverse, tag: _tags!(num ord),
        doc: "A helper struct for reverse ordering.",
        Reverse
    }

    /* enums */

    _reexport! { rust: core::cmp,
        location: "num/fin/ord" => enum Ordering, tag: _tags!(num ord result),
        test_size_of2(Ordering = 1 align 1; niche Option),
        doc: "The result of a comparison between two values.",
        Ordering
    }

    /* traits */

    // NOTE: the following traits and the corresponding derive macros have the same name:

    _reexport! { rust: core::cmp,
        location: "num/fin/ord" => trait Eq, tag: _tags!(num),
        doc: "Trait for comparisons corresponding to
            [equivalence relations](https://en.wikipedia.org/wiki/Equivalence_relation). (Derivable)",
        Eq
    }
    _reexport! { rust: core::cmp,
        location: "num/fin/ord" => trait PartialEq, tag: _tags!(num),
        doc: "Trait for comparisons using the equality operator. (Derivable)",
        PartialEq
    }

    _reexport! { rust: core::cmp,
        location: "num/fin/ord" => trait Ord, tag: _tags!(num ord),
        doc: "Trait for types that form a
            [total order](https://en.wikipedia.org/wiki/Total_order). (Derivable)",
        Ord
    }
    _reexport! { rust: core::cmp,
        location: "num/fin/ord" => trait PartialOrd, tag: _tags!(num ord),
        doc: "Trait for types that form a
            [partial order](https://en.wikipedia.org/wiki/Partial_order). (Derivable)",
        PartialOrd
    }
}

pub(crate) mod grain_niche {
    use super::*;

    /* structs */

    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct TryFromIntError, tag: _tags!(num error),
        test_size_of2(TryFromIntError = 1 align 1; niche Option),
        doc: "The error type returned when a checked integral type conversion fails.",
        TryFromIntError // IMPROVE: recreate
    }

    /* structs: niche behaviors */

    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct Saturating, tag: _tags!(num),
        doc: "Provides intentionally-saturating arithmetic on `T`.",
        Saturating
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct Wrapping, tag: _tags!(num),
        doc: "Provides intentionally-wrapped arithmetic on `T`.",
        Wrapping
    }

    /* structs: memory-optimization */

    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroI8 = 1 align 1; niche Option),
        doc: "A signed 8-bit integer that is known not to equal zero.",
        NonZeroI8
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroI16 = {
            64: 2 align 2, 32: 2 align 2, 16a1: 2 align 1, 16a2: 2 align 2,
        }; niche Option),
        doc: "A signed 16-bit integer that is known not to equal zero.",
        NonZeroI16
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroI32 = {
            64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
        }; niche Option),
        doc: "A signed 32-bit integer that is known not to equal zero.",
        NonZeroI32
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroI64 = {
            64: 8 align 8, 32: 8 align 8, 32a4: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
        }; niche Option),
        doc: "A signed 64-bit integer that is known not to equal zero.",
        NonZeroI64
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroI128 = {
            64: 16 align 16, 32: 16, 32a4: 16 align 16, 16a1: 16 align 1, 16a2: 16 align 2,
        }; niche Option),
        doc: "A signed 128-bit integer that is known not to equal zero.",
        NonZeroI128
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroIsize = {
            64: 8 align 8, 32: 4 align 4, 16a1: 2 align 1, 16a2: 2 align 2,
        }; niche Option),
        doc: "A signed pointer-sized integer that is known not to equal zero.",
        NonZeroIsize
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroU8 = 1 align 1; niche Option),
        doc: "An unsigned 8-bit integer that is known not to equal zero.",
        NonZeroU8
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroU16 = {
            64: 2 align 2, 32: 2 align 2, 16a1: 2 align 1, 16a2: 2 align 2,
        }; niche Option),
        doc: "An unsigned 16-bit integer that is known not to equal zero.",
        NonZeroU16
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroU32 = {
            64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
        }; niche Option),
        doc: "An unsigned 32-bit integer that is known not to equal zero.",
        NonZeroU32
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroU64 = {
            64: 8 align 8, 32: 8 align 8, 32a4: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
        }; niche Option),
        doc: "An unsigned 64-bit integer that is known not to equal zero.",
        NonZeroU64
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroU128 = {
            64: 16 align 16, 32: 16, 32a4: 16 align 16, 16a1: 16 align 1, 16a2: 16 align 2,
        }; niche Option),
        doc: "An unsigned 128-bit integer that is known not to equal zero.",
        NonZeroU128
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        test_size_of2(NonZeroUsize = {
            64: 8 align 8, 32: 4 align 4, 16a1: 2 align 1, 16a2: 2 align 2,
        }; niche Option),
        doc: "An unsigned pointer-sized integer that is known not to equal zero.",
        NonZeroUsize
    }
    _reexport! { rust: core::num,
        location: "num/grain/niche" => struct NonZero, tag: _tags!(num niche),
        doc: "A value that is known not to equal zero.",
        NonZero
    }
}

pub(crate) mod grain_simd {
    use super::*;

    // DOCS: https://doc.rust-lang.org/stable/core/simd/
    // WAIT: [portable_simd](https://github.com/rust-lang/rust/issues/86656)
    #[cfg(nightly_simd)]
    pub use nightly_simd::*;
    #[cfg(nightly_simd)]
    mod nightly_simd {
        use super::*;

        /* structs */

        // _reexport! { rust: core::simd,
        //     location: "num/grain/simd" => struct Mask,
        //     tag: _tags!(num),
        //     doc: "A SIMD vector mask for `N` elements of width specified by `Element`.",
        //     @Mask as SimdMask
        // }
        _reexport! { rust: core::simd,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => struct Simd, tag: _tags!(num),
            doc: "A SIMD vector with the shape of `[T; N]` but the operations of `T`.",
            Simd
        }

        /* traits */

        // cmp
        _reexport! { rust: core::simd::cmp,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdOrd, tag: _tags!(num ord),
            doc: "Parallel `Ord`.",
            SimdOrd
        }
        _reexport! { rust: core::simd::cmp,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdPartialEq, tag: _tags!(num),
            doc: "Parallel `PartialEq`.",
            SimdPartialEq
        }
        _reexport! { rust: core::simd::cmp,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdPartialOrd, tag: _tags!(num ord),
            doc: "Parallel PartialOrd.",
            SimdPartialOrd
        }

        // num
        _reexport! { rust: core::simd::num,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdFloat, tag: _tags!(num),
            doc: "Operations on SIMD vectors of floats.",
            SimdFloat
        }
        _reexport! { rust: core::simd::num,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdInt, tag: _tags!(num),
            doc: "Operations on SIMD vectors of signed integers.",
            SimdInt
        }
        _reexport! { rust: core::simd::num,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdUint, tag: _tags!(num),
            doc: "Operations on SIMD vectors of unsigned integers.",
            SimdUint
        }

        // ptr
        _reexport! { rust: core::simd::ptr,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdConstPtr, tag: _tags!(num lifetime),
            doc: "Operations on SIMD vectors of constant pointers.",
            SimdConstPtr
        }
        _reexport! { rust: core::simd::ptr,
            extra_flags:(nightly_simd),
            location: "num/grain/simd" => trait SimdMutPtr, tag: _tags!(num lifetime),
            doc: "Operations on SIMD vectors of mutable pointers.",
            SimdMutPtr
        }
    }
}

pub(crate) mod quant_cont {
    use super::*;

    /* macros */

    // FLAG_DISABLED:nightly_autodiff
    // _reexport! { rust: core::autodiff,
    //     location: "code/util" => macro autodiff, extra_flags:(nightly_autodiff),
    //     doc: "Automatic Differentiation macro.", autodiff
    // }
}
