//! Decoding an image and encoding its renditions.

use std::{borrow::Cow, io::Cursor};

use image::{
    AnimationDecoder, DynamicImage, ImageDecoder, ImageError, ImageReader, Limits,
    codecs::{gif::GifDecoder, png::PngDecoder, webp::WebPDecoder},
    imageops::FilterType,
};

use crate::{Format, ImagingError};

/// Longest edge in pixels of a thumbnail.
pub const THUMBNAIL_MAX_EDGE: u32 = 600;

/// Longest edge in pixels of a sample.
pub const SAMPLE_MAX_EDGE: u32 = 1600;

/// Largest accepted width or height in pixels of an image.
pub const MAX_DIMENSION: u32 = 16_384;

/// Most memory in bytes a decoder may allocate for one image.
const MAX_DECODE_ALLOC_BYTES: u64 = 512 * 1024 * 1024;

/// WebP quality from 0 to 100 used for every rendition.
const WEBP_QUALITY: f32 = 80.0;

/// Facts about the image that was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageInfo {
    pub format: Format,
    /// Width in pixels as displayed, after rotation stored in the file's metadata.
    pub width: u32,
    /// Height in pixels as displayed, after rotation stored in the file's metadata.
    pub height: u32,
    /// Whether the file holds more than one frame.
    pub animated: bool,
}

/// A rendition encoded as a WebP file.
#[derive(Debug, Clone)]
pub struct EncodedImage {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// The renditions of one image.
#[derive(Debug, Clone)]
pub struct Renditions {
    pub info: ImageInfo,
    /// Fits within [`THUMBNAIL_MAX_EDGE`] and is never upscaled. An animated image is
    /// represented by its first frame.
    pub thumbnail: EncodedImage,
    /// Fits within [`SAMPLE_MAX_EDGE`]. `None` for animated images and images too small to need
    /// one.
    pub sample: Option<EncodedImage>,
}

/// Decodes a JPEG, PNG, GIF or WebP file and encodes its renditions as WebP.
///
/// Images larger than [`SAMPLE_MAX_EDGE`] get a sample. Rotation stored in the file's metadata is
/// applied. Decoding is limited to [`MAX_DIMENSION`] pixels per side.
///
/// # Errors
///
/// Returns [`ImagingError::UnsupportedFormat`] when the bytes are not one of the supported
/// formats, [`ImagingError::Decode`] when the file is corrupt or over the limits, and
/// [`ImagingError::Encode`] when a rendition cannot be encoded.
pub fn render(bytes: &[u8]) -> Result<Renditions, ImagingError> {
    render_with_sample_above(bytes, SAMPLE_MAX_EDGE)
}

/// Like [`render`], for a still frame that is never shown itself, so it gets a sample whenever it
/// is larger than a thumbnail.
///
/// # Errors
///
/// Same as [`render`].
pub fn render_still(bytes: &[u8]) -> Result<Renditions, ImagingError> {
    render_with_sample_above(bytes, THUMBNAIL_MAX_EDGE)
}

/// Renders `bytes`, with a sample when its longest edge is over `sample_threshold`.
fn render_with_sample_above(
    bytes: &[u8],
    sample_threshold: u32,
) -> Result<Renditions, ImagingError> {
    let (image, format) = decode(bytes)?;
    let animated = is_animated(bytes, format);
    let info = ImageInfo {
        format,
        width: image.width(),
        height: image.height(),
        animated,
    };

    let sample_image = (!animated && longest_edge(&image) > sample_threshold)
        .then(|| fit(&image, SAMPLE_MAX_EDGE));
    let thumbnail_source = sample_image.as_deref().unwrap_or(&image);
    let thumbnail = encode(&fit(thumbnail_source, THUMBNAIL_MAX_EDGE))?;
    let sample = sample_image.as_deref().map(encode).transpose()?;

    Ok(Renditions {
        info,
        thumbnail,
        sample,
    })
}

fn decode(bytes: &[u8]) -> Result<(DynamicImage, Format), ImagingError> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(ImageError::from)?;
    let format = reader
        .format()
        .and_then(Format::from_image_format)
        .ok_or(ImagingError::UnsupportedFormat)?;

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_ALLOC_BYTES);
    reader.limits(limits);

    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok((image, format))
}

fn is_animated(bytes: &[u8], format: Format) -> bool {
    let frames = match format {
        Format::Gif => GifDecoder::new(Cursor::new(bytes)).map(AnimationDecoder::into_frames),
        Format::WebP => WebPDecoder::new(Cursor::new(bytes)).map(AnimationDecoder::into_frames),
        Format::Png => {
            let animated =
                PngDecoder::new(Cursor::new(bytes)).and_then(|decoder| decoder.is_apng());
            return animated.unwrap_or(false);
        }
        Format::Jpeg => return false,
    };
    frames.is_ok_and(|frames| frames.take(2).filter(Result::is_ok).count() > 1)
}

fn longest_edge(image: &DynamicImage) -> u32 {
    image.width().max(image.height())
}

/// Scales `image` down to fit within `max_edge` on both sides, keeping its aspect ratio.
fn fit(image: &DynamicImage, max_edge: u32) -> Cow<'_, DynamicImage> {
    if longest_edge(image) <= max_edge {
        Cow::Borrowed(image)
    } else {
        Cow::Owned(image.resize(max_edge, max_edge, FilterType::Lanczos3))
    }
}

fn encode(image: &DynamicImage) -> Result<EncodedImage, ImagingError> {
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    let memory = webp::Encoder::from_rgba(rgba.as_raw(), width, height)
        .encode_simple(false, WEBP_QUALITY)
        .map_err(|error| ImagingError::Encode(format!("{error:?}")))?;
    Ok(EncodedImage {
        bytes: memory.to_vec(),
        width,
        height,
    })
}
