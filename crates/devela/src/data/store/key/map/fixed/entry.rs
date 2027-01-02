//
//! Defines [`MapFixedEntry`].
//

#[doc = crate::_tags!(data_structure)]
/// Represents an entry in a [fixed-capacity map]
/// allowing in-place mutation or insertion.
#[doc = crate::_doc_meta!{
    location("data/store/key/map", enum MapFixedEntry),
    test_size_of2(MapFixedEntry<char> = {
        64: 16 align 8, 32: 8 align 4, 16a1: 3 align 1, 16a2: 4 align 2,
    }; niche Option),
}]
/// [fixed-capacity map]: crate::map!
#[derive(Debug)]
pub enum MapFixedEntry<'a, V> {
    /// An entry that contains a value.
    ///
    /// Provides a mutable reference to the stored value, allowing in-place modification.
    Occupied(&'a mut V),
    /// An entry that is vacant and can be used for insertion.
    ///
    /// Stores the index where a new value should be inserted.
    Vacant(usize),
}
