//! Pictures are written again: without where and with what they were taken.

use std::{fs, io, path::Path};

use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, Limits,
    codecs::jpeg::JpegEncoder, imageops::FilterType,
};

/// A 50 MP photo; more is a file like any other.
const MAX_PIXELS: u64 = 50_000_000;
const MAX_MEMORY: u64 = 256 * 1024 * 1024;
const THUMBNAIL: u32 = 360;
const AVATAR: u32 = 256;

fn read(bytes: &[u8]) -> Option<(ImageFormat, DynamicImage)> {
    let mut reader = ImageReader::new(io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let format = reader.format()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_MEMORY);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let orientation = decoder.orientation().ok()?;
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(orientation);
    Some((format, picture))
}

/// Writes it again in its place and leaves its small version. `false`: it is not a picture.
pub fn rework(path: &Path, thumbnail: &Path) -> io::Result<bool> {
    let bytes = fs::read(path)?;
    let Some((format, picture)) = read(&bytes) else {
        return Ok(false);
    };
    let clean = match format {
        ImageFormat::Jpeg => {
            let mut clean = Vec::new();
            JpegEncoder::new_with_quality(&mut clean, 90)
                .encode_image(&picture.to_rgb8())
                .map_err(io::Error::other)?;
            Some(clean)
        }
        ImageFormat::Png => Some(png(&picture)?),
        // Without loss it would weigh several times more: only its data goes away.
        ImageFormat::WebP => Some(without_metadata(&bytes)),
        _ => None,
    };
    if let Some(clean) = clean {
        fs::write(path, clean)?;
    }
    let small = if picture.width().max(picture.height()) > THUMBNAIL {
        picture.thumbnail(THUMBNAIL, THUMBNAIL)
    } else {
        picture
    };
    fs::write(thumbnail, png(&small)?)?;
    Ok(true)
}

/// Square and always of the same size.
pub fn avatar(bytes: &[u8]) -> Option<Vec<u8>> {
    let (_, picture) = read(bytes)?;
    png(&picture.resize_to_fill(AVATAR, AVATAR, FilterType::Lanczos3)).ok()
}

fn png(picture: &DynamicImage) -> io::Result<Vec<u8>> {
    let picture = picture.to_rgba8();
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            &picture,
            picture.width(),
            picture.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(io::Error::other)?;
    Ok(bytes)
}

/// The blocks of a WebP except the metadata: `RIFF size WEBP (name size content)*`.
fn without_metadata(bytes: &[u8]) -> Vec<u8> {
    let mut clean = bytes[..12].to_vec();
    let mut rest = &bytes[12..];
    while let Some((header, content)) = rest.split_at_checked(8) {
        let size = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        let padded = (size + size % 2).min(content.len());
        let (content, next) = content.split_at(padded);
        match &header[..4] {
            b"EXIF" | b"XMP " => {}
            // Its flags also say that they are there.
            b"VP8X" if !content.is_empty() => {
                clean.extend(header);
                clean.push(content[0] & !0b0000_1100);
                clean.extend(&content[1..]);
            }
            _ => {
                clean.extend(header);
                clean.extend(content);
            }
        }
        rest = next;
    }
    let size = u32::try_from(clean.len() - 8).unwrap_or(u32::MAX);
    clean[4..8].copy_from_slice(&size.to_le_bytes());
    clean
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use image::{ExtendedColorType, codecs::webp::WebPEncoder};

    use super::*;

    fn reworked(name: &str, bytes: &[u8]) -> (bool, Vec<u8>, Vec<u8>) {
        let path = env::temp_dir().join(format!("macdots-picture-{name}-{}", process::id()));
        let small = path.with_extension("mini");
        fs::write(&path, bytes).unwrap();
        let picture = rework(&path, &small).unwrap();
        let result = (
            picture,
            fs::read(&path).unwrap(),
            fs::read(&small).unwrap_or_default(),
        );
        fs::remove_file(&path).unwrap();
        if picture {
            fs::remove_file(&small).unwrap();
        }
        result
    }

    fn contains(bytes: &[u8], text: &[u8]) -> bool {
        bytes.windows(text.len()).any(|window| window == text)
    }

    /// TIFF block with the maker and an orientation of 90°.
    fn exif() -> Vec<u8> {
        let mut exif = b"II*\0\x08\0\0\0\x02\0".to_vec();
        exif.extend(b"\x0f\x01\x02\0\x0e\0\0\0\x26\0\0\0");
        exif.extend(b"\x12\x01\x03\0\x01\0\0\0\x06\0\0\0");
        exif.extend(b"\0\0\0\0SecretCamera\0\0");
        exif
    }

    #[test]
    fn a_photo_loses_its_data_and_stands_up() {
        let mut photo = Vec::new();
        let mut encoder = JpegEncoder::new(&mut photo);
        encoder.set_exif_metadata(exif()).unwrap();
        encoder
            .write_image(&[90; 900 * 600 * 3], 900, 600, ExtendedColorType::Rgb8)
            .unwrap();
        assert!(contains(&photo, b"SecretCamera"));
        let (picture, clean, small) = reworked("jpeg", &photo);
        assert!(picture && !contains(&clean, b"SecretCamera"));
        let size = |bytes: &[u8]| {
            let picture = image::load_from_memory(bytes).unwrap();
            (picture.width(), picture.height())
        };
        assert_eq!(size(&clean), (600, 900));
        assert_eq!(size(&small), (240, 360));
    }

    #[test]
    fn a_webp_keeps_everything_else() {
        let mut picture = Vec::new();
        let mut encoder = WebPEncoder::new_lossless(&mut picture);
        encoder.set_exif_metadata(exif()).unwrap();
        encoder
            .write_image(&[9; 40 * 20 * 4], 40, 20, ExtendedColorType::Rgba8)
            .unwrap();
        assert!(contains(&picture, b"SecretCamera"));
        let (is_picture, clean, _) = reworked("webp", &picture);
        assert!(is_picture && !contains(&clean, b"SecretCamera"));
        assert_eq!(image::load_from_memory(&clean).unwrap().width(), 40);
    }

    #[test]
    fn what_is_not_a_picture_stays_as_it_is() {
        let (picture, same, _) = reworked("text", b"#!/bin/sh\n");
        assert!(!picture);
        assert_eq!(same, b"#!/bin/sh\n");
        assert!(avatar(b"nothing").is_none());
    }
}
