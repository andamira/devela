//
//! Defines [`BitfieldExample`]
//

crate::bitfield! {
    #[doc = crate::_tags!(example bit mem data_structure)]
    /// A compact packet header.
    #[doc = crate::_doc_meta!{
        location("data/codec/bin", macro bitfield),
        test_size_of2(BitfieldExample = {
            64: 2 align 2, 32: 2 align 2, 16a1: 2 align 1, 16a2: 2 align 2,
        }; niche !Option),
    }]
    /// It has been generated with the [`bitfield!`][crate::bitfield] macro like this:
    /// ```
    /// use devela::bitfield;
    ///
    /// bitfield! {
    ///     /// A compact packet header.
    ///     pub struct BitfieldExample(u16) {
    ///         KIND    = 0..=3;
    ///         VERSION = 4..=7;
    ///         LENGTH  = 8..=15;
    ///     }
    /// }
    /// ```
    pub struct BitfieldExample(u16) {
        KIND    = 0..=3;
        VERSION = 4..=7;
        LENGTH  = 8..=15;
    }
}
