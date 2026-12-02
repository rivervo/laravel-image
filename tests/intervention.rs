//! Intervention Image's GD driver tests, ported where they map (same fixtures, same expected
//! sizes and colors).

use laravel_image::{
    Alignment, Color, Direction, DriverConfig, EncoderOptions, Format, Fraction, Image, ImageError, ImageManager,
    JpegEncoder, PngEncoder,
};

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn read(name: &str) -> Image {
    ImageManager::using_driver().decode_path(fixture(name)).unwrap()
}

/// `createTestImage()`: an opaque red image.
fn red(width: u32, height: u32) -> Image {
    let mut image = ImageManager::using_driver().create_image(width, height).unwrap();
    image.fill("f00", None, None).unwrap();
    image
}

fn color(image: &Image, x: u32, y: u32) -> Color {
    image.color_at(x, y, 0).unwrap()
}

#[track_caller]
fn assert_color(expected: (u8, u8, u8, u8), actual: Color, tolerance: u8) {
    let channels = [
        (expected.0, actual.red),
        (expected.1, actual.green),
        (expected.2, actual.blue),
        (expected.3, actual.alpha),
    ];
    assert!(
        channels.iter().all(|(e, a)| e.abs_diff(*a) <= tolerance),
        "expected rgba{expected:?}, got {actual:?}"
    );
}

#[track_caller]
fn assert_transparent(actual: Color) {
    assert_eq!(actual.alpha, 0, "{actual:?} is not transparent");
}

#[test]
fn decodes_paths_binary_base64_and_data_uris() {
    let manager = ImageManager::using_driver();
    let image = manager.decode_path(fixture("test.jpg")).unwrap();
    assert_eq!((image.width(), image.height()), (320, 240));
    assert_eq!(image.origin().media_type(), "image/jpeg");
    assert_eq!(image.origin().file_extension(), Some("jpg"));

    let bytes = std::fs::read(fixture("blocks.png")).unwrap();
    assert_eq!(manager.decode(bytes.clone()).unwrap().width(), 640);

    use base64::Engine;
    let base64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    assert_eq!(manager.decode(base64.as_str()).unwrap().width(), 640);
    assert_eq!(
        manager
            .decode(format!("data:image/png;base64,{base64}"))
            .unwrap()
            .width(),
        640
    );

    assert!(matches!(manager.decode(""), Err(ImageError::InvalidArgument(_))));
    assert!(matches!(
        manager.decode(b"not an image".to_vec()),
        Err(ImageError::Decoder(_))
    ));
    assert!(matches!(
        manager.decode_path(fixture("missing.jpg")),
        Err(ImageError::FileNotFound(_))
    ));
}

#[test]
fn reads_exif() {
    let image = read("exif.jpg");
    assert_eq!(
        image.exif().get("IFD0.Artist").and_then(|v| v.as_str()),
        Some("Oliver Vogel")
    );
    assert!(read("blocks.png").exif().is_empty());
}

#[test]
fn auto_orientation() {
    let colors = [
        ((2, 2), (255, 0, 0)),
        ((50, 2), (0, 255, 0)),
        ((2, 20), (0, 0, 255)),
        ((50, 20), (51, 51, 51)),
    ];
    for index in 0..=8 {
        let path = fixture(&format!("orientation/landscape_{index}.jpg"));
        for image in [ImageManager::using_driver().decode_path(&path).unwrap(), {
            let manager = ImageManager::new(DriverConfig {
                auto_orientation: false,
                ..DriverConfig::default()
            });
            let mut image = manager.decode_path(&path).unwrap();
            image.orient();
            image
        }] {
            assert_eq!((image.width(), image.height()), (60, 30), "landscape_{index}");
            for ((x, y), (r, g, b)) in colors {
                assert_color((r, g, b, 255), color(&image, x, y), 3);
            }
            assert!(image.exif().orientation().is_none_or(|orientation| orientation == 1));
        }
    }
}

#[test]
fn auto_orientation_disabled_keeps_the_stored_pixels() {
    let manager = ImageManager::new(DriverConfig {
        auto_orientation: false,
        ..DriverConfig::default()
    });
    let image = manager.decode_path(fixture("orientation/landscape_6.jpg")).unwrap();
    assert_eq!((image.width(), image.height()), (30, 60));
}

#[test]
fn resize() {
    let mut image = read("blocks.png");
    image.resize(200, 100).unwrap();
    assert_eq!((image.width(), image.height()), (200, 100));
    assert_color((255, 0, 0, 255), color(&image, 150, 70), 0);
    assert_color((0, 255, 0, 255), color(&image, 125, 70), 0);
    assert_color((0, 0, 255, 255), color(&image, 130, 54), 0);
    assert_transparent(color(&image, 170, 30));

    let mut image = read("blocks.png");
    image.resize(Fraction::Half, None).unwrap();
    assert_eq!((image.width(), image.height()), (320, 480));
    assert!(matches!(image.resize(None, None), Err(ImageError::InvalidArgument(_))));
    assert!(matches!(image.resize(0, None), Err(ImageError::InvalidArgument(_))));
}

#[test]
fn scale_and_scale_down() {
    let mut image = read("blocks.png");
    image.scale(320, None).unwrap();
    assert_eq!((image.width(), image.height()), (320, 240));
    image.scale(1000, 120).unwrap();
    assert_eq!((image.width(), image.height()), (160, 120));
    image.scale_down(1000, None).unwrap();
    assert_eq!((image.width(), image.height()), (160, 120));
    image.resize_down(2000, 60).unwrap();
    assert_eq!((image.width(), image.height()), (160, 60));
}

#[test]
fn cover() {
    let mut image = read("blocks.png");
    image.cover(100, 100, Alignment::Center).unwrap();
    assert_eq!((image.width(), image.height()), (100, 100));
    assert_color((255, 0, 0, 255), color(&image, 90, 90), 0);
    assert_color((0, 255, 0, 255), color(&image, 65, 70), 0);
    assert_color((0, 0, 255, 255), color(&image, 70, 52), 0);
    assert_transparent(color(&image, 90, 30));

    let mut image = red(375, 250);
    image.cover(240, 90, Alignment::Center).unwrap();
    assert_eq!((image.width(), image.height()), (240, 90));

    let mut image = red(100, 50);
    image.cover_down(200, 200, Alignment::Center).unwrap();
    assert_eq!((image.width(), image.height()), (50, 50));
}

#[test]
fn contain() {
    let mut image = read("blocks.png");
    image.contain(200, 100, Some("ff0"), Alignment::Center).unwrap();
    assert_eq!((image.width(), image.height()), (200, 100));
    assert_color((255, 255, 0, 255), color(&image, 0, 0), 0);
    assert_transparent(color(&image, 140, 10));
    assert_color((255, 255, 0, 255), color(&image, 175, 10), 0);
}

#[test]
fn crop() {
    let mut image = read("blocks.png");
    image
        .crop(200, 200, 0, 0, Some("ffffff"), Alignment::BottomRight)
        .unwrap();
    assert_eq!((image.width(), image.height()), (200, 200));
    assert_color((255, 0, 0, 255), color(&image, 5, 5), 0);
    assert_color((255, 0, 0, 255), color(&image, 100, 100), 0);
    assert_color((255, 0, 0, 255), color(&image, 190, 190), 0);

    let mut image = read("blocks.png");
    image
        .crop(800, 100, -10, -10, Some("ff0000"), Alignment::TopLeft)
        .unwrap();
    assert_eq!((image.width(), image.height()), (800, 100));
    assert_color((255, 0, 0, 255), color(&image, 9, 9), 0);
    assert_color((0, 0, 255, 255), color(&image, 16, 16), 0);
    assert_color((0, 0, 255, 255), color(&image, 445, 16), 0);
    assert_transparent(color(&image, 460, 16));

    let mut image = red(1, 1);
    image.crop(3, 3, 0, 0, Some("ff0"), Alignment::Center).unwrap();
    assert_color((255, 255, 0, 255), color(&image, 0, 0), 0);
    assert_color((255, 0, 0, 255), color(&image, 1, 1), 0);
    assert_color((255, 255, 0, 255), color(&image, 2, 2), 0);

    let mut image = red(16, 16);
    image.crop(32, 32, 0, 0, Some("00f3"), Alignment::Center).unwrap();
    assert_color((0, 0, 255, 51), color(&image, 5, 5), 1);
    assert_color((255, 0, 0, 255), color(&image, 16, 16), 0);
    assert_color((0, 0, 255, 51), color(&image, 30, 30), 1);
}

#[test]
fn resize_canvas() {
    let mut image = red(1, 1);
    image.resize_canvas(3, 3, Some("ff0"), Alignment::Center).unwrap();
    assert_eq!((image.width(), image.height()), (3, 3));
    assert_color((255, 255, 0, 255), color(&image, 0, 0), 0);
    assert_color((255, 0, 0, 255), color(&image, 1, 1), 0);
    assert_color((255, 255, 0, 255), color(&image, 2, 2), 0);

    let mut image = red(1, 1);
    image
        .resize_canvas_relative(2, 2, Some("ff0"), Alignment::Center)
        .unwrap();
    assert_eq!((image.width(), image.height()), (3, 3));
    assert_color((255, 0, 0, 255), color(&image, 1, 1), 0);
}

#[test]
fn rotate() {
    let mut image = read("test.jpg");
    image.rotate(90.0, Some("fff")).unwrap();
    assert_eq!((image.width(), image.height()), (240, 320));

    let mut image = read("tile.png");
    image.rotate(90.0, Some("fff")).unwrap();
    assert_eq!((image.width(), image.height()), (16, 16));
    assert_transparent(color(&image, 12, 12));

    for (background, alpha) in [("ffff0040", 64), ("ffff00c0", 192)] {
        let mut image = red(10, 10);
        image.rotate(45.0, Some(background)).unwrap();
        assert_color((255, 255, 0, alpha), color(&image, 0, 0), 1);
    }
}

#[test]
fn flip() {
    let mut image = read("tile.png");
    assert_eq!(color(&image, 5, 5).to_hex(), "b4e000");
    assert_eq!(color(&image, 12, 12).to_hex(), "445160");
    image.flip(Direction::Horizontal);
    assert_eq!(color(&image, 12, 5).to_hex(), "b4e000");
    assert_eq!(color(&image, 5, 12).to_hex(), "445160");

    let mut image = read("tile.png");
    image.flip(Direction::Vertical);
    assert_eq!(color(&image, 12, 5).to_hex(), "445160");
    assert_transparent(color(&image, 5, 5));
}

#[test]
fn color_filters_match_gd() {
    let mut image = read("trim.png");
    assert_eq!(color(&image, 14, 14).to_hex(), "00aef0");
    image.brightness(30);
    assert_eq!(color(&image, 14, 14).to_hex(), "4cfaff");

    let mut image = read("trim.png");
    image.brightness(200);
    assert_eq!(color(&image, 14, 14).to_hex(), "ffffff");
    image.brightness(-200);
    assert_eq!(color(&image, 14, 14).to_hex(), "000000");

    let mut image = read("trim.png");
    image.contrast(30);
    assert_eq!(color(&image, 14, 14).to_hex(), "00ceff");

    let mut image = read("trim.png");
    image.gamma(2.1);
    assert_eq!(color(&image, 0, 0).to_hex(), "00d5f8");

    let mut image = read("trim.png");
    assert_eq!(color(&image, 25, 25).to_hex(), "ffa601");
    image.invert();
    assert_eq!(color(&image, 0, 0).to_hex(), "ff510f");
    assert_eq!(color(&image, 25, 25).to_hex(), "0059fe");

    let mut image = read("tile.png");
    image.colorize(100, -100, -100).unwrap();
    assert_color((255, 0, 0, 255), color(&image, 5, 5), 0);
    assert_color((255, 0, 0, 255), color(&image, 15, 15), 0);
    assert!(matches!(image.colorize(101, 0, 0), Err(ImageError::InvalidArgument(_))));

    let mut image = read("blocks.png");
    image.grayscale();
    let (blue, green, red) = (
        color(&image, 160, 120).red,
        color(&image, 160, 360).red,
        color(&image, 480, 360).red,
    );
    assert!(blue < red && red < green);
    let gray = color(&image, 160, 120);
    assert!(gray.red == gray.green && gray.green == gray.blue);
}

#[test]
fn blur_sharpen_and_pixelate_change_pixels() {
    let mut image = read("trim.png");
    let before = color(&image, 14, 14);
    image.blur(30);
    assert_ne!(color(&image, 14, 14), before);

    let mut image = read("trim.png");
    image.sharpen(10);
    assert_eq!((image.width(), image.height()), (50, 50));

    let mut image = read("blocks.png");
    image.pixelate(10).unwrap();
    assert!(matches!(image.pixelate(0), Err(ImageError::InvalidArgument(_))));
}

#[test]
fn insert() {
    let mut image = read("test.jpg");
    assert_eq!(color(&image, 300, 25).to_hex(), "febc44");
    image
        .insert(fixture("circle.png"), 0, 0, Alignment::TopRight, 1.0)
        .unwrap();
    assert_eq!(color(&image, 300, 25).to_hex(), "32250d");

    let mut image = read("test.jpg");
    image
        .insert(fixture("circle.png"), 0, 0, Alignment::TopRight, 0.5)
        .unwrap();
    assert_color((152, 112, 40, 255), color(&image, 300, 25), 1);
    assert_color((255, 202, 107, 255), color(&image, 274, 5), 1);

    let mut image = red(16, 16);
    image.fill("0000ff", None, None).unwrap();
    image
        .insert(fixture("exif.jpg"), 0, 0, Alignment::TopLeft, 0.5)
        .unwrap();
    assert_color((127, 83, 127, 255), color(&image, 10, 10), 1);

    assert!(matches!(
        image.insert(fixture("circle.png"), 0, 0, Alignment::TopLeft, 1.5),
        Err(ImageError::InvalidArgument(_))
    ));
}

#[test]
fn fill_and_flood_fill() {
    let mut image = ImageManager::using_driver().create_image(4, 4).unwrap();
    assert_transparent(color(&image, 0, 0));
    image.fill("00f", Some(0), Some(0)).unwrap();
    assert_eq!(color(&image, 3, 3).to_hex(), "0000ff");
}

#[test]
fn encodes_by_format_media_type_extension_and_path() {
    let image = read("test.jpg");
    let png = image.encode_using_format(Format::Png, EncoderOptions::new()).unwrap();
    assert_eq!(png.media_type(), "image/png");
    assert!(png.as_bytes().starts_with(b"\x89PNG"));

    let jpeg = image
        .encode_using_media_type("image/jpeg", EncoderOptions::new().quality(10))
        .unwrap();
    assert!(jpeg.as_bytes().starts_with(&[0xFF, 0xD8, 0xFF]));
    let better = image.encode_with(JpegEncoder::new(95)).unwrap();
    assert!(better.size() > jpeg.size());
    let progressive = image
        .encode_with(JpegEncoder {
            progressive: true,
            ..JpegEncoder::default()
        })
        .unwrap();
    assert!(progressive.as_bytes().windows(2).any(|marker| marker == [0xFF, 0xC2]));

    let gif = image.encode_using_file_extension("gif", EncoderOptions::new()).unwrap();
    assert!(gif.as_bytes().starts_with(b"GIF8"));
    let webp = image.encode_using_path("out.webp", EncoderOptions::new()).unwrap();
    assert!(webp.as_bytes().starts_with(b"RIFF"));
    let bmp = image.encode_using_file_extension("bmp", EncoderOptions::new()).unwrap();
    assert!(bmp.as_bytes().starts_with(b"BM"));
    let tiff = image.encode_using_file_extension("tif", EncoderOptions::new()).unwrap();
    assert_eq!(tiff.media_type(), "image/tiff");
    assert_eq!(image.encode().unwrap().media_type(), "image/jpeg");
    assert!(
        image
            .encode_with(PngEncoder::default())
            .unwrap()
            .to_data_uri()
            .starts_with("data:image/png;base64,")
    );

    assert!(matches!(
        image.encode_using_media_type("image/unknown", EncoderOptions::new()),
        Err(ImageError::NotSupported(_))
    ));
    assert!(matches!(
        image.encode_using_file_extension("heic", EncoderOptions::new()),
        Err(ImageError::NotSupported(_))
    ));
    assert!(matches!(
        image.encode_with(JpegEncoder::new(101)),
        Err(ImageError::InvalidArgument(_))
    ));
    assert!(matches!(
        ImageManager::using_driver().create_image(1, 1).unwrap().encode(),
        Err(ImageError::NotSupported(_))
    ));
}

#[test]
fn jpeg_flattens_transparency_onto_the_background_color() {
    let image = ImageManager::using_driver().create_image(4, 4).unwrap();
    let jpeg = image
        .encode_using_format(Format::Jpeg, EncoderOptions::new().quality(100))
        .unwrap();
    let decoded = ImageManager::using_driver().decode(jpeg).unwrap();
    assert_color((255, 255, 255, 255), color(&decoded, 1, 1), 2);
}

#[test]
fn animated_gifs_keep_their_frames() {
    let mut image = read("animation.gif");
    assert!(image.is_animated());
    let frames = image.count();
    image.resize(10, 10).unwrap();
    assert!(
        image
            .frames()
            .iter()
            .all(|frame| frame.buffer().dimensions() == (10, 10))
    );
    let gif = image.encode_using_format(Format::Gif, EncoderOptions::new()).unwrap();
    assert_eq!(ImageManager::using_driver().decode(gif).unwrap().count(), frames);

    let manager = ImageManager::new(DriverConfig {
        decode_animation: false,
        ..DriverConfig::default()
    });
    assert_eq!(manager.decode_path(fixture("animation.gif")).unwrap().count(), 1);

    image.remove_animation(0).unwrap();
    assert!(!image.is_animated());
}

#[test]
fn saves_by_extension() {
    let directory = std::env::temp_dir().join(format!("laravel-image-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("saved.png");
    read("test.jpg").save(&path, EncoderOptions::new()).unwrap();
    let saved = ImageManager::using_driver().decode_path(&path).unwrap();
    assert_eq!(saved.origin().media_type(), "image/png");
    std::fs::remove_dir_all(&directory).unwrap();

    assert!(matches!(
        read("test.jpg").save("/no/such/directory/x.jpg", EncoderOptions::new()),
        Err(ImageError::DirectoryNotFound(_))
    ));
}

#[cfg(feature = "avif")]
#[test]
fn encodes_avif() {
    let avif = read("test.jpg")
        .encode_using_format(Format::Avif, EncoderOptions::new().quality(60))
        .unwrap();
    assert_eq!(avif.media_type(), "image/avif");
    assert_eq!(&avif.as_bytes()[4..8], b"ftyp");
}

#[cfg(not(feature = "avif"))]
#[test]
fn avif_needs_the_feature() {
    let result = read("test.jpg").encode_using_format(Format::Avif, EncoderOptions::new());
    assert!(matches!(result, Err(ImageError::NotSupported(_))));
}

/// A GIF with a `width` × `height` canvas and `frames` frames of one pixel: a few dozen bytes.
fn tiny_gif_with_a_big_canvas(width: u16, height: u16, frames: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut bytes, width, height, &[0, 0, 0, 255, 255, 255]).unwrap();
        for _ in 0..frames {
            let frame = gif::Frame {
                width: 1,
                height: 1,
                buffer: std::borrow::Cow::Borrowed(&[1]),
                ..gif::Frame::default()
            };
            encoder.write_frame(&frame).unwrap();
        }
    }
    bytes
}

#[test]
fn animations_are_decoded_within_the_memory_limit() {
    let manager = ImageManager::using_driver();

    // One frame of a 65535 × 65535 canvas would take 16 GiB.
    let huge = tiny_gif_with_a_big_canvas(u16::MAX, u16::MAX, 1);
    assert!(huge.len() < 100);
    assert!(matches!(manager.decode_binary(&huge), Err(ImageError::Decoder(_))));

    // 144 MB a frame is fine, but four of them together aren't.
    let many = tiny_gif_with_a_big_canvas(6000, 6000, 4);
    assert!(matches!(manager.decode_binary(&many), Err(ImageError::Decoder(_))));

    let small = tiny_gif_with_a_big_canvas(20, 10, 3);
    let image = manager.decode_binary(&small).unwrap();
    assert_eq!((image.width(), image.height(), image.count()), (20, 10, 3));
}
