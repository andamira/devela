//
//! Shared errors and format-specific adapters for the `image` dependency.
//

#[cfg(all(test, feature = "image_png"))]
mod _test;

#[cfg(feature = "image")]
mod error;
#[cfg(feature = "image_png")]
mod png;

#[cfg(feature = "image")]
pub use error::ImageCodecError;
#[cfg(feature = "image_png")]
pub use png::ImagePng;
