//! Unified asset manager, handle caching, memory tracking, and image decoding (`image`).

use std::collections::HashMap;
use std::path::Path;

use pyron_core::{HandleArena, PyronError, PyronResult, ResourceHandle};

pub const ASSET_KIND_IMAGE: u16 = 10;

/// Decoded RGBA8 image ready for GPU texture upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

impl ImageData {
    pub fn byte_len(&self) -> usize {
        self.rgba8.len()
    }

    pub fn from_bytes(bytes: &[u8]) -> PyronResult<Self> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| PyronError::InvalidArgument(format!("image decode failed: {e}")))?
            .into_rgba8();
        Ok(Self {
            width: img.width(),
            height: img.height(),
            rgba8: img.into_raw(),
        })
    }

    pub fn from_file(path: impl AsRef<Path>) -> PyronResult<Self> {
        let bytes = std::fs::read(path.as_ref()).map_err(|e| {
            PyronError::NotFound(format!(
                "failed to read image '{}': {e}",
                path.as_ref().display()
            ))
        })?;
        Self::from_bytes(&bytes)
    }

    /// Encodes a solid RGBA8 test/procedural image (zero external files required).
    pub fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Self {
        let mut rgba8 = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..(width * height) {
            rgba8.extend_from_slice(&rgba);
        }
        Self {
            width,
            height,
            rgba8,
        }
    }
}

/// Manages cached assets by path with generational handles and byte-budget tracking.
#[derive(Debug)]
pub struct AssetManager {
    images: HandleArena<ImageData>,
    path_cache: HashMap<String, ResourceHandle>,
    total_bytes: usize,
}

impl Default for AssetManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetManager {
    pub fn new() -> Self {
        Self {
            images: HandleArena::new(ASSET_KIND_IMAGE),
            path_cache: HashMap::new(),
            total_bytes: 0,
        }
    }

    pub fn insert_image(
        &mut self,
        key: impl Into<String>,
        image: ImageData,
    ) -> PyronResult<ResourceHandle> {
        let key_str = key.into();
        if let Some(&existing) = self.path_cache.get(&key_str) {
            if self.images.get(existing).is_ok() {
                return Ok(existing);
            }
        }
        let bytes = image.byte_len();
        let handle = self.images.insert(image)?;
        self.total_bytes += bytes;
        self.path_cache.insert(key_str, handle);
        Ok(handle)
    }

    pub fn load_image_file(&mut self, path: impl AsRef<Path>) -> PyronResult<ResourceHandle> {
        let key = path.as_ref().to_string_lossy().into_owned();
        if let Some(&existing) = self.path_cache.get(&key) {
            if self.images.get(existing).is_ok() {
                return Ok(existing);
            }
        }
        let image = ImageData::from_file(path)?;
        self.insert_image(key, image)
    }

    pub fn get_image(&self, handle: ResourceHandle) -> PyronResult<&ImageData> {
        self.images.get(handle)
    }

    pub fn unload_image(&mut self, handle: ResourceHandle) -> PyronResult<()> {
        let removed = self.images.remove(handle)?;
        self.total_bytes = self.total_bytes.saturating_sub(removed.byte_len());
        self.path_cache.retain(|_, v| *v != handle);
        Ok(())
    }

    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    pub fn image_count(&self) -> usize {
        self.images.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_and_unloads_images_with_memory_tracking() {
        let mut mgr = AssetManager::new();
        let h1 = mgr
            .insert_image("white.png", ImageData::solid(4, 4, [255, 255, 255, 255]))
            .unwrap();
        let h2 = mgr
            .insert_image("white.png", ImageData::solid(4, 4, [0, 0, 0, 255]))
            .unwrap();
        assert_eq!(h1, h2);
        assert_eq!(mgr.image_count(), 1);
        assert_eq!(mgr.total_bytes(), 64);

        mgr.unload_image(h1).unwrap();
        assert_eq!(mgr.image_count(), 0);
        assert_eq!(mgr.total_bytes(), 0);
        assert!(mgr.get_image(h1).is_err());
    }

    #[test]
    fn decodes_real_png_bytes() {
        let mut png_bytes = Vec::new();
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        img.write_to(
            &mut std::io::Cursor::new(&mut png_bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
        let decoded = ImageData::from_bytes(&png_bytes).unwrap();
        assert_eq!((decoded.width, decoded.height), (2, 2));
        assert_eq!(&decoded.rgba8[0..4], &[255, 0, 0, 255]);
    }
}
