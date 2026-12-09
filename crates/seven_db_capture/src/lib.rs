use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPEncoder;
use image::{DynamicImage, ImageEncoder, RgbaImage};
use serde::{Deserialize, Serialize};
use seven_db_core::CaptureFormat;
use thiserror::Error;
use xcap::{Monitor, Window};

#[derive(Debug, Error)]
pub enum CaptureError {
    #[error("No monitors available for capture")]
    NoMonitors,

    #[error("Monitor with id {0} not found")]
    MonitorNotFound(u32),

    #[error("No active window found to capture")]
    NoActiveWindow,

    #[error("Window with id {0} not found")]
    WindowNotFound(u32),

    #[error("Selected region is empty")]
    EmptyRegion,

    #[error("Screen capture failed: {0}")]
    Backend(String),

    #[error("Image encoding failed: {0}")]
    Encode(#[from] image::ImageError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowInfo {
    pub id: u32,
    pub title: String,
    pub app_name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_minimized: bool,
    pub is_focused: bool,
}

#[derive(Debug, Clone)]
pub struct CapturedFrame {
    pub image: RgbaImage,
    pub origin_x: i32,
    pub origin_y: i32,
    pub scale_factor: f32,
}

pub fn list_monitors() -> Result<Vec<MonitorInfo>, CaptureError> {
    let monitors = Monitor::all().map_err(|e| CaptureError::Backend(e.to_string()))?;
    let mut out = Vec::with_capacity(monitors.len());
    for m in monitors {
        out.push(MonitorInfo {
            id: m.id().unwrap_or(0),
            name: m.name().unwrap_or_else(|_| "Monitor".to_string()),
            x: m.x().unwrap_or(0),
            y: m.y().unwrap_or(0),
            width: m.width().unwrap_or(0),
            height: m.height().unwrap_or(0),
            scale_factor: m.scale_factor().unwrap_or(1.0),
            is_primary: m.is_primary().unwrap_or(false),
        });
    }
    Ok(out)
}

pub fn list_windows() -> Result<Vec<WindowInfo>, CaptureError> {
    let windows = Window::all().map_err(|e| CaptureError::Backend(e.to_string()))?;
    let mut out = Vec::new();
    for w in windows {
        let is_minimized = w.is_minimized().unwrap_or(true);
        let width = w.width().unwrap_or(0);
        let height = w.height().unwrap_or(0);
        let title = w.title().unwrap_or_default();
        if is_minimized || width < 10 || height < 10 || title.trim().is_empty() {
            continue;
        }
        out.push(WindowInfo {
            id: w.id().unwrap_or(0),
            title,
            app_name: w.app_name().unwrap_or_default(),
            x: w.x().unwrap_or(0),
            y: w.y().unwrap_or(0),
            width,
            height,
            is_minimized,
            is_focused: w.is_focused().unwrap_or(false),
        });
    }
    Ok(out)
}

pub fn capture_primary_monitor() -> Result<CapturedFrame, CaptureError> {
    let monitors = Monitor::all().map_err(|e| CaptureError::Backend(e.to_string()))?;
    let target = monitors
        .into_iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .or_else(|| Monitor::all().ok().and_then(|mut v| v.drain(..).next()))
        .ok_or(CaptureError::NoMonitors)?;

    capture_monitor(&target)
}

pub fn capture_monitor_by_id(id: u32) -> Result<CapturedFrame, CaptureError> {
    let monitors = Monitor::all().map_err(|e| CaptureError::Backend(e.to_string()))?;
    let target = monitors
        .into_iter()
        .find(|m| m.id().unwrap_or(0) == id)
        .ok_or(CaptureError::MonitorNotFound(id))?;

    capture_monitor(&target)
}

/// Capture all connected monitors and composite them onto a single virtual desktop canvas.
pub fn capture_all_monitors_composite() -> Result<CapturedFrame, CaptureError> {
    let monitors = Monitor::all().map_err(|e| CaptureError::Backend(e.to_string()))?;
    if monitors.is_empty() {
        return Err(CaptureError::NoMonitors);
    }

    let mut frames = Vec::with_capacity(monitors.len());
    for m in &monitors {
        frames.push(capture_monitor(m)?);
    }
    composite_frames(&frames)
}

pub fn composite_frames(frames: &[CapturedFrame]) -> Result<CapturedFrame, CaptureError> {
    if frames.is_empty() {
        return Err(CaptureError::NoMonitors);
    }
    if frames.len() == 1 {
        return Ok(frames[0].clone());
    }

    let mut min_x = i64::MAX;
    let mut min_y = i64::MAX;
    let mut max_x = i64::MIN;
    let mut max_y = i64::MIN;

    for f in frames {
        let x0 = f.origin_x as i64;
        let y0 = f.origin_y as i64;
        let x1 = x0 + f.image.width() as i64;
        let y1 = y0 + f.image.height() as i64;
        min_x = min_x.min(x0);
        min_y = min_y.min(y0);
        max_x = max_x.max(x1);
        max_y = max_y.max(y1);
    }

    let total_w = u32::try_from(max_x - min_x).map_err(|_| CaptureError::EmptyRegion)?;
    let total_h = u32::try_from(max_y - min_y).map_err(|_| CaptureError::EmptyRegion)?;
    if total_w == 0 || total_h == 0 {
        return Err(CaptureError::EmptyRegion);
    }

    let mut canvas = RgbaImage::from_pixel(total_w, total_h, image::Rgba([0, 0, 0, 255]));
    for f in frames {
        let ox = (f.origin_x as i64 - min_x) as i64;
        let oy = (f.origin_y as i64 - min_y) as i64;
        image::imageops::overlay(&mut canvas, &f.image, ox, oy);
    }

    Ok(CapturedFrame {
        image: canvas,
        origin_x: min_x as i32,
        origin_y: min_y as i32,
        scale_factor: 1.0,
    })
}

fn capture_monitor(monitor: &Monitor) -> Result<CapturedFrame, CaptureError> {
    let raw = monitor
        .capture_image()
        .map_err(|e| CaptureError::Backend(e.to_string()))?;
    let img = convert_xcap_image(raw)?;
    Ok(CapturedFrame {
        image: img,
        origin_x: monitor.x().unwrap_or(0),
        origin_y: monitor.y().unwrap_or(0),
        scale_factor: monitor.scale_factor().unwrap_or(1.0),
    })
}

pub fn capture_active_window(exclude_title_substring: Option<&str>) -> Result<CapturedFrame, CaptureError> {
    let windows = Window::all().map_err(|e| CaptureError::Backend(e.to_string()))?;
    let target = windows
        .into_iter()
        .find(|w| {
            let focused = w.is_focused().unwrap_or(false);
            let minimized = w.is_minimized().unwrap_or(true);
            let width = w.width().unwrap_or(0);
            let height = w.height().unwrap_or(0);
            if !focused || minimized || width < 10 || height < 10 {
                return false;
            }
            if let Some(substr) = exclude_title_substring {
                let title = w.title().unwrap_or_default();
                if title.contains(substr) {
                    return false;
                }
            }
            true
        })
        .ok_or(CaptureError::NoActiveWindow)?;

    capture_window(&target)
}

pub fn capture_window_by_id(id: u32) -> Result<CapturedFrame, CaptureError> {
    let windows = Window::all().map_err(|e| CaptureError::Backend(e.to_string()))?;
    let target = windows
        .into_iter()
        .find(|w| w.id().unwrap_or(0) == id)
        .ok_or(CaptureError::WindowNotFound(id))?;

    capture_window(&target)
}

fn capture_window(window: &Window) -> Result<CapturedFrame, CaptureError> {
    let raw = window
        .capture_image()
        .map_err(|e| CaptureError::Backend(e.to_string()))?;
    let img = convert_xcap_image(raw)?;
    Ok(CapturedFrame {
        image: img,
        origin_x: window.x().unwrap_or(0),
        origin_y: window.y().unwrap_or(0),
        scale_factor: 1.0,
    })
}

/// Convert xcap's RgbaImage (which may come from its re-exported image crate version)
/// into our crate's `image::RgbaImage`.
fn convert_xcap_image(raw: xcap::image::RgbaImage) -> Result<RgbaImage, CaptureError> {
    let (w, h) = raw.dimensions();
    RgbaImage::from_raw(w, h, raw.into_raw())
        .ok_or_else(|| CaptureError::Backend("Failed to convert captured RGBA buffer".into()))
}

pub fn crop_region(
    img: &RgbaImage,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<RgbaImage, CaptureError> {
    if width == 0 || height == 0 || img.width() == 0 || img.height() == 0 {
        return Err(CaptureError::EmptyRegion);
    }
    let clamped_x = x.min(img.width().saturating_sub(1));
    let clamped_y = y.min(img.height().saturating_sub(1));
    let max_w = img.width().saturating_sub(clamped_x);
    let max_h = img.height().saturating_sub(clamped_y);
    let final_w = width.min(max_w);
    let final_h = height.min(max_h);
    if final_w == 0 || final_h == 0 {
        return Err(CaptureError::EmptyRegion);
    }
    let cropped = image::imageops::crop_imm(img, clamped_x, clamped_y, final_w, final_h).to_image();
    Ok(cropped)
}

pub fn encode_rgba_raw(
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    format: CaptureFormat,
    jpeg_quality: u8,
) -> Result<Vec<u8>, CaptureError> {
    let img = RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| CaptureError::Backend("Invalid RGBA image dimensions".into()))?;
    encode_image(&img, format, jpeg_quality)
}

pub fn encode_image(
    img: &RgbaImage,
    format: CaptureFormat,
    jpeg_quality: u8,
) -> Result<Vec<u8>, CaptureError> {
    let mut buf = Vec::new();
    match format {
        CaptureFormat::Png => {
            let encoder = PngEncoder::new(&mut buf);
            encoder.write_image(
                img.as_raw(),
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgba8,
            )?;
        }
        CaptureFormat::Jpeg => {
            let rgb = DynamicImage::ImageRgba8(img.clone()).to_rgb8();
            let quality = jpeg_quality.clamp(10, 100);
            let mut cursor = Cursor::new(&mut buf);
            let mut encoder = JpegEncoder::new_with_quality(&mut cursor, quality);
            encoder.encode_image(&rgb)?;
        }
        CaptureFormat::Webp => {
            let encoder = WebPEncoder::new_lossless(&mut buf);
            encoder.write_image(
                img.as_raw(),
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgba8,
            )?;
        }
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn sample_image() -> RgbaImage {
        RgbaImage::from_fn(20, 10, |x, y| Rgba([x as u8 * 10, y as u8 * 20, 128, 255]))
    }

    #[test]
    fn crop_clamps_to_image_bounds() {
        let img = sample_image();
        let cropped = crop_region(&img, 15, 5, 100, 100).unwrap();
        assert_eq!(cropped.dimensions(), (5, 5));
        assert_eq!(*cropped.get_pixel(0, 0), *img.get_pixel(15, 5));
    }

    #[test]
    fn crop_rejects_empty() {
        let img = sample_image();
        assert!(matches!(
            crop_region(&img, 0, 0, 0, 10),
            Err(CaptureError::EmptyRegion)
        ));
    }

    #[test]
    fn encodes_png_jpeg_and_webp() {
        let img = sample_image();
        let png = encode_image(&img, CaptureFormat::Png, 90).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");

        let jpg = encode_image(&img, CaptureFormat::Jpeg, 85).unwrap();
        assert_eq!(&jpg[..2], &[0xFF, 0xD8]);

        let webp = encode_image(&img, CaptureFormat::Webp, 90).unwrap();
        assert_eq!(&webp[..4], b"RIFF");
        assert_eq!(&webp[8..12], b"WEBP");
    }

    #[test]
    fn composites_multi_monitor_frames_with_negative_origin() {
        let left = CapturedFrame {
            image: RgbaImage::from_pixel(10, 10, Rgba([255, 0, 0, 255])),
            origin_x: -10,
            origin_y: 0,
            scale_factor: 1.0,
        };
        let right = CapturedFrame {
            image: RgbaImage::from_pixel(10, 10, Rgba([0, 255, 0, 255])),
            origin_x: 0,
            origin_y: 5,
            scale_factor: 1.0,
        };
        let comp = composite_frames(&[left, right]).unwrap();
        assert_eq!(comp.origin_x, -10);
        assert_eq!(comp.origin_y, 0);
        assert_eq!(comp.image.dimensions(), (20, 15));
        assert_eq!(*comp.image.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
        assert_eq!(*comp.image.get_pixel(10, 5), Rgba([0, 255, 0, 255]));
    }
}
