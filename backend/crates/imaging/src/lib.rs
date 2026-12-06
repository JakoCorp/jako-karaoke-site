//! WebP thumbnail and sample renditions of uploaded images.

mod error;
mod format;
mod render;

pub use error::ImagingError;
pub use format::Format;
pub use render::{
    EncodedImage, ImageInfo, MAX_DIMENSION, Renditions, SAMPLE_MAX_EDGE, THUMBNAIL_MAX_EDGE,
    render, render_still,
};
