//! PBR metallic-roughness material and optional post-processing configuration.

/// Physically based metallic-roughness material descriptor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PbrMaterial {
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 3],
}

impl Default for PbrMaterial {
    fn default() -> Self {
        Self {
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            emissive: [0.0, 0.0, 0.0],
        }
    }
}

impl PbrMaterial {
    pub fn clamped(self) -> Self {
        Self {
            base_color: self.base_color.map(|c| c.clamp(0.0, 1.0)),
            metallic: self.metallic.clamp(0.0, 1.0),
            roughness: self.roughness.clamp(0.04, 1.0),
            emissive: self.emissive.map(|c| c.max(0.0)),
        }
    }
}

/// Optional advanced rendering features (all expensive effects default to off).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PostProcessConfig {
    pub hdr: bool,
    pub bloom: bool,
    pub ssao: bool,
    pub tone_mapping: bool,
    pub msaa_samples: u8,
}
