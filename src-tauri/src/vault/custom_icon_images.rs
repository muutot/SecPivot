//! Bounded raster/vector decoding and PNG output; no file, URL or credential access.
use image::{DynamicImage, ImageFormat, ImageReader, Limits};
use std::io::Cursor;

pub(super) const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;

fn decode(bytes: &[u8]) -> Result<DynamicImage, String> {
    if bytes.is_empty() || bytes.len() > MAX_INPUT_BYTES {
        return Err("图标图片为空或超过 8 MiB 上限".into());
    }
    if super::metafiles::recognizes(bytes) {
        return super::metafiles::decode(bytes);
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| "无法识别图标图片")?;
    if !matches!(
        reader.format(),
        Some(
            ImageFormat::Png
                | ImageFormat::Jpeg
                | ImageFormat::Gif
                | ImageFormat::Bmp
                | ImageFormat::Ico
                | ImageFormat::Tiff
                | ImageFormat::WebP
        )
    ) {
        return Err(
            "仅支持 PNG、JPEG、GIF、BMP、ICO、TIFF、WebP 及 Windows 有界 EMF/WMF 图标图片".into(),
        );
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    // The library strictly checks dimensions/output size. Decoder-internal
    // allocation accounting is best-effort, not a whole-process memory cap.
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|_| "图标图片无效、不受支持或解码超限")?;
    if image.width() == 0 || image.height() == 0 {
        return Err("图标图片尺寸无效".into());
    }
    Ok(image)
}

fn png(image: DynamicImage, max_output: usize) -> Result<Vec<u8>, String> {
    let mut output = Cursor::new(Vec::new());
    image
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|_| "无法生成 PNG 图标")?;
    let bytes = output.into_inner();
    if bytes.len() > max_output {
        return Err("PNG 图标数据超限".into());
    }
    Ok(bytes)
}

pub(super) fn import_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let image = decode(bytes)?;
    // Official ScaleImage requests exactly128x128 when either side is larger;
    // a small non-square source retains its dimensions and is never enlarged.
    let image = if image.width() > 128 || image.height() > 128 {
        image.resize_exact(128, 128, image::imageops::FilterType::CatmullRom)
    } else {
        image
    };
    png(image, 256 * 1024)
}

pub(super) fn export_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    // Existing icons can exceed the recommended128px size. Export retains
    // their original geometry rather than applying the import resize policy.
    png(decode(bytes)?, 32 * 1024 * 1024)
}

pub(super) fn preview_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let image = decode(bytes)?;
    let image = if image.width() > 128 || image.height() > 128 {
        image.thumbnail(128, 128)
    } else {
        image
    };
    png(image, 256 * 1024)
}
