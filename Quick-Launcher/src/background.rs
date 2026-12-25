use cpui::Bitmap;
use image::imageops::{self, FilterType};
use image::RgbaImage;
use std::path::{Path, PathBuf};
use zune_jpeg::zune_core::{
    bytestream::ZCursor, colorspace::ColorSpace, options::{DecoderOptions, JpegScale},
};
use zune_jpeg::JpegDecoder;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BgKey {
    pub path: String,
    pub width_px: u32,
    pub height_px: u32,
    pub blur: u32,
    pub scale_x: u32,
    pub scale_y: u32,
    pub light: bool,
}

#[derive(Clone, Debug)]
pub struct BgJob {
    pub revision: u64,
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub blur: u32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub light: bool,
}

impl BgJob {
    pub fn key(&self) -> BgKey {
        BgKey {
            path: self.path.to_string_lossy().to_string(),
            width_px: self.width,
            height_px: self.height,
            blur: self.blur,
            scale_x: (self.scale_x * 100.0).round() as u32,
            scale_y: (self.scale_y * 100.0).round() as u32,
            light: self.light,
        }
    }
}

pub struct BgResult {
    pub revision: u64,
    pub key: BgKey,
    pub result: Result<Bitmap, String>,
}

fn clamp_channel(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn add_glow(rgb: &mut [f32; 3], dx: f32, dy: f32, color: [f32; 3], strength: f32) {
    let d = (dx * dx + dy * dy).sqrt();
    if d >= 1.0 {
        return;
    }
    let t = 1.0 - d;
    let a = t * t * strength;
    rgb[0] += color[0] * a;
    rgb[1] += color[1] * a;
    rgb[2] += color[2] * a;
}

/// The default look of the original launcher: two soft radial accent glows over a deep neutral
/// blue-black (or pale blue-white in light mode). Rendering it at a small resolution and
/// letting the image widget scale it keeps startup and resize costs negligible.
pub fn gradient_rgba(width: u32, height: u32, light: bool) -> RgbaImage {
    let w = width.max(1);
    let h = height.max(1);
    let base = if light {
        [0.933, 0.953, 0.984]
    } else {
        [0.043, 0.059, 0.078]
    };
    let glow_blue = [86.0 / 255.0, 135.0 / 255.0, 1.0];
    let glow_cyan = [24.0 / 255.0, 200.0 / 255.0, 219.0 / 255.0];
    let blue_strength = if light { 0.18 } else { 0.16 };
    let cyan_strength = if light { 0.16 } else { 0.14 };
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let fy = y as f32 / h as f32;
        for x in 0..w {
            let fx = x as f32 / w as f32;
            let mut rgb = base;
            let dx1 = (fx - 0.30) / 1.125;
            let dy1 = (fy - 0.20) / 0.75;
            add_glow(&mut rgb, dx1, dy1, glow_blue, blue_strength);
            let dx2 = (fx - 0.70) / 0.875;
            let dy2 = (fy - 0.10) / 0.667;
            add_glow(&mut rgb, dx2, dy2, glow_cyan, cyan_strength);
            let idx = ((y * w + x) * 4) as usize;
            rgba[idx] = clamp_channel(rgb[0]);
            rgba[idx + 1] = clamp_channel(rgb[1]);
            rgba[idx + 2] = clamp_channel(rgb[2]);
            rgba[idx + 3] = 255;
        }
    }
    RgbaImage::from_raw(w, h, rgba).expect("gradient size matches")
}

pub fn default_bitmap(light: bool) -> Bitmap {
    let img = gradient_rgba(320, 240, light);
    let (w, h) = img.dimensions();
    Bitmap::from_rgba(w, h, img.into_raw()).expect("valid rgba")
}

fn scaled_jpeg_dimensions(width: u32, height: u32, scale: JpegScale) -> (u32, u32) {
    let num = scale.numerator() as u32;
    let den = scale.denominator() as u32;
    (
        ((width * num) / den).max(1),
        ((height * num) / den).max(1),
    )
}

fn choose_jpeg_scale(
    width: u32,
    height: u32,
    target_w: u32,
    target_h: u32,
) -> Option<JpegScale> {
    if width == 0 || height == 0 {
        return None;
    }
    let required = (target_w as f32 / width as f32).max(target_h as f32 / height as f32);
    const SCALES: &[JpegScale] = &[
        JpegScale::Eighth,
        JpegScale::Quarter,
        JpegScale::ThreeEighths,
        JpegScale::Half,
        JpegScale::FiveEighths,
        JpegScale::ThreeQuarters,
        JpegScale::SevenEighths,
    ];
    for &scale in SCALES {
        let factor = scale.numerator() as f32 / scale.denominator() as f32;
        if factor >= required {
            return Some(scale);
        }
    }
    None
}

/// JPEG is the dominant wallpaper format and can be much larger than the window. zune-jpeg's
/// reduced IDCT scales directly during decoding (1/8, 1/4, ...), which avoids allocating a
/// hundred-megabyte full-resolution frame just to shrink it to the window size.
fn decode_jpeg_scaled(
    path: &Path,
    target_w: u32,
    target_h: u32,
) -> Result<RgbaImage, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let header_options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut header_decoder =
        JpegDecoder::new_with_options(ZCursor::new(bytes.as_slice()), header_options);
    header_decoder
        .decode_headers()
        .map_err(|e| e.to_string())?;
    let dimensions = header_decoder.info().map(|i| (i.width as u32, i.height as u32));
    let Some((width, height)) = dimensions else {
        return Err("missing JPEG dimensions".into());
    };
    let scale = choose_jpeg_scale(width, height, target_w, target_h);
    let options = if let Some(scale) = scale {
        header_options.jpeg_set_scale(scale)
    } else {
        header_options
    };
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes.as_slice()), options);
    decoder.decode_headers().map_err(|e| e.to_string())?;
    let (out_w, out_h) = decoder
        .output_dimensions()
        .unwrap_or_else(|| match scale {
            Some(s) => {
                let (w, h) = scaled_jpeg_dimensions(width, height, s);
                (w as usize, h as usize)
            }
            None => (width as usize, height as usize),
        });
    let rgba = decoder.decode().map_err(|e| e.to_string())?;
    let (out_w, out_h) = (out_w as u32, out_h as u32);
    if rgba.len() != (out_w as usize) * (out_h as usize) * 4 {
        // Some JPEGs decode as three-channel even with a requested color space; convert safely.
        let rgb = image::RgbImage::from_raw(out_w, out_h, rgba)
            .ok_or_else(|| "unexpected JPEG output size".to_string())?;
        return Ok(image::DynamicImage::ImageRgb8(rgb).to_rgba8());
    }
    RgbaImage::from_raw(out_w, out_h, rgba)
        .ok_or_else(|| "unexpected JPEG output size".to_string())
}

fn decode_raster(path: &Path, target_w: u32, target_h: u32) -> Result<RgbaImage, String> {
    let is_jpeg = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
    if is_jpeg {
        return decode_jpeg_scaled(path, target_w, target_h);
    }
    image::open(path)
        .map(|img| img.to_rgba8())
        .map_err(|e| e.to_string())
}

fn decode_svg(
    bytes: &[u8],
    target_w: u32,
    target_h: u32,
    extra_scale: f32,
) -> Result<RgbaImage, String> {
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(
        bytes,
        &options,
        &resvg::usvg::Resolvers::default(),
    )
        .map_err(|e| e.to_string())?;
    let size = tree.size();
    let src_w = size.width();
    let src_h = size.height();
    if src_w <= 0.0 || src_h <= 0.0 {
        return Err("invalid SVG size".into());
    }
    let cover = (target_w as f32 / src_w)
        .max(target_h as f32 / src_h)
        .max(0.01)
        * extra_scale.max(1.0);
    let max_dim = 4096.0f32;
    let mut scale = cover;
    let out_w = src_w * scale;
    let out_h = src_h * scale;
    if out_w > max_dim || out_h > max_dim || out_w * out_h > 16_000_000.0 {
        let area_ratio: f32 = 16_000_000.0 / (out_w * out_h);
        let factor = (max_dim / out_w.max(out_h)).min(area_ratio.sqrt());
        scale *= factor;
    }
    let width = (src_w * scale).ceil().max(1.0) as u32;
    let height = (src_h * scale).ceil().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| "SVG canvas is too large".to_string())?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    RgbaImage::from_raw(width, height, pixmap.take())
        .ok_or_else(|| "invalid SVG raster".to_string())
}

fn decode_source(
    path: &Path,
    target_w: u32,
    target_h: u32,
    extra_scale: f32,
) -> Result<RgbaImage, String> {
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    if is_svg {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        decode_svg(&bytes, target_w, target_h, extra_scale)
    } else {
        decode_raster(path, target_w, target_h)
    }
}

fn resize_to_fill(src: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    let (sw, sh) = src.dimensions();
    if sw == 0 || sh == 0 {
        return RgbaImage::new(width.max(1), height.max(1));
    }
    let by_width = width as f32 / sw as f32;
    let by_height = height as f32 / sh as f32;
    // `background-size: cover`: fill the window completely, then crop the overflowing
    // dimension around the centre. Using `min` here would letterbox and distort the image.
    let scale = by_width.max(by_height);
    let bw = ((sw as f32 * scale).round() as u32).max(width.max(1));
    let bh = ((sh as f32 * scale).round() as u32).max(height.max(1));
    let scaled = imageops::resize(src, bw, bh, FilterType::Triangle);
    if bw == width && bh == height {
        return scaled;
    }
    imageops::crop_imm(
        &scaled,
        (bw - width) / 2,
        (bh - height) / 2,
        width,
        height,
    )
    .to_image()
}

fn blur_image(src: &RgbaImage, blur_px: u32) -> RgbaImage {
    if blur_px == 0 {
        return src.clone();
    }
    let (w, h) = src.dimensions();
    let factor = ((blur_px as f32) / 3.0).ceil().clamp(1.0, 8.0) as u32;
    let sw = ((w + factor - 1) / factor).max(1);
    let sh = ((h + factor - 1) / factor).max(1);
    let small = imageops::resize(src, sw, sh, FilterType::Triangle);
    let sigma = (blur_px as f32 / factor as f32).max(0.5);
    let blurred = imageops::blur(&small, sigma);
    imageops::resize(&blurred, w, h, FilterType::Triangle)
}

/// Decodes, cover-fits, applies horizontal/vertical stretch around the center and finally
/// blurs. Every expensive step happens on the background worker; the GUI only sees a finished
/// bitmap and stores it.
pub fn render_background(job: &BgJob) -> Result<Bitmap, String> {
    let target_w = job.width.max(1);
    let target_h = job.height.max(1);
    let extra = job.scale_x.max(job.scale_y).max(1.0);
    let src = decode_source(&job.path, target_w, target_h, extra)?;
    let base = resize_to_fill(&src, target_w, target_h);
    let (bw, bh) = base.dimensions();

    let stretched = if (job.scale_x - 1.0).abs() < 0.001 && (job.scale_y - 1.0).abs() < 0.001 {
        base
    } else {
        let sw = ((bw as f32 * job.scale_x).round() as u32).max(1);
        let sh = ((bh as f32 * job.scale_y).round() as u32).max(1);
        imageops::resize(&base, sw, sh, FilterType::Triangle)
    };
    let (sw, sh) = stretched.dimensions();
    let small = gradient_rgba(64, 48, job.light);
    let mut canvas =
        imageops::resize(&small, target_w, target_h, FilterType::Triangle);
    let x = (target_w as i64 - sw as i64) / 2;
    let y = (target_h as i64 - sh as i64) / 2;
    imageops::overlay(&mut canvas, &stretched, x, y);
    let final_img = blur_image(&canvas, job.blur);
    Bitmap::from_rgba(target_w, target_h, final_img.into_raw())
        .ok_or_else(|| "background bitmap size mismatch".to_string())
}

pub fn relative_texture_size(window_w: f32, window_h: f32, scale: f32) -> (u32, u32, f32, f32) {
    let scale = scale.clamp(1.0, 4.0);
    let pw = (window_w.max(1.0) * scale).ceil() as u32;
    let ph = (window_h.max(1.0) * scale).ceil() as u32;
    (pw, ph, window_w.max(1.0), window_h.max(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn render_probe() {
        let path = std::env::var("QL_TEST_BG").expect("QL_TEST_BG");
        let start = std::time::Instant::now();
        let job = BgJob {
            revision: 1,
            path: PathBuf::from(path),
            width: 800,
            height: 600,
            blur: 0,
            scale_x: 1.0,
            scale_y: 1.0,
            light: false,
        };
        let result = render_background(&job);
        eprintln!(
            "render_background elapsed={:?} ok={} err={:?}",
            start.elapsed(),
            result.is_ok(),
            result.err()
        );
    }

}
