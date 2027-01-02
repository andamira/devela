//
//! Implements traits for the unit type [`()`] to represent the absence of data.
//

#[doc = crate::_tags!(no data)]
/// Represents the absence of some data.
#[doc = crate::_doc_meta!{
    location("data/value", type NoData),
    test_size_of2(NoData = 0 align 1),
}]
pub type NoData = ();
