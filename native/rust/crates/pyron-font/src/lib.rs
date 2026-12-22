//! Real TTF/OTF font loading, Unicode measurement, rasterization, and shelf atlas packing.

use std::collections::HashMap;
use std::path::Path;

use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use pyron_core::{PyronError, PyronResult};

/// Loaded TTF/OTF font supporting Unicode text measurement and glyph rasterization.
#[derive(Clone)]
pub struct PyronFont {
    font: FontArc,
    size_px: f32,
}

impl PyronFont {
    pub fn from_bytes(bytes: Vec<u8>, size_px: f32) -> PyronResult<Self> {
        if !size_px.is_finite() || size_px <= 0.0 {
            return Err(PyronError::InvalidArgument(
                "font size must be a positive finite number".into(),
            ));
        }
        let font = FontArc::try_from_vec(bytes)
            .map_err(|e| PyronError::InvalidArgument(format!("invalid font data: {e}")))?;
        Ok(Self { font, size_px })
    }

    pub fn from_file(path: impl AsRef<Path>, size_px: f32) -> PyronResult<Self> {
        let data = std::fs::read(path.as_ref()).map_err(|e| {
            PyronError::NotFound(format!(
                "failed to read font '{}': {e}",
                path.as_ref().display()
            ))
        })?;
        Self::from_bytes(data, size_px)
    }

    pub fn size_px(&self) -> f32 {
        self.size_px
    }

    pub fn line_height(&self) -> f32 {
        let scaled = self.font.as_scaled(PxScale::from(self.size_px));
        scaled.height() + scaled.line_gap()
    }

    pub fn ascent(&self) -> f32 {
        let scaled = self.font.as_scaled(PxScale::from(self.size_px));
        scaled.ascent()
    }

    pub fn kern(&self, prev: char, next: char) -> f32 {
        let scaled = self.font.as_scaled(PxScale::from(self.size_px));
        scaled.kern(scaled.glyph_id(prev), scaled.glyph_id(next))
    }

    pub fn h_advance(&self, ch: char) -> f32 {
        let scaled = self.font.as_scaled(PxScale::from(self.size_px));
        scaled.h_advance(scaled.glyph_id(ch))
    }

    /// Measures the advance width and line height of a UTF-8 string (supports kerning).
    pub fn measure_text(&self, text: &str) -> (f32, f32) {
        let scaled = self.font.as_scaled(PxScale::from(self.size_px));
        let mut width = 0.0_f32;
        let mut prev_glyph = None;
        for ch in text.chars() {
            let gid = scaled.glyph_id(ch);
            if let Some(prev) = prev_glyph {
                width += scaled.kern(prev, gid);
            }
            width += scaled.h_advance(gid);
            prev_glyph = Some(gid);
        }
        (width, self.line_height())
    }

    /// Rasterizes a single Unicode character into grayscale coverage bytes `(width, height, data)`.
    pub fn rasterize_glyph(&self, ch: char) -> Option<(u32, u32, Vec<u8>)> {
        let scaled = self.font.as_scaled(PxScale::from(self.size_px));
        let glyph = scaled.scaled_glyph(ch);
        let outlined = self.font.outline_glyph(glyph)?;
        let bounds = outlined.px_bounds();
        let w = bounds.width().ceil().max(0.0) as u32;
        let h = bounds.height().ceil().max(0.0) as u32;
        if w == 0 || h == 0 {
            return None;
        }
        let mut buf = vec![0u8; (w * h) as usize];
        outlined.draw(|x, y, cov| {
            let idx = (y * w + x) as usize;
            if idx < buf.len() {
                buf[idx] = (cov.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        });
        Some((w, h, buf))
    }
    /// Rasterizes a Unicode character with positioning metrics for baseline-aligned rendering.
    pub fn rasterize_glyph_with_metrics(&self, ch: char) -> Option<(GlyphMetrics, Vec<u8>)> {
        let scaled = self.font.as_scaled(PxScale::from(self.size_px));
        let gid = scaled.glyph_id(ch);
        let glyph = scaled.scaled_glyph(ch);
        let advance = scaled.h_advance(gid);
        let outlined = self.font.outline_glyph(glyph)?;
        let bounds = outlined.px_bounds();
        let w = bounds.width().ceil().max(0.0) as u32;
        let h = bounds.height().ceil().max(0.0) as u32;
        if w == 0 || h == 0 {
            return None;
        }
        let mut buf = vec![0u8; (w * h) as usize];
        outlined.draw(|x, y, cov| {
            let idx = (y * w + x) as usize;
            if idx < buf.len() {
                buf[idx] = (cov.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        });
        Some((
            GlyphMetrics {
                offset_x: bounds.min.x,
                offset_y: bounds.min.y,
                width: w,
                height: h,
                advance,
            },
            buf,
        ))
    }
}

/// Positioning metrics for a rasterized glyph relative to the pen baseline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphMetrics {
    pub offset_x: f32,
    pub offset_y: f32,
    pub width: u32,
    pub height: u32,
    pub advance: f32,
}

/// Simple shelf-packed grayscale font atlas with glyph caching.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub advance: f32,
}

pub struct FontAtlas {
    width: u32,
    height: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    pixels: Vec<u8>,
    cache: HashMap<char, AtlasRegion>,
}

impl FontAtlas {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            cursor_x: 1,
            cursor_y: 1,
            row_height: 0,
            pixels: vec![0u8; (width * height) as usize],
            cache: HashMap::new(),
        }
    }

    pub fn get_or_insert(&mut self, font: &PyronFont, ch: char) -> Option<AtlasRegion> {
        if let Some(&region) = self.cache.get(&ch) {
            return Some(region);
        }
        let (metrics, data) = font.rasterize_glyph_with_metrics(ch)?;
        let gw = metrics.width;
        let gh = metrics.height;
        if self.cursor_x + gw + 1 > self.width {
            self.cursor_x = 1;
            self.cursor_y += self.row_height + 1;
            self.row_height = 0;
        }
        if self.cursor_y + gh + 1 > self.height {
            return None;
        }
        for row in 0..gh {
            let dst_start = ((self.cursor_y + row) * self.width + self.cursor_x) as usize;
            let src_start = (row * gw) as usize;
            self.pixels[dst_start..dst_start + gw as usize]
                .copy_from_slice(&data[src_start..src_start + gw as usize]);
        }
        let region = AtlasRegion {
            x: self.cursor_x,
            y: self.cursor_y,
            width: gw,
            height: gh,
            offset_x: metrics.offset_x,
            offset_y: metrics.offset_y,
            advance: metrics.advance,
        };
        self.cursor_x += gw + 1;
        self.row_height = self.row_height.max(gh);
        self.cache.insert(ch, region);
        Some(region)
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn glyph_count(&self) -> usize {
        self.cache.len()
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Converts grayscale alpha coverage pixels into RGBA8 white `(255, 255, 255, a)` for GPU upload.
    pub fn to_rgba8(&self) -> Vec<u8> {
        let mut rgba = Vec::with_capacity(self.pixels.len() * 4);
        for &a in &self.pixels {
            rgba.extend_from_slice(&[255, 255, 255, a]);
        }
        rgba
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_system_font_measures_and_packs_atlas_when_available() {
        let candidates = [
            r"C:\Windows\Fonts\arial.ttf",
            r"C:\Windows\Fonts\segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ];
        let Some(path) = candidates.iter().find(|p| Path::new(p).is_file()) else {
            return;
        };
        let font = PyronFont::from_file(path, 32.0).unwrap();
        let (w, h) = font.measure_text("Hello PYRON");
        assert!(w > 0.0 && h > 0.0);

        let mut atlas = FontAtlas::new(512, 512);
        let r = atlas.get_or_insert(&font, 'A').unwrap();
        assert!(r.width > 0 && r.height > 0);
        assert_eq!(atlas.get_or_insert(&font, 'A'), Some(r));
        assert_eq!(atlas.glyph_count(), 1);
    }

    #[test]
    fn rejects_invalid_font_bytes() {
        assert!(PyronFont::from_bytes(b"not a font".to_vec(), 24.0).is_err());
    }
}
