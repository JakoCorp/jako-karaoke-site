use std::io::Cursor;

use image::{
    DynamicImage, Frame, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage, codecs::gif::GifEncoder,
};
use imaging::{
    EncodedImage, Format, ImageInfo, ImagingError, MAX_DIMENSION, SAMPLE_MAX_EDGE, render,
    render_still,
};

fn gray(width: u32, height: u32) -> DynamicImage {
    DynamicImage::ImageRgb8(RgbImage::from_pixel(width, height, Rgb([128, 128, 128])))
}

fn encode(image: DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn png(width: u32, height: u32) -> Vec<u8> {
    encode(gray(width, height), ImageFormat::Png)
}

fn size_of(rendition: &EncodedImage) -> (u32, u32) {
    let decoded = image::load_from_memory_with_format(&rendition.bytes, ImageFormat::WebP).unwrap();
    assert_eq!(
        (decoded.width(), decoded.height()),
        (rendition.width, rendition.height)
    );
    (rendition.width, rendition.height)
}

/// Inserts an Exif segment holding `orientation` right after the JPEG start marker.
fn with_exif_orientation(jpeg: &[u8], orientation: u8) -> Vec<u8> {
    let mut segment = vec![0xFF, 0xE1, 0x00, 0x22];
    segment.extend_from_slice(b"Exif\0\0");
    segment.extend_from_slice(&[0x49, 0x49, 0x2A, 0x00, 0x08, 0x00, 0x00, 0x00]);
    segment.extend_from_slice(&[0x01, 0x00, 0x12, 0x01, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00]);
    segment.extend_from_slice(&[orientation, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

    let mut bytes = jpeg[..2].to_vec();
    bytes.extend(segment);
    bytes.extend_from_slice(&jpeg[2..]);
    bytes
}

#[test]
fn renditions_fit_their_limits_without_upscaling() {
    let cases = [
        ((300, 200), (300, 200), None),
        ((1200, 800), (600, 400), None),
        ((2400, 1200), (600, 300), Some((1600, 800))),
        ((1200, 2400), (300, 600), Some((800, 1600))),
    ];
    for ((width, height), thumbnail_size, sample_size) in cases {
        let renditions = render(&png(width, height)).unwrap();

        let info = ImageInfo {
            format: Format::Png,
            width,
            height,
            animated: false,
        };
        assert_eq!(renditions.info, info);
        assert_eq!(size_of(&renditions.thumbnail), thumbnail_size);
        assert_eq!(renditions.sample.as_ref().map(size_of), sample_size);
    }

    let still = render_still(&png(1200, 800)).unwrap();
    assert_eq!(still.sample.as_ref().map(size_of), Some((1200, 800)));
}

#[test]
fn transparency_is_kept() {
    let image = RgbaImage::from_fn(100, 100, |x, _| {
        Rgba([128, 128, 128, if x < 50 { 0 } else { 255 }])
    });
    let renditions = render(&encode(DynamicImage::ImageRgba8(image), ImageFormat::Png)).unwrap();

    let thumbnail =
        image::load_from_memory_with_format(&renditions.thumbnail.bytes, ImageFormat::WebP)
            .unwrap()
            .to_rgba8();
    assert_eq!(thumbnail.get_pixel(10, 50).0[3], 0);
    assert_eq!(thumbnail.get_pixel(90, 50).0[3], 255);
}

#[test]
fn stored_rotation_is_applied() {
    let jpeg = encode(gray(40, 20), ImageFormat::Jpeg);
    let renditions = render(&with_exif_orientation(&jpeg, 6)).unwrap();

    assert_eq!(renditions.info.format, Format::Jpeg);
    assert_eq!((renditions.info.width, renditions.info.height), (20, 40));
    assert_eq!(size_of(&renditions.thumbnail), (20, 40));
}

#[test]
fn animated_images_get_no_sample() {
    let frames = (0..2).map(|_| {
        Frame::new(RgbaImage::from_pixel(
            SAMPLE_MAX_EDGE + 100,
            8,
            Rgba([128, 128, 128, 255]),
        ))
    });
    let mut gif = Vec::new();
    GifEncoder::new(&mut gif).encode_frames(frames).unwrap();

    let renditions = render(&gif).unwrap();
    assert_eq!(renditions.info.format, Format::Gif);
    assert!(renditions.info.animated);
    assert!(renditions.sample.is_none());
}

#[test]
fn rejects_unsupported_and_oversized_files() {
    assert!(matches!(
        render(b"not an image"),
        Err(ImagingError::UnsupportedFormat)
    ));
    assert!(matches!(
        render(&png(MAX_DIMENSION + 1, 1)),
        Err(ImagingError::Decode(_))
    ));
}
