//! SPIR-V binary validation helpers for Vulkan shader module loading.

use pyron_core::{PyronError, PyronResult};

/// Standard Khronos SPIR-V magic number (`0x07230203`).
pub const SPIRV_MAGIC: u32 = 0x0723_0203;

/// Embedded built-in SPIR-V shaders so installed wheels work from any directory.
pub const TRIANGLE_VERT_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/triangle.vert.spv"
));
pub const TRIANGLE_FRAG_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/triangle.frag.spv"
));
pub const QUAD_VERT_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/quad.vert.spv"
));
pub const QUAD_FRAG_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/quad.frag.spv"
));
pub const TEXT_VERT_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/text.vert.spv"
));
pub const TEXT_FRAG_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/text.frag.spv"
));
pub const SPRITE_FRAG_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/sprite.frag.spv"
));
pub const MESH_VERT_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/mesh.vert.spv"
));
pub const MESH_FRAG_SPV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../shaders/compiled/mesh.frag.spv"
));

/// Validates SPIR-V binary bytes and converts them to aligned `u32` words.
pub fn validate_spirv_bytes(bytes: &[u8]) -> PyronResult<Vec<u32>> {
    if bytes.is_empty() || bytes.len() % 4 != 0 {
        return Err(PyronError::InvalidArgument(
            "SPIR-V binary length must be a non-zero multiple of 4 bytes".into(),
        ));
    }

    let words: Vec<u32> = bytes
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();

    if words[0] != SPIRV_MAGIC {
        return Err(PyronError::InvalidArgument(format!(
            "invalid SPIR-V magic number: expected {SPIRV_MAGIC:#x}, got {:#x}",
            words[0]
        )));
    }

    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_length_and_magic() {
        assert!(validate_spirv_bytes(&[]).is_err());
        assert!(validate_spirv_bytes(&[1, 2, 3]).is_err());
        assert!(validate_spirv_bytes(&[0, 0, 0, 0]).is_err());
    }

    #[test]
    fn accepts_valid_spirv_magic_header() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&SPIRV_MAGIC.to_le_bytes());
        bytes.extend_from_slice(&0x0001_0000_u32.to_le_bytes());
        let words = validate_spirv_bytes(&bytes).unwrap();
        assert_eq!(words[0], SPIRV_MAGIC);
    }
}
