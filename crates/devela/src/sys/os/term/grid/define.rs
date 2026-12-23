//
//! Defines [`TermGrid`].
//

use crate::{Extent2, PhantomData};

#[doc = crate::_tags!(term data_structure)]
/// A dense row-major grid of terminal-space elements.
#[doc = crate::_doc_meta!{
    location("sys/os/term/grid", struct TermGrid),
}]
/// The grid occupies the first `width × height` elements of its storage.
/// Any remaining storage is retained but lies outside the grid.
///
/// # Methods
///
/// - [Construction and structural access](#construction-and-structural-access)
///   - [new](#method.new).
///   - [extent](#method.extent).
///   - [width](#method.width).
///   - [height](#method.height).
///   - [len](#method.len).
///   - [is_empty](#method.is_empty).
///   - [storage](#method.storage)
///     ([*into*](#method.into_storage), [*slice*](#method.storage_slice)).
///   - [as_slice](#method.as_slice).
///   - [spare_len](#method.spare_len).
///
/// - [Coordinate queries](#coordinate-queries)
///   - [contains](#method.contains).
///   - [index_of](#method.index_of).
///   - [position_of](#method.position_of).
///   - [get](#method.get) ([*xy*](#method.get_xy)).
///   - [row](#method.row).
///   - [view_rows](#method.view_rows).
///
/// - [Mutable access](#mutable-access)
///   - [as_mut_slice](#method.as_mut_slice).
///   - [storage_slice_mut](#method.storage_slice_mut).
///   - [get_mut](#method.get_mut) ([*xy*](#method.get_xy_mut)).
///   - [row_mut](#method.row_mut).
///   - [set](#method.set) ([*xy*](#method.set_xy)).
///
/// - [Text drawing](#text-drawing)
///   - [write_str_at](#method.write_str_at)
///   - [write_str_xy](#method.write_str_xy)
///   - [write_clusters_at](#method.write_clusters_at)
///   - [write_clusters_xy](#method.write_clusters_xy)
///
/// - [Copy-oriented operations](#copy-oriented-operations)
///   - [fill](#method.fill).
///   - [resize_with](#method.resize_with).
///   - [get_copy](#method.get_copy) ([*xy*](#method.get_xy_copy)).
///
/// - [Images](#images)
///   - [draw_indexed](#method.draw_indexed)
///     <sup>`braille`, `color`, `image`, `unitile`</sup>.
///
/// - [Region drawing](#region-drawing)
///   - [fill_region](#method.fill_region).
///   - [hline](#method.hline).
///   - [vline](#method.vline).
///   - [frame](#method.frame).
///
/// - [Grid transfer](#grid-transfer)
///   - [blit_at](#method.blit_at).
///   - [blit_region_at](#method.blit_region_at).
//
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TermGrid<E, S> {
    pub(super) storage: S,
    pub(super) extent: Extent2<usize>,
    pub(super) len: usize,
    pub(super) _element: PhantomData<fn() -> E>,
}
