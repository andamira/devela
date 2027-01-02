//
//!
//
// TOC
// * typed-sample family
//   - trait RasterView
//   - trait RasterBuf
//   - trait Raster
// * byte-view family
//   - trait RasterViewBytes
//   - trait RasterBufBytes
// * typed packed adapter
//   - (trait RasterSampleBytes)
//   - (trait Sealed)
//   - trait RasterSamplePacked
//   - trait RasterViewPacked
// * helpers

#[cfg(feature = "unsafe_layout")]
use crate::MemPod;
use crate::{Boundary1d, Extent2, Position2, RasterElement, RasterGrid, is};

/* typed-sample family */

#[doc = crate::_tags!(image)]
/// A dense 2D raster view over contiguous samples.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster", trait RasterView),
}]
/// This is the minimal read contract for typed raster consumption and export.
///
/// The samples form one row-major, top-down image. The first sample belongs
/// to the upper-left pixel, and complete rows proceed from upper to lower.
///
/// It does not imply mutability, ownership, resizing, or any byte layout.
///
/// # Invariants
///
/// `raster_samples().len()` must equal `width * height`,
/// where the dimensions are returned by `raster_extent()`.
pub trait RasterView {
    /// The stored sample or packed pixel type.
    type Sample;

    /// Returns the logical raster extent in samples.
    fn raster_extent(&self) -> Extent2<u32>;
    /// Returns the dense sample slice in row-major order.
    fn raster_samples(&self) -> &[Self::Sample];

    /* provided */

    /// Returns the sample at `coord`.
    ///
    /// Coordinates use canonical raster space: upper-left origin,
    /// positive x rightward, positive y downward.
    fn raster_get(&self, coord: Position2<u32>) -> Option<&Self::Sample> {
        let index = RasterGrid::new(self.raster_extent()).cell_index(coord)?;
        is! { index > usize::MAX as u64, return None }
        self.raster_samples().get(index as usize)
    }
}

#[rustfmt::skip]
#[doc = crate::_tags!(image)]
/// Exclusive access to a dense 2D raster over contiguous samples.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster", trait RasterBuf),
}]
/// This extends [`RasterView`] with direct mutable access to the dense sample
/// storage.
///
/// It is suitable for drawing into existing raster memory.
/// It does not imply retained ownership or successful resizing.
pub trait RasterBuf: RasterView {
    /// Returns the dense mutable sample slice in row-major order.
    fn raster_samples_mut(&mut self) -> &mut [Self::Sample];

    /* provided */

    /// Fills the whole raster with one sample value.
    fn raster_fill(&mut self, sample: Self::Sample) where Self::Sample: Clone {
        self.raster_samples_mut().fill(sample);
    }
    /// Returns exclusive access to the sample at `coord`.
    fn raster_get_mut(&mut self, coord: Position2<u32>) -> Option<&mut Self::Sample> {
        let index = RasterGrid::new(self.raster_extent()).cell_index(coord)?;
        is! { index > usize::MAX as u64, return None }
        self.raster_samples_mut().get_mut(index as usize)
    }
    /// Repaints the cells of `elements`, with the samples returned by `paint`.
    ///
    /// `paint` receives each element, with its coordinates and coverage, and the
    /// current sample of its cell. Elements outside the raster are skipped.
    ///
    /// # Examples
    /// ```
    /// use devela::{Coverage8, Extent2, RasterBuf, RasterElement, RasterFormat};
    /// use devela::{RasterSlice, pos};
    ///
    /// let mut pixels = [100_u8; 4];
    /// let size = Extent2::new([4, 1]);
    /// let mut raster = RasterSlice::dense_mut(RasterFormat::GRAY8, size, &mut pixels).unwrap();
    ///
    /// let elements = [
    ///     RasterElement::full(pos![1, 0]),
    ///     RasterElement::new(pos![2, 0], Coverage8::new(51)),
    ///     RasterElement::full(pos![4, 0]), // outside
    /// ];
    /// raster.raster_paint_elements(elements, |element, under| {
    ///     under + element.coverage().scale_u8(200 - under)
    /// });
    /// assert_eq!(pixels, [100, 200, 120, 100]);
    /// ```
    fn raster_paint_elements(
        &mut self,
        elements: impl IntoIterator<Item = RasterElement>,
        mut paint: impl FnMut(RasterElement, Self::Sample) -> Self::Sample,
    ) where
        Self: Sized,
        Self::Sample: Copy,
    {
        for element in elements {
            if let Some(sample) = self.raster_get_mut(element.coord()) {
                *sample = paint(element, *sample);
            }
        }
    }
}

#[doc = crate::_tags!(image)]
/// A retained dense raster that owns its sample storage.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster", trait Raster),
}]
/// This is the practical CPU-side raster contract for surfaces that keep pixels
/// across frames and may need to reshape their backing memory.
///
/// It includes creation, direct mutable access, and reshaping.
pub trait Raster: RasterBuf {
    /// The error produced when a target extent cannot be realized.
    type ResizeError;

    /// Creates a raster with the given extent, filled with `fill`.
    fn raster_new(extent: Extent2<u32>, fill: Self::Sample) -> Result<Self, Self::ResizeError>
    where
        Self: Sized,
        Self::Sample: Clone;
    /// Reshapes the raster to `extent`, filling newly exposed samples with `fill`.
    fn raster_resize(
        &mut self,
        extent: Extent2<u32>,
        fill: Self::Sample,
    ) -> Result<(), Self::ResizeError>
    where
        Self::Sample: Clone;
}

/* byte-view family */

#[doc = crate::_tags!(image)]
/// A 2D byte raster view with explicit storage layout.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster", trait RasterViewBytes),
}]
/// This is the safe byte-first bridge for presentation and backend upload.
///
/// It is for rasters whose consumer needs raw bytes,
/// stored pixel width, scanline stride, and row orientation.
///
/// It is a sibling of [`RasterView`], not a replacement for it.
pub trait RasterViewBytes {
    /// Returns the logical raster extent in samples or pixels.
    fn raster_extent_bytes(&self) -> Extent2<u32>;

    /// Returns the logical raster depth in bits.
    ///
    /// This may differ from the stored bits per pixel.
    /// For example, a 32-bit stored XRGB pixel may have a logical depth of 24.
    fn raster_depth(&self) -> u8;

    /// Returns the raw raster bytes.
    fn raster_bytes(&self) -> &[u8];

    /// Returns the stored bytes occupied by one pixel.
    fn raster_bytes_per_pixel_bytes(&self) -> usize;

    /// Returns the stored bytes between the starts of consecutive rows.
    fn raster_bytes_per_line(&self) -> usize;

    /// Returns the boundary corresponding to the first stored row.
    fn raster_row_start_bytes(&self) -> Boundary1d;

    /* provided */

    /// Returns the stored bytes of the pixel at `coord`.
    ///
    /// Coordinates use canonical raster space: upper-left origin,
    /// positive x rightward, positive y downward.
    fn raster_get_bytes(&self, coord: Position2<u32>) -> Option<&[u8]> {
        let (start, end) = raster_pixel_span_bytes(
            self.raster_extent_bytes(),
            self.raster_bytes_per_pixel_bytes(),
            self.raster_bytes_per_line(),
            self.raster_row_start_bytes(),
            coord,
        )?;
        self.raster_bytes().get(start..end)
    }

    /// Returns the total exposed byte length.
    fn raster_len_bytes(&self) -> usize {
        self.raster_bytes().len()
    }

    /// Returns the stored bits occupied by one pixel.
    ///
    /// This is storage width, including padding bits, rather than logical depth.
    fn raster_bits_per_pixel_bytes(&self) -> Option<u16> {
        let bits = self.raster_bytes_per_pixel_bytes().checked_mul(8)?;
        u16::try_from(bits).ok()
    }
}
impl<T> RasterViewBytes for T
where
    T: RasterViewPacked,
    T::Sample: RasterSampleBytes,
{
    fn raster_extent_bytes(&self) -> Extent2<u32> {
        self.raster_extent()
    }
    fn raster_depth(&self) -> u8 {
        RasterViewPacked::raster_depth(self)
    }
    fn raster_bytes(&self) -> &[u8] {
        <T::Sample as RasterSampleBytes>::slice_as_bytes(self.raster_samples())
    }
    fn raster_bytes_per_pixel_bytes(&self) -> usize {
        RasterViewPacked::raster_bytes_per_pixel(self)
    }
    fn raster_bytes_per_line(&self) -> usize {
        RasterViewPacked::raster_bytes_per_line(self)
    }
    fn raster_row_start_bytes(&self) -> Boundary1d {
        Boundary1d::Upper // RasterView's typed order is canonical and top-down
    }
}

#[doc = crate::_tags!(image)]
/// Exclusive access to a 2D byte raster with explicit row layout.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster", trait RasterBufBytes),
}]
/// This extends [`RasterViewBytes`] with direct mutable access to the backing
/// bytes used by a backend-native image layout.
pub trait RasterBufBytes: RasterViewBytes {
    /// Returns the raw raster bytes mutably.
    fn raster_bytes_mut(&mut self) -> &mut [u8];

    /* provided */

    /// Returns exclusive access to the stored bytes of the pixel at `coord`.
    fn raster_get_bytes_mut(&mut self, coord: Position2<u32>) -> Option<&mut [u8]> {
        let (start, end) = raster_pixel_span_bytes(
            self.raster_extent_bytes(),
            self.raster_bytes_per_pixel_bytes(),
            self.raster_bytes_per_line(),
            self.raster_row_start_bytes(),
            coord,
        )?;
        self.raster_bytes_mut().get_mut(start..end)
    }
}
impl<T> RasterBufBytes for T
where
    T: RasterBuf + RasterViewPacked,
    T::Sample: RasterSampleBytes,
{
    fn raster_bytes_mut(&mut self) -> &mut [u8] {
        <T::Sample as RasterSampleBytes>::slice_as_bytes_mut(self.raster_samples_mut())
    }
}

/* typed packed adapter */

/// Internal byte-conversion bridge for packed raster sample slices.
///
/// It centralizes how `&[Sample]` and `&mut [Sample]`
/// are exposed as byte slices for the public raster byte-view adapters.
///
/// In safe mode it is only implemented for byte-addressable sample layouts that
/// can be flattened without unsafe reinterpreting, i.e. `u8` and `[u8; N]`.
///
/// With `unsafe_layout`, any `MemPod` sample may also use this bridge.
#[rustfmt::skip]
trait RasterSampleBytes: RasterSamplePacked {
    fn slice_as_bytes(samples: &[Self]) -> &[u8] where Self: Sized;
    fn slice_as_bytes_mut(samples: &mut [Self]) -> &mut [u8] where Self: Sized;
}

#[rustfmt::skip]
#[cfg(not(feature = "unsafe_layout"))]
mod safe_impls {
    impl super::RasterSampleBytes for u8 {
        fn slice_as_bytes(samples: &[Self]) -> &[u8] { samples }
        fn slice_as_bytes_mut(samples: &mut [Self]) -> &mut [u8] { samples }
    }
    impl<const N: usize> super::RasterSampleBytes for [u8; N] {
        fn slice_as_bytes(samples: &[Self]) -> &[u8] { samples.as_flattened() }
        fn slice_as_bytes_mut(samples: &mut [Self]) -> &mut [u8] { samples.as_flattened_mut() }
    }
}
#[cfg(feature = "unsafe_layout")]
impl<T: MemPod> RasterSampleBytes for T {
    fn slice_as_bytes(samples: &[Self]) -> &[u8] {
        let len = core::mem::size_of_val(samples);
        unsafe { core::slice::from_raw_parts(samples.as_ptr().cast::<u8>(), len) }
    }
    fn slice_as_bytes_mut(samples: &mut [Self]) -> &mut [u8] {
        let len = core::mem::size_of_val(samples);
        unsafe { core::slice::from_raw_parts_mut(samples.as_mut_ptr().cast::<u8>(), len) }
    }
}

/// Marker trait to prevent downstream implementations of the `RasterSamplePacked` trait.
trait Sealed {}

#[cfg(feature = "unsafe_layout")]
impl<T: MemPod> Sealed for T {}

#[cfg(not(feature = "unsafe_layout"))]
impl Sealed for u8 {}
#[cfg(not(feature = "unsafe_layout"))]
impl<const N: usize> Sealed for [u8; N] {}

#[doc = crate::_tags!(image)]
/// Marker for packed sample types supported by safe byte reinterpretation.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster", trait RasterSamplePacked),
}]
/// This trait is sealed.
///
/// # Features
/// With the `unsafe_layout` feature enabled, any [`MemPod`] type also qualifies.
///
/// Otherwise it is implemented for selected primitive
/// and fixed-array sample types with known packed layouts.
#[expect(private_bounds, reason = "Sealed trait")]
pub trait RasterSamplePacked: Sealed {}

impl<T: Sealed> RasterSamplePacked for T {}

#[doc = crate::_tags!(image)]
/// A typed raster view whose packed samples can be exposed as bytes.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster", trait RasterViewPacked),
}]
/// This bridges typed sample rasters into [`RasterViewBytes`] when the sample
/// layout is known to be safely byte-addressable.
///
/// It is intended for tightly packed sample rows by default.
/// Backends with padded scanlines may override
/// [`raster_bytes_per_line`][Self::raster_bytes_per_line].
pub trait RasterViewPacked: RasterView
where
    Self::Sample: RasterSamplePacked,
{
    /// Returns the logical storage depth in bits.
    ///
    /// This is a compact backend-style depth value, not necessarily the full
    /// stored bits per pixel. For example, a 32-bit stored pixel may have
    /// logical depth 24.
    fn raster_depth(&self) -> u8;

    /* provided */

    /// Returns the stored bits per pixel.
    ///
    /// This is derived from the packed sample type and includes padding bits.
    fn raster_bits_per_pixel(&self) -> Option<u16> {
        let bits = self.raster_bytes_per_pixel().checked_mul(8)?;
        u16::try_from(bits).ok()
    }
    /// Returns the stored bytes per pixel.
    fn raster_bytes_per_pixel(&self) -> usize {
        size_of::<Self::Sample>()
    }
    /// Returns the stored bytes per scanline.
    ///
    /// Default: tightly packed rows.
    fn raster_bytes_per_line(&self) -> usize {
        let [w, _h] = self.raster_extent().dim;
        w as usize * self.raster_bytes_per_pixel()
    }
}

/* helpers */

fn raster_pixel_span_bytes(
    extent: Extent2<u32>,
    bytes_per_pixel: usize,
    bytes_per_line: usize,
    row_start: Boundary1d,
    coord: Position2<u32>,
) -> Option<(usize, usize)> {
    let [width, height] = extent.dim;
    let [x, y] = coord.dim;
    is! { x >= width || y >= height || bytes_per_pixel == 0, return None }
    let row = match row_start {
        Boundary1d::Upper => y,
        Boundary1d::Lower => height - 1 - y,
    } as usize;
    let start = row
        .checked_mul(bytes_per_line)?
        .checked_add((x as usize).checked_mul(bytes_per_pixel)?)?;
    let end = start.checked_add(bytes_per_pixel)?;
    Some((start, end))
}
