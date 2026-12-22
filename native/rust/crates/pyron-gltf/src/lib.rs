//! glTF 2.0 and GLB model loading built on `gltf-rs`.

use std::path::Path;

use pyron_3d::{Mesh3D, Vertex3D};
use pyron_core::{PyronError, PyronResult};

/// Loaded glTF material metallic-roughness parameters.
#[derive(Debug, Clone)]
pub struct GltfMaterial {
    pub name: Option<String>,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
}

/// Loaded glTF scene summary containing decoded meshes and materials.
#[derive(Debug, Clone)]
pub struct GltfModel {
    pub meshes: Vec<Mesh3D>,
    pub materials: Vec<GltfMaterial>,
    pub node_count: usize,
    pub animation_count: usize,
}

impl GltfModel {
    /// Parses a `.gltf` or `.glb` file from disk, extracting geometry, materials, and metadata.
    pub fn load(path: impl AsRef<Path>) -> PyronResult<Self> {
        let (document, buffers, _images) = gltf::import(path.as_ref()).map_err(|e| {
            PyronError::InvalidArgument(format!(
                "failed to import glTF '{}': {e}",
                path.as_ref().display()
            ))
        })?;

        let materials = document
            .materials()
            .map(|mat| {
                let pbr = mat.pbr_metallic_roughness();
                GltfMaterial {
                    name: mat.name().map(str::to_string),
                    base_color: pbr.base_color_factor(),
                    metallic: pbr.metallic_factor(),
                    roughness: pbr.roughness_factor(),
                }
            })
            .collect();

        let mut meshes = Vec::new();
        for mesh in document.meshes() {
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
                let positions: Vec<[f32; 3]> = reader
                    .read_positions()
                    .map(|it| it.collect())
                    .unwrap_or_default();
                let normals: Vec<[f32; 3]> = reader
                    .read_normals()
                    .map(|it| it.collect())
                    .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);
                let uvs: Vec<[f32; 2]> = reader
                    .read_tex_coords(0)
                    .map(|tc| tc.into_f32().collect())
                    .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);
                let indices: Vec<u32> = reader
                    .read_indices()
                    .map(|it| it.into_u32().collect())
                    .unwrap_or_else(|| (0..positions.len() as u32).collect());

                let vertices = positions
                    .into_iter()
                    .enumerate()
                    .map(|(i, pos)| Vertex3D {
                        position: pos,
                        normal: normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]),
                        uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
                    })
                    .collect();

                meshes.push(Mesh3D { vertices, indices });
            }
        }

        Ok(Self {
            meshes,
            materials,
            node_count: document.nodes().count(),
            animation_count: document.animations().count(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_gltf_returns_error() {
        assert!(GltfModel::load("does_not_exist.glb").is_err());
    }
}
