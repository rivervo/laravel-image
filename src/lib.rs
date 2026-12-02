//! Image handling and manipulation for [Laravel Rust](https://crates.io/crates/laravel-rust): a
//! port of [intervention/image-laravel](https://github.com/Intervention/image-laravel) and
//! [Intervention Image](https://github.com/Intervention/image) 4, with a pure-Rust driver built
//! on the [image](https://crates.io/crates/image) crate.
//!
//! ```ignore
//! use laravel_image::{Alignment, EncoderOptions, Format, Image};
//!
//! let mut image = Image::decode("storage/app/photo.jpg")?;
//! image.cover(300, 200, Alignment::Center)?.grayscale();
//! let webp = image.encode_using_format(Format::Webp, EncoderOptions::new())?;
//! ```
//!
//! See the [README](https://github.com/rivervo/laravel-image) for the guide.

mod color;
mod config;
mod encoders;
mod error;
mod exif;
mod format;
mod geometry;
mod image;
mod manager;
mod modifiers;
mod provider;
mod response;

pub use crate::color::Color;
pub use crate::config::{DriverConfig, ImageConfig};
pub use crate::encoders::{
    AvifEncoder, BmpEncoder, DEFAULT_QUALITY, EncodedImage, Encoder, EncoderOptions, GifEncoder, HeicEncoder,
    IcoEncoder, IntoFileExtension, IntoMediaType, Jpeg2000Encoder, JpegEncoder, JxlEncoder, PngEncoder, TiffEncoder,
    WebpEncoder,
};
pub use crate::error::{ImageError, Result};
pub use crate::exif::Exif;
pub use crate::format::{FileExtension, Format, IntoFormat, MediaType};
pub use crate::geometry::{Alignment, Dimension, Direction, Fraction, Point, Size};
pub use crate::image::{Colorspace, Frame, Image, Origin};
pub use crate::manager::{ImageManager, Source};
pub use crate::provider::ImageServiceProvider;
pub use crate::response::{ImageResponseFactory, ResponseFormat};
