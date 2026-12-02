//! Formats, media types and file extensions: Intervention Image's `Format`, `MediaType` and
//! `FileExtension` enums, with the same cases and conversions.

use std::fmt;

use crate::error::{ImageError, Result};

/// An image format: `Intervention\Image\Format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    Avif,
    Bmp,
    Gif,
    Heic,
    Ico,
    Jp2,
    Jpeg,
    Jxl,
    Png,
    Tiff,
    Webp,
}

impl Format {
    /// Every format, in the order of the PHP enum.
    pub const ALL: [Format; 11] = [
        Format::Avif,
        Format::Bmp,
        Format::Gif,
        Format::Heic,
        Format::Ico,
        Format::Jp2,
        Format::Jpeg,
        Format::Jxl,
        Format::Png,
        Format::Tiff,
        Format::Webp,
    ];

    /// `Format::create()`: a format from a media type (`image/jpeg`) or a file extension (`jpg`),
    /// case-insensitive.
    ///
    /// # Errors
    ///
    /// [`ImageError::InvalidArgument`] when the identifier is neither.
    pub fn create(identifier: impl IntoFormat) -> Result<Format> {
        identifier.into_format()
    }

    /// `Format::tryCreate()`.
    pub fn try_create(identifier: impl IntoFormat) -> Option<Format> {
        identifier.into_format().ok()
    }

    /// Every media type of the format.
    pub fn media_types(self) -> Vec<MediaType> {
        MediaType::ALL
            .into_iter()
            .filter(|media_type| media_type.format() == self)
            .collect()
    }

    /// The format's first media type, such as `image/jpeg`.
    pub fn media_type(self) -> MediaType {
        self.media_types()[0]
    }

    /// Every file extension of the format.
    pub fn file_extensions(self) -> Vec<FileExtension> {
        FileExtension::ALL
            .into_iter()
            .filter(|extension| extension.format() == self)
            .collect()
    }

    /// The format's first file extension, such as `jpg`.
    pub fn file_extension(self) -> FileExtension {
        self.file_extensions()[0]
    }
}

/// A media type: `Intervention\Image\MediaType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaType {
    ImageJpeg,
    ImageJpg,
    ImagePjpeg,
    ImageXJpeg,
    ImageWebp,
    ImageXWebp,
    ImageGif,
    ImagePng,
    ImageXPng,
    ImageApng,
    ImageAvif,
    ImageXAvif,
    ImageBmp,
    ImageMsBmp,
    ImageXBitmap,
    ImageXBmp,
    ImageXMsBmp,
    ImageXWindowsBmp,
    ImageXWinBitmap,
    ImageXXbitmap,
    ImageXBmp3,
    ImageTiff,
    ImageJp2,
    ImageXJp2Codestream,
    ImageJpx,
    ImageJpm,
    ImageHeic,
    ImageXHeic,
    ImageHeif,
    ImageJxl,
    ImageXJxl,
    ImageXIcon,
    ImageVndMicrosoftIcon,
}

impl MediaType {
    /// Every media type, in the order of the PHP enum.
    pub const ALL: [MediaType; 33] = [
        MediaType::ImageJpeg,
        MediaType::ImageJpg,
        MediaType::ImagePjpeg,
        MediaType::ImageXJpeg,
        MediaType::ImageWebp,
        MediaType::ImageXWebp,
        MediaType::ImageGif,
        MediaType::ImagePng,
        MediaType::ImageXPng,
        MediaType::ImageApng,
        MediaType::ImageAvif,
        MediaType::ImageXAvif,
        MediaType::ImageBmp,
        MediaType::ImageMsBmp,
        MediaType::ImageXBitmap,
        MediaType::ImageXBmp,
        MediaType::ImageXMsBmp,
        MediaType::ImageXWindowsBmp,
        MediaType::ImageXWinBitmap,
        MediaType::ImageXXbitmap,
        MediaType::ImageXBmp3,
        MediaType::ImageTiff,
        MediaType::ImageJp2,
        MediaType::ImageXJp2Codestream,
        MediaType::ImageJpx,
        MediaType::ImageJpm,
        MediaType::ImageHeic,
        MediaType::ImageXHeic,
        MediaType::ImageHeif,
        MediaType::ImageJxl,
        MediaType::ImageXJxl,
        MediaType::ImageXIcon,
        MediaType::ImageVndMicrosoftIcon,
    ];

    /// The media type's string, such as `image/jpeg`.
    pub fn value(self) -> &'static str {
        match self {
            MediaType::ImageJpeg => "image/jpeg",
            MediaType::ImageJpg => "image/jpg",
            MediaType::ImagePjpeg => "image/pjpeg",
            MediaType::ImageXJpeg => "image/x-jpeg",
            MediaType::ImageWebp => "image/webp",
            MediaType::ImageXWebp => "image/x-webp",
            MediaType::ImageGif => "image/gif",
            MediaType::ImagePng => "image/png",
            MediaType::ImageXPng => "image/x-png",
            MediaType::ImageApng => "image/apng",
            MediaType::ImageAvif => "image/avif",
            MediaType::ImageXAvif => "image/x-avif",
            MediaType::ImageBmp => "image/bmp",
            MediaType::ImageMsBmp => "image/ms-bmp",
            MediaType::ImageXBitmap => "image/x-bitmap",
            MediaType::ImageXBmp => "image/x-bmp",
            MediaType::ImageXMsBmp => "image/x-ms-bmp",
            MediaType::ImageXWindowsBmp => "image/x-windows-bmp",
            MediaType::ImageXWinBitmap => "image/x-win-bitmap",
            MediaType::ImageXXbitmap => "image/x-xbitmap",
            MediaType::ImageXBmp3 => "image/x-bmp3",
            MediaType::ImageTiff => "image/tiff",
            MediaType::ImageJp2 => "image/jp2",
            MediaType::ImageXJp2Codestream => "image/x-jp2-codestream",
            MediaType::ImageJpx => "image/jpx",
            MediaType::ImageJpm => "image/jpm",
            MediaType::ImageHeic => "image/heic",
            MediaType::ImageXHeic => "image/x-heic",
            MediaType::ImageHeif => "image/heif",
            MediaType::ImageJxl => "image/jxl",
            MediaType::ImageXJxl => "image/x-jxl",
            MediaType::ImageXIcon => "image/x-icon",
            MediaType::ImageVndMicrosoftIcon => "image/vnd.microsoft.icon",
        }
    }

    /// `MediaType::from()`: the exact (lower-case) media type string.
    pub fn from_value(value: &str) -> Option<MediaType> {
        MediaType::ALL
            .into_iter()
            .find(|media_type| media_type.value() == value)
    }

    /// `MediaType::create()`: a media type from a media type string or a file extension.
    ///
    /// # Errors
    ///
    /// [`ImageError::InvalidArgument`] when the identifier is neither.
    pub fn create(identifier: &str) -> Result<MediaType> {
        let lower = identifier.to_lowercase();
        MediaType::from_value(&lower)
            .or_else(|| FileExtension::from_value(&lower).map(FileExtension::media_type))
            .ok_or_else(|| ImageError::InvalidArgument(format!("Unable to create media type from \"{identifier}\"")))
    }

    /// The format of the media type.
    pub fn format(self) -> Format {
        use MediaType::*;
        match self {
            ImageJpeg | ImageJpg | ImagePjpeg | ImageXJpeg => Format::Jpeg,
            ImageWebp | ImageXWebp => Format::Webp,
            ImageGif => Format::Gif,
            ImagePng | ImageXPng | ImageApng => Format::Png,
            ImageAvif | ImageXAvif => Format::Avif,
            ImageBmp | ImageMsBmp | ImageXBitmap | ImageXBmp | ImageXMsBmp | ImageXXbitmap | ImageXWindowsBmp
            | ImageXBmp3 | ImageXWinBitmap => Format::Bmp,
            ImageTiff => Format::Tiff,
            ImageJp2 | ImageJpx | ImageXJp2Codestream | ImageJpm => Format::Jp2,
            ImageHeif | ImageHeic | ImageXHeic => Format::Heic,
            ImageJxl | ImageXJxl => Format::Jxl,
            ImageXIcon | ImageVndMicrosoftIcon => Format::Ico,
        }
    }

    /// The file extensions of the media type's format.
    pub fn file_extensions(self) -> Vec<FileExtension> {
        self.format().file_extensions()
    }

    /// The first file extension of the media type's format.
    pub fn file_extension(self) -> FileExtension {
        self.format().file_extension()
    }
}

impl fmt::Display for MediaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.value())
    }
}

/// A file extension: `Intervention\Image\FileExtension`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileExtension {
    Jpg,
    Jpeg,
    Pjpg,
    Pjpeg,
    Webp,
    Avif,
    Bmp,
    Gif,
    Png,
    Tif,
    Tiff,
    Jp2,
    J2k,
    Jp2k,
    Jpf,
    Jpm,
    Jpg2,
    J2c,
    Jpc,
    Jpx,
    Heic,
    Heif,
    Jxl,
    Ico,
}

impl FileExtension {
    /// Every file extension, in the order of the PHP enum.
    pub const ALL: [FileExtension; 24] = [
        FileExtension::Jpg,
        FileExtension::Jpeg,
        FileExtension::Pjpg,
        FileExtension::Pjpeg,
        FileExtension::Webp,
        FileExtension::Avif,
        FileExtension::Bmp,
        FileExtension::Gif,
        FileExtension::Png,
        FileExtension::Tif,
        FileExtension::Tiff,
        FileExtension::Jp2,
        FileExtension::J2k,
        FileExtension::Jp2k,
        FileExtension::Jpf,
        FileExtension::Jpm,
        FileExtension::Jpg2,
        FileExtension::J2c,
        FileExtension::Jpc,
        FileExtension::Jpx,
        FileExtension::Heic,
        FileExtension::Heif,
        FileExtension::Jxl,
        FileExtension::Ico,
    ];

    /// The extension, such as `jpg`.
    pub fn value(self) -> &'static str {
        use FileExtension::*;
        match self {
            Jpg => "jpg",
            Jpeg => "jpeg",
            Pjpg => "pjpg",
            Pjpeg => "pjpeg",
            Webp => "webp",
            Avif => "avif",
            Bmp => "bmp",
            Gif => "gif",
            Png => "png",
            Tif => "tif",
            Tiff => "tiff",
            Jp2 => "jp2",
            J2k => "j2k",
            Jp2k => "jp2k",
            Jpf => "jpf",
            Jpm => "jpm",
            Jpg2 => "jpg2",
            J2c => "j2c",
            Jpc => "jpc",
            Jpx => "jpx",
            Heic => "heic",
            Heif => "heif",
            Jxl => "jxl",
            Ico => "ico",
        }
    }

    /// `FileExtension::from()`: the exact (lower-case) extension.
    pub fn from_value(value: &str) -> Option<FileExtension> {
        FileExtension::ALL
            .into_iter()
            .find(|extension| extension.value() == value)
    }

    /// `FileExtension::create()`: an extension from an extension or a media type string.
    ///
    /// # Errors
    ///
    /// [`ImageError::InvalidArgument`] when the identifier is neither.
    pub fn create(identifier: &str) -> Result<FileExtension> {
        let lower = identifier.to_lowercase();
        FileExtension::from_value(&lower)
            .or_else(|| MediaType::from_value(&lower).map(MediaType::file_extension))
            .ok_or_else(|| {
                ImageError::InvalidArgument(format!("Unable to create file extension from \"{identifier}\""))
            })
    }

    /// The format of the extension.
    pub fn format(self) -> Format {
        use FileExtension::*;
        match self {
            Jpeg | Jpg | Pjpeg | Pjpg => Format::Jpeg,
            Webp => Format::Webp,
            Gif => Format::Gif,
            Png => Format::Png,
            Avif => Format::Avif,
            Bmp => Format::Bmp,
            Tif | Tiff => Format::Tiff,
            Jp2 | Jp2k | J2k | Jpf | Jpm | Jpg2 | J2c | Jpc | Jpx => Format::Jp2,
            Heic | Heif => Format::Heic,
            Jxl => Format::Jxl,
            Ico => Format::Ico,
        }
    }

    /// The media types of the extension's format.
    pub fn media_types(self) -> Vec<MediaType> {
        self.format().media_types()
    }

    /// The first media type of the extension's format.
    pub fn media_type(self) -> MediaType {
        self.format().media_type()
    }
}

impl fmt::Display for FileExtension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.value())
    }
}

/// Anything PHP accepts as a format identifier: a [`Format`], [`MediaType`], [`FileExtension`]
/// or a string holding a media type or a file extension.
pub trait IntoFormat {
    /// The format.
    ///
    /// # Errors
    ///
    /// [`ImageError::InvalidArgument`] for a string that is neither a media type nor an extension.
    fn into_format(self) -> Result<Format>;
}

impl IntoFormat for Format {
    fn into_format(self) -> Result<Format> {
        Ok(self)
    }
}

impl IntoFormat for MediaType {
    fn into_format(self) -> Result<Format> {
        Ok(self.format())
    }
}

impl IntoFormat for FileExtension {
    fn into_format(self) -> Result<Format> {
        Ok(self.format())
    }
}

impl IntoFormat for &str {
    fn into_format(self) -> Result<Format> {
        let lower = self.to_lowercase();
        MediaType::from_value(&lower)
            .map(MediaType::format)
            .or_else(|| FileExtension::from_value(&lower).map(FileExtension::format))
            .ok_or_else(|| ImageError::InvalidArgument(format!("Unable to create format from \"{self}\"")))
    }
}

impl IntoFormat for &String {
    fn into_format(self) -> Result<Format> {
        self.as_str().into_format()
    }
}

impl IntoFormat for String {
    fn into_format(self) -> Result<Format> {
        self.as_str().into_format()
    }
}
