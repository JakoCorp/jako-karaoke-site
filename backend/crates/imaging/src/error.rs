//! Error type returned by [`render`](crate::render).

/// Reasons an image could not be turned into renditions.
#[derive(Debug, thiserror::Error)]
pub enum ImagingError {
    /// The bytes are not a JPEG, PNG, GIF or WebP file.
    #[error("unsupported image format")]
    UnsupportedFormat,

    /// The file is corrupt or exceeds the decoding limits.
    #[error("could not decode image: {0}")]
    Decode(#[from] image::ImageError),

    /// A rendition could not be encoded.
    #[error("could not encode image: {0}")]
    Encode(String),
}
