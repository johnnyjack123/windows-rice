//! Images → data URLs: JPEG for wallpapers and covers, PNG for icons.
//!
//! Data URLs keep the frontend's canvas untainted, so it can extract colours
//! and pre-render the glass layers (docs/BACKEND.md §2).

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader};
use std::io::Cursor;
use std::path::Path;

/// JPEG quality of every data URL the backend produces.
pub const JPEG_QUALITY: u8 = 85;

/// How an image is fitted into the bounding box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scaling {
    /// Shrink until the image just covers the box (fill, fit, stretch, span).
    Cover,
    /// Shrink until the image fits inside the box (icons, covers).
    Contain,
    /// Keep the native size (centre, tile).
    Native,
}

/// Size an image of `width` × `height` gets for the box; never enlarges.
pub fn scaled_size(width: u32, height: u32, max_width: u32, max_height: u32, scaling: Scaling) -> (u32, u32) {
    if width == 0 || height == 0 || max_width == 0 || max_height == 0 {
        return (width, height);
    }
    let sx = f64::from(max_width) / f64::from(width);
    let sy = f64::from(max_height) / f64::from(height);
    let factor = match scaling {
        Scaling::Cover => sx.max(sy),
        Scaling::Contain => sx.min(sy),
        Scaling::Native => 1.0,
    }
    .min(1.0);
    let scale = |v: u32| ((f64::from(v) * factor).round() as u32).max(1);
    (scale(width), scale(height))
}

/// Decodes an image file (format sniffed from its content), shrinks it to the
/// box and encodes it as a `data:image/jpeg;base64,…` URL.
pub fn file_to_jpeg_data_url(path: &Path, max_width: u32, max_height: u32, scaling: Scaling) -> Result<String, String> {
    let image = ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;
    image_to_jpeg_data_url(&image, max_width, max_height, scaling)
}

/// Decodes image bytes (cover art, icons) like [`file_to_jpeg_data_url`].
pub fn bytes_to_jpeg_data_url(bytes: &[u8], max_width: u32, max_height: u32, scaling: Scaling) -> Result<String, String> {
    let image = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    image_to_jpeg_data_url(&image, max_width, max_height, scaling)
}

/// Encodes raw RGBA pixels as a PNG data URL. Icons need transparency, which
/// JPEG lacks.
pub fn rgba_to_png_data_url(width: u32, height: u32, rgba: Vec<u8>) -> Result<String, String> {
    let image = image::RgbaImage::from_raw(width, height, rgba).ok_or("pixel buffer does not match the size")?;
    let mut bytes = Vec::new();
    image.write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(&bytes)))
}

/// Encodes RGBA pixels as a data URL for a preview: JPEG when the picture is
/// opaque (much smaller), PNG when it has transparency.
pub fn rgba_to_preview_data_url(width: u32, height: u32, rgba: Vec<u8>) -> Result<String, String> {
    if rgba.as_chunks::<4>().0.iter().any(|p| p[3] < 255) {
        return rgba_to_png_data_url(width, height, rgba);
    }
    let image = image::RgbaImage::from_raw(width, height, rgba).ok_or("pixel buffer does not match the size")?;
    image_to_jpeg_data_url(&DynamicImage::ImageRgba8(image), width, height, Scaling::Native)
}

/// A picture for the clipboard history: PNG bytes and the size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipImage {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Reads the size of PNG bytes as copied by an app; they are kept as they are.
pub fn png_image(png: Vec<u8>) -> Result<ClipImage, String> {
    let reader = ImageReader::with_format(Cursor::new(&png), image::ImageFormat::Png);
    let (width, height) = reader.into_dimensions().map_err(|e| e.to_string())?;
    Ok(ClipImage { png, width, height })
}

/// Turns a clipboard DIB (a BMP without its file header) into PNG bytes.
pub fn dib_image(dib: &[u8]) -> Result<ClipImage, String> {
    let bmp = bmp_file(dib).ok_or("not a device-independent bitmap")?;
    let image = image::load_from_memory_with_format(&bmp, image::ImageFormat::Bmp).map_err(|e| e.to_string())?;
    let mut png = Vec::new();
    image.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(ClipImage { png, width: image.width(), height: image.height() })
}

/// The DIB of a picture file (any format the decoder knows), for apps that
/// cannot paste PNG: 24-bit with the classic 40-byte header, which every
/// app understands.
pub fn file_to_dib(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let image = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let mut bmp = Vec::new();
    DynamicImage::ImageRgb8(image.to_rgb8()).write_to(&mut Cursor::new(&mut bmp), image::ImageFormat::Bmp).map_err(|e| e.to_string())?;
    bmp.get(BMP_FILE_HEADER..).map(<[u8]>::to_vec).ok_or_else(|| "empty bitmap".to_owned())
}

/// Encodes a picture file as PNG (JPEG screenshots, for the clipboard).
pub fn to_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.starts_with(b"\x89PNG") {
        return Ok(bytes.to_vec());
    }
    let image = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let mut png = Vec::new();
    image.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(png)
}

/// Size of a BMP file header ("BM", file size, reserved, pixel offset).
const BMP_FILE_HEADER: usize = 14;

/// Puts a BMP file header in front of a DIB. The pixels start after the info
/// header, the colour masks of a 40-byte header and the colour table.
fn bmp_file(dib: &[u8]) -> Option<Vec<u8>> {
    let u32_at = |at: usize| dib.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let header = u32_at(0)? as usize;
    let bits = u16::from_le_bytes([*dib.get(14)?, *dib.get(15)?]);
    let compression = u32_at(16)?;
    let used = u32_at(32)? as usize;
    // BI_BITFIELDS (3) and BI_ALPHABITFIELDS (6) put their masks after a 40-byte header.
    let masks = match (header, compression) {
        (40, 3) => 12,
        (40, 6) => 16,
        _ => 0,
    };
    let colors = if used > 0 { used } else if bits <= 8 { 1 << bits } else { 0 };
    let offset = BMP_FILE_HEADER + header + masks + colors * 4;
    if header < 40 || offset > BMP_FILE_HEADER + dib.len() {
        return None;
    }
    let size = u32::try_from(BMP_FILE_HEADER + dib.len()).ok()?;
    let mut file = Vec::with_capacity(BMP_FILE_HEADER + dib.len());
    file.extend(b"BM");
    file.extend(size.to_le_bytes());
    file.extend([0; 4]);
    file.extend(u32::try_from(offset).ok()?.to_le_bytes());
    file.extend(dib);
    Some(file)
}

/// Decodes image bytes (app logos), shrinks them into the box and encodes a
/// PNG data URL, keeping transparency.
pub fn bytes_to_png_data_url(bytes: &[u8], max_width: u32, max_height: u32) -> Result<String, String> {
    let image = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let (width, height) = scaled_size(image.width(), image.height(), max_width, max_height, Scaling::Contain);
    let rgba = if (width, height) == (image.width(), image.height()) {
        image.to_rgba8()
    } else {
        image.resize_exact(width, height, FilterType::Triangle).to_rgba8()
    };
    rgba_to_png_data_url(width, height, rgba.into_raw())
}

/// Encodes an already decoded image like [`file_to_jpeg_data_url`].
pub fn image_to_jpeg_data_url(image: &DynamicImage, max_width: u32, max_height: u32, scaling: Scaling) -> Result<String, String> {
    let (width, height) = scaled_size(image.width(), image.height(), max_width, max_height, scaling);
    let resized;
    let source = if (width, height) == (image.width(), image.height()) {
        image
    } else {
        resized = image.resize_exact(width, height, FilterType::Triangle);
        &resized
    };
    let rgb = source.to_rgb8();
    let mut bytes = Vec::with_capacity(rgb.len() / 8);
    JpegEncoder::new_with_quality(Cursor::new(&mut bytes), JPEG_QUALITY)
        .encode_image(&rgb)
        .map_err(|e| e.to_string())?;
    Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn converts_clipboard_pictures() {
        let picture = RgbaImage::from_fn(5, 3, |x, y| Rgba([(x * 40) as u8, (y * 80) as u8, 200, 255]));
        let mut png = Vec::new();
        picture.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let read = png_image(png.clone()).unwrap();
        assert_eq!((read.width, read.height, read.png == png), (5, 3, true));
        // A DIB as rice writes it, and back to PNG as another app's copy would arrive.
        let dib = file_to_dib(&png).unwrap();
        assert_eq!(u32::from_le_bytes(dib[..4].try_into().unwrap()), 40);
        let back = dib_image(&dib).unwrap();
        assert_eq!((back.width, back.height), (5, 3));
        let decoded = image::load_from_memory(&back.png).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(4, 2), picture.get_pixel(4, 2));
        assert!(dib_image(&[1, 2, 3]).is_err());
        assert_eq!(to_png(&png).unwrap(), png);
    }

    #[test]
    fn previews_opaque_pictures_as_jpeg() {
        let opaque = rgba_to_preview_data_url(2, 2, vec![255; 16]).unwrap();
        assert!(opaque.starts_with("data:image/jpeg;base64,"));
        let clear = rgba_to_preview_data_url(2, 2, vec![0; 16]).unwrap();
        assert!(clear.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn computes_sizes_without_enlarging() {
        assert_eq!(scaled_size(3840, 2160, 1920, 1080, Scaling::Cover), (1920, 1080));
        // Portrait image on a landscape monitor: cover keeps the width.
        assert_eq!(scaled_size(2000, 4000, 1920, 1080, Scaling::Cover), (1920, 3840));
        assert_eq!(scaled_size(2000, 4000, 300, 300, Scaling::Contain), (150, 300));
        assert_eq!(scaled_size(800, 600, 1920, 1080, Scaling::Cover), (800, 600));
        assert_eq!(scaled_size(4000, 3000, 1920, 1080, Scaling::Native), (4000, 3000));
    }

    #[test]
    fn encodes_any_format_as_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        // No extension, like Windows' TranscodedWallpaper.
        let path = dir.path().join("TranscodedWallpaper");
        let png = RgbaImage::from_pixel(64, 32, Rgba([30, 120, 200, 255]));
        png.save_with_format(&path, image::ImageFormat::Png).unwrap();

        let url = file_to_jpeg_data_url(&path, 32, 16, Scaling::Cover).unwrap();
        let encoded = url.strip_prefix("data:image/jpeg;base64,").unwrap();
        let bytes = STANDARD.decode(encoded).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (32, 16));
    }

    #[test]
    fn encodes_covers_from_bytes() {
        let mut png = Vec::new();
        RgbaImage::from_pixel(600, 400, Rgba([200, 30, 30, 255]))
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let url = bytes_to_jpeg_data_url(&png, 300, 300, Scaling::Contain).unwrap();
        let bytes = STANDARD.decode(url.strip_prefix("data:image/jpeg;base64,").unwrap()).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (300, 200));
        assert!(bytes_to_jpeg_data_url(b"junk", 300, 300, Scaling::Contain).is_err());
    }

    #[test]
    fn encodes_icons_as_png_with_alpha() {
        let pixels = [10u8, 20, 30, 0].repeat(4 * 4);
        let url = rgba_to_png_data_url(4, 4, pixels).unwrap();
        let bytes = STANDARD.decode(url.strip_prefix("data:image/png;base64,").unwrap()).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(0, 0).0, [10, 20, 30, 0]);
        assert!(rgba_to_png_data_url(4, 4, vec![0; 3]).is_err());
    }

    #[test]
    fn shrinks_logos_into_pngs() {
        let mut png = Vec::new();
        RgbaImage::from_pixel(96, 64, Rgba([200, 30, 30, 128]))
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let url = bytes_to_png_data_url(&png, 48, 48).unwrap();
        let bytes = STANDARD.decode(url.strip_prefix("data:image/png;base64,").unwrap()).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (48, 32));
        assert_eq!(decoded.get_pixel(10, 10).0[3], 128);
        assert!(bytes_to_png_data_url(b"junk", 48, 48).is_err());
    }

    #[test]
    fn reports_unreadable_files() {
        let dir = tempfile::tempdir().unwrap();
        assert!(file_to_jpeg_data_url(&dir.path().join("missing.jpg"), 10, 10, Scaling::Cover).is_err());
        let junk = dir.path().join("junk.jpg");
        std::fs::write(&junk, b"not an image").unwrap();
        assert!(file_to_jpeg_data_url(&junk, 10, 10, Scaling::Cover).is_err());
    }
}
