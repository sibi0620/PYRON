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

/// Extracted glTF/GLB image converted to RGBA8 pixels ready for GPU texture upload.
#[derive(Debug, Clone)]
pub struct GltfTexture {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

/// Loaded glTF scene summary containing decoded meshes and materials.
#[derive(Debug, Clone)]
pub struct GltfModel {
    pub meshes: Vec<Mesh3D>,
    pub materials: Vec<GltfMaterial>,
    pub node_count: usize,
    pub animation_count: usize,
    pub texture_count: usize,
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
            texture_count: _images.len(),
        })
    }
    /// Auto-detects `.gltf`/`.glb` vs `.obj` by file extension and loads the 3D model.
    pub fn load_auto(path: impl AsRef<Path>) -> PyronResult<Self> {
        let p = path.as_ref();
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "gltf" | "glb" => Self::load(p),
            "obj" => Self::load_obj(p),
            other => Err(PyronError::InvalidArgument(format!(
                "unsupported 3D model format '.{other}' (expected .glb, .gltf, or .obj)"
            ))),
        }
    }

    /// Loads a Wavefront `.obj` (and optional `.mtl` materials) using `tobj`.
    pub fn load_obj(path: impl AsRef<Path>) -> PyronResult<Self> {
        let (models, mtl_res) =
            tobj::load_obj(path.as_ref(), &tobj::GPU_LOAD_OPTIONS).map_err(|e| {
                PyronError::InvalidArgument(format!(
                    "failed to load OBJ '{}': {e}",
                    path.as_ref().display()
                ))
            })?;

        let materials: Vec<GltfMaterial> = match mtl_res {
            Ok(mtls) if !mtls.is_empty() => mtls
                .into_iter()
                .map(|m| {
                    let diffuse = m.diffuse.unwrap_or([0.82, 0.84, 0.90]);
                    GltfMaterial {
                        name: Some(m.name),
                        base_color: [
                            diffuse[0],
                            diffuse[1],
                            diffuse[2],
                            m.dissolve.unwrap_or(1.0),
                        ],
                        metallic: 0.0,
                        roughness: 0.7,
                    }
                })
                .collect(),
            _ => vec![GltfMaterial {
                name: None,
                base_color: [0.82, 0.84, 0.90, 1.0],
                metallic: 0.0,
                roughness: 0.7,
            }],
        };

        let mut meshes = Vec::with_capacity(models.len());
        for model in models {
            let m = model.mesh;
            let vert_count = m.positions.len() / 3;
            let has_normals = m.normals.len() == m.positions.len();
            let has_uvs = m.texcoords.len() == vert_count * 2;
            let mut vertices: Vec<Vertex3D> = (0..vert_count)
                .map(|i| Vertex3D {
                    position: [
                        m.positions[i * 3],
                        m.positions[i * 3 + 1],
                        m.positions[i * 3 + 2],
                    ],
                    normal: if has_normals {
                        [m.normals[i * 3], m.normals[i * 3 + 1], m.normals[i * 3 + 2]]
                    } else {
                        [0.0, 0.0, 0.0]
                    },
                    uv: if has_uvs {
                        [m.texcoords[i * 2], m.texcoords[i * 2 + 1]]
                    } else {
                        [0.0, 0.0]
                    },
                })
                .collect();

            if !has_normals {
                for tri in m.indices.chunks_exact(3) {
                    let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    let (p0, p1, p2) = (
                        vertices[i0].position,
                        vertices[i1].position,
                        vertices[i2].position,
                    );
                    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
                    let nx = e1[1] * e2[2] - e1[2] * e2[1];
                    let ny = e1[2] * e2[0] - e1[0] * e2[2];
                    let nz = e1[0] * e2[1] - e1[1] * e2[0];
                    let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
                    let n = [nx / len, ny / len, nz / len];
                    vertices[i0].normal = n;
                    vertices[i1].normal = n;
                    vertices[i2].normal = n;
                }
            }

            meshes.push(Mesh3D {
                vertices,
                indices: m.indices,
            });
        }

        if meshes.is_empty() || meshes.iter().all(|m| m.indices.is_empty()) {
            return Err(PyronError::InvalidArgument(format!(
                "OBJ '{}' contains no valid triangle geometry",
                path.as_ref().display()
            )));
        }

        Ok(Self {
            node_count: meshes.len(),
            meshes,
            materials,
            animation_count: 0,
            texture_count: 0,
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

    #[test]
    fn load_obj_parses_quad_into_two_triangles() {
        let dir = std::env::temp_dir();
        let path = dir.join("pyron_test_quad.obj");
        std::fs::write(&path, "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
        let model = GltfModel::load_auto(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(model.meshes.len(), 1);
        assert_eq!(model.meshes[0].indices.len(), 6);
        assert_eq!(model.meshes[0].vertices.len(), 4);
    }
}
