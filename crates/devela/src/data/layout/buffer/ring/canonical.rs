//
//! Defines [`BufferRingU8`].
//

crate::buffer_ring!(
    #[doc = crate::_tags!(data_structure)]
    #[cfg_attr(nightly_doc, doc(cfg(any(feature = "buffer", feature = "event"))))]
    /// A fixed-capacity ring buffer using `u8` indices.
    #[doc = crate::_doc_meta!{
        location("data/layout/buffer", struct BufferRingU8),
        test_size_of2(BufferRingU8<i8, [i8; 8]> = 10 align 1; niche !Option),
    }]
    /// This is the canonical small ring buffer type for queues and short
    /// circular buffers with capacities up to `255`.
    ///
    /// It is generated with [`buffer_ring!`][crate::buffer_ring] and implements the static
    /// `array` and `option` storage backends.
    ///
    /// Use the `array` backend for fully initialized storage such as `[u8; CAP]`.
    /// Use the `option` backend for moving arbitrary values through
    /// `[Option<T>; CAP]` without replacement values.
    ///
    /// See [`BufferRingStaticExample`][crate::BufferRingStaticExample]
    /// for the full generated method surface.
    pub struct BufferRingU8: (u8);
    array, option
);
