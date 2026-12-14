//
//! Shared errors and format-specific adapters for the `image` dependency.
//

#[cfg(all(test, feature = "image_png"))]
mod _test;
#[cfg(all(test, feature = "image_jpeg"))]
mod _test_jpeg;

#[cfg(feature = "image")]
mod error;
#[cfg(any(feature = "image_png", feature = "image_jpeg"))]
mod raster;
#[cfg(feature = "image_jpeg")]
mod jpeg;
#[cfg(feature = "image_png")]
mod png;

#[cfg(feature = "image")]
pub use error::ImageCodecError;
#[cfg(feature = "image_jpeg")]
pub use jpeg::ImageJpeg;
#[cfg(feature = "image_png")]
pub use png::ImagePng;
