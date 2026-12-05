//! All handles and raster storage are private to one decode, with no HDC/file/stream.
use super::admission::{Admitted, Kind};
use image::{DynamicImage, RgbaImage};
use std::ptr;
use windows_sys::Win32::Graphics::{Gdi, GdiPlus as Gp};

const FAILED: &str = "Windows 无法解码此矢量图标或尺寸超限";
// GDI+ PixelFormat32bppARGB: 32-bit, alpha, GDI-compatible, canonical (index10).
const ARGB: i32 = 0x0026_200a;

struct Startup(usize);
impl Drop for Startup {
    fn drop(&mut self) {
        unsafe {
            Gp::GdiplusShutdown(self.0);
        }
    }
}

enum MetafileHandle {
    Emf(Gdi::HENHMETAFILE),
    Wmf(Gdi::HMETAFILE),
}
impl Drop for MetafileHandle {
    fn drop(&mut self) {
        unsafe {
            match self {
                Self::Emf(handle) => {
                    Gdi::DeleteEnhMetaFile(*handle);
                }
                Self::Wmf(handle) => {
                    Gdi::DeleteMetaFile(*handle);
                }
            }
        }
    }
}

struct Image(*mut Gp::GpImage);
impl Drop for Image {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                Gp::GdipDisposeImage(self.0);
            }
        }
    }
}

struct Graphics(*mut Gp::GpGraphics);
impl Drop for Graphics {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                Gp::GdipDeleteGraphics(self.0);
            }
        }
    }
}

fn status(value: Gp::Status) -> Result<(), String> {
    if value == 0 {
        Ok(())
    } else {
        Err(FAILED.into())
    }
}

pub(super) fn render(bytes: &[u8], admitted: Admitted) -> Result<DynamicImage, String> {
    let kind = admitted.kind;
    let input = Gp::GdiplusStartupInput {
        GdiplusVersion: 1,
        DebugEventCallback: 0,
        SuppressBackgroundThread: 0,
        SuppressExternalCodecs: 1,
    };
    let mut token = 0;
    unsafe {
        status(Gp::GdiplusStartup(&mut token, &input, ptr::null_mut()))?;
    }
    if token == 0 {
        return Err(FAILED.into());
    }
    let _startup = Startup(token);
    let handle = unsafe {
        match kind {
            Kind::Emf => {
                let raw = Gdi::SetEnhMetaFileBits(bytes.len() as u32, bytes.as_ptr());
                if raw.is_null() {
                    return Err(FAILED.into());
                }
                MetafileHandle::Emf(raw)
            }
            Kind::Wmf { .. } | Kind::WmfRecordFrame { .. } => {
                let offset = if matches!(kind, Kind::Wmf { .. }) {
                    22
                } else {
                    0
                };
                let body = &bytes[offset..];
                let raw = Gdi::SetMetaFileBitsEx(body.len() as u32, body.as_ptr());
                if raw.is_null() {
                    return Err(FAILED.into());
                }
                MetafileHandle::Wmf(raw)
            }
        }
    };
    let mut metafile = Image(ptr::null_mut());
    unsafe {
        match (&handle, kind) {
            (MetafileHandle::Emf(raw), Kind::Emf) => {
                status(Gp::GdipCreateMetafileFromEmf(
                    *raw,
                    0,
                    (&mut metafile.0 as *mut *mut Gp::GpImage).cast(),
                ))?;
            }
            (MetafileHandle::Wmf(raw), Kind::Wmf { bounds, .. })
            | (MetafileHandle::Wmf(raw), Kind::WmfRecordFrame { bounds }) => {
                let (inch, checksum) = match kind {
                    Kind::Wmf { inch, .. } => (inch, u16::from_le_bytes([bytes[20], bytes[21]])),
                    Kind::WmfRecordFrame { .. } => {
                        let checksum = bounds
                            .iter()
                            .fold(0x9ac6 ^ 0xcdd7 ^ 96, |value, bound| value ^ *bound as u16);
                        (96, checksum)
                    }
                    Kind::Emf => return Err(FAILED.into()),
                };
                let placeable = Gp::WmfPlaceableFileHeader {
                    Key: 0x9ac6_cdd7,
                    Hmf: 0,
                    BoundingBox: Gp::PWMFRect16 {
                        Left: bounds[0],
                        Top: bounds[1],
                        Right: bounds[2],
                        Bottom: bounds[3],
                    },
                    Inch: inch as i16,
                    Reserved: 0,
                    Checksum: checksum as i16,
                };
                status(Gp::GdipCreateMetafileFromWmf(
                    *raw,
                    0,
                    &placeable,
                    (&mut metafile.0 as *mut *mut Gp::GpImage).cast(),
                ))?;
            }
            _ => return Err(FAILED.into()),
        }
    }
    if metafile.0.is_null() {
        return Err(FAILED.into());
    }
    let (mut width, mut height) = (0, 0);
    unsafe {
        status(Gp::GdipGetImageWidth(metafile.0, &mut width))?;
        status(Gp::GdipGetImageHeight(metafile.0, &mut height))?;
    }
    if width == 0
        || height == 0
        || width > 4096
        || height > 4096
        || u64::from(width) * u64::from(height) > 4 * 1024 * 1024
        || u64::from(width) * u64::from(height) * admitted.primitive_work as u64 > 64 * 1024 * 1024
    {
        return Err(FAILED.into());
    }
    let count = width as usize * height as usize;
    let mut pixels = Vec::<u32>::new();
    pixels.try_reserve_exact(count).map_err(|_| FAILED)?;
    pixels.resize(count, 0);
    // Bitmap and graphics are declared after the backing pixels and disposed
    // first on all returns/unwinds; GDI+ does not own this caller's scan buffer.
    let mut bitmap = Image(ptr::null_mut());
    unsafe {
        status(Gp::GdipCreateBitmapFromScan0(
            width as i32,
            height as i32,
            (width * 4) as i32,
            ARGB,
            pixels.as_mut_ptr().cast(),
            (&mut bitmap.0 as *mut *mut Gp::GpImage).cast(),
        ))?;
    }
    if bitmap.0.is_null() {
        return Err(FAILED.into());
    }
    let mut graphics = Graphics(ptr::null_mut());
    unsafe {
        status(Gp::GdipGetImageGraphicsContext(bitmap.0, &mut graphics.0))?;
        if graphics.0.is_null() {
            return Err(FAILED.into());
        }
        status(Gp::GdipGraphicsClear(graphics.0, 0))?;
        status(Gp::GdipDrawImageRectI(
            graphics.0,
            metafile.0,
            0,
            0,
            width as i32,
            height as i32,
        ))?;
        status(Gp::GdipFlush(graphics.0, Gp::FlushIntentionSync))?;
    }
    drop(graphics);
    drop(bitmap);
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(count * 4).map_err(|_| FAILED)?;
    for pixel in pixels {
        rgba.extend_from_slice(&[
            (pixel >> 16) as u8,
            (pixel >> 8) as u8,
            pixel as u8,
            (pixel >> 24) as u8,
        ]);
    }
    let image = RgbaImage::from_raw(width, height, rgba).ok_or(FAILED)?;
    Ok(DynamicImage::ImageRgba8(image))
}
