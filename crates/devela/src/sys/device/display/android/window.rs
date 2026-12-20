//! Borrowed native window and software frame.

#[crate::macro_apply(crate::_android)]
use super::_raw::*;
use core::{ffi::c_void, marker::PhantomData, mem::MaybeUninit, ptr::NonNull, slice};

#[doc = crate::_tags!(android display error)]
/// A failure while configuring or presenting an Android window.
#[doc = crate::_doc_meta!{
    location("sys/device/display/android", enum AndroidWindowError),
    test_size_of(AndroidWindowError = 8|64; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AndroidWindowError {
    /// The native buffer geometry request failed.
    Geometry(i32),
    /// The native window could not be locked.
    Lock(i32),
    /// The buffer is neither RGBA8888 nor RGBX8888.
    Format(i32),
    /// Invalid pointer, dimensions or row stride.
    InvalidBuffer,
    /// The native window could not be posted.
    Post(i32),
}

#[doc = crate::_tags!(android display)]
/// Exclusive, non-owning access to a live ANativeWindow.
#[doc = crate::_doc_meta!{
    location("sys/device/display/android", struct AndroidWindow),
    #[cfg(target_pointer_width = "32")]
    test_size_of(AndroidWindow<'_> = 4|32; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(AndroidWindow<'_> = 8|64; niche Option),
}]
#[derive(Debug)]
pub struct AndroidWindow<'a> {
    #[allow(dead_code, reason = "only read by Android window calls")]
    ptr: NonNull<c_void>,
    borrow: PhantomData<&'a mut c_void>,
}

#[crate::macro_apply(crate::_android)]
impl<'a> AndroidWindow<'a> {
    /// Borrows a native window without acquiring a reference.
    ///
    /// # Safety
    /// A non-null pointer must identify a live ANativeWindow available for
    /// exclusive software rendering throughout the borrow. End the borrow
    /// before returning from the window destruction callback.
    pub unsafe fn from_raw(window: *mut c_void) -> Option<Self> {
        NonNull::new(window).map(|ptr| Self { ptr, borrow: PhantomData })
    }

    /// Requests RGBA8888 buffers at the window's current size.
    pub fn request_rgba8888(&mut self) -> Result<(), AndroidWindowError> {
        // SAFETY: the window is exclusively borrowed. Zero dimensions follow the window.
        match unsafe { ANativeWindow_setBuffersGeometry(self.ptr.as_ptr(), 0, 0, RGBA_8888) } {
            0 => Ok(()),
            e => Err(AndroidWindowError::Geometry(e)),
        }
    }

    /// Locks, clears visible pixels to opaque RGB, draws and posts one frame.
    ///
    /// The buffer is returned even on validation failure or unwinding.
    /// No pixel data is retained between calls.
    pub fn with_surface_frame<T>(
        &mut self,
        background: [u8; 3],
        draw: impl FnOnce(&mut AndroidSurfaceFrame<'_>) -> T,
    ) -> Result<T, AndroidWindowError> {
        let w = self.ptr.as_ptr();
        let mut buf = MaybeUninit::<Buffer>::zeroed();
        // SAFETY: writable output, live window and a full-frame update.
        let status = unsafe { ANativeWindow_lock(w, buf.as_mut_ptr(), core::ptr::null_mut()) };
        if status != 0 {
            return Err(AndroidWindowError::Lock(status));
        }
        let lock = Locked(w);
        // SAFETY: a successful lock grants exclusive storage up to the post.
        let mut frame = unsafe { AndroidSurfaceFrame::new(&lock, buf.assume_init(), background)? };
        let value = draw(&mut frame);
        lock.post()?;
        Ok(value)
    }
}

#[crate::macro_apply(crate::_android)]
struct Locked(*mut c_void);
#[crate::macro_apply(crate::_android)]
impl Locked {
    fn post(self) -> Result<(), AndroidWindowError> {
        let w = self.0;
        core::mem::forget(self);
        // SAFETY: consumes the only guard for this successful lock.
        match unsafe { ANativeWindow_unlockAndPost(w) } {
            0 => Ok(()),
            e => Err(AndroidWindowError::Post(e)),
        }
    }
}
#[crate::macro_apply(crate::_android)]
impl Drop for Locked {
    fn drop(&mut self) {
        // SAFETY: only reached if post was skipped.
        unsafe { ANativeWindow_unlockAndPost(self.0) };
    }
}

#[doc = crate::_tags!(android display runtime)]
/// A locked Android software frame with top-down rows of RGBA or RGBX bytes.
#[doc = crate::_doc_meta!{
    location("sys/device/display/android", struct AndroidSurfaceFrame),
    #[cfg(target_pointer_width = "32")]
    test_size_of(AndroidSurfaceFrame<'_> = 20|160; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(AndroidSurfaceFrame<'_> = 40|320; niche Option),
}]
pub struct AndroidSurfaceFrame<'a> {
    pixels: &'a mut [MaybeUninit<[u8; 4]>],
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> AndroidSurfaceFrame<'a> {
    #[crate::macro_apply(crate::_android)]
    // SAFETY: b must describe the uniquely locked buffer owned by this guard.
    unsafe fn new(
        _: &'a Locked,
        b: Buffer,
        background: [u8; 3],
    ) -> Result<Self, AndroidWindowError> {
        use AndroidWindowError as E;
        if !matches!(b.format, RGBA_8888 | RGBX_8888) {
            return Err(E::Format(b.format));
        }
        if b.bits.is_null() || b.width <= 0 || b.height <= 0 || b.stride < b.width {
            return Err(E::InvalidBuffer);
        }
        let (width, height, stride) = (b.width as usize, b.height as usize, b.stride as usize);
        let len = (height - 1)
            .checked_mul(stride)
            .and_then(|n| n.checked_add(width))
            .filter(|&n| n <= isize::MAX as usize / 4)
            .ok_or(E::InvalidBuffer)?;
        // SAFETY: byte alignment, checked span through the final visible pixel.
        // Foreign memory can be uninitialized, including padding between rows.
        let pixels = unsafe { slice::from_raw_parts_mut(b.bits.cast(), len) };
        let mut frame = Self { pixels, width, height, stride };
        frame.clear(background);
        Ok(frame)
    }

    /// Visible width in pixels.
    pub const fn width(&self) -> u32 {
        self.width as u32
    }
    /// Visible height in pixels.
    pub const fn height(&self) -> u32 {
        self.height as u32
    }
    /// Distance between consecutive row starts in pixels.
    pub const fn stride(&self) -> u32 {
        self.stride as u32
    }

    #[allow(dead_code, reason = "used by Android and draw")]
    fn clear(&mut self, [r, g, b]: [u8; 3]) {
        for row in self.pixels.chunks_mut(self.stride) {
            row[..self.width].fill(MaybeUninit::new([r, g, b, 255]));
        }
    }

    /// Borrows one visible row, excluding padding. Keep the fourth byte opaque.
    pub fn row_mut(&mut self, y: u32) -> Option<&mut [[u8; 4]]> {
        if y >= self.height() {
            return None;
        }
        let offset = y as usize * self.stride;
        let row = &mut self.pixels[offset..offset + self.width];
        // SAFETY: clear initializes every visible pixel before the frame escapes.
        Some(unsafe { slice::from_raw_parts_mut(row.as_mut_ptr().cast(), row.len()) })
    }
}

#[cfg(feature = "draw")]
use crate::{Canvas, Extent2, Position2, RegionS2};

#[cfg(feature = "draw")]
impl Canvas for AndroidSurfaceFrame<'_> {
    type Unit = u32;
    type Color = [u8; 3];
    type Error = core::convert::Infallible;

    fn canvas_extent(&self) -> Extent2<u32> {
        Extent2::new([self.width(), self.height()])
    }
    fn canvas_clear(&mut self, color: [u8; 3]) -> Result<(), Self::Error> {
        self.clear(color);
        Ok(())
    }
    fn canvas_set_color(
        &mut self,
        p: Position2<u32>,
        [r, g, b]: [u8; 3],
    ) -> Result<(), Self::Error> {
        if let Some(pixel) = self.row_mut(p.y()).and_then(|row| row.get_mut(p.x() as usize)) {
            *pixel = [r, g, b, 255];
        }
        Ok(())
    }
    fn canvas_fill_region(
        &mut self,
        rect: RegionS2<u32>,
        [r, g, b]: [u8; 3],
    ) -> Result<(), Self::Error> {
        let x = rect.x().min(self.width()) as usize;
        let end = rect.x().saturating_add(rect.w()).min(self.width()) as usize;
        let bottom = rect.y().saturating_add(rect.h()).min(self.height());
        for y in rect.y()..bottom {
            if let Some(row) = self.row_mut(y) {
                row[x..end].fill([r, g, b, 255]);
            }
        }
        Ok(())
    }
}

#[cfg(all(feature = "draw", feature = "image"))]
impl crate::CanvasRaster for AndroidSurfaceFrame<'_> {}
