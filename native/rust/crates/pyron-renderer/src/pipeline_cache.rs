//! Pipeline state cache keyed by shader, blend, depth, and target format.

use std::collections::HashMap;

use crate::resources::TextureFormat;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PipelineKey {
    pub vertex_shader_slot: u32,
    pub fragment_shader_slot: u32,
    pub target_format: TextureFormat,
    pub depth_test: bool,
    pub alpha_blend: bool,
}

/// Caches logical pipeline IDs to minimize redundant GPU pipeline creation.
#[derive(Debug, Default)]
pub struct PipelineCache {
    entries: HashMap<PipelineKey, u64>,
    next_id: u64,
}

impl PipelineCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns an existing cached pipeline ID or inserts a new entry (`created = true`).
    pub fn get_or_insert(&mut self, key: PipelineKey) -> (u64, bool) {
        if let Some(&id) = self.entries.get(&key) {
            return (id, false);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.entries.insert(key, id);
        (id, true)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_cached_pipeline_for_matching_key() {
        let mut cache = PipelineCache::new();
        let key = PipelineKey {
            vertex_shader_slot: 0,
            fragment_shader_slot: 1,
            target_format: TextureFormat::Bgra8Srgb,
            depth_test: true,
            alpha_blend: false,
        };
        let (id1, created1) = cache.get_or_insert(key);
        let (id2, created2) = cache.get_or_insert(key);
        assert!(created1);
        assert!(!created2);
        assert_eq!(id1, id2);
        assert_eq!(cache.len(), 1);
    }
}
